//! Host-native filesystem candidate collection.
//! Shell syntax and display spelling remain adapter-supplied facts.
use crate::candidate::{Candidate, LiteralPath};
use crate::domain::{ContextSupport, LexicalFacts, QuoteState, TokenTopology};
use std::collections::HashMap;
use std::path::{Component, MAIN_SEPARATOR, Path, PathBuf, is_separator};
use std::sync::Arc;
#[cfg(not(unix))]
use std::time::SystemTime;
use std::{fs, io};
use unicode_casefold::{Locale, UnicodeCaseFold, Variant};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilesystemQuery {
    pub cwd: PathBuf,
    /// Literal path used for lookup; any shell expansion has already been verified.
    pub path_prefix: String,
    /// Literal spelling used for candidates (may differ after home expansion).
    pub insertion_prefix: String,
    pub options: FilesystemOptions,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FilesystemOptions {
    pub ignore_case: bool,
    pub ignore_parent_case: bool,
    pub include_hidden: bool,
    /// Resolve relative to the supplied cwd and insert the absolute result.
    pub absolute_insertion: bool,
}

const MAX_SNAPSHOT_BYTES: usize = 1_048_576;
const MAX_SCANNED_ENTRIES: usize = 65_536;
const DEFAULT_LISTING_CACHE_MAX_DIRS: usize = 32;
const DEFAULT_LISTING_CACHE_MAX_BYTES: usize = 4 * 1024 * 1024;

#[derive(Debug)]
pub enum CollectionError {
    LimitExceeded,
    ReadDirectory(io::Error),
    Cancelled,
}

/// Filesystem metadata stamp used to validate whether a cached directory listing
/// still reflects the on-disk directory. If the stamp cannot be verified or
/// differs in device, inode, or modification time, the listing is invalidated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DirStamp {
    #[cfg(unix)]
    dev: u64,
    #[cfg(unix)]
    ino: u64,
    #[cfg(unix)]
    mtime_sec: i64,
    #[cfg(unix)]
    mtime_nsec: i64,
    #[cfg(not(unix))]
    modified: SystemTime,
    len: u64,
}

impl DirStamp {
    pub fn capture(path: &Path) -> Option<Self> {
        let meta = fs::metadata(path).ok()?;
        if !meta.is_dir() {
            return None;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            Some(Self {
                dev: meta.dev(),
                ino: meta.ino(),
                mtime_sec: meta.mtime(),
                mtime_nsec: meta.mtime_nsec(),
                len: meta.len(),
            })
        }
        #[cfg(not(unix))]
        {
            Some(Self {
                modified: meta.modified().ok()?,
                len: meta.len(),
            })
        }
    }

    pub fn still_matches(&self, path: &Path) -> bool {
        Self::capture(path).is_some_and(|current| current == *self)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    Directory,
    NonDirectory,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectoryEntry {
    pub name: String,
    pub kind: EntryKind,
}

impl DirectoryEntry {
    fn is_directory(&self, abs_dir: &Path) -> bool {
        match self.kind {
            EntryKind::Directory => true,
            EntryKind::NonDirectory => false,
            EntryKind::Unknown => abs_dir.join(&self.name).is_dir(),
        }
    }
}

/// Complete, query-independent snapshot of one directory's UTF-8 entries.
/// Filtering by basename prefix, hidden flag, case sensitivity, and display
/// spelling is performed separately at query time.
#[derive(Debug, Clone)]
pub struct DirectoryListing {
    pub directory: PathBuf,
    pub stamp: Option<DirStamp>,
    pub entries: Arc<[DirectoryEntry]>,
    pub scanned_entries: usize,
    pub retained_bytes: usize,
}

impl DirectoryListing {
    /// Enumerate `directory` once into a query-independent listing.
    /// Returns `Ok(None)` when the directory does not exist or is not a directory.
    pub fn read_cancellable(
        directory: &Path,
        is_cancelled: &dyn Fn() -> bool,
    ) -> Result<Option<Self>, CollectionError> {
        Self::read_with_limits(directory, MAX_SCANNED_ENTRIES, is_cancelled, &|path| {
            fs::read_dir(path)
        })
    }

    fn read_with_limits<I: Iterator<Item = io::Result<fs::DirEntry>>>(
        directory: &Path,
        max_entries: usize,
        is_cancelled: &dyn Fn() -> bool,
        read_directory: &impl Fn(&Path) -> io::Result<I>,
    ) -> Result<Option<Self>, CollectionError> {
        if is_cancelled() {
            return Err(CollectionError::Cancelled);
        }
        let stamp_before = DirStamp::capture(directory);
        let Some(iter) = open_directory(read_directory, directory)? else {
            return Ok(None);
        };
        let mut entries = Vec::new();
        let mut scanned_entries = 0usize;
        let mut retained_bytes = 0usize;
        for entry in iter {
            if scanned_entries.is_multiple_of(64) && is_cancelled() {
                return Err(CollectionError::Cancelled);
            }
            scanned_entries = scanned_entries.saturating_add(1);
            if scanned_entries > max_entries {
                return Err(CollectionError::LimitExceeded);
            }
            let entry = entry.map_err(CollectionError::ReadDirectory)?;
            let name = entry.file_name();
            let Some(name_text) = name.to_str() else {
                continue;
            };
            let kind = match entry.file_type() {
                Ok(ft) if ft.is_dir() => EntryKind::Directory,
                Ok(ft) if ft.is_symlink() => EntryKind::Unknown,
                Ok(_) => EntryKind::NonDirectory,
                Err(_) => EntryKind::Unknown,
            };
            let owned = name_text.to_owned();
            retained_bytes =
                retained_bytes.saturating_add(size_of::<DirectoryEntry>() + owned.capacity());
            entries.push(DirectoryEntry { name: owned, kind });
        }
        if is_cancelled() {
            return Err(CollectionError::Cancelled);
        }
        let stamp_after = DirStamp::capture(directory);
        let stamp = match (stamp_before, stamp_after) {
            (Some(a), Some(b)) if a == b => Some(b),
            _ => None,
        };
        Ok(Some(Self {
            directory: directory.to_path_buf(),
            stamp,
            entries: Arc::from(entries),
            scanned_entries,
            retained_bytes,
        }))
    }

    pub fn is_fresh(&self) -> bool {
        self.stamp
            .is_some_and(|stamp| stamp.still_matches(&self.directory))
    }
}

/// Bounded LRU cache of query-independent `DirectoryListing`s with `DirStamp`
/// freshness validation so external filesystem changes invalidate cached listings.
#[derive(Debug)]
pub struct DirectoryListingCache {
    entries: HashMap<PathBuf, DirectoryListing>,
    order: Vec<PathBuf>,
    max_dirs: usize,
    max_bytes: usize,
    total_bytes: usize,
    #[cfg(test)]
    read_dir_count: usize,
}

impl Default for DirectoryListingCache {
    fn default() -> Self {
        Self::new(
            DEFAULT_LISTING_CACHE_MAX_DIRS,
            DEFAULT_LISTING_CACHE_MAX_BYTES,
        )
    }
}

impl DirectoryListingCache {
    pub fn new(max_dirs: usize, max_bytes: usize) -> Self {
        Self {
            entries: HashMap::new(),
            order: Vec::new(),
            max_dirs: max_dirs.max(1),
            max_bytes: max_bytes.max(1),
            total_bytes: 0,
            #[cfg(test)]
            read_dir_count: 0,
        }
    }

    #[cfg(test)]
    fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn has_fresh(&self, directory: &Path) -> bool {
        self.entries
            .get(directory)
            .is_some_and(DirectoryListing::is_fresh)
    }

    #[cfg(test)]
    pub fn read_dir_count(&self) -> usize {
        self.read_dir_count
    }

    fn touch(&mut self, key: &Path) {
        self.order.retain(|p| p != key);
        self.order.push(key.to_path_buf());
    }

    fn remove_entry(&mut self, key: &Path) {
        if let Some(removed) = self.entries.remove(key) {
            self.total_bytes = self.total_bytes.saturating_sub(removed.retained_bytes);
            self.order.retain(|p| p != key);
        }
    }

    fn insert(&mut self, listing: DirectoryListing) {
        if listing.stamp.is_none() || listing.retained_bytes > self.max_bytes {
            self.remove_entry(&listing.directory);
            return;
        }
        self.remove_entry(&listing.directory);
        let eviction_limit = self.order.len();
        for _ in 0..eviction_limit {
            if self.entries.len() < self.max_dirs
                && self.total_bytes + listing.retained_bytes <= self.max_bytes
            {
                break;
            }
            let Some(oldest) = self.order.first().cloned() else {
                break;
            };
            self.remove_entry(&oldest);
        }
        let key = listing.directory.clone();
        self.total_bytes += listing.retained_bytes;
        self.entries.insert(key.clone(), listing);
        self.order.push(key);
    }

    /// Return a fresh `DirectoryListing` for `directory`, enumerating from disk
    /// only on cache miss or when `DirStamp` indicates the directory changed.
    pub fn get_or_read(
        &mut self,
        directory: &Path,
        is_cancelled: &dyn Fn() -> bool,
    ) -> Result<Option<DirectoryListing>, CollectionError> {
        self.get_or_read_with_limit(directory, MAX_SCANNED_ENTRIES, is_cancelled)
    }

    fn get_or_read_with_limit(
        &mut self,
        directory: &Path,
        max_entries: usize,
        is_cancelled: &dyn Fn() -> bool,
    ) -> Result<Option<DirectoryListing>, CollectionError> {
        if is_cancelled() {
            return Err(CollectionError::Cancelled);
        }
        if let Some(existing) = self.entries.get(directory).cloned() {
            if existing.is_fresh() {
                if existing.scanned_entries > max_entries {
                    return Err(CollectionError::LimitExceeded);
                }
                self.touch(directory);
                return Ok(Some(existing));
            }
            self.remove_entry(directory);
        }
        #[cfg(test)]
        {
            self.read_dir_count += 1;
        }
        let Some(listing) =
            DirectoryListing::read_with_limits(directory, max_entries, is_cancelled, &|path| {
                fs::read_dir(path)
            })?
        else {
            return Ok(None);
        };
        let result = listing.clone();
        self.insert(listing);
        Ok(Some(result))
    }
}

/// Outcome of a cached filesystem collection, carrying the directory stamp
/// when a single directory was listed so callers can attach a sound `ReuseScope`.
#[derive(Debug)]
pub struct FilesystemCollection {
    pub candidates: Vec<Candidate>,
    pub listed_directory: Option<(PathBuf, Option<DirStamp>)>,
}

type ListingProvider<'a> =
    &'a mut dyn FnMut(&Path, usize) -> Result<Option<DirectoryListing>, CollectionError>;

impl FilesystemQuery {
    /// Build a `FilesystemQuery` from normalized `LexicalFacts` when eligible.
    ///
    /// Honors `TokenTopology` and `QuoteState` so shell virtual namespaces
    /// (e.g. PowerShell `HKLM:\` / `Env:\`) and unverified/quoted contexts are
    /// never probed against the host OS filesystem.
    pub fn from_lexical(
        lexical: &LexicalFacts,
        cwd: &Path,
        home: Option<&Path>,
        options: FilesystemOptions,
    ) -> Option<Self> {
        if lexical.context_support != ContextSupport::Verified
            || lexical.quote_state != QuoteState::Unquoted
            || !lexical.cursor_at_word_end()
            || !cwd.is_absolute()
        {
            return None;
        }
        match lexical.token_topology {
            TokenTopology::ShellVirtualNamespace => return None,
            TokenTopology::BareWord => {
                if lexical.command_position != crate::domain::CommandPosition::Argument {
                    return None;
                }
            }
            TokenTopology::OsPath => {}
        }
        let prefix = lexical.prefix_to_cursor.as_str();
        if let Some(rest) = prefix.strip_prefix("~/") {
            let home_dir = home.filter(|h| h.is_absolute())?;
            let trimmed = rest.trim_start_matches('/');
            let mut opts = options;
            opts.absolute_insertion = true;
            return Some(Self {
                cwd: home_dir.to_path_buf(),
                path_prefix: trimmed.to_string(),
                insertion_prefix: prefix.to_string(),
                options: opts,
            });
        }
        Some(Self {
            cwd: cwd.to_path_buf(),
            path_prefix: prefix.to_string(),
            insertion_prefix: prefix.to_string(),
            options,
        })
    }

    /// Return the single absolute directory this query will enumerate when
    /// `ignore_parent_case` is disabled.
    pub fn single_target_directory(&self) -> Option<PathBuf> {
        if self.options.ignore_parent_case || !self.is_valid_lookup() {
            return None;
        }
        let (typed_dir, _) = split_prefix(&self.path_prefix);
        Some(self.cwd.join(typed_dir))
    }

    /// Collect an optional query; a request without one has no file candidates.
    pub fn collect_optional(query: Option<Self>) -> Result<Vec<Candidate>, CollectionError> {
        query.map_or_else(|| Ok(Vec::new()), |query| query.collect())
    }

    /// Collect an optional query using a shared query-independent directory
    /// listing cache.
    pub fn collect_optional_cached(
        query: Option<&Self>,
        cache: &mut DirectoryListingCache,
        is_cancelled: &dyn Fn() -> bool,
    ) -> Result<FilesystemCollection, CollectionError> {
        match query {
            None => Ok(FilesystemCollection {
                candidates: Vec::new(),
                listed_directory: None,
            }),
            Some(query) => query.collect_cached(cache, is_cancelled),
        }
    }

    pub fn collect(&self) -> Result<Vec<Candidate>, CollectionError> {
        self.collect_with_budget(MAX_SNAPSHOT_BYTES, MAX_SCANNED_ENTRIES)
    }

    /// Collect candidates by separating directory enumeration (via `cache`)
    /// from query-time prefix/case/hidden/display filtering.
    pub fn collect_cached(
        &self,
        cache: &mut DirectoryListingCache,
        is_cancelled: &dyn Fn() -> bool,
    ) -> Result<FilesystemCollection, CollectionError> {
        self.collect_cached_with_precomputed(cache, None, is_cancelled)
    }

    /// Like `collect_cached`, but consumes a `precomputed` worker result
    /// (including errors, `Ok(None)`, or uncacheable oversized listings) so the
    /// daemon event loop never re-reads the same directory.
    pub fn collect_cached_with_precomputed(
        &self,
        cache: &mut DirectoryListingCache,
        mut precomputed: Option<(PathBuf, Result<Option<DirectoryListing>, CollectionError>)>,
        is_cancelled: &dyn Fn() -> bool,
    ) -> Result<FilesystemCollection, CollectionError> {
        self.collect_with_provider(
            MAX_SNAPSHOT_BYTES,
            MAX_SCANNED_ENTRIES,
            is_cancelled,
            &mut |abs_dir, max_entries| {
                if precomputed.as_ref().is_some_and(|(p, _)| p == abs_dir) {
                    let (_, res) = precomputed.take().expect("checked Some");
                    let Some(listing) = res? else {
                        return Ok(None);
                    };
                    if listing.scanned_entries > max_entries {
                        return Err(CollectionError::LimitExceeded);
                    }
                    cache.insert(listing.clone());
                    return Ok(Some(listing));
                }
                cache.get_or_read_with_limit(abs_dir, max_entries, is_cancelled)
            },
        )
    }

    fn is_valid_lookup(&self) -> bool {
        if !self.cwd.is_absolute()
            || self.path_prefix.contains('\0')
            || self.insertion_prefix.contains('\0')
        {
            return false;
        }
        let prefix = Path::new(&self.path_prefix);
        supports_lookup_prefix(prefix)
            && !(self.options.absolute_insertion
                && matches!(
                    prefix.components().next(),
                    Some(Component::Prefix(_) | Component::RootDir)
                ))
    }

    fn collect_with_provider(
        &self,
        budget: usize,
        mut remaining_entries: usize,
        is_cancelled: &dyn Fn() -> bool,
        get_listing: ListingProvider<'_>,
    ) -> Result<FilesystemCollection, CollectionError> {
        if is_cancelled() {
            return Err(CollectionError::Cancelled);
        }
        if !self.is_valid_lookup() {
            return Ok(FilesystemCollection {
                candidates: Vec::new(),
                listed_directory: None,
            });
        }
        let (typed_directory, basename) = split_prefix(&self.path_prefix);
        let directory = Path::new(typed_directory);
        let (insertion_directory, _) = split_prefix(&self.insertion_prefix);
        let (exact_directory, resolved_directories) = if self.options.ignore_parent_case {
            (
                None,
                self.resolve_directories_with(
                    directory,
                    budget,
                    &mut remaining_entries,
                    get_listing,
                )?,
            )
        } else {
            (Some(directory), Vec::new())
        };
        let display_anchor = if self.options.ignore_parent_case {
            let Some(anchor) = self.insertion_prefix.strip_suffix(&self.path_prefix) else {
                return Ok(FilesystemCollection {
                    candidates: Vec::new(),
                    listed_directory: None,
                });
            };
            anchor
        } else {
            ""
        };
        let folded_prefix: Vec<_> = if self.options.ignore_case {
            fold(basename).collect()
        } else {
            Vec::new()
        };
        let mut candidates = Vec::new();
        let mut retained_bytes = 0usize;
        let mut listed_directory: Option<(PathBuf, Option<DirStamp>)> = None;
        let mut listed_count = 0usize;
        for directory in exact_directory
            .into_iter()
            .chain(resolved_directories.iter().map(PathBuf::as_path))
        {
            let corrected_display;
            let insertion_directory = if self.options.ignore_parent_case {
                let Some(spelling) = corrected_directory_spelling(typed_directory, directory)
                else {
                    continue;
                };
                corrected_display = format!("{display_anchor}{spelling}");
                &corrected_display
            } else {
                insertion_directory
            };
            let abs_dir = self.cwd.join(directory);
            let Some(listing) = get_listing(&abs_dir, remaining_entries)? else {
                continue;
            };
            remaining_entries = remaining_entries
                .checked_sub(listing.scanned_entries)
                .ok_or(CollectionError::LimitExceeded)?;
            listed_count += 1;
            if listed_count == 1 {
                listed_directory = Some((listing.directory.clone(), listing.stamp));
            } else {
                listed_directory = None;
            }
            self.filter_listing_into(
                &listing,
                directory,
                &abs_dir,
                insertion_directory,
                basename,
                &folded_prefix,
                budget,
                &mut retained_bytes,
                &mut candidates,
            )?;
        }
        candidates.sort_by(|a, b| a.text.cmp(&b.text));
        Ok(FilesystemCollection {
            candidates,
            listed_directory,
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn filter_listing_into(
        &self,
        listing: &DirectoryListing,
        directory: &Path,
        abs_dir: &Path,
        insertion_directory: &str,
        basename: &str,
        folded_prefix: &[char],
        budget: usize,
        retained_bytes: &mut usize,
        candidates: &mut Vec<Candidate>,
    ) -> Result<(), CollectionError> {
        let mut display_directory = String::with_capacity(insertion_directory.len());
        push_display(&mut display_directory, insertion_directory);
        let shared_query: Arc<str> = Arc::from(self.insertion_prefix.as_str());
        for entry in listing.entries.iter() {
            let name_text = entry.name.as_str();
            if !self.options.include_hidden
                && name_text.starts_with('.')
                && !basename.starts_with('.')
            {
                continue;
            }
            if !name_text.starts_with(basename)
                && !(self.options.ignore_case && {
                    let mut folded_name = fold(name_text);
                    folded_prefix.iter().all(|&c| folded_name.next() == Some(c))
                })
            {
                continue;
            }
            let is_directory = entry.is_directory(abs_dir);
            let path = directory.join(name_text);
            let path = if self.options.absolute_insertion {
                self.cwd.join(path)
            } else {
                path
            };
            let mut text = String::with_capacity(
                insertion_directory.len() + name_text.len() + usize::from(is_directory),
            );
            text.push_str(&display_directory);
            push_display(&mut text, name_text);
            if is_directory {
                text.push(MAIN_SEPARATOR);
            }
            let path_bytes = path.capacity();
            let candidate = Candidate {
                text,
                description: if is_directory { "directory" } else { "file" }.into(),
                kind: if is_directory { "directory" } else { "file" }.into(),
                insert_text: None,
                cursor_offset: None,
                literal_path: Some(LiteralPath {
                    path,
                    ignore_case: self.options.ignore_case,
                }),
                source_group: Default::default(),
                extras: Some(Box::new(crate::candidate::CandidateExtras {
                    prematched_for_query: Some(Arc::clone(&shared_query)),
                    ..Default::default()
                })),
            };
            *retained_bytes += size_of::<Candidate>()
                + candidate.text.capacity()
                + candidate.description.capacity()
                + candidate.kind.capacity()
                + path_bytes;
            if *retained_bytes > budget {
                return Err(CollectionError::LimitExceeded);
            }
            candidates.push(candidate);
        }
        Ok(())
    }

    fn resolve_directories_with(
        &self,
        directory: &Path,
        budget: usize,
        remaining_entries: &mut usize,
        get_listing: ListingProvider<'_>,
    ) -> Result<Vec<PathBuf>, CollectionError> {
        let mut directories = vec![PathBuf::new()];
        for component in directory.components() {
            let Component::Normal(name) = component else {
                let mut remaining_bytes = budget;
                for path in &mut directories {
                    path.push(component.as_os_str());
                    remaining_bytes = remaining_bytes
                        .checked_sub(size_of::<PathBuf>() + path.capacity())
                        .ok_or(CollectionError::LimitExceeded)?;
                }
                continue;
            };
            let Some(name) = name.to_str() else {
                return Ok(Vec::new());
            };
            let folded: Vec<_> = fold(name).collect();
            let mut matches = Vec::new();
            let mut remaining_bytes = budget;
            for path in directories {
                let abs_path = self.cwd.join(&path);
                let Some(listing) = get_listing(&abs_path, *remaining_entries)? else {
                    continue;
                };
                *remaining_entries = remaining_entries
                    .checked_sub(listing.scanned_entries)
                    .ok_or(CollectionError::LimitExceeded)?;
                for entry in listing.entries.iter() {
                    if fold(&entry.name).eq(folded.iter().copied()) && entry.is_directory(&abs_path)
                    {
                        let next = path.join(&entry.name);
                        remaining_bytes = remaining_bytes
                            .checked_sub(size_of::<PathBuf>() + next.capacity())
                            .ok_or(CollectionError::LimitExceeded)?;
                        matches.push(next);
                    }
                }
            }
            if matches.is_empty() {
                return Ok(matches);
            }
            directories = matches;
        }
        Ok(directories)
    }

    fn collect_with_budget(
        &self,
        budget: usize,
        remaining_entries: usize,
    ) -> Result<Vec<Candidate>, CollectionError> {
        self.collect_from(budget, remaining_entries, &|path| fs::read_dir(path))
    }

    fn collect_from<I: Iterator<Item = io::Result<fs::DirEntry>>>(
        &self,
        budget: usize,
        remaining_entries: usize,
        read_directory: &impl Fn(&Path) -> io::Result<I>,
    ) -> Result<Vec<Candidate>, CollectionError> {
        self.collect_with_provider(
            budget,
            remaining_entries,
            &|| false,
            &mut |abs_dir, max_entries| {
                DirectoryListing::read_with_limits(abs_dir, max_entries, &|| false, read_directory)
            },
        )
        .map(|collection| collection.candidates)
    }

    #[cfg(test)]
    fn resolve_directories<I: Iterator<Item = io::Result<fs::DirEntry>>>(
        &self,
        directory: &Path,
        budget: usize,
        remaining_entries: &mut usize,
        read_directory: &impl Fn(&Path) -> io::Result<I>,
    ) -> Result<Vec<PathBuf>, CollectionError> {
        self.resolve_directories_with(
            directory,
            budget,
            remaining_entries,
            &mut |abs_dir, max_entries| {
                DirectoryListing::read_with_limits(abs_dir, max_entries, &|| false, read_directory)
            },
        )
    }
}

/// Append display text: controls and literal backslashes get distinct escapes.
fn push_display(text: &mut String, raw: &str) {
    for c in raw.chars() {
        if c == '\\' && !is_separator(c) {
            text.push_str("\\\\");
        } else if c.is_control() {
            text.extend(c.escape_default());
        } else {
            text.push(c);
        }
    }
}

fn open_directory<I>(
    read_directory: &impl Fn(&Path) -> io::Result<I>,
    path: &Path,
) -> Result<Option<I>, CollectionError> {
    match read_directory(path) {
        Ok(entries) => Ok(Some(entries)),
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
            ) =>
        {
            Ok(None)
        }
        Err(error) => Err(CollectionError::ReadDirectory(error)),
    }
}

fn fold(text: &str) -> impl Iterator<Item = char> + '_ {
    text.case_fold_with(Variant::Simple, Locale::NonTurkic)
}

/// Substitute the on-disk names without normalizing the typed separators or dots.
fn corrected_directory_spelling(typed: &str, resolved: &Path) -> Option<String> {
    let prefix_len = match Path::new(typed).components().next() {
        Some(Component::Prefix(prefix)) => prefix.as_os_str().len(),
        _ => 0,
    };
    let (prefix, rest) = typed.split_at(prefix_len);
    let mut names = resolved
        .components()
        .filter_map(|component| match component {
            Component::Normal(name) => Some(name),
            _ => None,
        });
    let mut spelling = String::with_capacity(typed.len());
    spelling.push_str(prefix);
    for part in rest.split_inclusive(is_separator) {
        let (typed_name, separator) = part.split_at(part.trim_end_matches(is_separator).len());
        let name = match typed_name {
            "" | "." | ".." => typed_name,
            _ => names.next()?.to_str()?,
        };
        spelling.push_str(name);
        spelling.push_str(separator);
    }
    names.next().is_none().then_some(spelling)
}

// A drive-qualified relative path requires per-drive shell state that this
// verified cwd-relative/absolute query does not supply. Decide before I/O.
fn supports_lookup_prefix(prefix: &Path) -> bool {
    !matches!(prefix.components().next(), Some(Component::Prefix(_))) || prefix.is_absolute()
}

fn split_prefix(prefix: &str) -> (&str, &str) {
    prefix
        .rfind(is_separator)
        .map_or(("", prefix), |i| (&prefix[..=i], &prefix[i + 1..]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_insensitive_prefixes_preserve_the_names_on_disk() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join("Ωmega"), "").unwrap();
        std::fs::write(root.path().join(".Ωmega"), "").unwrap();
        let mut query = FilesystemQuery {
            cwd: root.path().into(),
            path_prefix: "ωM".into(),
            insertion_prefix: "ωM".into(),
            options: FilesystemOptions::default(),
        };
        assert!(query.collect().unwrap().is_empty());
        query.options.ignore_case = true;
        let candidates = query.collect().unwrap();
        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].text, "Ωmega");
        assert_eq!(
            candidates[0].literal_path.as_deref(),
            Some(Path::new("Ωmega"))
        );
    }

    #[test]
    fn folded_parent_lookup_preserves_actual_names_under_the_query_anchor() {
        let root = tempfile::tempdir().unwrap();
        let actual = root.path().join("Folder").join("Child");
        std::fs::create_dir_all(&actual).unwrap();
        std::fs::write(actual.join("Name"), "").unwrap();
        std::fs::write(actual.join(".hidden"), "").unwrap();
        let typed = format!("folder{MAIN_SEPARATOR}CHILD{MAIN_SEPARATOR}");
        let mut query = FilesystemQuery {
            cwd: root.path().into(),
            path_prefix: format!("{typed}na"),
            insertion_prefix: format!("~/{typed}na"),
            options: FilesystemOptions {
                ignore_case: true,
                ignore_parent_case: true,
                absolute_insertion: true,
                ..FilesystemOptions::default()
            },
        };
        let rows = query.collect().unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(
            rows[0].text,
            format!("~/Folder{MAIN_SEPARATOR}Child{MAIN_SEPARATOR}Name")
        );
        assert_eq!(
            rows[0].literal_path.as_deref(),
            Some(actual.join("Name").as_path())
        );

        query.path_prefix = typed.clone();
        query.insertion_prefix = format!("~/{typed}");
        assert_eq!(query.collect().unwrap().len(), 1);
        query.options.include_hidden = true;
        assert_eq!(query.collect().unwrap().len(), 2);
    }

    #[test]
    fn oversized_snapshot_is_rejected_as_a_whole() {
        let root = tempfile::tempdir().unwrap();
        let query = FilesystemQuery {
            cwd: root.path().into(),
            path_prefix: String::new(),
            insertion_prefix: String::new(),
            options: FilesystemOptions::default(),
        };
        let budget = size_of::<Candidate>() + 64;
        std::fs::write(root.path().join("first"), "").unwrap();
        assert_eq!(
            query
                .collect_with_budget(budget, MAX_SCANNED_ENTRIES)
                .unwrap()
                .len(),
            1
        );
        std::fs::write(root.path().join("other"), "").unwrap();
        assert!(matches!(
            query.collect_with_budget(budget, MAX_SCANNED_ENTRIES),
            Err(CollectionError::LimitExceeded)
        ));
    }

    #[test]
    fn snapshot_budget_admits_exactly_the_bytes_the_candidates_retain() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join("file"), "").unwrap();
        std::fs::write(root.path().join("longer-file-name"), "").unwrap();
        std::fs::create_dir(root.path().join("directory")).unwrap();
        for absolute_insertion in [false, true] {
            let query = FilesystemQuery {
                cwd: root.path().into(),
                path_prefix: String::new(),
                insertion_prefix: String::new(),
                options: FilesystemOptions {
                    absolute_insertion,
                    ..FilesystemOptions::default()
                },
            };
            let retained: usize = query
                .collect()
                .unwrap()
                .iter()
                .map(|candidate| {
                    size_of::<Candidate>()
                        + candidate.text.capacity()
                        + candidate.description.capacity()
                        + candidate.kind.capacity()
                        + candidate.literal_path.as_ref().unwrap().path.capacity()
                })
                .sum();

            assert_eq!(
                query
                    .collect_with_budget(retained, MAX_SCANNED_ENTRIES)
                    .unwrap()
                    .len(),
                3
            );
            assert!(matches!(
                query.collect_with_budget(retained - 1, MAX_SCANNED_ENTRIES),
                Err(CollectionError::LimitExceeded)
            ));
        }
    }

    #[test]
    fn scan_limit_counts_nonmatching_entries_across_parent_and_leaf() {
        let root = tempfile::tempdir().unwrap();
        let parent = root.path().join("Folder");
        std::fs::create_dir(&parent).unwrap();
        std::fs::write(root.path().join("unrelated"), "").unwrap();
        std::fs::write(parent.join("first"), "").unwrap();
        std::fs::write(parent.join("second"), "").unwrap();
        let mut query = FilesystemQuery {
            cwd: root.path().into(),
            path_prefix: "absent".into(),
            insertion_prefix: "absent".into(),
            options: FilesystemOptions::default(),
        };
        assert!(query.collect_with_budget(MAX_SNAPSHOT_BYTES, 1).is_err());
        assert!(
            query
                .collect_with_budget(MAX_SNAPSHOT_BYTES, 2)
                .unwrap()
                .is_empty()
        );
        query.path_prefix = format!("folder{MAIN_SEPARATOR}absent");
        query.insertion_prefix = query.path_prefix.clone();
        query.options.ignore_parent_case = true;
        assert!(query.collect_with_budget(MAX_SNAPSHOT_BYTES, 3).is_err());
        assert!(
            query
                .collect_with_budget(MAX_SNAPSHOT_BYTES, 4)
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn a_directory_iteration_error_discards_the_snapshot() {
        let root = tempfile::tempdir().unwrap();
        let parent = root.path().join("Folder");
        fs::create_dir(&parent).unwrap();
        fs::write(parent.join("match"), "").unwrap();
        let typed_path = format!("folder{MAIN_SEPARATOR}mat");
        for (cwd, prefix, ignore_parent_case, failing_directory) in [
            (parent.as_path(), "mat", false, parent.as_path()),
            (root.path(), typed_path.as_str(), true, root.path()),
            (root.path(), typed_path.as_str(), true, parent.as_path()),
        ] {
            let query = FilesystemQuery {
                cwd: cwd.into(),
                path_prefix: prefix.into(),
                insertion_prefix: prefix.into(),
                options: FilesystemOptions {
                    ignore_parent_case,
                    ..FilesystemOptions::default()
                },
            };
            assert_eq!(query.collect().unwrap().len(), 1);
            let read_directory = |path: &Path| {
                let error = (path == failing_directory)
                    .then(|| Err(io::Error::from(io::ErrorKind::ConnectionReset)));
                Ok(fs::read_dir(path)?.chain(error))
            };
            assert!(matches!(
                query.collect_from(MAX_SNAPSHOT_BYTES, MAX_SCANNED_ENTRIES, &read_directory),
                Err(CollectionError::ReadDirectory(error)) if error.kind() == io::ErrorKind::ConnectionReset
            ));
        }
    }

    #[test]
    fn appending_parents_counts_against_the_directory_budget() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir(root.path().join("Folder")).unwrap();
        let query = FilesystemQuery {
            cwd: root.path().into(),
            path_prefix: "folder".into(),
            insertion_prefix: "folder".into(),
            options: FilesystemOptions::default(),
        };
        let budget = size_of::<PathBuf>() + PathBuf::new().join("Folder").capacity();
        let mut parents = PathBuf::from("folder");
        for _ in 0..8 {
            parents.push("..");
        }
        let read_directory = |path: &Path| fs::read_dir(path);
        assert!(
            query
                .resolve_directories(Path::new("folder"), budget, &mut 16, &read_directory)
                .is_ok()
        );
        assert!(matches!(
            query.resolve_directories(&parents, budget, &mut 16, &read_directory),
            Err(CollectionError::LimitExceeded)
        ));
    }

    #[test]
    fn host_paths_preserve_relative_and_explicit_prefix_spelling() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir(root.path().join("child")).unwrap();
        std::fs::write(root.path().join("sample"), "").unwrap();
        std::fs::create_dir(root.path().join("sample-dir")).unwrap();
        let cases: [(PathBuf, String, String, PathBuf, String); 6] = [
            (
                root.path().to_path_buf(),
                "sam".into(),
                "sam".into(),
                PathBuf::from("sample"),
                "sample".into(),
            ),
            (
                root.path().to_path_buf(),
                "./sam".into(),
                "./sam".into(),
                PathBuf::from("./sample"),
                "./sample".into(),
            ),
            (
                root.path().join("child"),
                "../sam".into(),
                "../sam".into(),
                PathBuf::from("../sample"),
                "../sample".into(),
            ),
            (
                root.path().to_path_buf(),
                "child//../sam".into(),
                "child//../sam".into(),
                PathBuf::from("child//../sample"),
                "child//../sample".into(),
            ),
            (
                root.path().to_path_buf(),
                root.path().join("sam").to_str().unwrap().into(),
                root.path().join("sam").to_str().unwrap().into(),
                root.path().join("sample"),
                root.path().join("sample").to_str().unwrap().into(),
            ),
            (
                root.path().to_path_buf(),
                root.path().join("sam").to_str().unwrap().into(),
                "~/sam".into(),
                root.path().join("sample"),
                "~/sample".into(),
            ),
        ];
        for (cwd, lookup_prefix, display_prefix, expected_path, expected_text) in cases {
            let query = FilesystemQuery {
                cwd,
                path_prefix: lookup_prefix,
                insertion_prefix: display_prefix,
                options: FilesystemOptions::default(),
            };
            let candidates = query.collect().unwrap();
            let file = candidates.iter().find(|c| c.kind == "file").unwrap();
            assert_eq!(
                file.literal_path.as_ref().unwrap().as_os_str(),
                expected_path.as_os_str()
            );
            assert_eq!(file.text, expected_text);
            let directory = candidates.iter().find(|c| c.kind == "directory").unwrap();
            assert!(directory.text.ends_with(MAIN_SEPARATOR));
            assert!(
                !directory
                    .literal_path
                    .as_ref()
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .ends_with(is_separator)
            );
        }
        // Prefix splitting must retain a typed trailing separator rather than
        // treating the directory itself as a basename to complete.
        let query = FilesystemQuery {
            cwd: root.path().to_path_buf(),
            path_prefix: "./".into(),
            insertion_prefix: "./".into(),
            options: FilesystemOptions::default(),
        };
        assert!(query.collect().unwrap().iter().any(|c| c.text == "./sample"
            && c.literal_path.as_ref().unwrap().as_os_str() == std::ffi::OsStr::new("./sample")));
        assert_eq!(split_prefix("../child//"), ("../child//", ""));
    }

    #[test]
    fn collection_uses_host_separators_and_request_cwd() {
        let first = tempfile::tempdir().unwrap();
        let second = tempfile::tempdir().unwrap();
        std::fs::create_dir(first.path().join("directory")).unwrap();
        std::fs::write(first.path().join("sample"), "").unwrap();
        let mut query = FilesystemQuery {
            cwd: first.path().into(),
            path_prefix: "sam".into(),
            insertion_prefix: "sam".into(),
            options: FilesystemOptions::default(),
        };
        assert_eq!(
            query.collect().unwrap()[0].literal_path.as_deref(),
            Some(Path::new("sample"))
        );
        query.cwd = second.path().into();
        assert!(query.collect().unwrap().is_empty());
        query.cwd = first.path().into();
        query.path_prefix = "dire".into();
        query.insertion_prefix = "dire".into();
        let rows = query.collect().unwrap();
        assert_eq!(rows[0].text, format!("directory{MAIN_SEPARATOR}"));
        assert_eq!(
            rows[0].literal_path.as_deref(),
            Some(Path::new("directory"))
        );
        let host_prefix = format!("child{MAIN_SEPARATOR}");
        assert_eq!(split_prefix(&host_prefix), (host_prefix.as_str(), ""));
    }

    #[test]
    fn lookup_prefix_policy_does_not_depend_on_filesystem_contents() {
        assert!(supports_lookup_prefix(Path::new("child")));
        assert!(supports_lookup_prefix(Path::new("./child")));
        if is_separator('\\') {
            assert!(!supports_lookup_prefix(Path::new("C:child")));
            assert!(!supports_lookup_prefix(Path::new(r"C:child\sam")));
            assert!(supports_lookup_prefix(Path::new(r"C:\child")));
        } else {
            // On hosts without drive syntax this is an ordinary relative name.
            assert!(supports_lookup_prefix(Path::new("C:child")));
        }
    }

    #[cfg(unix)]
    #[test]
    fn display_distinguishes_controls_from_literal_backslashes() {
        let temp = tempfile::tempdir().unwrap();
        for name in ["tab\tname", "tab\\tname", "line\nname", "line\\nname"] {
            std::fs::write(temp.path().join(name), "").unwrap();
        }
        let query = FilesystemQuery {
            cwd: temp.path().into(),
            path_prefix: String::new(),
            insertion_prefix: String::new(),
            options: FilesystemOptions::default(),
        };
        let rows = query.collect().unwrap();
        let displays: std::collections::HashSet<_> = rows.iter().map(|c| c.text.as_str()).collect();
        assert_eq!(displays.len(), 4);
        assert!(
            rows.iter().any(|c| c.text == "tab\\tname"
                && c.literal_path.as_deref() == Some(Path::new("tab\tname")))
        );
        assert!(rows.iter().any(|c| c.text == "tab\\\\tname"
            && c.literal_path.as_deref() == Some(Path::new("tab\\tname"))));
    }

    /// Reverses `push_display` on hosts where a backslash is not a separator.
    #[cfg(unix)]
    fn parse_display(display: &str) -> Option<String> {
        let mut raw = String::new();
        let mut chars = display.chars();
        while let Some(c) = chars.next() {
            if c != '\\' {
                raw.push(c);
                continue;
            }
            raw.push(match chars.next()? {
                '\\' => '\\',
                't' => '\t',
                'n' => '\n',
                'r' => '\r',
                'u' => {
                    let rest = chars.as_str().strip_prefix('{')?;
                    let (digits, rest) = rest.split_once('}')?;
                    chars = rest.chars();
                    char::from_u32(u32::from_str_radix(digits, 16).ok()?)?
                }
                _ => return None,
            });
        }
        Some(raw)
    }

    /// Randomized only. Distinct names never share a display, because every
    /// display parses back to the one name that produced it.
    #[cfg(unix)]
    #[test]
    fn display_is_control_free_and_reversible_for_any_name() {
        bolero::check!().with_type::<String>().for_each(|raw| {
            let mut display = String::new();
            push_display(&mut display, raw);
            assert!(!display.chars().any(char::is_control));
            assert_eq!(parse_display(&display).as_ref(), Some(raw));
        });
    }

    /// Randomized only.
    #[test]
    fn split_prefix_cuts_after_the_last_separator_for_any_prefix() {
        bolero::check!().with_type::<String>().for_each(|prefix| {
            let (directory, basename) = split_prefix(prefix);
            assert_eq!(format!("{directory}{basename}"), *prefix);
            assert!(!basename.contains(is_separator));
            assert!(directory.is_empty() || directory.ends_with(is_separator));
        });
    }

    /// Randomized only. A spelling that already names the resolved directories
    /// comes back unchanged, including its dots and repeated separators.
    #[cfg(unix)]
    #[test]
    fn corrected_spelling_keeps_any_typed_path_that_already_matches() {
        const PARTS: [&str; 6] = ["", ".", "..", "name", "Name", "\u{e9}t\u{e9}"];
        bolero::check!().with_type::<Vec<u8>>().for_each(|choices| {
            let typed = choices
                .iter()
                .map(|&choice| PARTS[usize::from(choice) % PARTS.len()])
                .collect::<Vec<_>>()
                .join("/");
            assert_eq!(
                corrected_directory_spelling(&typed, Path::new(&typed)),
                Some(typed)
            );
        });
    }

    #[cfg(unix)]
    #[test]
    fn non_utf8_names_are_skipped_without_lossy_substitution() {
        use std::os::unix::ffi::OsStringExt;
        let temp = tempfile::tempdir().unwrap();
        match std::fs::write(
            temp.path()
                .join(std::ffi::OsString::from_vec(vec![b'a', 0xff])),
            "",
        ) {
            Ok(()) => {}
            Err(error)
                if cfg!(target_os = "macos") && error.raw_os_error() == Some(libc::EILSEQ) =>
            {
                // Some macOS filesystems reject this name before it can be collected.
                eprintln!("filesystem rejects the non-UTF-8 fixture: {error}");
                return;
            }
            Err(error) => panic!("failed to create non-UTF-8 fixture: {error}"),
        }
        let query = FilesystemQuery {
            cwd: temp.path().into(),
            path_prefix: String::new(),
            insertion_prefix: String::new(),
            options: FilesystemOptions::default(),
        };
        assert!(query.collect().unwrap().is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn literal_candidates_preserve_controls_and_classify_symlink_directories() {
        let temp = tempfile::tempdir().unwrap();
        for name in ["日本語 space", "tab\tname", "line\nname", ".hidden"] {
            std::fs::write(temp.path().join(name), "").unwrap();
        }
        std::fs::create_dir(temp.path().join("directory")).unwrap();
        std::os::unix::fs::symlink("directory", temp.path().join("link")).unwrap();
        let query = FilesystemQuery {
            cwd: temp.path().into(),
            path_prefix: String::new(),
            insertion_prefix: String::new(),
            options: FilesystemOptions::default(),
        };
        let rows = query.collect().unwrap();
        assert_eq!(rows.len(), 5);
        assert!(rows.iter().any(
            |c| c.literal_path.as_deref() == Some(Path::new("line\nname"))
                && c.text == "line\\nname"
        ));
        assert!(
            rows.iter()
                .any(|c| c.literal_path.as_deref() == Some(Path::new("link"))
                    && c.kind == "directory")
        );
        assert!(!rows.iter().any(|c| c.text.starts_with('.')));
    }
    #[cfg(unix)]
    #[test]
    fn cwd_and_prefix_are_request_local_and_literal() {
        let first = tempfile::tempdir().unwrap();
        let second = tempfile::tempdir().unwrap();
        std::fs::write(first.path().join("a*b"), "").unwrap();
        std::fs::write(second.path().join("another"), "").unwrap();
        let mut query = FilesystemQuery {
            cwd: first.path().into(),
            path_prefix: "a*".into(),
            insertion_prefix: "a*".into(),
            options: FilesystemOptions::default(),
        };
        assert_eq!(query.collect().unwrap()[0].text, "a*b");
        query.cwd = second.path().into();
        assert!(query.collect().unwrap().is_empty());
    }

    #[test]
    fn directory_listing_separates_enumeration_from_query_time_filtering() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join("alpha.txt"), "").unwrap();
        std::fs::write(root.path().join("alpine.txt"), "").unwrap();
        std::fs::write(root.path().join("Beta.txt"), "").unwrap();
        std::fs::write(root.path().join(".hidden"), "").unwrap();
        std::fs::create_dir(root.path().join("alps")).unwrap();

        let mut cache = DirectoryListingCache::default();
        let never_cancel = || false;

        // First query enumerates once.
        let q1 = FilesystemQuery {
            cwd: root.path().into(),
            path_prefix: "a".into(),
            insertion_prefix: "a".into(),
            options: FilesystemOptions::default(),
        };
        let r1 = q1.collect_cached(&mut cache, &never_cancel).unwrap();
        assert_eq!(cache.read_dir_count(), 1);
        assert_eq!(
            r1.candidates
                .iter()
                .map(|c| c.text.as_str())
                .collect::<Vec<_>>(),
            vec![
                "alpha.txt",
                "alpine.txt",
                format!("alps{MAIN_SEPARATOR}").as_str()
            ]
        );

        // Longer prefix reuses the cached DirectoryListing with zero extra read_dir.
        let q2 = FilesystemQuery {
            path_prefix: "alp".into(),
            insertion_prefix: "alp".into(),
            ..q1.clone()
        };
        let r2 = q2.collect_cached(&mut cache, &never_cancel).unwrap();
        assert_eq!(cache.read_dir_count(), 1);
        assert_eq!(r2.candidates.len(), 3);

        // Different prefix, hidden toggle, and case-folding reuse the exact same listing!
        let q3 = FilesystemQuery {
            path_prefix: "b".into(),
            insertion_prefix: "b".into(),
            options: FilesystemOptions {
                ignore_case: true,
                ..FilesystemOptions::default()
            },
            ..q1.clone()
        };
        let r3 = q3.collect_cached(&mut cache, &never_cancel).unwrap();
        assert_eq!(cache.read_dir_count(), 1);
        assert_eq!(r3.candidates.len(), 1);
        assert_eq!(r3.candidates[0].text, "Beta.txt");

        let q4 = FilesystemQuery {
            path_prefix: "".into(),
            insertion_prefix: "".into(),
            options: FilesystemOptions {
                include_hidden: true,
                ..FilesystemOptions::default()
            },
            ..q1
        };
        let r4 = q4.collect_cached(&mut cache, &never_cancel).unwrap();
        assert_eq!(cache.read_dir_count(), 1);
        assert!(r4.candidates.iter().any(|c| c.text == ".hidden"));
    }

    #[test]
    fn directory_listing_cache_invalidates_on_external_directory_change() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join("first.txt"), "").unwrap();

        let mut cache = DirectoryListingCache::default();
        let never_cancel = || false;
        let query = FilesystemQuery {
            cwd: root.path().into(),
            path_prefix: "".into(),
            insertion_prefix: "".into(),
            options: FilesystemOptions::default(),
        };
        let before = query.collect_cached(&mut cache, &never_cancel).unwrap();
        assert_eq!(before.candidates.len(), 1);
        assert_eq!(cache.read_dir_count(), 1);

        // External mutation: create a new file and ensure mtime advances even on
        // coarse-grained filesystems by touching or waiting briefly if needed.
        std::thread::sleep(std::time::Duration::from_millis(15));
        std::fs::write(root.path().join("second.txt"), "").unwrap();

        let after = query.collect_cached(&mut cache, &never_cancel).unwrap();
        assert_eq!(cache.read_dir_count(), 2);
        assert_eq!(
            after
                .candidates
                .iter()
                .map(|c| c.text.as_str())
                .collect::<Vec<_>>(),
            vec!["first.txt", "second.txt"]
        );
    }

    #[test]
    fn directory_listing_respects_cancellation_and_cache_bounds() {
        let d1 = tempfile::tempdir().unwrap();
        let d2 = tempfile::tempdir().unwrap();
        let d3 = tempfile::tempdir().unwrap();
        std::fs::write(d1.path().join("a"), "").unwrap();
        std::fs::write(d2.path().join("b"), "").unwrap();
        std::fs::write(d3.path().join("c"), "").unwrap();

        let mut cache = DirectoryListingCache::new(2, 1024 * 1024);
        assert!(matches!(
            cache.get_or_read(d1.path(), &|| true),
            Err(CollectionError::Cancelled)
        ));
        assert_eq!(cache.len(), 0);

        cache.get_or_read(d1.path(), &|| false).unwrap();
        cache.get_or_read(d2.path(), &|| false).unwrap();
        assert_eq!(cache.len(), 2);
        cache.get_or_read(d3.path(), &|| false).unwrap();
        assert_eq!(cache.len(), 2);
    }

    #[test]
    fn from_lexical_skips_virtual_namespaces_and_bare_command_words() {
        use crate::domain::{CommandPosition, OffsetEncoding};

        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("alpha.txt"), "").unwrap();

        let virtual_lex = LexicalFacts::from_encoded(
            "cd HKLM:\\Sof".into(),
            12,
            OffsetEncoding::Utf8Bytes,
            3,
            12,
            CommandPosition::Argument,
            Some("cd".into()),
            QuoteState::Unquoted,
            TokenTopology::ShellVirtualNamespace,
            ContextSupport::Verified,
        )
        .unwrap();
        assert!(
            FilesystemQuery::from_lexical(
                &virtual_lex,
                dir.path(),
                None,
                FilesystemOptions::default()
            )
            .is_none()
        );

        let bare_cmd = LexicalFacts::from_encoded(
            "alp".into(),
            3,
            OffsetEncoding::Utf8Bytes,
            0,
            3,
            CommandPosition::CommandWord,
            None,
            QuoteState::Unquoted,
            TokenTopology::BareWord,
            ContextSupport::Verified,
        )
        .unwrap();
        assert!(
            FilesystemQuery::from_lexical(
                &bare_cmd,
                dir.path(),
                None,
                FilesystemOptions::default()
            )
            .is_none()
        );

        let path_cmd = LexicalFacts::from_encoded(
            "./alp".into(),
            5,
            OffsetEncoding::Utf8Bytes,
            0,
            5,
            CommandPosition::CommandWord,
            None,
            QuoteState::Unquoted,
            TokenTopology::OsPath,
            ContextSupport::Verified,
        )
        .unwrap();
        let query = FilesystemQuery::from_lexical(
            &path_cmd,
            dir.path(),
            None,
            FilesystemOptions::default(),
        )
        .unwrap();
        let mut cache = DirectoryListingCache::default();
        let out = query.collect_cached(&mut cache, &|| false).unwrap();
        assert_eq!(out.candidates.len(), 1);
        assert_eq!(out.candidates[0].text, "./alpha.txt");
    }

    #[test]
    fn filtered_budget_applies_to_matching_candidates_not_unfiltered_directory_size() {
        let dir = tempfile::tempdir().unwrap();
        for i in 0..200 {
            std::fs::write(dir.path().join(format!("unrelated_{i:04}.txt")), "").unwrap();
        }
        std::fs::write(dir.path().join("target_one.txt"), "").unwrap();
        let query = FilesystemQuery {
            cwd: dir.path().into(),
            path_prefix: "target_".into(),
            insertion_prefix: "target_".into(),
            options: FilesystemOptions::default(),
        };
        // Budget large enough for 1 candidate, far smaller than 201 DirectoryEntries.
        let small_budget = size_of::<Candidate>() + 128;
        let out = query
            .collect_with_budget(small_budget, MAX_SCANNED_ENTRIES)
            .unwrap();
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].text, "target_one.txt");
    }

    #[test]
    fn directory_listing_cache_enforces_freshness_lru_and_byte_caps() {
        assert_eq!(DEFAULT_LISTING_CACHE_MAX_BYTES, 4 * 1024 * 1024);

        let d1 = tempfile::tempdir().unwrap();
        let d2 = tempfile::tempdir().unwrap();
        let d3 = tempfile::tempdir().unwrap();
        let sub = d1.path().join("realdir");
        std::fs::create_dir(&sub).unwrap();
        std::fs::write(d1.path().join("a.txt"), "").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(&sub, d1.path().join("link_to_dir")).unwrap();
        std::fs::write(d2.path().join("b.txt"), "").unwrap();
        std::fs::write(d3.path().join("c.txt"), "").unwrap();

        let l1 = DirectoryListing::read_cancellable(d1.path(), &|| false)
            .unwrap()
            .unwrap();
        assert!(l1.stamp.is_some());
        assert!(l1.retained_bytes >= l1.entries.len() * size_of::<DirectoryEntry>());
        #[cfg(unix)]
        {
            let link_entry = l1
                .entries
                .iter()
                .find(|e| e.name == "link_to_dir")
                .expect("symlink present");
            assert_eq!(link_entry.kind, EntryKind::Unknown);
            let file_entry = l1
                .entries
                .iter()
                .find(|e| e.name == "a.txt")
                .expect("file present");
            assert_eq!(file_entry.kind, EntryKind::NonDirectory);
        }

        // Exact byte cap tests: listing == max_bytes accepted, > max_bytes rejected,
        // and retained_bytes equals exact entry struct + name capacity sum.
        let l2 = DirectoryListing::read_cancellable(d2.path(), &|| false)
            .unwrap()
            .unwrap();
        assert_eq!(
            l2.retained_bytes,
            size_of::<DirectoryEntry>() + l2.entries[0].name.capacity()
        );
        let mut exact_fit = DirectoryListingCache::new(4, l2.retained_bytes);
        exact_fit.insert(l2.clone());
        assert!(exact_fit.has_fresh(d2.path()));

        // Concurrent directory mutation during read_with_limits yields stamp == None.
        let race_dir = tempfile::tempdir().unwrap();
        std::fs::write(race_dir.path().join("init.txt"), "").unwrap();
        let raced = DirectoryListing::read_with_limits(
            race_dir.path(),
            MAX_SCANNED_ENTRIES,
            &|| false,
            &|p| {
                std::thread::sleep(std::time::Duration::from_millis(15));
                std::fs::write(p.join("added_mid_read.txt"), "").unwrap();
                fs::read_dir(p)
            },
        )
        .unwrap()
        .unwrap();
        assert!(raced.stamp.is_none());

        let l3 = DirectoryListing::read_cancellable(d3.path(), &|| false)
            .unwrap()
            .unwrap();
        let mut too_small = DirectoryListingCache::new(4, l2.retained_bytes - 1);
        assert!(!too_small.has_fresh(d2.path()));
        too_small.insert(l2.clone());
        assert_eq!(too_small.len(), 0);
        assert!(!too_small.has_fresh(d2.path()));

        // Cache with room for l2 + l3 exactly, then inserting a 3rd entry evicts LRU.
        let mut cache = DirectoryListingCache::new(4, l2.retained_bytes + l3.retained_bytes);
        cache.insert(l2.clone());
        cache.insert(l3.clone());
        assert!(cache.has_fresh(d2.path()));
        assert!(cache.has_fresh(d3.path()));
        assert_eq!(cache.total_bytes, l2.retained_bytes + l3.retained_bytes);

        // Reading d2 touches it so d3 becomes LRU; reading d2 with max_entries < scanned fails.
        assert!(
            cache
                .get_or_read_with_limit(d2.path(), l2.scanned_entries, &|| false)
                .is_ok()
        );
        assert!(matches!(
            cache.get_or_read_with_limit(d2.path(), l2.scanned_entries - 1, &|| false),
            Err(CollectionError::LimitExceeded)
        ));
        assert_eq!(
            cache.order,
            vec![d3.path().to_path_buf(), d2.path().to_path_buf()]
        );

        // Inserting d1 (with retained_bytes > 0) evicts d3 first because d2 was touched,
        // leaving d2 intact in cache.order.
        let mut l3_dup = l3.clone();
        l3_dup.directory = d1.path().to_path_buf();
        cache.insert(l3_dup);
        assert!(!cache.has_fresh(d3.path()));
        assert!(cache.has_fresh(d2.path()));
        assert_eq!(
            cache.order,
            vec![d2.path().to_path_buf(), d1.path().to_path_buf()]
        );

        // Unstamped listing is never cached and removes any existing entry while keeping d1.
        let mut unstamped = l2.clone();
        unstamped.stamp = None;
        cache.insert(unstamped);
        assert!(!cache.has_fresh(d2.path()));
        assert_eq!(cache.order, vec![d1.path().to_path_buf()]);
    }

    #[test]
    fn filesystem_query_guards_precomputed_and_prematched_behavior() {
        use crate::domain::{CommandPosition, OffsetEncoding};
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("alpha.txt"), "").unwrap();

        let make_lex = |buf: &str,
                        cursor: usize,
                        start: usize,
                        end: usize,
                        pos: CommandPosition,
                        quote: QuoteState,
                        topo: TokenTopology,
                        support: ContextSupport| {
            LexicalFacts::from_encoded(
                buf.into(),
                cursor,
                OffsetEncoding::Utf8Bytes,
                start,
                end,
                pos,
                Some("cat".into()),
                quote,
                topo,
                support,
            )
            .unwrap()
        };

        // ContextSupport::NativeOnly, quoted, mid-word cursor, and relative cwd all return None.
        let native_only = make_lex(
            "cat al",
            6,
            4,
            6,
            CommandPosition::Argument,
            QuoteState::Unquoted,
            TokenTopology::BareWord,
            ContextSupport::NativeOnly,
        );
        assert!(
            FilesystemQuery::from_lexical(&native_only, dir.path(), None, Default::default())
                .is_none()
        );
        let quoted = make_lex(
            "cat 'al",
            7,
            4,
            7,
            CommandPosition::Argument,
            QuoteState::Single,
            TokenTopology::BareWord,
            ContextSupport::Verified,
        );
        assert!(
            FilesystemQuery::from_lexical(&quoted, dir.path(), None, Default::default()).is_none()
        );
        let mid_word = make_lex(
            "cat alpha",
            6,
            4,
            9,
            CommandPosition::Argument,
            QuoteState::Unquoted,
            TokenTopology::BareWord,
            ContextSupport::Verified,
        );
        assert!(
            FilesystemQuery::from_lexical(&mid_word, dir.path(), None, Default::default())
                .is_none()
        );
        let valid_lex = make_lex(
            "cat al",
            6,
            4,
            6,
            CommandPosition::Argument,
            QuoteState::Unquoted,
            TokenTopology::BareWord,
            ContextSupport::Verified,
        );
        assert!(
            FilesystemQuery::from_lexical(
                &valid_lex,
                Path::new("relative"),
                None,
                Default::default()
            )
            .is_none()
        );

        let query = FilesystemQuery::from_lexical(&valid_lex, dir.path(), None, Default::default())
            .unwrap();
        assert_eq!(
            query.single_target_directory(),
            Some(dir.path().to_path_buf())
        );

        let mut ignore_parent = query.clone();
        ignore_parent.options.ignore_parent_case = true;
        assert_eq!(ignore_parent.single_target_directory(), None);

        let bad_nul = FilesystemQuery {
            cwd: dir.path().into(),
            path_prefix: "a\0b".into(),
            insertion_prefix: "ab".into(),
            options: FilesystemOptions::default(),
        };
        assert_eq!(bad_nul.single_target_directory(), None);
        let bad_abs_ins = FilesystemQuery {
            cwd: dir.path().into(),
            path_prefix: "/tmp/a".into(),
            insertion_prefix: "~/a".into(),
            options: FilesystemOptions {
                absolute_insertion: true,
                ..Default::default()
            },
        };
        assert_eq!(bad_abs_ins.single_target_directory(), None);

        // Precomputed listing path: matching directory uses precomputed, respects scanned limit,
        // and attaches query-bound prematched_for_query to filtered candidates.
        let mut cache = DirectoryListingCache::default();
        let listing = DirectoryListing::read_cancellable(dir.path(), &|| false)
            .unwrap()
            .unwrap();
        let col = query
            .collect_cached_with_precomputed(
                &mut cache,
                Some((dir.path().to_path_buf(), Ok(Some(listing.clone())))),
                &|| false,
            )
            .unwrap();
        assert_eq!(col.candidates.len(), 1);
        assert_eq!(col.candidates[0].prematched_for_query(), Some("al"));
        assert_eq!(cache.read_dir_count(), 0);

        // Exact MAX_SCANNED_ENTRIES passes; MAX_SCANNED_ENTRIES + 2 fails (kills == and >=).
        let mut at_max = listing.clone();
        at_max.scanned_entries = MAX_SCANNED_ENTRIES;
        assert!(
            query
                .collect_cached_with_precomputed(
                    &mut cache,
                    Some((dir.path().to_path_buf(), Ok(Some(at_max)))),
                    &|| false,
                )
                .is_ok()
        );

        let mut huge = listing;
        huge.scanned_entries = MAX_SCANNED_ENTRIES + 2;
        assert!(matches!(
            query.collect_cached_with_precomputed(
                &mut cache,
                Some((dir.path().to_path_buf(), Ok(Some(huge)))),
                &|| false,
            ),
            Err(CollectionError::LimitExceeded)
        ));

        // ignore_parent_case resolves case-folded parent dirs while skipping sibling directories
        // whose names do not match and regular files whose names match (case-insensitive-FS safe).
        let case_dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(case_dir.path().join("sub")).unwrap();
        std::fs::write(case_dir.path().join("sub/target.txt"), "").unwrap();
        std::fs::create_dir(case_dir.path().join("other")).unwrap();
        std::fs::write(case_dir.path().join("other/target.txt"), "").unwrap();
        std::fs::write(case_dir.path().join("fileonly"), "regular file").unwrap();
        let case_query = FilesystemQuery {
            cwd: case_dir.path().into(),
            path_prefix: "SUB/tar".into(),
            insertion_prefix: "SUB/tar".into(),
            options: FilesystemOptions {
                ignore_parent_case: true,
                ..Default::default()
            },
        };
        let mut case_cache = DirectoryListingCache::default();
        let case_out = case_query
            .collect_cached(&mut case_cache, &|| false)
            .unwrap();
        assert_eq!(case_out.candidates.len(), 1);
        assert_eq!(case_out.candidates[0].text, "sub/target.txt");

        let mut remaining_entries = MAX_SCANNED_ENTRIES;
        let resolved_file = case_query
            .resolve_directories_with(
                Path::new("FILEONLY"),
                64 * 1024,
                &mut remaining_entries,
                &mut |dir, limit| {
                    DirectoryListing::read_with_limits(dir, limit, &|| false, &|p| fs::read_dir(p))
                },
            )
            .unwrap();
        assert!(resolved_file.is_empty());

        // Precomputed listing for a DIFFERENT directory falls back to reading target dir.
        let mut cache2 = DirectoryListingCache::default();
        let other_dir = tempfile::tempdir().unwrap();
        let col2 = query
            .collect_cached_with_precomputed(
                &mut cache2,
                Some((other_dir.path().to_path_buf(), Ok(None))),
                &|| false,
            )
            .unwrap();
        assert_eq!(col2.candidates.len(), 1);
    }
}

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

/// Best-effort filesystem metadata stamp used to validate whether a cached
/// directory listing still reflects the on-disk directory. Compares device,
/// inode, mtime, ctime, and byte length on Unix (mtime and length elsewhere);
/// same-tick external edits that preserve those fields or path swaps undone
/// between `capture` and `read_dir` are outside value comparison.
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
    #[cfg(unix)]
    ctime_sec: i64,
    #[cfg(unix)]
    ctime_nsec: i64,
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
                ctime_sec: meta.ctime(),
                ctime_nsec: meta.ctime_nsec(),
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
            let Ok(owned) = entry.file_name().into_string() else {
                continue;
            };
            let kind = match entry.file_type() {
                Ok(ft) if ft.is_dir() => EntryKind::Directory,
                Ok(ft) if ft.is_symlink() => EntryKind::Unknown,
                Ok(_) => EntryKind::NonDirectory,
                Err(_) => EntryKind::Unknown,
            };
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

fn cache_entry_bytes(listing: &DirectoryListing) -> usize {
    listing
        .retained_bytes
        .saturating_add(listing.directory.capacity().saturating_mul(3))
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
        if self.order.last().is_some_and(|p| p == key) {
            return;
        }
        if let Some(pos) = self.order.iter().position(|p| p == key) {
            let existing = self.order.remove(pos);
            self.order.push(existing);
        }
    }

    fn remove_entry(&mut self, key: &Path) {
        if let Some(removed) = self.entries.remove(key) {
            self.total_bytes = self.total_bytes.saturating_sub(cache_entry_bytes(&removed));
            self.order.retain(|p| p != key);
        }
    }

    fn insert(&mut self, listing: DirectoryListing) {
        let entry_bytes = cache_entry_bytes(&listing);
        if listing.stamp.is_none() || entry_bytes > self.max_bytes {
            self.remove_entry(&listing.directory);
            return;
        }
        self.remove_entry(&listing.directory);
        let eviction_limit = self.order.len();
        for _ in 0..eviction_limit {
            if self.entries.len() < self.max_dirs
                && self.total_bytes.saturating_add(entry_bytes) <= self.max_bytes
            {
                break;
            }
            let Some(oldest) = self.order.first().cloned() else {
                break;
            };
            self.remove_entry(&oldest);
        }
        let key = listing.directory.clone();
        self.total_bytes = self.total_bytes.saturating_add(entry_bytes);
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

/// Outcome of a cached filesystem collection. Carries `(directory, stamp)` only
/// when a single directory was listed with `ignore_parent_case` disabled.
#[derive(Debug, Default)]
pub struct FilesystemCollection {
    pub candidates: Vec<Candidate>,
    pub listed_directory: Option<(PathBuf, Option<DirStamp>)>,
}

type ListingProvider<'a> =
    &'a mut dyn FnMut(&Path, usize) -> Result<Option<DirectoryListing>, CollectionError>;

struct CandidateCollector<'a> {
    query: &'a FilesystemQuery,
    basename: &'a str,
    folded_prefix: Vec<char>,
    budget: usize,
    retained_bytes: usize,
    shared_query: Option<Arc<str>>,
    candidates: Vec<Candidate>,
}

impl<'a> CandidateCollector<'a> {
    fn new(query: &'a FilesystemQuery, basename: &'a str, budget: usize, bind_query: bool) -> Self {
        let folded_prefix = if query.options.ignore_case {
            fold(basename).collect()
        } else {
            Vec::new()
        };
        let shared_query = (bind_query && !query.insertion_prefix.is_empty())
            .then(|| Arc::from(query.insertion_prefix.as_str()));
        Self {
            query,
            basename,
            folded_prefix,
            budget,
            retained_bytes: 0,
            shared_query,
            candidates: Vec::new(),
        }
    }

    fn push_entry(
        &mut self,
        directory: &Path,
        display_directory: &str,
        insertion_directory: &str,
        name_text: &str,
        is_directory: impl FnOnce() -> bool,
    ) -> Result<(), CollectionError> {
        if !self.query.options.include_hidden
            && name_text.starts_with('.')
            && !self.basename.starts_with('.')
        {
            return Ok(());
        }
        if !name_text.starts_with(self.basename)
            && !(self.query.options.ignore_case && {
                let mut folded_name = fold(name_text);
                self.folded_prefix
                    .iter()
                    .all(|&c| folded_name.next() == Some(c))
            })
        {
            return Ok(());
        }
        let is_directory = is_directory();
        let path = directory.join(name_text);
        let path = if self.query.options.absolute_insertion {
            self.query.cwd.join(path)
        } else {
            path
        };
        let mut text = String::with_capacity(
            insertion_directory.len() + name_text.len() + usize::from(is_directory),
        );
        text.push_str(display_directory);
        push_display(&mut text, name_text);
        if is_directory {
            text.push(MAIN_SEPARATOR);
        }
        let path_bytes = path.capacity();
        let extras = self.shared_query.as_ref().map(|q| {
            Box::new(crate::candidate::CandidateExtras {
                prematched_for_query: Some(Arc::clone(q)),
                ..Default::default()
            })
        });
        let extras_bytes = extras
            .as_deref()
            .map_or(0, crate::candidate::CandidateExtras::retained_bytes);
        let candidate = Candidate {
            text,
            description: if is_directory { "directory" } else { "file" }.into(),
            kind: if is_directory { "directory" } else { "file" }.into(),
            insert_text: None,
            cursor_offset: None,
            literal_path: Some(LiteralPath {
                path,
                ignore_case: self.query.options.ignore_case,
            }),
            source_group: Default::default(),
            extras,
        };
        self.retained_bytes = self.retained_bytes.saturating_add(
            size_of::<Candidate>()
                + candidate.text.capacity()
                + candidate.description.capacity()
                + candidate.kind.capacity()
                + path_bytes
                + extras_bytes,
        );
        if self.retained_bytes > self.budget {
            return Err(CollectionError::LimitExceeded);
        }
        self.candidates.push(candidate);
        Ok(())
    }

    fn finish(mut self) -> Vec<Candidate> {
        self.candidates.sort_by(|a, b| a.text.cmp(&b.text));
        self.candidates
    }
}

impl FilesystemQuery {
    /// Build a `FilesystemQuery` from normalized `LexicalFacts` when eligible.
    ///
    /// Honors `TokenTopology` and `QuoteState` so shell virtual namespaces
    /// (e.g. PowerShell `HKLM:\` / `Env:\`) and unverified/quoted contexts are
    /// never probed against the host OS filesystem. Shell-specific expansions
    /// such as `~/` remain adapter-supplied facts.
    pub fn from_lexical(
        lexical: &LexicalFacts,
        cwd: &Path,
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
        Some(Self {
            cwd: cwd.to_path_buf(),
            path_prefix: prefix.to_string(),
            insertion_prefix: prefix.to_string(),
            options,
        })
    }

    /// Return the single absolute directory this query will enumerate when
    /// `ignore_parent_case` is disabled and the lookup prefix is valid.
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
                    if listing.directory == abs_dir {
                        cache.insert(listing.clone());
                    }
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
            return Ok(FilesystemCollection::default());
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
                    is_cancelled,
                    get_listing,
                )?,
            )
        } else {
            (Some(directory), Vec::new())
        };
        let display_anchor = if self.options.ignore_parent_case {
            let Some(anchor) = self.insertion_prefix.strip_suffix(&self.path_prefix) else {
                return Ok(FilesystemCollection::default());
            };
            anchor
        } else {
            ""
        };
        let mut collector = CandidateCollector::new(self, basename, budget, true);
        let mut listed_directory: Option<(PathBuf, Option<DirStamp>)> = None;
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
            if !self.options.ignore_parent_case {
                listed_directory = Some((listing.directory.clone(), listing.stamp));
            }
            let mut display_directory = String::with_capacity(insertion_directory.len());
            push_display(&mut display_directory, insertion_directory);
            for (idx, entry) in listing.entries.iter().enumerate() {
                if idx.is_multiple_of(64) && is_cancelled() {
                    return Err(CollectionError::Cancelled);
                }
                collector.push_entry(
                    directory,
                    &display_directory,
                    insertion_directory,
                    &entry.name,
                    || entry.is_directory(&abs_dir),
                )?;
            }
        }
        Ok(FilesystemCollection {
            candidates: collector.finish(),
            listed_directory,
        })
    }

    fn resolve_directories_with(
        &self,
        directory: &Path,
        budget: usize,
        remaining_entries: &mut usize,
        is_cancelled: &dyn Fn() -> bool,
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
                for (idx, entry) in listing.entries.iter().enumerate() {
                    if idx.is_multiple_of(64) && is_cancelled() {
                        return Err(CollectionError::Cancelled);
                    }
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
        mut remaining_entries: usize,
        read_directory: &impl Fn(&Path) -> io::Result<I>,
    ) -> Result<Vec<Candidate>, CollectionError> {
        if !self.is_valid_lookup() {
            return Ok(Vec::new());
        }
        let (typed_directory, basename) = split_prefix(&self.path_prefix);
        let directory = Path::new(typed_directory);
        let (insertion_directory, _) = split_prefix(&self.insertion_prefix);
        let (exact_directory, resolved_directories) = if self.options.ignore_parent_case {
            (
                None,
                self.resolve_directories(
                    directory,
                    budget,
                    &mut remaining_entries,
                    read_directory,
                )?,
            )
        } else {
            (Some(directory), Vec::new())
        };
        let display_anchor = if self.options.ignore_parent_case {
            let Some(anchor) = self.insertion_prefix.strip_suffix(&self.path_prefix) else {
                return Ok(Vec::new());
            };
            anchor
        } else {
            ""
        };
        let mut collector = CandidateCollector::new(self, basename, budget, false);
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
            let Some(entries) = open_directory(read_directory, &self.cwd.join(directory))? else {
                continue;
            };
            let mut display_directory = String::with_capacity(insertion_directory.len());
            push_display(&mut display_directory, insertion_directory);
            for entry in entries {
                remaining_entries = remaining_entries
                    .checked_sub(1)
                    .ok_or(CollectionError::LimitExceeded)?;
                let entry = entry.map_err(CollectionError::ReadDirectory)?;
                let name = entry.file_name();
                let Some(name_text) = name.to_str() else {
                    continue;
                };
                collector.push_entry(
                    directory,
                    &display_directory,
                    insertion_directory,
                    name_text,
                    || is_directory(&entry),
                )?;
            }
        }
        Ok(collector.finish())
    }

    fn resolve_directories<I: Iterator<Item = io::Result<fs::DirEntry>>>(
        &self,
        directory: &Path,
        budget: usize,
        remaining_entries: &mut usize,
        read_directory: &impl Fn(&Path) -> io::Result<I>,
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
                let Some(entries) = open_directory(read_directory, &self.cwd.join(&path))? else {
                    continue;
                };
                for entry in entries {
                    *remaining_entries = remaining_entries
                        .checked_sub(1)
                        .ok_or(CollectionError::LimitExceeded)?;
                    let entry = entry.map_err(CollectionError::ReadDirectory)?;
                    let entry_name = entry.file_name();
                    let Some(entry_text) = entry_name.to_str() else {
                        continue;
                    };
                    if fold(entry_text).eq(folded.iter().copied()) && is_directory(&entry) {
                        let next = path.join(entry_text);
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
}

/// A directory, or a symlink that resolves to one.
fn is_directory(entry: &fs::DirEntry) -> bool {
    entry
        .file_type()
        .is_ok_and(|kind| kind.is_dir() || (kind.is_symlink() && entry.path().is_dir()))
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

        let q1 = FilesystemQuery {
            cwd: root.path().into(),
            path_prefix: "a".into(),
            insertion_prefix: "a".into(),
            options: FilesystemOptions::default(),
        };
        let r1 = q1.collect_cached(&mut cache, &never_cancel).unwrap();
        assert_eq!(cache.read_dir_count(), 1);
        assert!(r1.listed_directory.is_some());
        assert_eq!(r1.candidates[0].prematched_for_query(), Some("a"));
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

        let q2 = FilesystemQuery {
            path_prefix: "alp".into(),
            insertion_prefix: "alp".into(),
            ..q1.clone()
        };
        let r2 = q2.collect_cached(&mut cache, &never_cancel).unwrap();
        assert_eq!(cache.read_dir_count(), 1);
        assert_eq!(r2.candidates.len(), 3);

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
            ..q1.clone()
        };
        let r4 = q4.collect_cached(&mut cache, &never_cancel).unwrap();
        assert_eq!(cache.read_dir_count(), 1);
        assert!(r4.candidates.iter().any(|c| c.text == ".hidden"));
        // Empty insertion_prefix skips per-candidate Box<CandidateExtras> allocation.
        assert!(r4.candidates.iter().all(|c| c.extras.is_none()));

        // Streaming collect() leaves extras as None, matching legacy uncached behavior.
        let uncached = q1.collect().unwrap();
        assert_eq!(uncached.len(), 3);
        assert!(uncached.iter().all(|c| c.extras.is_none()));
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

        // Wait past coarse filesystem mtime granularity before mutating the directory.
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
        for i in 0..70 {
            std::fs::write(d1.path().join(format!("f_{i:03}.txt")), "").unwrap();
        }
        std::fs::write(d2.path().join("b"), "").unwrap();
        std::fs::write(d3.path().join("c"), "").unwrap();

        let mut cache = DirectoryListingCache::new(2, 1024 * 1024);
        assert!(matches!(
            cache.get_or_read(d1.path(), &|| true),
            Err(CollectionError::Cancelled)
        ));
        assert_eq!(cache.len(), 0);

        // Cancel before, mid-enumeration (after 64 entries), and right after enumeration.
        assert!(matches!(
            DirectoryListing::read_cancellable(d1.path(), &|| true),
            Err(CollectionError::Cancelled)
        ));
        let mid_calls = std::cell::Cell::new(0usize);
        let cancel_on_second_check = || {
            let n = mid_calls.get() + 1;
            mid_calls.set(n);
            n >= 3
        };
        assert!(matches!(
            DirectoryListing::read_cancellable(d1.path(), &cancel_on_second_check),
            Err(CollectionError::Cancelled)
        ));

        let post_calls = std::cell::Cell::new(0usize);
        let cancel_after_loop = || {
            let n = post_calls.get() + 1;
            post_calls.set(n);
            n >= 3
        };
        assert!(matches!(
            DirectoryListing::read_cancellable(d2.path(), &cancel_after_loop),
            Err(CollectionError::Cancelled)
        ));

        let q = FilesystemQuery {
            cwd: d1.path().into(),
            path_prefix: "f_".into(),
            insertion_prefix: "f_".into(),
            options: FilesystemOptions::default(),
        };
        assert!(matches!(
            q.collect_cached(&mut cache, &|| true),
            Err(CollectionError::Cancelled)
        ));

        // Cancel during cached entry filtering (after listing is already cached).
        cache.get_or_read(d1.path(), &|| false).unwrap();
        let filter_calls = std::cell::Cell::new(0usize);
        let cancel_in_filter = || {
            let n = filter_calls.get() + 1;
            filter_calls.set(n);
            n >= 4
        };
        assert!(matches!(
            q.collect_cached(&mut cache, &cancel_in_filter),
            Err(CollectionError::Cancelled)
        ));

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
            FilesystemQuery::from_lexical(&virtual_lex, dir.path(), FilesystemOptions::default())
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
            FilesystemQuery::from_lexical(&bare_cmd, dir.path(), FilesystemOptions::default())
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
        let query =
            FilesystemQuery::from_lexical(&path_cmd, dir.path(), FilesystemOptions::default())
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

        // Cached path charges CandidateExtras::retained_bytes() against the byte budget.
        let mut cache = DirectoryListingCache::default();
        let cached = query.collect_cached(&mut cache, &|| false).unwrap();
        let cand = &cached.candidates[0];
        let exact_cached_bytes = size_of::<Candidate>()
            + cand.text.capacity()
            + cand.description.capacity()
            + cand.kind.capacity()
            + cand.literal_path.as_ref().unwrap().path.capacity()
            + cand
                .extras
                .as_deref()
                .map_or(0, crate::candidate::CandidateExtras::retained_bytes);
        assert!(
            query
                .collect_with_provider(
                    exact_cached_bytes,
                    MAX_SCANNED_ENTRIES,
                    &|| false,
                    &mut |d, limit| cache.get_or_read_with_limit(d, limit, &|| false),
                )
                .is_ok()
        );
        assert!(matches!(
            query.collect_with_provider(
                exact_cached_bytes - 1,
                MAX_SCANNED_ENTRIES,
                &|| false,
                &mut |d, limit| cache.get_or_read_with_limit(d, limit, &|| false),
            ),
            Err(CollectionError::LimitExceeded)
        ));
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

        let l2 = DirectoryListing::read_cancellable(d2.path(), &|| false)
            .unwrap()
            .unwrap();
        assert_eq!(
            l2.retained_bytes,
            size_of::<DirectoryEntry>() + l2.entries[0].name.capacity()
        );
        // Exact max_entries == scanned passes; max_entries == 0 on a 1-entry dir fails.
        assert!(
            DirectoryListing::read_with_limits(d2.path(), 1, &|| false, &|p| fs::read_dir(p))
                .is_ok()
        );
        assert!(matches!(
            DirectoryListing::read_with_limits(d2.path(), 0, &|| false, &|p| fs::read_dir(p)),
            Err(CollectionError::LimitExceeded)
        ));
        let l2_bytes = cache_entry_bytes(&l2);
        let mut exact_fit = DirectoryListingCache::new(4, l2_bytes);
        exact_fit.insert(l2.clone());
        assert!(exact_fit.has_fresh(d2.path()));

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
        let l3_bytes = cache_entry_bytes(&l3);
        let mut too_small = DirectoryListingCache::new(4, l2_bytes - 1);
        assert!(!too_small.has_fresh(d2.path()));
        too_small.insert(l2.clone());
        assert_eq!(too_small.len(), 0);
        assert!(!too_small.has_fresh(d2.path()));

        let mut cache = DirectoryListingCache::new(4, l2_bytes + l3_bytes);
        cache.insert(l2.clone());
        cache.insert(l3.clone());
        assert!(cache.has_fresh(d2.path()));
        assert!(cache.has_fresh(d3.path()));
        assert_eq!(cache.total_bytes, l2_bytes + l3_bytes);

        assert!(
            cache
                .get_or_read_with_limit(d2.path(), l2.scanned_entries, &|| false)
                .is_ok()
        );
        // Repeated read on already-MRU entry hits fast path without altering order.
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

        let mut l3_dup = l3.clone();
        l3_dup.directory = d1.path().to_path_buf();
        cache.insert(l3_dup);
        assert!(!cache.has_fresh(d3.path()));
        assert!(cache.has_fresh(d2.path()));
        assert_eq!(
            cache.order,
            vec![d2.path().to_path_buf(), d1.path().to_path_buf()]
        );

        let mut unstamped = l2.clone();
        unstamped.stamp = None;
        cache.insert(unstamped);
        assert!(!cache.has_fresh(d2.path()));
        assert_eq!(cache.order, vec![d1.path().to_path_buf()]);
    }

    #[test]
    fn filesystem_query_guards_precomputed_and_ignore_parent_case_behavior() {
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
            FilesystemQuery::from_lexical(&native_only, dir.path(), Default::default()).is_none()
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
        assert!(FilesystemQuery::from_lexical(&quoted, dir.path(), Default::default()).is_none());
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
        assert!(FilesystemQuery::from_lexical(&mid_word, dir.path(), Default::default()).is_none());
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
            FilesystemQuery::from_lexical(&valid_lex, Path::new("relative"), Default::default())
                .is_none()
        );

        let query =
            FilesystemQuery::from_lexical(&valid_lex, dir.path(), Default::default()).unwrap();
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

        let mut huge = listing.clone();
        huge.scanned_entries = MAX_SCANNED_ENTRIES + 2;
        assert!(matches!(
            query.collect_cached_with_precomputed(
                &mut cache,
                Some((dir.path().to_path_buf(), Ok(Some(huge)))),
                &|| false,
            ),
            Err(CollectionError::LimitExceeded)
        ));

        // Matching precomputed Ok(None) skips disk enumeration and returns empty.
        let mut cache_none = DirectoryListingCache::default();
        let col_none = query
            .collect_cached_with_precomputed(
                &mut cache_none,
                Some((dir.path().to_path_buf(), Ok(None))),
                &|| false,
            )
            .unwrap();
        assert!(col_none.candidates.is_empty());
        assert_eq!(cache_none.read_dir_count(), 0);

        // Precomputed listing whose inner directory disagrees with abs_dir is not cached.
        let mut cache_mismatch = DirectoryListingCache::default();
        let other_dir = tempfile::tempdir().unwrap();
        let mut bad_dir_listing = listing;
        bad_dir_listing.directory = other_dir.path().to_path_buf();
        let _ = query
            .collect_cached_with_precomputed(
                &mut cache_mismatch,
                Some((dir.path().to_path_buf(), Ok(Some(bad_dir_listing)))),
                &|| false,
            )
            .unwrap();
        assert_eq!(cache_mismatch.len(), 0);

        // Precomputed listing for a different directory falls back to reading target dir.
        let mut cache2 = DirectoryListingCache::default();
        let col2 = query
            .collect_cached_with_precomputed(
                &mut cache2,
                Some((other_dir.path().to_path_buf(), Ok(None))),
                &|| false,
            )
            .unwrap();
        assert_eq!(col2.candidates.len(), 1);
        assert_eq!(cache2.read_dir_count(), 1);

        // ignore_parent_case resolves case-folded parent dirs, skips sibling dirs & regular files,
        // and never reports a single listed_directory (because parent listings also affect results).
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
        assert!(case_out.listed_directory.is_none());

        let streaming_case = case_query.collect().unwrap();
        assert_eq!(streaming_case.len(), 1);
        assert_eq!(streaming_case[0].text, "sub/target.txt");

        let mut dot_path = PathBuf::new();
        dot_path.push(".");
        let dot_budget = size_of::<PathBuf>() + dot_path.capacity();
        let plain_sub = PathBuf::new().join("sub");
        let sub_budget = size_of::<PathBuf>() + plain_sub.capacity();
        let mut rem_dot_fail = MAX_SCANNED_ENTRIES;
        assert!(matches!(
            case_query.resolve_directories_with(
                Path::new("."),
                dot_budget - 1,
                &mut rem_dot_fail,
                &|| false,
                &mut |d, limit| {
                    DirectoryListing::read_with_limits(d, limit, &|| false, &|p| fs::read_dir(p))
                },
            ),
            Err(CollectionError::LimitExceeded)
        ));
        let mut rem_dot_ok = MAX_SCANNED_ENTRIES;
        assert_eq!(
            case_query
                .resolve_directories_with(
                    Path::new("."),
                    dot_budget,
                    &mut rem_dot_ok,
                    &|| false,
                    &mut |d, limit| {
                        DirectoryListing::read_with_limits(d, limit, &|| false, &|p| {
                            fs::read_dir(p)
                        })
                    },
                )
                .unwrap(),
            vec![PathBuf::from(".")]
        );
        let mut rem_sub_fail = MAX_SCANNED_ENTRIES;
        assert!(matches!(
            case_query.resolve_directories_with(
                Path::new("SUB"),
                sub_budget - 1,
                &mut rem_sub_fail,
                &|| false,
                &mut |d, limit| {
                    DirectoryListing::read_with_limits(d, limit, &|| false, &|p| fs::read_dir(p))
                },
            ),
            Err(CollectionError::LimitExceeded)
        ));
        let mut rem_sub_ok = MAX_SCANNED_ENTRIES;
        let resolved_sub = case_query
            .resolve_directories_with(
                Path::new("SUB"),
                sub_budget,
                &mut rem_sub_ok,
                &|| false,
                &mut |d, limit| {
                    DirectoryListing::read_with_limits(d, limit, &|| false, &|p| fs::read_dir(p))
                },
            )
            .unwrap();
        assert_eq!(resolved_sub, vec![PathBuf::from("sub")]);

        let mut remaining_entries = MAX_SCANNED_ENTRIES;
        let resolved_file = case_query
            .resolve_directories_with(
                Path::new("FILEONLY"),
                64 * 1024,
                &mut remaining_entries,
                &|| false,
                &mut |d, limit| {
                    DirectoryListing::read_with_limits(d, limit, &|| false, &|p| fs::read_dir(p))
                },
            )
            .unwrap();
        assert!(resolved_file.is_empty());

        // Cancel during resolve_directories_with entry loop.
        let mut rem_cancel = MAX_SCANNED_ENTRIES;
        let res_calls = std::cell::Cell::new(0usize);
        let cancel_in_resolve = || {
            let n = res_calls.get() + 1;
            res_calls.set(n);
            n >= 1
        };
        assert!(matches!(
            case_query.resolve_directories_with(
                Path::new("SUB"),
                64 * 1024,
                &mut rem_cancel,
                &cancel_in_resolve,
                &mut |d, limit| {
                    DirectoryListing::read_with_limits(d, limit, &|| false, &|p| fs::read_dir(p))
                },
            ),
            Err(CollectionError::Cancelled)
        ));
    }
}

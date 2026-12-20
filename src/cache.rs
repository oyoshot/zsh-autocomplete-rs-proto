//! Pre-parsed `Arc<[Candidate]>` candidate cache with explicit, sound `ReuseScope`,
//! byte quotas, and per-session isolation.

use std::collections::HashMap;
use std::path::{PathBuf, is_separator};
use std::sync::Arc;

use crate::candidate::Candidate;
use crate::filesystem::DirStamp;
use crate::fuzzy::OvershootQuery;

pub const DEFAULT_CACHE_MAX_ENTRIES: usize = 32;
pub const DEFAULT_CACHE_MAX_ENTRIES_PER_SESSION: usize = 8;
pub const DEFAULT_CACHE_MAX_TOTAL_BYTES: usize = 16 * 1024 * 1024;
pub const DEFAULT_ACTIVE_POPUP_MAX_ENTRIES: usize = 16;

/// Explicit soundness boundary for reusing a cached candidate set.
///
/// Storing observed candidates does not by itself prove that reusing them at a
/// later point preserves observable completion semantics. Every cached entry
/// must carry a `ReuseScope` backed by its source, and lookup checks both the
/// scope and session/config/external freshness before permitting reuse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReuseScope {
    /// Never reuse from cache (side-effecting, unverified, or incompatible merge).
    Never,
    /// Valid only when the typed prefix is identical to `source_prefix`,
    /// session epoch matches, and any attached external directory stamp still
    /// matches on disk.
    ///
    /// Note: Exact snapshot equality alone is NOT sufficient; session epoch
    /// and any attached external directory stamp are always verified.
    ExactSnapshotOnly {
        external_dir: Option<(PathBuf, DirStamp)>,
    },
    /// Valid for the identical prefix or a longer prefix within the same
    /// directory (no new path separator added after `source_prefix`, and no
    /// hidden-dot boundary crossed when `include_hidden` is false) ONLY while
    /// `dir_stamp` still matches `directory` on disk.
    DirectoryPrefix {
        directory: PathBuf,
        dir_stamp: DirStamp,
        include_hidden: bool,
    },
    /// Valid for the identical prefix or a longer extension of a non-empty
    /// `source_prefix` for declarative, pure Engine providers (e.g. abbreviations)
    /// while `config_gen` and `session_epoch` remain unchanged.
    DeclaredPrefixIndependent { config_gen: u64 },
}

impl ReuseScope {
    /// Intersect two scopes when candidates from multiple sources are merged.
    /// The combined entry is valid only within the narrower soundness boundary.
    pub fn intersect(self, other: Self) -> Self {
        use ReuseScope::*;
        match (self, other) {
            (Never, _) | (_, Never) => Never,
            (ExactSnapshotOnly { external_dir: a }, ExactSnapshotOnly { external_dir: b }) => {
                match (a, b) {
                    (None, x) | (x, None) => ExactSnapshotOnly { external_dir: x },
                    (Some(x), Some(y)) if x == y => ExactSnapshotOnly {
                        external_dir: Some(x),
                    },
                    (Some(_), Some(_)) => Never,
                }
            }
            (
                ExactSnapshotOnly { external_dir },
                DirectoryPrefix {
                    directory,
                    dir_stamp,
                    ..
                },
            )
            | (
                DirectoryPrefix {
                    directory,
                    dir_stamp,
                    ..
                },
                ExactSnapshotOnly { external_dir },
            ) => match external_dir {
                None => ExactSnapshotOnly {
                    external_dir: Some((directory, dir_stamp)),
                },
                Some((d, s)) if d == directory && s == dir_stamp => ExactSnapshotOnly {
                    external_dir: Some((d, s)),
                },
                Some(_) => Never,
            },
            (ExactSnapshotOnly { external_dir }, DeclaredPrefixIndependent { .. })
            | (DeclaredPrefixIndependent { .. }, ExactSnapshotOnly { external_dir }) => {
                ExactSnapshotOnly { external_dir }
            }
            (
                DirectoryPrefix {
                    directory: d1,
                    dir_stamp: s1,
                    include_hidden: h1,
                },
                DirectoryPrefix {
                    directory: d2,
                    dir_stamp: s2,
                    include_hidden: h2,
                },
            ) => {
                if d1 == d2 && s1 == s2 && h1 == h2 {
                    DirectoryPrefix {
                        directory: d1,
                        dir_stamp: s1,
                        include_hidden: h1,
                    }
                } else {
                    Never
                }
            }
            (
                DirectoryPrefix {
                    directory,
                    dir_stamp,
                    include_hidden,
                },
                DeclaredPrefixIndependent { .. },
            )
            | (
                DeclaredPrefixIndependent { .. },
                DirectoryPrefix {
                    directory,
                    dir_stamp,
                    include_hidden,
                },
            ) => DirectoryPrefix {
                directory,
                dir_stamp,
                include_hidden,
            },
            (
                DeclaredPrefixIndependent { config_gen: a },
                DeclaredPrefixIndependent { config_gen: b },
            ) => {
                if a == b {
                    DeclaredPrefixIndependent { config_gen: a }
                } else {
                    Never
                }
            }
        }
    }

    /// Check whether this scope permits reusing an entry gathered at
    /// `source_prefix` for `current_prefix`, including live external checks.
    ///
    /// Returns `(permitted, externally_stale)`: when `externally_stale` is true,
    /// the caller should evict the entry immediately.
    pub fn check_reuse(
        &self,
        source_prefix: &str,
        current_prefix: &str,
        current_config_gen: u64,
    ) -> (bool, bool) {
        match self {
            ReuseScope::Never => (false, false),
            ReuseScope::ExactSnapshotOnly { external_dir } => {
                if let Some((dir, stamp)) = external_dir
                    && !stamp.still_matches(dir)
                {
                    return (false, true);
                }
                (current_prefix == source_prefix, false)
            }
            ReuseScope::DirectoryPrefix {
                directory,
                dir_stamp,
                include_hidden,
            } => {
                if !dir_stamp.still_matches(directory) {
                    return (false, true);
                }
                if current_prefix == source_prefix {
                    return (true, false);
                }
                let Some(suffix) = current_prefix.strip_prefix(source_prefix) else {
                    return (false, false);
                };
                if suffix.contains(is_separator) {
                    return (false, false);
                }
                if !include_hidden {
                    let source_base = source_prefix
                        .rfind(is_separator)
                        .map_or(source_prefix, |i| &source_prefix[i + 1..]);
                    let current_base = current_prefix
                        .rfind(is_separator)
                        .map_or(current_prefix, |i| &current_prefix[i + 1..]);
                    if !source_base.starts_with('.') && current_base.starts_with('.') {
                        return (false, false);
                    }
                }
                (true, false)
            }
            ReuseScope::DeclaredPrefixIndependent { config_gen } => {
                if *config_gen != current_config_gen {
                    return (false, true);
                }
                if current_prefix == source_prefix {
                    return (true, false);
                }
                (
                    !source_prefix.is_empty() && current_prefix.starts_with(source_prefix),
                    false,
                )
            }
        }
    }
}

/// Estimate owned heap + inline bytes retained by a slice of candidates.
pub fn estimate_candidates_bytes(candidates: &[Candidate]) -> usize {
    candidates
        .iter()
        .map(|c| {
            size_of::<Candidate>()
                + c.text.capacity()
                + c.description.capacity()
                + c.kind.capacity()
                + c.insert_text.as_ref().map_or(0, String::capacity)
                + c.literal_path.as_ref().map_or(0, |p| p.path.capacity())
                + c.extras
                    .as_deref()
                    .map_or(0, crate::candidate::CandidateExtras::retained_bytes)
        })
        .sum()
}

#[derive(Clone, Debug)]
pub struct CandidateCacheEntry {
    pub session_id: String,
    pub session_epoch: u64,
    pub source_prefix: String,
    pub candidates: Arc<[Candidate]>,
    pub filesystem: Arc<[Candidate]>,
    pub reuse_hash: u64,
    pub reuse_scope: ReuseScope,
    pub retained_bytes: usize,
}

impl CandidateCacheEntry {
    /// Rescue candidates that the user typed past (`README.mdx` for `README.md`)
    /// directly from pre-parsed `Arc<[Candidate]>` without reparsing TSV.
    pub fn overshoot_rescue(&self, current_prefix: &str) -> Vec<Candidate> {
        if self.source_prefix.len() >= current_prefix.len()
            || !current_prefix.starts_with(&self.source_prefix)
        {
            return Vec::new();
        }
        let overshoot = OvershootQuery::new(current_prefix, false);
        self.candidates
            .iter()
            .filter(|c| overshoot.score(&c.text).is_some())
            .cloned()
            .collect()
    }
}

/// Bounded, session-isolated LRU cache storing pre-parsed `Arc<[Candidate]>`.
#[derive(Debug)]
pub struct CandidateCache {
    entries: HashMap<String, CandidateCacheEntry>,
    order: Vec<String>,
    max_entries: usize,
    max_entries_per_session: usize,
    max_total_bytes: usize,
    total_bytes: usize,
}

impl Default for CandidateCache {
    fn default() -> Self {
        Self::new(
            DEFAULT_CACHE_MAX_ENTRIES,
            DEFAULT_CACHE_MAX_ENTRIES_PER_SESSION,
            DEFAULT_CACHE_MAX_TOTAL_BYTES,
        )
    }
}

impl CandidateCache {
    pub fn new(max_entries: usize, max_entries_per_session: usize, max_total_bytes: usize) -> Self {
        Self {
            entries: HashMap::new(),
            order: Vec::new(),
            max_entries: max_entries.max(1),
            max_entries_per_session: max_entries_per_session.max(1),
            max_total_bytes: max_total_bytes.max(1),
            total_bytes: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn total_bytes(&self) -> usize {
        self.total_bytes
    }

    pub fn contains_key(&self, context_key: &str) -> bool {
        self.entries.contains_key(context_key)
    }

    pub fn get_raw(&self, context_key: &str) -> Option<&CandidateCacheEntry> {
        self.entries.get(context_key)
    }

    #[cfg(test)]
    pub fn order(&self) -> &[String] {
        &self.order
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.order.clear();
        self.total_bytes = 0;
    }

    pub fn remove(&mut self, context_key: &str) {
        if let Some(removed) = self.entries.remove(context_key) {
            self.total_bytes = self.total_bytes.saturating_sub(removed.retained_bytes);
            self.order.retain(|k| k != context_key);
        }
    }

    pub fn invalidate_session(&mut self, session_id: &str) {
        let to_remove: Vec<String> = self
            .entries
            .iter()
            .filter(|(_, v)| v.session_id == session_id)
            .map(|(k, _)| k.clone())
            .collect();
        for key in to_remove {
            self.remove(&key);
        }
    }

    fn touch(&mut self, context_key: &str) {
        self.order.retain(|k| k != context_key);
        self.order.push(context_key.to_string());
    }

    fn session_entry_count(&self, session_id: &str) -> usize {
        self.entries
            .values()
            .filter(|e| e.session_id == session_id)
            .count()
    }

    fn oldest_key_for_session(&self, session_id: &str) -> Option<String> {
        self.order
            .iter()
            .find(|k| {
                self.entries
                    .get(*k)
                    .is_some_and(|e| e.session_id == session_id)
            })
            .cloned()
    }

    #[allow(clippy::too_many_arguments)]
    pub fn store(
        &mut self,
        context_key: &str,
        session_id: String,
        session_epoch: u64,
        source_prefix: String,
        candidates: Arc<[Candidate]>,
        filesystem: Arc<[Candidate]>,
        reuse_hash: u64,
        reuse_scope: ReuseScope,
    ) {
        if matches!(reuse_scope, ReuseScope::Never) {
            self.remove(context_key);
            return;
        }
        let retained_bytes = estimate_candidates_bytes(&candidates)
            + estimate_candidates_bytes(&filesystem)
            + source_prefix.capacity()
            + context_key.len();
        if retained_bytes > self.max_total_bytes {
            self.remove(context_key);
            return;
        }
        self.remove(context_key);

        // Enforce per-session quota first so one busy shell cannot evict
        // another shell's entries before exhausting its own share.
        while self.session_entry_count(&session_id) >= self.max_entries_per_session {
            let Some(oldest) = self.oldest_key_for_session(&session_id) else {
                break;
            };
            self.remove(&oldest);
        }

        // Enforce global entry and memory bounds.
        while self.entries.len() >= self.max_entries
            || self.total_bytes + retained_bytes > self.max_total_bytes
        {
            let Some(oldest) = self.order.first().cloned() else {
                break;
            };
            self.remove(&oldest);
        }

        let entry = CandidateCacheEntry {
            session_id,
            session_epoch,
            source_prefix,
            candidates,
            filesystem,
            reuse_hash,
            reuse_scope,
            retained_bytes,
        };
        self.total_bytes += retained_bytes;
        self.entries.insert(context_key.to_string(), entry);
        self.order.push(context_key.to_string());
    }

    /// Look up a cached entry with full soundness verification:
    /// session identity, session epoch, and `ReuseScope` (which verifies
    /// `config_gen` for config-derived sets and live `DirStamp` for filesystem sets).
    pub fn lookup(
        &mut self,
        context_key: &str,
        session_id: &str,
        current_prefix: &str,
        config_gen: u64,
        session_epoch: u64,
    ) -> Option<CandidateCacheEntry> {
        let entry = self.entries.get(context_key)?;
        if entry.session_id != session_id {
            return None;
        }
        if entry.session_epoch != session_epoch {
            self.remove(context_key);
            return None;
        }
        let (permitted, stale) =
            entry
                .reuse_scope
                .check_reuse(&entry.source_prefix, current_prefix, config_gen);
        if stale {
            self.remove(context_key);
            return None;
        }
        if !permitted {
            return None;
        }
        let cloned = entry.clone();
        self.touch(context_key);
        Some(cloned)
    }

    /// Inspect an entry for overshoot rescue (typing past a candidate name).
    /// Still enforces session identity and session epoch.
    pub fn overshoot_rescue(
        &self,
        context_key: &str,
        session_id: &str,
        current_prefix: &str,
        session_epoch: u64,
    ) -> Vec<Candidate> {
        let Some(entry) = self.entries.get(context_key) else {
            return Vec::new();
        };
        if entry.session_id != session_id || entry.session_epoch != session_epoch {
            return Vec::new();
        }
        entry.overshoot_rescue(current_prefix)
    }
}

#[derive(Clone, Debug)]
pub struct ActivePopupEntry {
    pub prefix: String,
    pub candidates: Arc<[Candidate]>,
    pub filesystem: Arc<[Candidate]>,
    pub reuse_hash: u64,
}

#[derive(Debug)]
pub struct ActivePopupCache {
    entries: HashMap<String, ActivePopupEntry>,
    order: Vec<String>,
    max_entries: usize,
}

impl Default for ActivePopupCache {
    fn default() -> Self {
        Self::new(DEFAULT_ACTIVE_POPUP_MAX_ENTRIES)
    }
}

impl ActivePopupCache {
    pub fn new(max_entries: usize) -> Self {
        Self {
            entries: HashMap::new(),
            order: Vec::new(),
            max_entries: max_entries.max(1),
        }
    }

    pub fn remove(&mut self, popup_key: &str) {
        self.entries.remove(popup_key);
        self.order.retain(|k| k != popup_key);
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.order.clear();
    }

    pub fn contains_key(&self, popup_key: &str) -> bool {
        self.entries.contains_key(popup_key)
    }

    #[cfg(test)]
    pub fn order(&self) -> &[String] {
        &self.order
    }

    fn touch(&mut self, popup_key: &str) {
        self.order.retain(|k| k != popup_key);
        self.order.push(popup_key.to_string());
    }

    pub fn get(&mut self, popup_key: &str) -> Option<ActivePopupEntry> {
        let entry = self.entries.get(popup_key)?;
        let cloned = entry.clone();
        self.touch(popup_key);
        Some(cloned)
    }

    pub fn store(
        &mut self,
        popup_key: &str,
        prefix: String,
        candidates: Arc<[Candidate]>,
        filesystem: Arc<[Candidate]>,
        reuse_hash: u64,
    ) {
        let entry = ActivePopupEntry {
            prefix,
            candidates,
            filesystem,
            reuse_hash,
        };
        if self.entries.contains_key(popup_key) {
            self.entries.insert(popup_key.to_string(), entry);
            self.touch(popup_key);
            return;
        }
        if self.order.len() >= self.max_entries
            && let Some(oldest) = self.order.first().cloned()
        {
            self.entries.remove(&oldest);
            self.order.remove(0);
        }
        self.order.push(popup_key.to_string());
        self.entries.insert(popup_key.to_string(), entry);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cand(text: &str) -> Candidate {
        Candidate::parse_line(&format!("{text}\tdesc\tfile"))
    }

    #[test]
    fn exact_snapshot_only_rejects_longer_prefix_config_change_and_epoch_drift() {
        let mut cache = CandidateCache::default();
        let cands: Arc<[Candidate]> = Arc::from(vec![cand("alpha"), cand("alpine")]);
        cache.store(
            "ctx1",
            "sessA".into(),
            1,
            "al".into(),
            cands.clone(),
            Arc::default(),
            42,
            ReuseScope::ExactSnapshotOnly { external_dir: None },
        );

        let hit = cache.lookup("ctx1", "sessA", "al", 10, 1).unwrap();
        assert!(Arc::ptr_eq(&hit.candidates, &cands));
        assert!(cache.lookup("ctx1", "sessA", "alp", 10, 1).is_none());
        assert!(cache.lookup("ctx1", "sessB", "al", 10, 1).is_none());

        assert!(cache.lookup("ctx1", "sessA", "al", 10, 2).is_none());
        assert!(cache.is_empty());

        cache.store(
            "decl1",
            "sessA".into(),
            2,
            "al".into(),
            cands,
            Arc::default(),
            42,
            ReuseScope::DeclaredPrefixIndependent { config_gen: 10 },
        );
        assert!(cache.lookup("decl1", "sessA", "alp", 10, 2).is_some());
        assert!(cache.lookup("decl1", "sessA", "al", 11, 2).is_none());
    }

    #[test]
    fn directory_prefix_reuses_within_dir_rejects_dotfile_boundary_and_invalidates_externally() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("alpha.txt"), "").unwrap();
        let stamp = DirStamp::capture(dir.path()).unwrap();

        let mut cache = CandidateCache::default();
        let cands: Arc<[Candidate]> = Arc::from(vec![cand("alpha.txt")]);
        cache.store(
            "fs1",
            "sessA".into(),
            1,
            "a".into(),
            Arc::default(),
            cands.clone(),
            7,
            ReuseScope::DirectoryPrefix {
                directory: dir.path().to_path_buf(),
                dir_stamp: stamp,
                include_hidden: false,
            },
        );

        assert!(cache.lookup("fs1", "sessA", "alp", 1, 1).is_some());
        assert!(cache.lookup("fs1", "sessA", "a/b", 1, 1).is_none());

        // Hidden-dot boundary: empty prefix without hidden files must NOT reuse for "."!
        cache.store(
            "fs_empty",
            "sessA".into(),
            1,
            "".into(),
            Arc::default(),
            cands,
            8,
            ReuseScope::DirectoryPrefix {
                directory: dir.path().to_path_buf(),
                dir_stamp: stamp,
                include_hidden: false,
            },
        );
        assert!(cache.lookup("fs_empty", "sessA", "a", 1, 1).is_some());
        assert!(cache.lookup("fs_empty", "sessA", ".", 1, 1).is_none());
        assert!(cache.lookup("fs_empty", "sessA", ".env", 1, 1).is_none());

        // External filesystem change invalidates the cached entry immediately.
        std::thread::sleep(std::time::Duration::from_millis(15));
        std::fs::write(dir.path().join("alpine.txt"), "").unwrap();
        assert!(cache.lookup("fs1", "sessA", "alp", 1, 1).is_none());
        assert!(cache.lookup("fs_empty", "sessA", "a", 1, 1).is_none());
        assert!(cache.is_empty());
    }

    #[test]
    fn scope_intersection_always_narrows_to_sound_bound() {
        let dir = tempfile::tempdir().unwrap();
        let stamp = DirStamp::capture(dir.path()).unwrap();
        let fs_scope = ReuseScope::DirectoryPrefix {
            directory: dir.path().to_path_buf(),
            dir_stamp: stamp,
            include_hidden: false,
        };
        let decl_scope = ReuseScope::DeclaredPrefixIndependent { config_gen: 1 };
        let exact_scope = ReuseScope::ExactSnapshotOnly { external_dir: None };

        assert_eq!(fs_scope.clone().intersect(decl_scope.clone()), fs_scope);
        assert_eq!(
            exact_scope.clone().intersect(decl_scope),
            ReuseScope::ExactSnapshotOnly { external_dir: None }
        );
        assert_eq!(
            exact_scope.intersect(fs_scope.clone()),
            ReuseScope::ExactSnapshotOnly {
                external_dir: Some((dir.path().to_path_buf(), stamp))
            }
        );
        assert_eq!(fs_scope.intersect(ReuseScope::Never), ReuseScope::Never);
    }

    #[test]
    fn per_session_quota_isolates_sessions_from_evicting_each_other() {
        let mut cache = CandidateCache::new(4, 2, 1024 * 1024);
        let cands: Arc<[Candidate]> = Arc::from(vec![cand("x")]);

        cache.store(
            "b1",
            "sessB".into(),
            1,
            "x".into(),
            cands.clone(),
            Arc::default(),
            1,
            ReuseScope::ExactSnapshotOnly { external_dir: None },
        );

        for i in 0..4 {
            cache.store(
                &format!("a{i}"),
                "sessA".into(),
                1,
                "x".into(),
                cands.clone(),
                Arc::default(),
                i as u64,
                ReuseScope::ExactSnapshotOnly { external_dir: None },
            );
        }

        assert!(cache.lookup("b1", "sessB", "x", 1, 1).is_some());
        assert_eq!(cache.len(), 3);
    }
}

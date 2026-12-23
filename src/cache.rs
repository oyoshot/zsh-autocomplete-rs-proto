//! Pre-parsed `Arc<[Candidate]>` candidate cache with explicit `ReuseScope`,
//! byte quotas, and composite `(session_id, context_key)` isolation.
//!
//! Legacy Zsh text-protocol requests currently pass an empty `session_id` and
//! `session_epoch = 0` (relying on the per-PID `context_key` emitted by the
//! adapter), while multi-session dialogue callers supply explicit session IDs
//! and epochs.

use std::path::PathBuf;
use std::sync::Arc;

use tracing::debug;

use crate::candidate::Candidate;
use crate::filesystem::DirStamp;
use crate::fuzzy::OvershootQuery;

pub const DEFAULT_CACHE_MAX_ENTRIES: usize = 32;
pub const DEFAULT_CACHE_MAX_ENTRIES_PER_SESSION: usize = 8;
/// Sized so a single worst-case `MAX_CANDIDATE_BYTES` (1 MiB) TSV payload of
/// short unique candidates (~100k rows) still fits in cache alongside siblings.
pub const DEFAULT_CACHE_MAX_TOTAL_BYTES: usize = 32 * 1024 * 1024;
pub const DEFAULT_ACTIVE_POPUP_MAX_ENTRIES: usize = 16;

/// Explicit soundness boundary for reusing a cached candidate set.
///
/// Storing observed candidates does not by itself prove that reusing them at a
/// later point preserves observable completion semantics. Every cached entry
/// carries a `ReuseScope` backed by its source, and lookup checks session
/// identity, session epoch, exact prefix match, and any attached external
/// directory stamp (a best-effort filesystem metadata check subject to OS
/// timestamp granularity) before permitting reuse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReuseScope {
    /// Never reuse from cache (unverified stamp, multi-directory query, or side-effecting source).
    Never,
    /// Valid only when the typed prefix is identical to `source_prefix`,
    /// session epoch matches, and any attached external directory stamp still
    /// matches on disk.
    ExactSnapshotOnly {
        external_dir: Option<(PathBuf, DirStamp)>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReuseCheck {
    Permitted,
    Denied,
    StaleEvict,
}

impl ReuseScope {
    pub fn is_externally_fresh(&self) -> bool {
        match self {
            ReuseScope::Never => false,
            ReuseScope::ExactSnapshotOnly { external_dir } => external_dir
                .as_ref()
                .is_none_or(|(dir, stamp)| stamp.still_matches(dir)),
        }
    }

    pub fn check_reuse(&self, source_prefix: &str, current_prefix: &str) -> ReuseCheck {
        match self {
            ReuseScope::Never => ReuseCheck::Denied,
            ReuseScope::ExactSnapshotOnly { external_dir } => {
                if let Some((dir, stamp)) = external_dir
                    && !stamp.still_matches(dir)
                {
                    return ReuseCheck::StaleEvict;
                }
                if current_prefix == source_prefix {
                    ReuseCheck::Permitted
                } else {
                    ReuseCheck::Denied
                }
            }
        }
    }
}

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

pub fn estimate_payload_bytes(candidates: &[Candidate], filesystem: &[Candidate]) -> usize {
    estimate_candidates_bytes(candidates).saturating_add(estimate_candidates_bytes(filesystem))
}

#[derive(Debug)]
pub struct CacheStoreEntry {
    pub session_id: String,
    pub session_epoch: u64,
    pub source_prefix: String,
    pub candidates: Arc<[Candidate]>,
    pub filesystem: Arc<[Candidate]>,
    pub reuse_hash: u64,
    pub reuse_scope: ReuseScope,
}

/// Lightweight handle returned on cache hit without cloning key/session metadata.
#[derive(Clone, Debug)]
pub struct CandidateCacheHit {
    pub candidates: Arc<[Candidate]>,
    pub filesystem: Arc<[Candidate]>,
    pub reuse_hash: u64,
    pub payload_bytes: usize,
}

#[derive(Clone, Debug)]
pub struct CandidateCacheEntry {
    context_key: String,
    pub session_id: String,
    pub session_epoch: u64,
    pub source_prefix: String,
    pub candidates: Arc<[Candidate]>,
    pub filesystem: Arc<[Candidate]>,
    pub reuse_hash: u64,
    pub reuse_scope: ReuseScope,
    payload_bytes: usize,
    retained_bytes: usize,
}

impl CandidateCacheEntry {
    pub fn overshoot_rescue(&self, current_prefix: &str) -> Vec<Candidate> {
        if current_prefix == self.source_prefix || !current_prefix.starts_with(&self.source_prefix)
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
///
/// Entries are ordered oldest-first (LRU at index 0, MRU at the back). With
/// small default bounds (32 entries), a single `Vec` avoids key duplication,
/// lookup allocations, and map/order drift.
#[derive(Debug)]
pub struct CandidateCache {
    entries: Vec<CandidateCacheEntry>,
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
            entries: Vec::new(),
            max_entries: max_entries.max(1),
            max_entries_per_session: max_entries_per_session.max(1),
            max_total_bytes: max_total_bytes.max(1),
            total_bytes: 0,
        }
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    #[cfg(test)]
    pub fn contains_key(&self, session_id: &str, context_key: &str) -> bool {
        self.find_index(session_id, context_key).is_some()
    }

    #[cfg(test)]
    pub fn get_raw(&self, session_id: &str, context_key: &str) -> Option<&CandidateCacheEntry> {
        let idx = self.find_index(session_id, context_key)?;
        self.entries.get(idx)
    }

    #[cfg(test)]
    pub fn order_keys(&self) -> Vec<&str> {
        self.entries
            .iter()
            .map(|e| e.context_key.as_str())
            .collect()
    }

    fn find_index(&self, session_id: &str, context_key: &str) -> Option<usize> {
        self.entries
            .iter()
            .position(|e| e.session_id == session_id && e.context_key == context_key)
    }

    fn remove_at(&mut self, idx: usize) {
        let removed = self.entries.remove(idx);
        self.total_bytes = self.total_bytes.saturating_sub(removed.retained_bytes);
    }

    fn promote(&mut self, idx: usize) {
        self.entries[idx..].rotate_left(1);
    }

    pub fn remove(&mut self, session_id: &str, context_key: &str) {
        if let Some(idx) = self.find_index(session_id, context_key) {
            self.remove_at(idx);
        }
    }

    pub fn invalidate_session(&mut self, session_id: &str) {
        let mut removed_bytes = 0usize;
        self.entries.retain(|e| {
            if e.session_id == session_id {
                removed_bytes = removed_bytes.saturating_add(e.retained_bytes);
                false
            } else {
                true
            }
        });
        self.total_bytes = self.total_bytes.saturating_sub(removed_bytes);
    }

    fn session_entry_count(&self, session_id: &str) -> usize {
        self.entries
            .iter()
            .filter(|e| e.session_id == session_id)
            .count()
    }

    pub fn store(&mut self, context_key: &str, input: CacheStoreEntry) -> usize {
        let payload_bytes = estimate_payload_bytes(&input.candidates, &input.filesystem);
        self.store_with_payload_bytes(context_key, input, payload_bytes);
        payload_bytes
    }

    pub fn store_with_payload_bytes(
        &mut self,
        context_key: &str,
        input: CacheStoreEntry,
        payload_bytes: usize,
    ) {
        if matches!(input.reuse_scope, ReuseScope::Never) {
            self.remove(&input.session_id, context_key);
            return;
        }
        let retained_bytes = payload_bytes
            .saturating_add(input.source_prefix.capacity())
            .saturating_add(input.session_id.capacity())
            .saturating_add(context_key.len());
        if retained_bytes > self.max_total_bytes {
            debug!(
                context_key,
                retained_bytes,
                max_total_bytes = self.max_total_bytes,
                "skipping candidate cache store: entry exceeds byte budget"
            );
            self.remove(&input.session_id, context_key);
            return;
        }
        self.remove(&input.session_id, context_key);

        let session_limit = self.entries.len();
        for _ in 0..session_limit {
            if self.session_entry_count(&input.session_id) < self.max_entries_per_session {
                break;
            }
            let Some(oldest_idx) = self
                .entries
                .iter()
                .position(|e| e.session_id == input.session_id)
            else {
                break;
            };
            self.remove_at(oldest_idx);
        }

        let eviction_limit = self.entries.len();
        for _ in 0..eviction_limit {
            if self.entries.len() < self.max_entries
                && self.total_bytes.saturating_add(retained_bytes) <= self.max_total_bytes
            {
                break;
            }
            debug!(
                evicted_key = self.entries[0].context_key.as_str(),
                total_bytes = self.total_bytes,
                retained_bytes,
                max_total_bytes = self.max_total_bytes,
                "evicting oldest candidate cache entry"
            );
            self.remove_at(0);
        }

        let entry = CandidateCacheEntry {
            context_key: context_key.to_string(),
            session_id: input.session_id,
            session_epoch: input.session_epoch,
            source_prefix: input.source_prefix,
            candidates: input.candidates,
            filesystem: input.filesystem,
            reuse_hash: input.reuse_hash,
            reuse_scope: input.reuse_scope,
            payload_bytes,
            retained_bytes,
        };
        self.total_bytes = self.total_bytes.saturating_add(retained_bytes);
        self.entries.push(entry);
    }

    /// Look up a cached entry with full soundness verification:
    /// session identity, session epoch, exact prefix, and live `DirStamp`.
    pub fn lookup(
        &mut self,
        context_key: &str,
        session_id: &str,
        current_prefix: &str,
        session_epoch: u64,
    ) -> Option<CandidateCacheHit> {
        let idx = self.find_index(session_id, context_key)?;
        if self.entries[idx].session_epoch != session_epoch {
            self.remove_at(idx);
            return None;
        }
        match self.entries[idx]
            .reuse_scope
            .check_reuse(&self.entries[idx].source_prefix, current_prefix)
        {
            ReuseCheck::Permitted => {
                let hit = CandidateCacheHit {
                    candidates: Arc::clone(&self.entries[idx].candidates),
                    filesystem: Arc::clone(&self.entries[idx].filesystem),
                    reuse_hash: self.entries[idx].reuse_hash,
                    payload_bytes: self.entries[idx].payload_bytes,
                };
                self.promote(idx);
                Some(hit)
            }
            ReuseCheck::Denied => None,
            ReuseCheck::StaleEvict => {
                self.remove_at(idx);
                None
            }
        }
    }

    /// Inspect an entry for overshoot rescue (typing past a candidate name).
    /// Enforces session identity, session epoch, and external directory freshness.
    pub fn overshoot_rescue(
        &self,
        context_key: &str,
        session_id: &str,
        current_prefix: &str,
        session_epoch: u64,
    ) -> Vec<Candidate> {
        let Some(idx) = self.find_index(session_id, context_key) else {
            return Vec::new();
        };
        let entry = &self.entries[idx];
        if entry.session_epoch != session_epoch || !entry.reuse_scope.is_externally_fresh() {
            return Vec::new();
        }
        entry.overshoot_rescue(current_prefix)
    }
}

#[derive(Clone, Debug)]
pub struct ActivePopupHit {
    pub prefix: String,
    pub candidates: Arc<[Candidate]>,
    pub filesystem: Arc<[Candidate]>,
}

#[derive(Clone, Debug)]
struct ActivePopupEntry {
    popup_key: String,
    prefix: String,
    candidates: Arc<[Candidate]>,
    filesystem: Arc<[Candidate]>,
    retained_bytes: usize,
}

#[derive(Debug)]
pub struct ActivePopupCache {
    entries: Vec<ActivePopupEntry>,
    max_entries: usize,
    max_total_bytes: usize,
    total_bytes: usize,
}

impl Default for ActivePopupCache {
    fn default() -> Self {
        Self::new(DEFAULT_ACTIVE_POPUP_MAX_ENTRIES)
    }
}

impl ActivePopupCache {
    pub fn new(max_entries: usize) -> Self {
        Self {
            entries: Vec::new(),
            max_entries: max_entries.max(1),
            max_total_bytes: DEFAULT_CACHE_MAX_TOTAL_BYTES,
            total_bytes: 0,
        }
    }

    fn find_index(&self, popup_key: &str) -> Option<usize> {
        self.entries.iter().position(|e| e.popup_key == popup_key)
    }

    fn remove_at(&mut self, idx: usize) {
        let removed = self.entries.remove(idx);
        self.total_bytes = self.total_bytes.saturating_sub(removed.retained_bytes);
    }

    fn promote(&mut self, idx: usize) {
        self.entries[idx..].rotate_left(1);
    }

    pub fn remove(&mut self, popup_key: &str) {
        if let Some(idx) = self.find_index(popup_key) {
            self.remove_at(idx);
        }
    }

    #[cfg(test)]
    pub fn contains_key(&self, popup_key: &str) -> bool {
        self.find_index(popup_key).is_some()
    }

    #[cfg(test)]
    pub fn order_keys(&self) -> Vec<&str> {
        self.entries.iter().map(|e| e.popup_key.as_str()).collect()
    }

    pub fn get(&mut self, popup_key: &str) -> Option<ActivePopupHit> {
        let idx = self.find_index(popup_key)?;
        let hit = ActivePopupHit {
            prefix: self.entries[idx].prefix.clone(),
            candidates: Arc::clone(&self.entries[idx].candidates),
            filesystem: Arc::clone(&self.entries[idx].filesystem),
        };
        self.promote(idx);
        Some(hit)
    }

    pub fn store(
        &mut self,
        popup_key: &str,
        prefix: String,
        candidates: Arc<[Candidate]>,
        filesystem: Arc<[Candidate]>,
    ) {
        let payload_bytes = estimate_payload_bytes(&candidates, &filesystem);
        self.store_with_payload_bytes(popup_key, prefix, candidates, filesystem, payload_bytes);
    }

    pub fn store_with_payload_bytes(
        &mut self,
        popup_key: &str,
        prefix: String,
        candidates: Arc<[Candidate]>,
        filesystem: Arc<[Candidate]>,
        payload_bytes: usize,
    ) {
        let retained_bytes = payload_bytes
            .saturating_add(prefix.capacity())
            .saturating_add(popup_key.len());
        if retained_bytes > self.max_total_bytes {
            debug!(
                popup_key,
                retained_bytes,
                max_total_bytes = self.max_total_bytes,
                "skipping active popup cache store: entry exceeds byte budget"
            );
            self.remove(popup_key);
            return;
        }
        self.remove(popup_key);
        let eviction_limit = self.entries.len();
        for _ in 0..eviction_limit {
            if self.entries.len() < self.max_entries
                && self.total_bytes.saturating_add(retained_bytes) <= self.max_total_bytes
            {
                break;
            }
            debug!(
                evicted_key = self.entries[0].popup_key.as_str(),
                total_bytes = self.total_bytes,
                retained_bytes,
                max_total_bytes = self.max_total_bytes,
                "evicting oldest active popup entry"
            );
            self.remove_at(0);
        }
        let entry = ActivePopupEntry {
            popup_key: popup_key.to_string(),
            prefix,
            candidates,
            filesystem,
            retained_bytes,
        };
        self.total_bytes = self.total_bytes.saturating_add(retained_bytes);
        self.entries.push(entry);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cand(text: &str) -> Candidate {
        Candidate::parse_line(&format!("{text}\tdesc\tfile"))
    }

    fn store_exact(
        cache: &mut CandidateCache,
        key: &str,
        session: &str,
        prefix: &str,
        candidates: Arc<[Candidate]>,
        filesystem: Arc<[Candidate]>,
        external_dir: Option<(PathBuf, DirStamp)>,
    ) {
        cache.store(
            key,
            CacheStoreEntry {
                session_id: session.into(),
                session_epoch: 1,
                source_prefix: prefix.into(),
                candidates,
                filesystem,
                reuse_hash: 42,
                reuse_scope: ReuseScope::ExactSnapshotOnly { external_dir },
            },
        );
    }

    #[test]
    fn exact_snapshot_only_rejects_longer_prefix_cross_session_and_epoch_drift() {
        let mut cache = CandidateCache::default();
        let cands: Arc<[Candidate]> = Arc::from(vec![cand("alpha"), cand("alpine")]);
        store_exact(
            &mut cache,
            "ctx1",
            "sessA",
            "al",
            cands.clone(),
            Arc::default(),
            None,
        );

        let hit = cache.lookup("ctx1", "sessA", "al", 1).unwrap();
        assert!(Arc::ptr_eq(&hit.candidates, &cands));
        assert!(cache.lookup("ctx1", "sessA", "alp", 1).is_none());
        assert!(cache.lookup("ctx1", "sessB", "al", 1).is_none());

        assert!(cache.lookup("ctx1", "sessA", "al", 2).is_none());
        assert!(cache.is_empty());
    }

    #[test]
    fn sessions_sharing_context_key_are_isolated_on_write_and_invalidation() {
        let mut cache = CandidateCache::default();
        let cands_a: Arc<[Candidate]> = Arc::from(vec![cand("alpha")]);
        let cands_b: Arc<[Candidate]> = Arc::from(vec![cand("beta")]);

        store_exact(
            &mut cache,
            "shared",
            "sessA",
            "a",
            cands_a.clone(),
            Arc::default(),
            None,
        );
        store_exact(
            &mut cache,
            "shared",
            "sessB",
            "b",
            cands_b.clone(),
            Arc::default(),
            None,
        );

        assert_eq!(cache.len(), 2);
        let hit_a = cache.lookup("shared", "sessA", "a", 1).unwrap();
        assert!(Arc::ptr_eq(&hit_a.candidates, &cands_a));
        let hit_b = cache.lookup("shared", "sessB", "b", 1).unwrap();
        assert!(Arc::ptr_eq(&hit_b.candidates, &cands_b));

        cache.invalidate_session("sessA");
        assert_eq!(cache.len(), 1);
        assert!(cache.lookup("shared", "sessA", "a", 1).is_none());
        assert!(cache.lookup("shared", "sessB", "b", 1).is_some());
    }

    #[test]
    fn reuse_scope_never_denies_reuse_and_evicts_existing_entry_on_store() {
        assert!(!ReuseScope::Never.is_externally_fresh());
        assert_eq!(
            ReuseScope::Never.check_reuse("al", "al"),
            ReuseCheck::Denied
        );

        let mut cache = CandidateCache::default();
        let cands: Arc<[Candidate]> = Arc::from(vec![cand("alpha")]);

        // Storing ReuseScope::Never into an empty cache inserts nothing.
        cache.store(
            "ctx1",
            CacheStoreEntry {
                session_id: "sessA".into(),
                session_epoch: 1,
                source_prefix: "al".into(),
                candidates: cands.clone(),
                filesystem: Arc::default(),
                reuse_hash: 1,
                reuse_scope: ReuseScope::Never,
            },
        );
        assert!(cache.is_empty());
        assert_eq!(cache.total_bytes, 0);

        // Storing ReuseScope::Never for an existing key removes it and frees bytes.
        store_exact(
            &mut cache,
            "ctx1",
            "sessA",
            "al",
            cands.clone(),
            Arc::default(),
            None,
        );
        assert_eq!(cache.len(), 1);
        assert!(cache.total_bytes > 0);

        cache.store(
            "ctx1",
            CacheStoreEntry {
                session_id: "sessA".into(),
                session_epoch: 1,
                source_prefix: "al".into(),
                candidates: cands,
                filesystem: Arc::default(),
                reuse_hash: 2,
                reuse_scope: ReuseScope::Never,
            },
        );
        assert!(cache.is_empty());
        assert_eq!(cache.total_bytes, 0);
        assert!(cache.order_keys().is_empty());
    }

    #[test]
    fn external_dir_stamp_invalidates_exact_lookup_and_overshoot_rescue() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("README.md"), "").unwrap();
        let stamp = DirStamp::capture(dir.path()).unwrap();

        let mut cache = CandidateCache::default();
        let native_cands: Arc<[Candidate]> = Arc::from(vec![cand("README.md")]);
        let fs_only: Arc<[Candidate]> = Arc::from(vec![cand("README.txt")]);
        store_exact(
            &mut cache,
            "fs1",
            "sessA",
            "README",
            native_cands,
            fs_only,
            Some((dir.path().to_path_buf(), stamp)),
        );

        assert!(cache.lookup("fs1", "sessA", "README", 1).is_some());
        // Overshoot rescue only rescues native candidates, not filesystem snapshots.
        let rescued = cache.overshoot_rescue("fs1", "sessA", "README.mdx", 1);
        assert_eq!(rescued.len(), 1);
        assert_eq!(rescued[0].text, "README.md");

        // Missing key and identical prefix return empty rescue sets.
        assert!(
            cache
                .overshoot_rescue("missing", "sessA", "README.mdx", 1)
                .is_empty()
        );

        let mut same_prefix = CandidateCache::default();
        store_exact(
            &mut same_prefix,
            "same",
            "sessA",
            "README.mdx",
            Arc::from(vec![cand("README.md")]),
            Arc::default(),
            None,
        );
        assert!(
            same_prefix
                .overshoot_rescue("same", "sessA", "README.mdx", 1)
                .is_empty()
        );
        assert!(
            same_prefix
                .overshoot_rescue("same", "sessA", "OTHER", 1)
                .is_empty()
        );

        std::thread::sleep(std::time::Duration::from_millis(15));
        std::fs::write(dir.path().join("other.txt"), "").unwrap();
        assert!(
            cache
                .overshoot_rescue("fs1", "sessA", "README.mdx", 1)
                .is_empty()
        );
        assert!(cache.lookup("fs1", "sessA", "README", 1).is_none());
        assert!(cache.is_empty());
    }

    #[test]
    fn per_session_quota_isolates_sessions_from_evicting_each_other() {
        let mut cache = CandidateCache::new(4, 2, 1024 * 1024);
        let cands: Arc<[Candidate]> = Arc::from(vec![cand("x")]);

        store_exact(
            &mut cache,
            "b1",
            "sessB",
            "x",
            cands.clone(),
            Arc::default(),
            None,
        );
        for i in 0..4 {
            store_exact(
                &mut cache,
                &format!("a{i}"),
                "sessA",
                "x",
                cands.clone(),
                Arc::default(),
                None,
            );
        }

        assert!(cache.lookup("b1", "sessB", "x", 1).is_some());
        assert_eq!(cache.len(), 3);
    }

    #[test]
    fn candidate_cache_accounts_for_bytes_evicts_by_quota_and_invalidates_sessions() {
        assert_eq!(DEFAULT_CACHE_MAX_TOTAL_BYTES, 32 * 1024 * 1024);

        let mut rich = Candidate::parse_line("alpha\tdescription\tfile");
        rich.insert_text = Some("alpha ".into());
        rich.literal_path = Some(crate::candidate::LiteralPath {
            path: PathBuf::from("/tmp/alpha"),
            ignore_case: false,
        });
        rich.extras = Some(Box::new(crate::candidate::CandidateExtras {
            explicit_suffix: Some(" ".into()),
            prematched_for_query: Some(Arc::from("al")),
            ..Default::default()
        }));
        let expected_rich = size_of::<Candidate>()
            + rich.text.capacity()
            + rich.description.capacity()
            + rich.kind.capacity()
            + rich.insert_text.as_ref().unwrap().capacity()
            + rich.literal_path.as_ref().unwrap().path.capacity()
            + rich.extras.as_deref().unwrap().retained_bytes();
        assert_eq!(
            estimate_candidates_bytes(std::slice::from_ref(&rich)),
            expected_rich
        );

        let cands: Arc<[Candidate]> = Arc::from(vec![rich]);
        let fs_cands: Arc<[Candidate]> = Arc::from(vec![cand("beta")]);
        let prefix = String::from("al");
        let sess = String::from("sessA");
        let key = "key1";
        let exact_entry_bytes = estimate_payload_bytes(&cands, &fs_cands)
            + prefix.capacity()
            + sess.capacity()
            + key.len();

        // Exact fit at max_total_bytes succeeds; 1 byte over rejects and evicts existing key.
        let mut tight = CandidateCache::new(4, 4, exact_entry_bytes);
        store_exact(
            &mut tight,
            key,
            &sess,
            &prefix,
            cands.clone(),
            fs_cands.clone(),
            None,
        );
        assert_eq!(tight.len(), 1);
        assert_eq!(tight.total_bytes, exact_entry_bytes);

        let mut too_small = CandidateCache::new(4, 4, exact_entry_bytes - 1);
        store_exact(
            &mut too_small,
            key,
            &sess,
            &prefix,
            Arc::from(vec![cand("tiny")]),
            Arc::default(),
            None,
        );
        assert_eq!(too_small.len(), 1);
        store_exact(
            &mut too_small,
            key,
            &sess,
            &prefix,
            cands.clone(),
            fs_cands.clone(),
            None,
        );
        assert!(too_small.is_empty());
        assert_eq!(too_small.total_bytes, 0);

        // Byte-budget eviction keeps two exact entries and evicts oldest on the third.
        let mut two_cap = CandidateCache::new(4, 4, exact_entry_bytes * 2);
        store_exact(
            &mut two_cap,
            "key1",
            &sess,
            &prefix,
            cands.clone(),
            fs_cands.clone(),
            None,
        );
        store_exact(
            &mut two_cap,
            "key2",
            "sessB",
            &prefix,
            cands.clone(),
            fs_cands.clone(),
            None,
        );
        assert_eq!(two_cap.len(), 2);
        assert_eq!(two_cap.total_bytes, exact_entry_bytes * 2);

        // Non-MRU lookup promotes key1 above key2.
        assert!(two_cap.lookup("key1", &sess, &prefix, 1).is_some());
        assert_eq!(two_cap.order_keys(), ["key2", "key1"]);

        // Storing a third entry evicts key2 (now oldest) to stay within byte cap.
        store_exact(
            &mut two_cap,
            "key3",
            &sess,
            &prefix,
            cands.clone(),
            fs_cands.clone(),
            None,
        );
        assert!(!two_cap.contains_key("sessB", "key2"));
        assert!(two_cap.contains_key(&sess, "key1"));
        assert!(two_cap.contains_key(&sess, "key3"));

        // Multi-entry byte eviction: storing one larger entry evicts two smaller entries.
        let small: Arc<[Candidate]> = Arc::from(vec![cand("s")]);
        let large: Arc<[Candidate]> = Arc::from(vec![cand("l1"), cand("l2"), cand("l3")]);
        let large_bytes =
            estimate_payload_bytes(&large, &[]) + prefix.capacity() + sess.capacity() + 4;
        let mut multi = CandidateCache::new(4, 4, large_bytes);
        store_exact(
            &mut multi,
            "sm01",
            &sess,
            &prefix,
            small.clone(),
            Arc::default(),
            None,
        );
        store_exact(
            &mut multi,
            "sm02",
            &sess,
            &prefix,
            small,
            Arc::default(),
            None,
        );
        assert_eq!(multi.len(), 2);
        store_exact(
            &mut multi,
            "big1",
            &sess,
            &prefix,
            large,
            Arc::default(),
            None,
        );
        assert_eq!(multi.len(), 1);
        assert!(multi.contains_key(&sess, "big1"));

        // max_entries cap strictly enforces entries.len() <= max_entries.
        let mut cap_cand = CandidateCache::new(2, 4, usize::MAX);
        for (k, s) in [("k1", "s1"), ("k2", "s2"), ("k3", "s3")] {
            cap_cand.store(
                k,
                CacheStoreEntry {
                    session_id: s.into(),
                    session_epoch: 0,
                    source_prefix: "a".into(),
                    candidates: cands.clone(),
                    filesystem: Arc::default(),
                    reuse_hash: 0,
                    reuse_scope: ReuseScope::ExactSnapshotOnly { external_dir: None },
                },
            );
        }
        assert_eq!(cap_cand.len(), 2);
        assert!(!cap_cand.contains_key("s1", "k1"));

        // Zero constructor bounds clamp to 1.
        let mut clamped = CandidateCache::new(0, 0, 0);
        assert_eq!(clamped.max_entries, 1);
        assert_eq!(clamped.max_entries_per_session, 1);
        assert_eq!(clamped.max_total_bytes, 1);
        store_exact(
            &mut clamped,
            "k",
            "s",
            "a",
            cands.clone(),
            Arc::default(),
            None,
        );
        assert!(clamped.is_empty());

        // overshoot_rescue succeeds for matching session+epoch and rejects wrong session/epoch.
        assert_eq!(
            two_cap.overshoot_rescue("key1", &sess, "alphax", 1).len(),
            1
        );
        assert!(
            two_cap
                .overshoot_rescue("key1", "other", "alphax", 1)
                .is_empty()
        );
        assert!(
            two_cap
                .overshoot_rescue("key1", &sess, "alphax", 2)
                .is_empty()
        );

        // invalidate_session removes only target session's entries.
        two_cap.invalidate_session(&sess);
        assert!(two_cap.is_empty());
        assert_eq!(two_cap.total_bytes, 0);
    }

    #[test]
    fn default_byte_budget_retains_realistic_one_mib_tsv_payload() {
        // ~1 MiB of short 12-byte unique TSV rows (~87k candidates).
        let mut tsv = String::with_capacity(1_048_576);
        let mut i = 0u32;
        while tsv.len() + 12 <= crate::daemon::MAX_CANDIDATE_BYTES {
            use std::fmt::Write;
            let _ = writeln!(tsv, "c{i:06}\t\tcmd");
            i += 1;
        }
        let parsed: Arc<[Candidate]> = Arc::from(Candidate::parse_lines_dedup(&tsv));
        let mut cache = CandidateCache::default();
        let mut popups = ActivePopupCache::default();
        let payload_bytes = cache.store(
            "large",
            CacheStoreEntry {
                session_id: String::new(),
                session_epoch: 0,
                source_prefix: "c".into(),
                candidates: Arc::clone(&parsed),
                filesystem: Arc::default(),
                reuse_hash: 1,
                reuse_scope: ReuseScope::ExactSnapshotOnly { external_dir: None },
            },
        );
        popups.store_with_payload_bytes(
            "popup-large",
            "c".into(),
            parsed,
            Arc::default(),
            payload_bytes,
        );
        assert!(cache.contains_key("", "large"));
        assert!(popups.contains_key("popup-large"));
    }

    #[test]
    fn active_popup_cache_tracks_lru_order_and_enforces_byte_budget() {
        let cands: Arc<[Candidate]> = Arc::from(vec![cand("alpha")]);
        let fs_cands: Arc<[Candidate]> = Arc::from(vec![cand("beta")]);
        let prefix = String::from("al");
        let entry_bytes =
            estimate_payload_bytes(&cands, &fs_cands) + prefix.capacity() + "pop1".len();

        // Exact fit at max_total_bytes succeeds.
        let mut exact = ActivePopupCache {
            entries: Vec::new(),
            max_entries: 4,
            max_total_bytes: entry_bytes,
            total_bytes: 0,
        };
        exact.store("pop1", prefix.clone(), cands.clone(), fs_cands.clone());
        assert!(exact.contains_key("pop1"));
        assert_eq!(exact.total_bytes, entry_bytes);

        let mut cache = ActivePopupCache {
            entries: Vec::new(),
            max_entries: 4,
            max_total_bytes: entry_bytes * 2,
            total_bytes: 0,
        };
        cache.store("pop1", prefix.clone(), cands.clone(), fs_cands.clone());
        cache.store("pop2", prefix.clone(), cands.clone(), fs_cands.clone());
        assert_eq!(cache.order_keys(), ["pop1", "pop2"]);
        assert_eq!(cache.total_bytes, entry_bytes * 2);

        // Overwriting an existing key keeps total_bytes accurate and moves it to MRU.
        cache.store("pop1", prefix.clone(), cands.clone(), fs_cands.clone());
        assert_eq!(cache.order_keys(), ["pop2", "pop1"]);
        assert_eq!(cache.total_bytes, entry_bytes * 2);

        // MRU get preserves order; non-MRU get promotes pop2 above pop1.
        assert!(cache.get("pop1").is_some());
        assert_eq!(cache.order_keys(), ["pop2", "pop1"]);
        assert!(cache.get("pop2").is_some());
        assert_eq!(cache.order_keys(), ["pop1", "pop2"]);

        cache.store("pop3", prefix.clone(), cands.clone(), fs_cands.clone());
        assert!(!cache.contains_key("pop1"));
        assert!(cache.contains_key("pop2"));
        assert!(cache.contains_key("pop3"));
        assert_eq!(cache.total_bytes, entry_bytes * 2);

        // Oversized single entry (1 byte over budget) rejects and removes existing key.
        let mut tiny = ActivePopupCache {
            entries: Vec::new(),
            max_entries: 4,
            max_total_bytes: entry_bytes - 1,
            total_bytes: 0,
        };
        tiny.store(
            "pop1",
            prefix.clone(),
            Arc::from(vec![cand("s")]),
            Arc::default(),
        );
        assert!(tiny.contains_key("pop1"));
        tiny.store("pop1", prefix.clone(), cands.clone(), fs_cands.clone());
        assert!(!tiny.contains_key("pop1"));
        assert_eq!(tiny.total_bytes, 0);

        // Multi-entry eviction: one larger entry evicts two smaller entries.
        let small: Arc<[Candidate]> = Arc::from(vec![cand("s")]);
        let large: Arc<[Candidate]> = Arc::from(vec![cand("l1"), cand("l2"), cand("l3")]);
        let large_bytes = estimate_payload_bytes(&large, &[]) + prefix.capacity() + 4;
        let mut multi = ActivePopupCache {
            entries: Vec::new(),
            max_entries: 4,
            max_total_bytes: large_bytes,
            total_bytes: 0,
        };
        multi.store("sm01", prefix.clone(), small.clone(), Arc::default());
        multi.store("sm02", prefix.clone(), small, Arc::default());
        assert_eq!(multi.entries.len(), 2);
        multi.store("big1", prefix.clone(), large, Arc::default());
        assert_eq!(multi.entries.len(), 1);
        assert!(multi.contains_key("big1"));

        // max_entries cap strictly enforces entries.len() <= max_entries.
        let mut cap_popup = ActivePopupCache::new(2);
        cap_popup.store("pop1", prefix.clone(), cands.clone(), fs_cands.clone());
        cap_popup.store("pop2", prefix.clone(), cands.clone(), fs_cands.clone());
        cap_popup.store("pop3", prefix, cands, fs_cands);
        assert_eq!(cap_popup.entries.len(), 2);
        assert!(!cap_popup.contains_key("pop1"));

        // Zero max_entries clamps to 1.
        let clamped = ActivePopupCache::new(0);
        assert_eq!(clamped.max_entries, 1);
    }
}

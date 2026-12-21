//! Pre-parsed `Arc<[Candidate]>` candidate cache with explicit `ReuseScope`,
//! byte quotas, and per-session isolation.

use std::collections::HashMap;
use std::path::PathBuf;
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
/// carries a `ReuseScope` backed by its source, and lookup checks session
/// identity, session epoch, exact prefix match, and any attached external
/// directory stamp before permitting reuse.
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

pub struct CacheStoreEntry {
    pub session_id: String,
    pub session_epoch: u64,
    pub source_prefix: String,
    pub candidates: Arc<[Candidate]>,
    pub filesystem: Arc<[Candidate]>,
    pub reuse_hash: u64,
    pub reuse_scope: ReuseScope,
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
    pub fn overshoot_rescue(&self, current_prefix: &str) -> Vec<Candidate> {
        if self.source_prefix.len() >= current_prefix.len()
            || !current_prefix.starts_with(&self.source_prefix)
        {
            return Vec::new();
        }
        let overshoot = OvershootQuery::new(current_prefix, false);
        self.candidates
            .iter()
            .chain(self.filesystem.iter())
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

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn contains_key(&self, context_key: &str) -> bool {
        self.entries.contains_key(context_key)
    }

    #[cfg(test)]
    pub fn get_raw(&self, context_key: &str) -> Option<&CandidateCacheEntry> {
        self.entries.get(context_key)
    }

    #[cfg(test)]
    pub fn order(&self) -> &[String] {
        &self.order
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

    pub fn store(&mut self, context_key: &str, input: CacheStoreEntry) {
        if matches!(input.reuse_scope, ReuseScope::Never) {
            self.remove(context_key);
            return;
        }
        let retained_bytes = estimate_candidates_bytes(&input.candidates)
            + estimate_candidates_bytes(&input.filesystem)
            + input.source_prefix.capacity()
            + input.session_id.capacity()
            + context_key.len() * 2;
        if retained_bytes > self.max_total_bytes {
            self.remove(context_key);
            return;
        }
        self.remove(context_key);

        let session_limit = self.order.len();
        for _ in 0..session_limit {
            if self.session_entry_count(&input.session_id) < self.max_entries_per_session {
                break;
            }
            let Some(oldest) = self.oldest_key_for_session(&input.session_id) else {
                break;
            };
            self.remove(&oldest);
        }

        let eviction_limit = self.order.len();
        for _ in 0..eviction_limit {
            if self.entries.len() < self.max_entries
                && self.total_bytes + retained_bytes <= self.max_total_bytes
            {
                break;
            }
            let Some(oldest) = self.order.first().cloned() else {
                break;
            };
            self.remove(&oldest);
        }

        let entry = CandidateCacheEntry {
            session_id: input.session_id,
            session_epoch: input.session_epoch,
            source_prefix: input.source_prefix,
            candidates: input.candidates,
            filesystem: input.filesystem,
            reuse_hash: input.reuse_hash,
            reuse_scope: input.reuse_scope,
            retained_bytes,
        };
        self.total_bytes += retained_bytes;
        self.entries.insert(context_key.to_string(), entry);
        self.order.push(context_key.to_string());
    }

    /// Look up a cached entry with full soundness verification:
    /// session identity, session epoch, exact prefix, and live `DirStamp`.
    pub fn lookup(
        &mut self,
        context_key: &str,
        session_id: &str,
        current_prefix: &str,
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
        match entry
            .reuse_scope
            .check_reuse(&entry.source_prefix, current_prefix)
        {
            ReuseCheck::Permitted => {
                let cloned = entry.clone();
                self.touch(context_key);
                Some(cloned)
            }
            ReuseCheck::Denied => None,
            ReuseCheck::StaleEvict => {
                self.remove(context_key);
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
        let Some(entry) = self.entries.get(context_key) else {
            return Vec::new();
        };
        if entry.session_id != session_id
            || entry.session_epoch != session_epoch
            || !entry.reuse_scope.is_externally_fresh()
        {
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
    retained_bytes: usize,
}

#[derive(Debug)]
pub struct ActivePopupCache {
    entries: HashMap<String, ActivePopupEntry>,
    order: Vec<String>,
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
            entries: HashMap::new(),
            order: Vec::new(),
            max_entries: max_entries.max(1),
            max_total_bytes: DEFAULT_CACHE_MAX_TOTAL_BYTES,
            total_bytes: 0,
        }
    }

    pub fn remove(&mut self, popup_key: &str) {
        if let Some(removed) = self.entries.remove(popup_key) {
            self.total_bytes = self.total_bytes.saturating_sub(removed.retained_bytes);
            self.order.retain(|k| k != popup_key);
        }
    }

    #[cfg(test)]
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
    ) {
        let retained_bytes = estimate_candidates_bytes(&candidates)
            + estimate_candidates_bytes(&filesystem)
            + prefix.capacity()
            + popup_key.len() * 2;
        if retained_bytes > self.max_total_bytes {
            self.remove(popup_key);
            return;
        }
        self.remove(popup_key);
        let eviction_limit = self.order.len();
        for _ in 0..eviction_limit {
            if self.entries.len() < self.max_entries
                && self.total_bytes + retained_bytes <= self.max_total_bytes
            {
                break;
            }
            let Some(oldest) = self.order.first().cloned() else {
                break;
            };
            self.remove(&oldest);
        }
        let entry = ActivePopupEntry {
            prefix,
            candidates,
            filesystem,
            retained_bytes,
        };
        self.total_bytes += retained_bytes;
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
    fn external_dir_stamp_invalidates_exact_lookup_and_overshoot_rescue() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("README.md"), "").unwrap();
        let stamp = DirStamp::capture(dir.path()).unwrap();

        let mut cache = CandidateCache::default();
        let fs_cands: Arc<[Candidate]> = Arc::from(vec![cand("README.md")]);
        store_exact(
            &mut cache,
            "fs1",
            "sessA",
            "README",
            Arc::default(),
            fs_cands,
            Some((dir.path().to_path_buf(), stamp)),
        );

        assert!(cache.lookup("fs1", "sessA", "README", 1).is_some());
        let rescued = cache.overshoot_rescue("fs1", "sessA", "README.mdx", 1);
        assert_eq!(rescued.len(), 1);
        assert_eq!(rescued[0].text, "README.md");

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
        assert_eq!(DEFAULT_CACHE_MAX_TOTAL_BYTES, 16 * 1024 * 1024);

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
        let exact_entry_bytes = estimate_candidates_bytes(&cands)
            + estimate_candidates_bytes(&fs_cands)
            + prefix.capacity()
            + sess.capacity()
            + key.len() * 2;

        // Exact fit at max_total_bytes succeeds; 1 byte over is rejected.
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
            cands.clone(),
            fs_cands.clone(),
            None,
        );
        assert!(too_small.is_empty());

        // Byte-budget eviction evicts oldest when total_bytes + entry > max_total_bytes,
        // while keeping both when total_bytes + entry == max_total_bytes.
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

        // Storing a third entry with exact_entry_bytes evicts "key1" to stay within byte cap.
        store_exact(
            &mut two_cap,
            "key3",
            &sess,
            &prefix,
            cands.clone(),
            fs_cands.clone(),
            None,
        );
        assert!(!two_cap.contains_key("key1"));
        assert!(two_cap.contains_key("key2"));
        assert!(two_cap.contains_key("key3"));

        // invalidate_session removes only target session's entries.
        two_cap.invalidate_session(&sess);
        assert!(!two_cap.contains_key("key3"));
        assert!(two_cap.contains_key("key2"));

        // overshoot_rescue succeeds for matching session+epoch ("alphax" rescues "alpha"),
        // and rejects wrong session or wrong epoch even when external dir is fresh.
        assert_eq!(
            two_cap.overshoot_rescue("key2", "sessB", "alphax", 1).len(),
            1
        );
        assert!(
            two_cap
                .overshoot_rescue("key2", "other", "alphax", 1)
                .is_empty()
        );
        assert!(
            two_cap
                .overshoot_rescue("key2", "sessB", "alphax", 2)
                .is_empty()
        );
    }

    #[test]
    fn active_popup_cache_tracks_lru_order_and_enforces_byte_budget() {
        let cands: Arc<[Candidate]> = Arc::from(vec![cand("alpha")]);
        let fs_cands: Arc<[Candidate]> = Arc::from(vec![cand("beta")]);
        let prefix = String::from("al");
        // Key length 4 distinguishes `len * 2` (8) from `len + 2` (6) and `len / 2` (2).
        let entry_bytes = estimate_candidates_bytes(&cands)
            + estimate_candidates_bytes(&fs_cands)
            + prefix.capacity()
            + "pop1".len() * 2;

        // Exact fit at max_total_bytes succeeds; 1 byte over is rejected.
        let mut exact = ActivePopupCache {
            entries: HashMap::new(),
            order: Vec::new(),
            max_entries: 4,
            max_total_bytes: entry_bytes,
            total_bytes: 0,
        };
        exact.store("pop1", prefix.clone(), cands.clone(), fs_cands.clone());
        assert!(exact.contains_key("pop1"));

        let mut cache = ActivePopupCache {
            entries: HashMap::new(),
            order: Vec::new(),
            max_entries: 4,
            max_total_bytes: entry_bytes * 2,
            total_bytes: 0,
        };
        cache.store("pop1", prefix.clone(), cands.clone(), fs_cands.clone());
        cache.store("pop2", prefix.clone(), cands.clone(), fs_cands.clone());
        assert_eq!(cache.order(), &["pop1", "pop2"]);
        assert_eq!(cache.total_bytes, entry_bytes * 2);

        // Reading "pop1" touches it so "pop2" becomes oldest and is evicted first.
        assert!(cache.get("pop1").is_some());
        assert_eq!(cache.order(), &["pop2", "pop1"]);

        cache.store("pop3", prefix.clone(), cands.clone(), fs_cands.clone());
        assert!(!cache.contains_key("pop2"));
        assert!(cache.contains_key("pop1"));
        assert!(cache.contains_key("pop3"));
        assert_eq!(cache.total_bytes, entry_bytes * 2);

        // Oversized single entry (1 byte over budget) is rejected and removes existing key.
        let mut tiny = ActivePopupCache {
            entries: HashMap::new(),
            order: Vec::new(),
            max_entries: 4,
            max_total_bytes: entry_bytes - 1,
            total_bytes: 0,
        };
        tiny.store("pop1", prefix.clone(), cands.clone(), fs_cands.clone());
        assert!(!tiny.contains_key("pop1"));

        // max_entries cap strictly enforces entries.len() <= max_entries (kills < -> <=).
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
        assert_eq!(cap_cand.entries.len(), 2);
        assert!(!cap_cand.contains_key("k1"));

        let mut cap_popup = ActivePopupCache::new(2);
        cap_popup.store("pop1", prefix.clone(), cands.clone(), fs_cands.clone());
        cap_popup.store("pop2", prefix.clone(), cands.clone(), fs_cands.clone());
        cap_popup.store("pop3", prefix, cands, fs_cands);
        assert_eq!(cap_popup.entries.len(), 2);
        assert!(!cap_popup.contains_key("pop1"));
    }
}

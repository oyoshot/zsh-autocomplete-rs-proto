//! Pre-parsed `Arc<[Candidate]>` candidate cache with explicit `ReuseScope`,
//! byte quotas, O(1) LRU tracking, and composite `(session_id, context_key, source_prefix)` isolation.
//!
//! Legacy Zsh text-protocol requests currently pass an empty `session_id` and
//! `session_epoch = 0` (relying on the per-PID `context_key` emitted by the
//! adapter), while multi-session dialogue callers supply explicit session IDs
//! and epochs.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use tracing::debug;

use crate::candidate::Candidate;
use crate::filesystem::DirStamp;
use crate::fuzzy::OvershootQuery;

pub const DEFAULT_CACHE_MAX_ENTRIES: usize = 64;
pub const DEFAULT_CACHE_MAX_ENTRIES_PER_SESSION: usize = 32;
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
struct LruNode<T> {
    value: T,
    prev: Option<usize>,
    next: Option<usize>,
}

/// Index-backed doubly-linked list for O(1) LRU promotion, removal, and oldest eviction.
#[derive(Debug)]
pub(crate) struct LruSlab<T> {
    slots: Vec<Option<LruNode<T>>>,
    free_slots: Vec<usize>,
    head: Option<usize>,
    tail: Option<usize>,
    len: usize,
}

impl<T> Default for LruSlab<T> {
    fn default() -> Self {
        Self {
            slots: Vec::new(),
            free_slots: Vec::new(),
            head: None,
            tail: None,
            len: 0,
        }
    }
}

impl<T> LruSlab<T> {
    pub(crate) fn len(&self) -> usize {
        self.len
    }

    #[cfg(test)]
    pub(crate) fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[cfg(test)]
    pub(crate) fn slot_capacity(&self) -> usize {
        self.slots.len()
    }

    pub(crate) fn head(&self) -> Option<usize> {
        self.head
    }

    pub(crate) fn get(&self, slot: usize) -> Option<&T> {
        self.slots.get(slot)?.as_ref().map(|n| &n.value)
    }

    pub(crate) fn get_mut(&mut self, slot: usize) -> Option<&mut T> {
        self.slots.get_mut(slot)?.as_mut().map(|n| &mut n.value)
    }

    pub(crate) fn values_mut(&mut self) -> impl Iterator<Item = &mut T> {
        self.slots
            .iter_mut()
            .filter_map(|slot| slot.as_mut().map(|n| &mut n.value))
    }

    fn unlink(&mut self, slot: usize) {
        let (prev, next) = {
            let Some(node) = self.slots[slot].as_mut() else {
                return;
            };
            (node.prev.take(), node.next.take())
        };
        match prev {
            Some(p) => {
                if let Some(p_node) = self.slots[p].as_mut() {
                    p_node.next = next;
                }
            }
            None => self.head = next,
        }
        match next {
            Some(n) => {
                if let Some(n_node) = self.slots[n].as_mut() {
                    n_node.prev = prev;
                }
            }
            None => self.tail = prev,
        }
    }

    fn link_tail(&mut self, slot: usize) {
        if let Some(old_tail) = self.tail {
            if let Some(tail_node) = self.slots[old_tail].as_mut() {
                tail_node.next = Some(slot);
            }
            if let Some(node) = self.slots[slot].as_mut() {
                node.prev = Some(old_tail);
                node.next = None;
            }
            self.tail = Some(slot);
        } else {
            self.head = Some(slot);
            self.tail = Some(slot);
        }
    }

    pub(crate) fn push_back(&mut self, value: T) -> usize {
        let node = LruNode {
            value,
            prev: None,
            next: None,
        };
        let slot = if let Some(reused) = self.free_slots.pop() {
            self.slots[reused] = Some(node);
            reused
        } else {
            let idx = self.slots.len();
            self.slots.push(Some(node));
            idx
        };
        self.link_tail(slot);
        self.len += 1;
        slot
    }

    pub(crate) fn touch(&mut self, slot: usize) {
        if self.tail == Some(slot) {
            return;
        }
        self.unlink(slot);
        self.link_tail(slot);
    }

    pub(crate) fn remove(&mut self, slot: usize) -> Option<T> {
        self.unlink(slot);
        let node = self.slots[slot].take()?;
        self.free_slots.push(slot);
        self.len = self.len.saturating_sub(1);
        Some(node.value)
    }

    pub(crate) fn iter_slots(&self) -> LruSlotIter<'_, T> {
        LruSlotIter {
            slab: self,
            cur: self.head,
        }
    }
}

pub(crate) struct LruSlotIter<'a, T> {
    slab: &'a LruSlab<T>,
    cur: Option<usize>,
}

impl<'a, T> Iterator for LruSlotIter<'a, T> {
    type Item = (usize, &'a T);

    fn next(&mut self) -> Option<Self::Item> {
        let slot = self.cur?;
        let node = self.slab.slots[slot].as_ref()?;
        self.cur = node.next;
        Some((slot, &node.value))
    }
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
    context_key: Arc<str>,
    pub session_id: Arc<str>,
    pub session_epoch: u64,
    pub source_prefix: Arc<str>,
    pub candidates: Arc<[Candidate]>,
    pub filesystem: Arc<[Candidate]>,
    pub reuse_hash: u64,
    pub reuse_scope: ReuseScope,
    payload_bytes: usize,
    retained_bytes: usize,
}

impl CandidateCacheEntry {
    fn overshoot_rescue_with(&self, overshoot: &OvershootQuery) -> Vec<Candidate> {
        self.candidates
            .iter()
            .chain(self.filesystem.iter())
            .filter(|c| overshoot.score(&c.text).is_some())
            .cloned()
            .collect()
    }
}

#[derive(Debug)]
struct ContextBucket {
    epoch: u64,
    prefixes: HashMap<Arc<str>, usize>,
}

#[derive(Debug, Default)]
struct SessionBucket {
    contexts: HashMap<Arc<str>, ContextBucket>,
    entry_count: usize,
}

/// Bounded, session-isolated O(1) LRU cache storing pre-parsed `Arc<[Candidate]>`.
///
/// Entries are indexed by `(session_id, context_key, source_prefix)` so typing
/// forward does not overwrite earlier prefixes at the same word position: erasing
/// back with Backspace hits the exact-prefix snapshot without re-running native
/// completion, while `overshoot_rescue` still inspects shorter prefixes stored
/// under the same `context_key`.
#[derive(Debug)]
pub struct CandidateCache {
    by_session: HashMap<Arc<str>, SessionBucket>,
    lru: LruSlab<CandidateCacheEntry>,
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
            by_session: HashMap::new(),
            lru: LruSlab::default(),
            max_entries: max_entries.max(1),
            max_entries_per_session: max_entries_per_session.max(1),
            max_total_bytes: max_total_bytes.max(1),
            total_bytes: 0,
        }
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.lru.len()
    }

    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.lru.is_empty()
    }

    #[cfg(test)]
    pub fn contains_key(&self, session_id: &str, context_key: &str) -> bool {
        self.by_session
            .get(session_id)
            .and_then(|session| session.contexts.get(context_key))
            .is_some_and(|bucket| !bucket.prefixes.is_empty())
    }

    #[cfg(test)]
    pub fn get_raw(&self, session_id: &str, context_key: &str) -> Option<&CandidateCacheEntry> {
        let bucket = self.by_session.get(session_id)?.contexts.get(context_key)?;
        if bucket.prefixes.len() == 1 {
            let &slot = bucket.prefixes.values().next()?;
            return self.lru.get(slot);
        }
        self.lru
            .iter_slots()
            .filter(|(_, entry)| {
                entry.session_id.as_ref() == session_id && entry.context_key.as_ref() == context_key
            })
            .last()
            .map(|(_, entry)| entry)
    }

    #[cfg(test)]
    pub fn order_keys(&self) -> Vec<&str> {
        self.lru
            .iter_slots()
            .map(|(_, e)| e.context_key.as_ref())
            .collect()
    }

    fn find_slot(&self, session_id: &str, context_key: &str, prefix: &str) -> Option<usize> {
        self.by_session
            .get(session_id)?
            .contexts
            .get(context_key)?
            .prefixes
            .get(prefix)
            .copied()
    }

    fn evict_lru_slot(&mut self, slot: usize) -> Option<CandidateCacheEntry> {
        let removed = self.lru.remove(slot)?;
        self.total_bytes = self.total_bytes.saturating_sub(removed.retained_bytes);
        Some(removed)
    }

    fn remove_slot(&mut self, slot: usize) {
        let Some(removed) = self.evict_lru_slot(slot) else {
            return;
        };
        if let Some(session) = self.by_session.get_mut(removed.session_id.as_ref()) {
            if let Some(bucket) = session.contexts.get_mut(removed.context_key.as_ref()) {
                if bucket
                    .prefixes
                    .remove(removed.source_prefix.as_ref())
                    .is_some()
                {
                    session.entry_count = session.entry_count.saturating_sub(1);
                }
                if bucket.prefixes.is_empty() {
                    session.contexts.remove(removed.context_key.as_ref());
                }
            }
            if session.contexts.is_empty() {
                self.by_session.remove(removed.session_id.as_ref());
            }
        }
    }

    fn remove_prefix(&mut self, session_id: &str, context_key: &str, prefix: &str) {
        if let Some(slot) = self.find_slot(session_id, context_key, prefix) {
            self.remove_slot(slot);
        }
    }

    pub fn remove(&mut self, session_id: &str, context_key: &str) {
        let Some(session) = self.by_session.get_mut(session_id) else {
            return;
        };
        let Some(bucket) = session.contexts.remove(context_key) else {
            return;
        };
        session.entry_count = session.entry_count.saturating_sub(bucket.prefixes.len());
        if session.contexts.is_empty() {
            self.by_session.remove(session_id);
        }
        for slot in bucket.prefixes.into_values() {
            self.evict_lru_slot(slot);
        }
    }

    pub fn invalidate_session(&mut self, session_id: &str) {
        let Some(session) = self.by_session.remove(session_id) else {
            return;
        };
        for bucket in session.contexts.into_values() {
            for slot in bucket.prefixes.into_values() {
                self.evict_lru_slot(slot);
            }
        }
    }

    fn session_entry_count(&self, session_id: &str) -> usize {
        self.by_session
            .get(session_id)
            .map_or(0, |session| session.entry_count)
    }

    pub fn store(&mut self, context_key: &str, input: CacheStoreEntry) -> usize {
        if let Some(existing_epoch) = self
            .by_session
            .get(input.session_id.as_str())
            .and_then(|session| session.contexts.get(context_key))
            .map(|bucket| bucket.epoch)
        {
            match existing_epoch.cmp(&input.session_epoch) {
                std::cmp::Ordering::Greater => {
                    debug!(
                        context_key,
                        incoming_epoch = input.session_epoch,
                        "skipping stale candidate cache store from older session epoch"
                    );
                    return 0;
                }
                std::cmp::Ordering::Less => {
                    self.remove(&input.session_id, context_key);
                }
                std::cmp::Ordering::Equal => {}
            }
        }
        let payload_bytes = estimate_payload_bytes(&input.candidates, &input.filesystem);
        if matches!(input.reuse_scope, ReuseScope::Never) {
            self.remove_prefix(&input.session_id, context_key, &input.source_prefix);
            return payload_bytes;
        }
        let scope_bytes = match &input.reuse_scope {
            ReuseScope::ExactSnapshotOnly {
                external_dir: Some((path, _)),
            } => path.as_os_str().len(),
            _ => 0,
        };
        let retained_bytes = payload_bytes
            .saturating_add(input.source_prefix.len())
            .saturating_add(input.session_id.len())
            .saturating_add(context_key.len())
            .saturating_add(scope_bytes);
        if retained_bytes > self.max_total_bytes {
            debug!(
                context_key,
                retained_bytes,
                max_total_bytes = self.max_total_bytes,
                "skipping candidate cache store: entry exceeds byte budget"
            );
            self.remove_prefix(&input.session_id, context_key, &input.source_prefix);
            return payload_bytes;
        }
        self.remove_prefix(&input.session_id, context_key, &input.source_prefix);

        let session_count = self.session_entry_count(&input.session_id);
        if session_count >= self.max_entries_per_session {
            let to_evict = session_count - self.max_entries_per_session + 1;
            let doomed: Vec<usize> = self
                .lru
                .iter_slots()
                .filter(|(_, e)| e.session_id.as_ref() == input.session_id.as_str())
                .take(to_evict)
                .map(|(slot, _)| slot)
                .collect();
            for slot in doomed {
                self.remove_slot(slot);
            }
        }

        let eviction_limit = self.lru.len();
        for _ in 0..eviction_limit {
            if self.lru.len() < self.max_entries
                && self
                    .total_bytes
                    .checked_add(retained_bytes)
                    .is_some_and(|total| total <= self.max_total_bytes)
            {
                break;
            }
            let Some(oldest) = self.lru.head() else {
                break;
            };
            if let Some(evicted) = self.lru.get(oldest) {
                debug!(
                    evicted_key = evicted.context_key.as_ref(),
                    total_bytes = self.total_bytes,
                    retained_bytes,
                    max_total_bytes = self.max_total_bytes,
                    "evicting oldest candidate cache entry"
                );
            }
            self.remove_slot(oldest);
        }

        let key_arc: Arc<str> = Arc::from(context_key);
        let session_arc: Arc<str> = Arc::from(input.session_id.as_str());
        let prefix_arc: Arc<str> = Arc::from(input.source_prefix.as_str());
        let entry = CandidateCacheEntry {
            context_key: Arc::clone(&key_arc),
            session_id: Arc::clone(&session_arc),
            session_epoch: input.session_epoch,
            source_prefix: Arc::clone(&prefix_arc),
            candidates: input.candidates,
            filesystem: input.filesystem,
            reuse_hash: input.reuse_hash,
            reuse_scope: input.reuse_scope,
            payload_bytes,
            retained_bytes,
        };
        let slot = self.lru.push_back(entry);
        self.total_bytes = self.total_bytes.saturating_add(retained_bytes);
        let session = self.by_session.entry(session_arc).or_default();
        let bucket = session
            .contexts
            .entry(key_arc)
            .or_insert_with(|| ContextBucket {
                epoch: input.session_epoch,
                prefixes: HashMap::new(),
            });
        bucket.prefixes.insert(prefix_arc, slot);
        session.entry_count += 1;
        payload_bytes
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
        let (bucket_epoch, slot) = {
            let bucket = self.by_session.get(session_id)?.contexts.get(context_key)?;
            (bucket.epoch, bucket.prefixes.get(current_prefix).copied())
        };
        match bucket_epoch.cmp(&session_epoch) {
            std::cmp::Ordering::Less => {
                self.remove(session_id, context_key);
                return None;
            }
            std::cmp::Ordering::Greater => return None,
            std::cmp::Ordering::Equal => {}
        }
        let slot = slot?;
        let (reuse_check, hit) = {
            let entry = self.lru.get(slot)?;
            let check = entry
                .reuse_scope
                .check_reuse(&entry.source_prefix, current_prefix);
            let hit = (check == ReuseCheck::Permitted).then(|| CandidateCacheHit {
                candidates: Arc::clone(&entry.candidates),
                filesystem: Arc::clone(&entry.filesystem),
                reuse_hash: entry.reuse_hash,
                payload_bytes: entry.payload_bytes,
            });
            (check, hit)
        };
        match reuse_check {
            ReuseCheck::Permitted => {
                self.lru.touch(slot);
                hit
            }
            ReuseCheck::Denied => None,
            ReuseCheck::StaleEvict => {
                self.remove_slot(slot);
                None
            }
        }
    }

    /// Inspect entries at `context_key` for overshoot rescue (typing past a candidate name).
    /// Enforces session identity, session epoch, and external directory freshness.
    ///
    /// Unlike `lookup`, overshoot rescue intentionally reads an entry under a
    /// strictly longer `current_prefix` than `source_prefix`. Because rescued
    /// candidates were not confirmed by a fresh gather for `current_prefix`,
    /// callers must present them for explicit user selection rather than
    /// auto-applying them.
    pub fn overshoot_rescue(
        &self,
        context_key: &str,
        session_id: &str,
        current_prefix: &str,
        session_epoch: u64,
    ) -> Vec<Candidate> {
        let Some(bucket) = self
            .by_session
            .get(session_id)
            .and_then(|session| session.contexts.get(context_key))
        else {
            return Vec::new();
        };
        if bucket.epoch != session_epoch {
            return Vec::new();
        }
        let mut eligible: Vec<&CandidateCacheEntry> = bucket
            .prefixes
            .values()
            .filter_map(|&slot| self.lru.get(slot))
            .filter(|entry| {
                entry.source_prefix.len() < current_prefix.len()
                    && current_prefix.starts_with(entry.source_prefix.as_ref())
            })
            .collect();
        if eligible.is_empty() {
            return Vec::new();
        }
        eligible.sort_unstable_by_key(|a| std::cmp::Reverse(a.source_prefix.len()));
        let overshoot = OvershootQuery::new(current_prefix, false);
        for entry in eligible {
            if !entry.reuse_scope.is_externally_fresh() {
                continue;
            }
            let rescued = entry.overshoot_rescue_with(&overshoot);
            if !rescued.is_empty() {
                return rescued;
            }
        }
        Vec::new()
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
    popup_key: Arc<str>,
    prefix: String,
    candidates: Arc<[Candidate]>,
    filesystem: Arc<[Candidate]>,
    retained_bytes: usize,
}

#[derive(Debug)]
pub struct ActivePopupCache {
    index: HashMap<Arc<str>, usize>,
    lru: LruSlab<ActivePopupEntry>,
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
            index: HashMap::new(),
            lru: LruSlab::default(),
            max_entries: max_entries.max(1),
            max_total_bytes: DEFAULT_CACHE_MAX_TOTAL_BYTES,
            total_bytes: 0,
        }
    }

    fn remove_slot(&mut self, slot: usize) {
        if let Some(removed) = self.lru.remove(slot) {
            self.index.remove(removed.popup_key.as_ref());
            self.total_bytes = self.total_bytes.saturating_sub(removed.retained_bytes);
        }
    }

    pub fn remove(&mut self, popup_key: &str) {
        if let Some(&slot) = self.index.get(popup_key) {
            self.remove_slot(slot);
        }
    }

    #[cfg(test)]
    pub fn contains_key(&self, popup_key: &str) -> bool {
        self.index.contains_key(popup_key)
    }

    #[cfg(test)]
    pub fn order_keys(&self) -> Vec<&str> {
        self.lru
            .iter_slots()
            .map(|(_, e)| e.popup_key.as_ref())
            .collect()
    }

    pub fn get(&mut self, popup_key: &str) -> Option<ActivePopupHit> {
        let slot = *self.index.get(popup_key)?;
        let hit = {
            let entry = self.lru.get(slot)?;
            ActivePopupHit {
                prefix: entry.prefix.clone(),
                candidates: Arc::clone(&entry.candidates),
                filesystem: Arc::clone(&entry.filesystem),
            }
        };
        self.lru.touch(slot);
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

    pub(crate) fn store_with_payload_bytes(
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
        let eviction_limit = self.lru.len();
        for _ in 0..eviction_limit {
            if self.lru.len() < self.max_entries
                && self
                    .total_bytes
                    .checked_add(retained_bytes)
                    .is_some_and(|total| total <= self.max_total_bytes)
            {
                break;
            }
            let Some(oldest) = self.lru.head() else {
                break;
            };
            if let Some(evicted) = self.lru.get(oldest) {
                debug!(
                    evicted_key = evicted.popup_key.as_ref(),
                    total_bytes = self.total_bytes,
                    retained_bytes,
                    max_total_bytes = self.max_total_bytes,
                    "evicting oldest active popup entry"
                );
            }
            self.remove_slot(oldest);
        }
        let key_arc: Arc<str> = Arc::from(popup_key);
        let entry = ActivePopupEntry {
            popup_key: Arc::clone(&key_arc),
            prefix,
            candidates,
            filesystem,
            retained_bytes,
        };
        let slot = self.lru.push_back(entry);
        self.total_bytes = self.total_bytes.saturating_add(retained_bytes);
        self.index.insert(key_arc, slot);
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
        let rescued = cache.overshoot_rescue("fs1", "sessA", "README.mdx", 1);
        assert_eq!(rescued.len(), 1);
        assert_eq!(rescued[0].text, "README.md");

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
        assert_eq!(cache.order_keys(), ["a2", "a3", "b1"]);
        // Slot pool stays bounded by max_entries due to free-slot reuse.
        assert!(cache.lru.slots.len() <= 4);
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

        assert!(two_cap.lookup("key1", &sess, &prefix, 1).is_some());
        assert_eq!(two_cap.order_keys(), ["key2", "key1"]);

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

        // Middle-node promotion and removal in O(1) LRU slab.
        let mut mid = CandidateCache::new(4, 4, usize::MAX);
        for k in ["m1", "m2", "m3"] {
            store_exact(
                &mut mid,
                k,
                &sess,
                &prefix,
                cands.clone(),
                Arc::default(),
                None,
            );
        }
        assert!(mid.lookup("m2", &sess, &prefix, 1).is_some());
        assert_eq!(mid.order_keys(), ["m1", "m3", "m2"]);
        mid.remove(&sess, "m3");
        assert_eq!(mid.order_keys(), ["m1", "m2"]);
        mid.remove(&sess, "m2");
        assert_eq!(mid.order_keys(), ["m1"]);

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

        two_cap.invalidate_session(&sess);
        assert!(two_cap.is_empty());
        assert_eq!(two_cap.total_bytes, 0);
    }

    #[test]
    fn default_byte_budget_retains_realistic_one_mib_tsv_payload() {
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

        let mut exact = ActivePopupCache {
            index: HashMap::new(),
            lru: LruSlab::default(),
            max_entries: 4,
            max_total_bytes: entry_bytes,
            total_bytes: 0,
        };
        exact.store("pop1", prefix.clone(), cands.clone(), fs_cands.clone());
        assert!(exact.contains_key("pop1"));
        assert_eq!(exact.total_bytes, entry_bytes);

        let mut cache = ActivePopupCache {
            index: HashMap::new(),
            lru: LruSlab::default(),
            max_entries: 4,
            max_total_bytes: entry_bytes * 2,
            total_bytes: 0,
        };
        cache.store("pop1", prefix.clone(), cands.clone(), fs_cands.clone());
        cache.store("pop2", prefix.clone(), cands.clone(), fs_cands.clone());
        assert_eq!(cache.order_keys(), ["pop1", "pop2"]);
        assert_eq!(cache.total_bytes, entry_bytes * 2);

        cache.store("pop1", prefix.clone(), cands.clone(), fs_cands.clone());
        assert_eq!(cache.order_keys(), ["pop2", "pop1"]);
        assert_eq!(cache.total_bytes, entry_bytes * 2);

        assert!(cache.get("pop1").is_some());
        assert_eq!(cache.order_keys(), ["pop2", "pop1"]);
        assert!(cache.get("pop2").is_some());
        assert_eq!(cache.order_keys(), ["pop1", "pop2"]);

        cache.store("pop3", prefix.clone(), cands.clone(), fs_cands.clone());
        assert!(!cache.contains_key("pop1"));
        assert!(cache.contains_key("pop2"));
        assert!(cache.contains_key("pop3"));
        assert_eq!(cache.total_bytes, entry_bytes * 2);

        let mut tiny = ActivePopupCache {
            index: HashMap::new(),
            lru: LruSlab::default(),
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

        let small: Arc<[Candidate]> = Arc::from(vec![cand("s")]);
        let large: Arc<[Candidate]> = Arc::from(vec![cand("l1"), cand("l2"), cand("l3")]);
        let large_bytes = estimate_payload_bytes(&large, &[]) + prefix.capacity() + 4;
        let mut multi = ActivePopupCache {
            index: HashMap::new(),
            lru: LruSlab::default(),
            max_entries: 4,
            max_total_bytes: large_bytes,
            total_bytes: 0,
        };
        multi.store("sm01", prefix.clone(), small.clone(), Arc::default());
        multi.store("sm02", prefix.clone(), small, Arc::default());
        assert_eq!(multi.lru.len(), 2);
        multi.store("big1", prefix.clone(), large, Arc::default());
        assert_eq!(multi.lru.len(), 1);
        assert!(multi.contains_key("big1"));

        let mut cap_popup = ActivePopupCache::new(2);
        cap_popup.store("pop1", prefix.clone(), cands.clone(), fs_cands.clone());
        cap_popup.store("pop2", prefix.clone(), cands.clone(), fs_cands.clone());
        cap_popup.store("pop3", prefix, cands, fs_cands);
        assert_eq!(cap_popup.lru.len(), 2);
        assert!(!cap_popup.contains_key("pop1"));

        let clamped = ActivePopupCache::new(0);
        assert_eq!(clamped.max_entries, 1);
    }

    #[test]
    fn monotonic_epoch_protects_newer_entries_and_accounts_for_external_dir_bytes() {
        let mut cache = CandidateCache::new(8, 4, 1024 * 1024);
        let mk = |epoch: u64, name: &str| CacheStoreEntry {
            session_id: "sess".into(),
            session_epoch: epoch,
            source_prefix: "gi".into(),
            candidates: Arc::from(vec![cand(name)]),
            filesystem: Arc::default(),
            reuse_hash: epoch,
            reuse_scope: ReuseScope::ExactSnapshotOnly { external_dir: None },
        };
        cache.store("ctx", mk(5, "git"));
        // Stale lookup from an older epoch misses without evicting the newer entry.
        assert!(cache.lookup("ctx", "sess", "gi", 4).is_none());
        assert!(cache.contains_key("sess", "ctx"));
        // Stale store from an older epoch does not overwrite the newer entry.
        assert_eq!(cache.store("ctx", mk(4, "stale")), 0);
        let hit = cache
            .lookup("ctx", "sess", "gi", 5)
            .expect("newer entry intact");
        assert_eq!(hit.candidates[0].text, "git");
        // Newer epoch lookup evicts the stale older entry.
        assert!(cache.lookup("ctx", "sess", "gi", 6).is_none());
        assert!(!cache.contains_key("sess", "ctx"));

        // External dir path bytes are counted in retained_bytes.
        let dir = tempfile::tempdir().unwrap();
        let stamp = DirStamp::capture(dir.path()).unwrap();
        let cands: Arc<[Candidate]> = Arc::from(vec![cand("a")]);
        let payload = estimate_payload_bytes(&cands, &[]);
        let base_bytes = payload + "gi".len() + "s".len() + "k".len();
        let mut tight = CandidateCache::new(4, 4, base_bytes);
        tight.store(
            "k",
            CacheStoreEntry {
                session_id: "s".into(),
                session_epoch: 0,
                source_prefix: "gi".into(),
                candidates: cands,
                filesystem: Arc::default(),
                reuse_hash: 1,
                reuse_scope: ReuseScope::ExactSnapshotOnly {
                    external_dir: Some((dir.path().to_path_buf(), stamp)),
                },
            },
        );
        assert!(!tight.contains_key("s", "k"));
    }

    #[test]
    fn overshoot_rescue_includes_filesystem_candidates() {
        let mut cache = CandidateCache::new(8, 4, 1024 * 1024);
        cache.store(
            "ctx-fs",
            CacheStoreEntry {
                session_id: "sess".into(),
                session_epoch: 1,
                source_prefix: "re".into(),
                candidates: Arc::default(),
                filesystem: Arc::from(vec![cand("readme.md")]),
                reuse_hash: 7,
                reuse_scope: ReuseScope::ExactSnapshotOnly { external_dir: None },
            },
        );
        let rescued = cache.overshoot_rescue("ctx-fs", "sess", "readme.mdx", 1);
        assert_eq!(rescued.len(), 1);
        assert_eq!(rescued[0].text, "readme.md");
    }

    #[test]
    fn multiple_prefixes_under_same_context_key_survive_for_backspace_and_overshoot() {
        let mut cache = CandidateCache::new(16, 8, 1024 * 1024);
        let c_empty: Arc<[Candidate]> = Arc::from(vec![cand("status"), cand("stash"), cand("add")]);
        let c_s: Arc<[Candidate]> = Arc::from(vec![cand("status"), cand("stash")]);
        let c_st: Arc<[Candidate]> = Arc::from(vec![cand("status"), cand("stash")]);
        let c_sta: Arc<[Candidate]> = Arc::from(vec![cand("status")]);

        for (prefix, cands) in [
            ("", c_empty.clone()),
            ("s", c_s.clone()),
            ("st", c_st.clone()),
            ("sta", c_sta.clone()),
        ] {
            store_exact(
                &mut cache,
                "git-arg",
                "sess",
                prefix,
                cands,
                Arc::default(),
                None,
            );
        }
        assert_eq!(cache.len(), 4);

        assert!(Arc::ptr_eq(
            &cache.lookup("git-arg", "sess", "st", 1).unwrap().candidates,
            &c_st
        ));
        assert!(Arc::ptr_eq(
            &cache.lookup("git-arg", "sess", "s", 1).unwrap().candidates,
            &c_s
        ));
        assert!(Arc::ptr_eq(
            &cache.lookup("git-arg", "sess", "", 1).unwrap().candidates,
            &c_empty
        ));
        assert!(cache.lookup("git-arg", "sess", "stat", 1).is_none());
        assert!(cache.lookup("git-arg", "sess", "x", 1).is_none());

        let rescued = cache.overshoot_rescue("git-arg", "sess", "statusx", 1);
        assert_eq!(rescued.len(), 1);
        assert_eq!(rescued[0].text, "status");

        cache.store(
            "git-arg",
            CacheStoreEntry {
                session_id: "sess".into(),
                session_epoch: 2,
                source_prefix: "a".into(),
                candidates: Arc::from(vec![cand("add")]),
                filesystem: Arc::default(),
                reuse_hash: 99,
                reuse_scope: ReuseScope::ExactSnapshotOnly { external_dir: None },
            },
        );
        assert_eq!(cache.len(), 1);
        assert!(cache.lookup("git-arg", "sess", "st", 1).is_none());
        assert!(cache.lookup("git-arg", "sess", "a", 2).is_some());
        assert_eq!(
            cache.store(
                "git-arg",
                CacheStoreEntry {
                    session_id: "sess".into(),
                    session_epoch: 1,
                    source_prefix: "s".into(),
                    candidates: c_s,
                    filesystem: Arc::default(),
                    reuse_hash: 1,
                    reuse_scope: ReuseScope::ExactSnapshotOnly { external_dir: None },
                },
            ),
            0
        );
        assert_eq!(cache.len(), 1);

        store_exact(
            &mut cache,
            "other-arg",
            "sess",
            "x",
            Arc::from(vec![cand("x")]),
            Arc::default(),
            None,
        );
        cache.remove("sess", "git-arg");
        assert!(!cache.contains_key("sess", "git-arg"));
        assert!(cache.contains_key("sess", "other-arg"));
        assert_eq!(cache.session_entry_count("sess"), 1);

        store_exact(
            &mut cache,
            "ep-ctx",
            "sess",
            "s",
            Arc::from(vec![cand("status")]),
            Arc::default(),
            None,
        );
        store_exact(
            &mut cache,
            "ep-ctx",
            "sess",
            "st",
            Arc::from(vec![cand("status")]),
            Arc::default(),
            None,
        );
        assert_eq!(cache.session_entry_count("sess"), 3);
        assert!(cache.lookup("ep-ctx", "sess", "unseen", 2).is_none());
        assert!(!cache.contains_key("sess", "ep-ctx"));
        assert_eq!(cache.session_entry_count("sess"), 1);
    }
}

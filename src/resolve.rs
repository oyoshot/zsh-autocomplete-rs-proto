//! Engine-led completion orchestration with typed dialogue state (`PendingGather`).

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::app::{App, CompletionSet};
use crate::cache::{CacheStoreEntry, CandidateCache, LruSlab, ReuseScope};
use crate::candidate::{Candidate, CandidateExtras};
use crate::config::{Config, Theme};
use crate::domain::{
    CommandPosition, ContextSupport, InsertionPayload, LexicalFacts, PayloadSpelling, QuoteState,
    TokenTopology,
};
pub use crate::domain::{DialogueAction, EncodedSpan, EngineInstruction, FallbackSymbol};
use crate::filesystem::{
    CollectionError, DirectoryListing, DirectoryListingCache, FilesystemOptions, FilesystemQuery,
};
use crate::fuzzy::FuzzyMatcher;
use crate::handoff::{Fnv1aHasher, compute_reuse_token_with_hash};
use crate::protocol::{Snapshot, encode_length_prefixed_key};
use crate::ui;
use crate::worker::CancelToken;

pub const MAX_DIALOGUE_SESSIONS: usize = 128;
pub const PENDING_GATHER_TTL: Duration = Duration::from_secs(5);
const TYPO_RESCUE_MIN_CHARS: usize = 3;

/// Request facts for Stage 1 (`Ask`).
#[derive(Debug, Clone)]
pub struct AskInput {
    pub session_id: String,
    pub seq: u64,
    pub session_epoch: u64,
    pub action: DialogueAction,
    pub snapshot: Snapshot,
    pub lexical: LexicalFacts,
    pub fs_options: FilesystemOptions,
    pub cursor_row: u16,
    pub cursor_col: u16,
    pub term_cols: u16,
    pub term_rows: u16,
    pub accept_single: bool,
}

/// Payload for Stage 2 (`Supply`) after the adapter finishes native completion.
#[derive(Debug, Clone)]
pub struct SupplyInput {
    pub session_id: String,
    pub seq: u64,
    pub post_snapshot: Snapshot,
    pub native_candidates: Vec<Candidate>,
    pub fallback_symbols: Vec<FallbackSymbol>,
}

/// Validated Stage 2 supply that passed session, sequence, TTL, and Rule 8.2
/// (`pre_snapshot == post_snapshot`) checks and transitioned its session from
/// `Pending` to `Resolving`.
#[derive(Debug)]
pub struct PreparedSupply {
    pub pending: PendingGather,
    pub native_candidates: Vec<Candidate>,
    pub fallback_symbols: Vec<FallbackSymbol>,
    pub fs_query: Option<FilesystemQuery>,
}

impl PreparedSupply {
    pub fn session_id(&self) -> &str {
        &self.pending.ask.session_id
    }

    pub fn seq(&self) -> u64 {
        self.pending.ask.seq
    }

    /// Return the single absolute directory that can be enumerated off-thread
    /// before `finish_supply`, together with this request's `CancelToken`.
    pub fn offload_dir_target(&self) -> Option<(PathBuf, Arc<CancelToken>)> {
        let dir = self.fs_query.as_ref()?.single_target_directory()?;
        Some((dir, Arc::clone(&self.pending.cancel_token)))
    }
}

/// Result of Stage 2 pre-validation (`prepare_supply`).
#[derive(Debug)]
pub enum SupplyPrep {
    /// Terminal decision already reached (stale, duplicate, cancelled, expired, or drifted).
    Immediate(EngineInstruction),
    /// Validated supply ready for candidate resolution (optionally after worker I/O).
    Ready(Box<PreparedSupply>),
}

/// Typed dialogue state retained by the Engine between `Ask -> Gather` and `Supply`.
#[derive(Debug)]
pub struct PendingGather {
    pub ask: AskInput,
    pub cache_key: Option<String>,
    pub fallback_cmd_prefix: Option<String>,
    pub created_at: Instant,
    pub cancel_token: Arc<CancelToken>,
}

impl PendingGather {
    pub fn is_expired(&self, now: Instant) -> bool {
        now.saturating_duration_since(self.created_at) >= PENDING_GATHER_TTL
    }
}

#[derive(Debug)]
enum SessionFlight {
    Pending(Box<PendingGather>),
    Resolving {
        seq: u64,
        cancel_token: Arc<CancelToken>,
    },
}

impl SessionFlight {
    fn seq(&self) -> u64 {
        match self {
            Self::Pending(p) => p.ask.seq,
            Self::Resolving { seq, .. } => *seq,
        }
    }

    fn cancel(&self) {
        match self {
            Self::Pending(p) => p.cancel_token.cancel(),
            Self::Resolving { cancel_token, .. } => cancel_token.cancel(),
        }
    }

    #[cfg(test)]
    fn cancel_token(&self) -> &Arc<CancelToken> {
        match self {
            Self::Pending(p) => &p.cancel_token,
            Self::Resolving { cancel_token, .. } => cancel_token,
        }
    }
}

#[derive(Debug)]
struct DialogueSession {
    session_id: Arc<str>,
    latest_seq: Option<u64>,
    cancelled_seq: Option<u64>,
    session_epoch: Option<u64>,
    flight: Option<SessionFlight>,
}

impl DialogueSession {
    fn new(session_id: Arc<str>, session_epoch: Option<u64>) -> Self {
        Self {
            session_id,
            latest_seq: None,
            cancelled_seq: None,
            session_epoch,
            flight: None,
        }
    }

    fn pending(&self) -> Option<&PendingGather> {
        match self.flight.as_ref() {
            Some(SessionFlight::Pending(p)) => Some(p),
            _ => None,
        }
    }
}

/// Bounded per-session dialogue state registry with O(1) LRU tracking.
#[derive(Debug)]
pub struct DialogueManager {
    index: HashMap<Arc<str>, usize>,
    lru: LruSlab<DialogueSession>,
    max_sessions: usize,
    pending_count: usize,
}

impl Default for DialogueManager {
    fn default() -> Self {
        Self::new(MAX_DIALOGUE_SESSIONS)
    }
}

impl DialogueManager {
    pub fn new(max_sessions: usize) -> Self {
        Self {
            index: HashMap::new(),
            lru: LruSlab::default(),
            max_sessions: max_sessions.max(1),
            pending_count: 0,
        }
    }

    fn get_session(&self, session_id: &str) -> Option<&DialogueSession> {
        let &slot = self.index.get(session_id)?;
        self.lru.get(slot)
    }

    fn clear_flight_at(&mut self, slot: usize) -> Option<SessionFlight> {
        let prev = self.lru.get_mut(slot)?.flight.take();
        if matches!(prev, Some(SessionFlight::Pending(_))) {
            self.pending_count -= 1;
        }
        prev
    }

    fn cancel_flight_at(&mut self, slot: usize) {
        if let Some(flight) = self.clear_flight_at(slot) {
            flight.cancel();
        }
    }

    fn set_flight_at(&mut self, slot: usize, flight: SessionFlight) {
        self.cancel_flight_at(slot);
        let is_pending = matches!(flight, SessionFlight::Pending(_));
        if let Some(session) = self.lru.get_mut(slot) {
            session.flight = Some(flight);
            if is_pending {
                self.pending_count += 1;
            }
        }
    }

    fn clear_resolving(&mut self, session_id: &str, seq: u64) {
        let Some(&slot) = self.index.get(session_id) else {
            return;
        };
        if let Some(session) = self.lru.get_mut(slot)
            && matches!(session.flight, Some(SessionFlight::Resolving { seq: s, .. }) if s == seq)
        {
            session.flight = None;
        }
    }

    #[cfg(test)]
    pub fn session_count(&self) -> usize {
        self.lru.len()
    }

    #[cfg(test)]
    pub fn pending_count(&self) -> usize {
        self.pending_count
    }

    #[cfg(test)]
    pub fn has_pending(&self, session_id: &str) -> bool {
        self.get_session(session_id)
            .is_some_and(|s| s.pending().is_some())
    }

    #[cfg(test)]
    pub fn active_cancel_token(&self, session_id: &str) -> Option<Arc<CancelToken>> {
        self.get_session(session_id)
            .and_then(|s| s.flight.as_ref())
            .map(|f| Arc::clone(f.cancel_token()))
    }

    #[cfg(test)]
    fn order_session_ids(&self) -> Vec<&str> {
        self.lru
            .iter_slots()
            .map(|(_, s)| s.session_id.as_ref())
            .collect()
    }

    pub fn pending_lexical(&self, session_id: &str, seq: u64) -> Option<LexicalFacts> {
        self.get_session(session_id)
            .and_then(DialogueSession::pending)
            .filter(|p| p.ask.seq == seq)
            .map(|p| p.ask.lexical.clone())
    }

    pub fn is_seq_current(&self, session_id: &str, seq: u64) -> bool {
        self.get_session(session_id).is_some_and(|s| {
            s.latest_seq == Some(seq) && !s.cancelled_seq.is_some_and(|c| seq <= c)
        })
    }

    pub fn nearest_pending_expiry(&self) -> Option<Instant> {
        if self.pending_count == 0 {
            return None;
        }
        self.lru
            .iter_slots()
            .filter_map(|(_, s)| s.pending().map(|p| p.created_at + PENDING_GATHER_TTL))
            .min()
    }

    fn evict_slot(&mut self, slot: usize, cache: &mut CandidateCache) -> Option<String> {
        let mut session = self.lru.remove(slot)?;
        if let Some(flight) = session.flight.take() {
            if matches!(flight, SessionFlight::Pending(_)) {
                self.pending_count -= 1;
            }
            flight.cancel();
        }
        self.index.remove(session.session_id.as_ref());
        cache.invalidate_session(session.session_id.as_ref());
        Some(session.session_id.to_string())
    }

    /// Ensure `session_id` exists, returning its slot and any LRU-evicted
    /// session ID so the daemon can cancel its offloaded worker jobs too.
    fn ensure_session(
        &mut self,
        session_id: &str,
        session_epoch: Option<u64>,
        cache: &mut CandidateCache,
    ) -> (usize, Option<String>) {
        if let Some(&slot) = self.index.get(session_id) {
            self.lru.touch(slot);
            return (slot, None);
        }

        let evicted = if self.lru.len() >= self.max_sessions {
            self.lru
                .head()
                .and_then(|oldest| self.evict_slot(oldest, cache))
        } else {
            None
        };

        let sid_arc: Arc<str> = Arc::from(session_id);
        let slot = self
            .lru
            .push_back(DialogueSession::new(Arc::clone(&sid_arc), session_epoch));
        self.index.insert(sid_arc, slot);
        (slot, evicted)
    }

    /// Reap any `PendingGather` whose TTL has elapsed.
    pub fn reap_expired(&mut self, now: Instant) -> usize {
        if self.pending_count == 0 {
            return 0;
        }
        let mut reaped = 0usize;
        for session in self.lru.values_mut() {
            if session.pending().is_some_and(|p| p.is_expired(now))
                && let Some(flight) = session.flight.take()
            {
                flight.cancel();
                self.pending_count -= 1;
                reaped += 1;
            }
        }
        reaped
    }

    /// Record cancellation high-water mark up to `seq` (even for unseen
    /// sessions) and cancel any pending or resolving flight up to `seq`.
    pub fn cancel_request(
        &mut self,
        session_id: &str,
        seq: u64,
        cache: &mut CandidateCache,
    ) -> Option<String> {
        if session_id.is_empty() {
            return None;
        }
        let (slot, evicted) = self.ensure_session(session_id, None, cache);
        let should_cancel = {
            let Some(session) = self.lru.get_mut(slot) else {
                return evicted;
            };
            session.cancelled_seq = Some(session.cancelled_seq.map_or(seq, |c| c.max(seq)));
            session.flight.as_ref().is_some_and(|f| f.seq() <= seq)
        };
        if should_cancel {
            self.cancel_flight_at(slot);
        }
        evicted
    }

    /// Release all dialogue state, cancel active tokens, and evict cached
    /// candidate sets owned by `session_id`.
    pub fn close_session(&mut self, session_id: &str, cache: &mut CandidateCache) {
        if session_id.is_empty() {
            return;
        }
        if let Some(&slot) = self.index.get(session_id) {
            self.evict_slot(slot, cache);
        } else {
            cache.invalidate_session(session_id);
        }
    }
}

fn meets_typo_rescue_len(prefix: &str) -> bool {
    prefix.chars().nth(TYPO_RESCUE_MIN_CHARS - 1).is_some()
}

/// For command words of at least 3 chars, request the 1-char prefix so the
/// engine can apply typo rescue when exact prefix matches are empty.
pub fn compute_fallback_cmd_prefix(lexical: &LexicalFacts) -> Option<String> {
    if lexical.context_support != ContextSupport::Verified
        || lexical.quote_state != QuoteState::Unquoted
        || lexical.command_position != CommandPosition::CommandWord
        || lexical.token_topology != TokenTopology::BareWord
        || lexical.prefix_to_cursor.is_empty()
    {
        return None;
    }
    if meets_typo_rescue_len(&lexical.prefix_to_cursor) {
        lexical
            .prefix_to_cursor
            .chars()
            .next()
            .map(|c| c.to_string())
    } else {
        Some(lexical.prefix_to_cursor.clone())
    }
}

/// Shared mutable Engine state accessed by `handle_ask`, `prepare_supply`, and `finish_supply`.
pub struct EngineContext<'a> {
    pub config: &'a Config,
    pub theme: &'a Theme,
    pub fuzzy: &'a mut FuzzyMatcher,
    pub cache: &'a mut CandidateCache,
    pub directory_cache: &'a mut DirectoryListingCache,
    pub dialogues: &'a mut DialogueManager,
}

fn no_popup_instruction(action: DialogueAction) -> EngineInstruction {
    match action {
        DialogueAction::Popup => EngineInstruction::Clear,
        DialogueAction::Tab => EngineInstruction::UseNative,
    }
}

fn cache_key_for_ask(
    snapshot: &Snapshot,
    lexical: &LexicalFacts,
    fs_options: FilesystemOptions,
) -> Option<String> {
    if lexical.buffer.len() > Snapshot::MAX_KEYED_FIELD_BYTES {
        return None;
    }
    let buf = lexical.buffer.as_bytes();
    let before_word = buf.get(..lexical.word_span.start)?;
    let after_cursor_in_word = buf.get(lexical.cursor_byte..lexical.word_span.end)?;
    let after_word = buf.get(lexical.word_span.end..)?;
    let cmd_ctx = lexical.command_context.as_deref().unwrap_or("").as_bytes();
    let flags = [
        u8::from(fs_options.ignore_case),
        u8::from(fs_options.ignore_parent_case),
        u8::from(fs_options.include_hidden),
        u8::from(fs_options.absolute_insertion),
        u8::from(lexical.command_context.is_some()),
    ];
    encode_length_prefixed_key(&[
        &snapshot.shell,
        &snapshot.session,
        &snapshot.cwd,
        before_word,
        after_cursor_in_word,
        after_word,
        &snapshot.home,
        &snapshot.options,
        lexical.command_position.as_wire_str().as_bytes(),
        cmd_ctx,
        lexical.quote_state.as_wire_str().as_bytes(),
        lexical.token_topology.as_wire_str().as_bytes(),
        lexical.context_support.as_wire_str().as_bytes(),
        &flags,
    ])
}

/// Stage 1: Handle `Ask`, returning the instruction and any LRU-evicted session ID.
pub fn handle_ask(
    ctx: &mut EngineContext<'_>,
    input: AskInput,
    now: Instant,
) -> (EngineInstruction, Option<String>) {
    ctx.dialogues.reap_expired(now);

    if input.session_id.is_empty() {
        return (EngineInstruction::Nothing, None);
    }

    if let Some(existing) = ctx.dialogues.get_session(&input.session_id) {
        match existing.session_epoch {
            Some(cur_epoch) => match input.session_epoch.cmp(&cur_epoch) {
                std::cmp::Ordering::Less => return (EngineInstruction::Nothing, None),
                std::cmp::Ordering::Equal => {
                    if existing
                        .latest_seq
                        .is_some_and(|latest| input.seq <= latest)
                        || existing
                            .cancelled_seq
                            .is_some_and(|cancelled| input.seq <= cancelled)
                    {
                        return (EngineInstruction::Nothing, None);
                    }
                }
                std::cmp::Ordering::Greater => {
                    // Strictly newer epoch (e.g. shell option change or reload):
                    // accept and invalidate prior epoch state below.
                }
            },
            None => {
                if existing
                    .cancelled_seq
                    .is_some_and(|cancelled| input.seq <= cancelled)
                {
                    return (EngineInstruction::Nothing, None);
                }
            }
        }
    }

    let (slot, evicted) =
        ctx.dialogues
            .ensure_session(&input.session_id, Some(input.session_epoch), ctx.cache);
    ctx.dialogues.cancel_flight_at(slot);
    let epoch_advanced = {
        let session = ctx.dialogues.lru.get_mut(slot).expect("session inserted");
        let epoch_advanced = session
            .session_epoch
            .is_some_and(|cur| input.session_epoch > cur);
        session.session_epoch = Some(input.session_epoch);
        if epoch_advanced {
            session.cancelled_seq = None;
        }
        session.latest_seq = Some(input.seq);
        epoch_advanced
    };
    if epoch_advanced {
        ctx.cache.invalidate_session(&input.session_id);
    }

    if input.lexical.context_support == ContextSupport::NativeOnly
        || input.lexical.is_blank_before_cursor()
    {
        return (no_popup_instruction(input.action), evicted);
    }

    let cache_key = cache_key_for_ask(&input.snapshot, &input.lexical, input.fs_options);
    if let Some(entry) = cache_key.as_deref().and_then(|key| {
        ctx.cache.lookup(
            key,
            &input.session_id,
            &input.lexical.prefix_to_cursor,
            input.session_epoch,
        )
    }) {
        let instr = finalize_candidates(
            ctx,
            &input,
            entry.filesystem,
            entry.candidates,
            entry.reuse_hash,
            input.accept_single,
        );
        return (instr, evicted);
    }

    let seq = input.seq;
    let fallback_cmd_prefix = compute_fallback_cmd_prefix(&input.lexical);
    let pending = PendingGather {
        ask: input,
        cache_key,
        fallback_cmd_prefix: fallback_cmd_prefix.clone(),
        created_at: now,
        cancel_token: CancelToken::new(),
    };
    ctx.dialogues
        .set_flight_at(slot, SessionFlight::Pending(Box::new(pending)));
    (
        EngineInstruction::Gather {
            seq,
            fallback_cmd_prefix,
        },
        evicted,
    )
}

/// Stage 2a: Validate session, sequence, TTL, and Rule 8.2 before any
/// filesystem I/O or worker offload, transitioning `Pending` to `Resolving`.
pub fn prepare_supply(ctx: &mut EngineContext<'_>, input: SupplyInput, now: Instant) -> SupplyPrep {
    ctx.dialogues.reap_expired(now);

    if input.session_id.is_empty() {
        return SupplyPrep::Immediate(EngineInstruction::Clear);
    }

    let Some(&slot) = ctx.dialogues.index.get(input.session_id.as_str()) else {
        return SupplyPrep::Immediate(EngineInstruction::Clear);
    };
    let matches_pending = ctx
        .dialogues
        .lru
        .get(slot)
        .and_then(DialogueSession::pending)
        .is_some_and(|active| active.ask.seq == input.seq);
    if !matches_pending {
        return SupplyPrep::Immediate(EngineInstruction::Nothing);
    }
    let Some(SessionFlight::Pending(pending)) = ctx.dialogues.clear_flight_at(slot) else {
        return SupplyPrep::Immediate(EngineInstruction::Nothing);
    };
    let pending = *pending;

    if pending.ask.snapshot != input.post_snapshot {
        return SupplyPrep::Immediate(EngineInstruction::Clear);
    }

    ctx.dialogues.set_flight_at(
        slot,
        SessionFlight::Resolving {
            seq: pending.ask.seq,
            cancel_token: Arc::clone(&pending.cancel_token),
        },
    );

    let mut native_candidates = input.native_candidates;
    Candidate::dedup_in_place(&mut native_candidates);

    let fallback_symbols = if pending.fallback_cmd_prefix.is_some() {
        input.fallback_symbols
    } else {
        Vec::new()
    };

    let fs_query = if native_candidates.is_empty() {
        std::str::from_utf8(&pending.ask.snapshot.cwd)
            .ok()
            .and_then(|cwd| {
                FilesystemQuery::from_lexical(
                    &pending.ask.lexical,
                    Path::new(cwd),
                    pending.ask.fs_options,
                )
            })
    } else {
        None
    };

    SupplyPrep::Ready(Box::new(PreparedSupply {
        pending,
        native_candidates,
        fallback_symbols,
        fs_query,
    }))
}

/// Stage 2b: Complete a validated supply, consuming an optional precomputed
/// worker directory listing so the daemon event loop never re-reads on error
/// or cache rejection.
pub fn finish_supply(
    ctx: &mut EngineContext<'_>,
    prepared: PreparedSupply,
    precomputed_listing: Option<(PathBuf, Result<Option<DirectoryListing>, CollectionError>)>,
) -> EngineInstruction {
    let PreparedSupply {
        pending,
        mut native_candidates,
        fallback_symbols,
        fs_query,
    } = prepared;

    ctx.dialogues
        .clear_resolving(&pending.ask.session_id, pending.ask.seq);

    if pending.cancel_token.is_cancelled() {
        return EngineInstruction::Nothing;
    }

    let is_cancelled = || pending.cancel_token.is_cancelled();

    let mut file_candidates: Vec<Candidate> = Vec::new();
    let mut reuse_scope = ReuseScope::ExactSnapshotOnly { external_dir: None };

    if native_candidates.is_empty()
        && let Some(query) = fs_query
    {
        match query.collect_cached_with_precomputed(
            ctx.directory_cache,
            precomputed_listing,
            &is_cancelled,
        ) {
            Ok(collection) => {
                file_candidates = collection.candidates;
                reuse_scope = match collection.listed_directory {
                    Some((dir, Some(stamp))) => ReuseScope::ExactSnapshotOnly {
                        external_dir: Some((dir, stamp)),
                    },
                    _ => ReuseScope::Never,
                };
            }
            Err(CollectionError::Cancelled) => {
                return EngineInstruction::Nothing;
            }
            Err(_) => {
                if let Some(ref key) = pending.cache_key {
                    ctx.cache.remove(&pending.ask.session_id, key);
                }
                return no_popup_instruction(pending.ask.action);
            }
        }
    }

    if native_candidates.is_empty() && !fallback_symbols.is_empty() {
        let prefix = pending.ask.lexical.prefix_to_cursor.as_str();
        let make_symbol_candidate = |name: String, description: String, kind: String| Candidate {
            text: name,
            description,
            kind,
            extras: Some(Box::new(CandidateExtras {
                spelling: Some(PayloadSpelling::Unquoted),
                ..Default::default()
            })),
            ..Candidate::default()
        };
        if fallback_symbols.iter().any(|s| s.name.starts_with(prefix)) {
            native_candidates = fallback_symbols
                .into_iter()
                .filter(|s| s.name.starts_with(prefix))
                .map(|s| {
                    let desc = s.kind.clone();
                    make_symbol_candidate(s.name, desc, s.kind)
                })
                .collect();
        } else if meets_typo_rescue_len(prefix) {
            native_candidates = fallback_symbols
                .into_iter()
                .map(|s| {
                    let rescue_kind = format!("{}_rescue", s.kind);
                    make_symbol_candidate(s.name, s.kind, rescue_kind)
                })
                .collect();
        }
        Candidate::dedup_in_place(&mut native_candidates);
    }

    let mut rescued_from_cache = false;
    if native_candidates.is_empty()
        && file_candidates.is_empty()
        && let Some(ref key) = pending.cache_key
    {
        let rescued = ctx.cache.overshoot_rescue(
            key,
            &pending.ask.session_id,
            &pending.ask.lexical.prefix_to_cursor,
            pending.ask.session_epoch,
        );
        if !rescued.is_empty() {
            native_candidates = rescued;
            rescued_from_cache = true;
        }
    }

    let reuse_hash = compute_candidates_hash(&native_candidates, &file_candidates);
    let arc_native: Arc<[Candidate]> = Arc::from(native_candidates);
    let arc_files: Arc<[Candidate]> = Arc::from(file_candidates);

    if !rescued_from_cache
        && (!arc_native.is_empty() || !arc_files.is_empty())
        && let Some(ref key) = pending.cache_key
    {
        ctx.cache.store(
            key,
            CacheStoreEntry {
                session_id: pending.ask.session_id.clone(),
                session_epoch: pending.ask.session_epoch,
                source_prefix: pending.ask.lexical.prefix_to_cursor.clone(),
                candidates: Arc::clone(&arc_native),
                filesystem: Arc::clone(&arc_files),
                reuse_hash,
                reuse_scope,
            },
        );
    }

    finalize_candidates(
        ctx,
        &pending.ask,
        arc_files,
        arc_native,
        reuse_hash,
        pending.ask.accept_single && !rescued_from_cache,
    )
}

#[cfg(test)]
pub fn handle_supply(
    ctx: &mut EngineContext<'_>,
    input: SupplyInput,
    now: Instant,
) -> EngineInstruction {
    match prepare_supply(ctx, input, now) {
        SupplyPrep::Immediate(instr) => instr,
        SupplyPrep::Ready(prepared) => finish_supply(ctx, *prepared, None),
    }
}

fn write_framed_bytes(hasher: &mut Fnv1aHasher, bytes: &[u8]) {
    hasher.write(&bytes.len().to_le_bytes());
    hasher.write(bytes);
}

fn write_optional_str(hasher: &mut Fnv1aHasher, value: Option<&str>) {
    match value {
        Some(s) => {
            hasher.write(&[1]);
            write_framed_bytes(hasher, s.as_bytes());
        }
        None => hasher.write(&[0]),
    }
}

fn hash_candidate_slice(hasher: &mut Fnv1aHasher, candidates: &[Candidate]) {
    hasher.write(&candidates.len().to_le_bytes());
    for c in candidates {
        write_framed_bytes(hasher, c.text.as_bytes());
        write_framed_bytes(hasher, c.kind.as_bytes());
        write_framed_bytes(hasher, c.description.as_bytes());
        write_optional_str(hasher, c.insert_text.as_deref());
        match c.cursor_offset {
            Some(off) => {
                hasher.write(&[1]);
                hasher.write(&off.to_le_bytes());
            }
            None => hasher.write(&[0]),
        }
        hasher.write(&c.source_group.index.to_le_bytes());
        hasher.write(&[
            u8::from(c.source_group.keep_order),
            u8::from(c.source_group.numeric),
            u8::from(c.source_group.reverse),
        ]);
        let (replace_span, spelling, explicit_suffix) =
            c.extras
                .as_deref()
                .map_or((None, PayloadSpelling::PreQuoted, None), |e| {
                    (
                        e.replace_span,
                        e.spelling.unwrap_or(PayloadSpelling::PreQuoted),
                        e.explicit_suffix.as_deref(),
                    )
                });
        match replace_span {
            Some(span) => {
                hasher.write(&[1]);
                hasher.write(&span.start.to_le_bytes());
                hasher.write(&span.end.to_le_bytes());
            }
            None => hasher.write(&[0]),
        }
        write_framed_bytes(hasher, spelling.as_wire_str().as_bytes());
        write_optional_str(hasher, explicit_suffix);
    }
}

fn compute_candidates_hash(native: &[Candidate], files: &[Candidate]) -> u64 {
    let mut hasher = Fnv1aHasher::default();
    hash_candidate_slice(&mut hasher, native);
    hash_candidate_slice(&mut hasher, files);
    hasher.finish()
}

pub(crate) fn render_popup_frame(
    app: &mut App,
    theme: &Theme,
    candidates_hash: u64,
) -> io::Result<(Vec<u8>, String)> {
    let (mut scroll_bytes, _) = ui::render::scroll_for_popup(app);
    let cursor_row_final = app.cursor_row;
    let filtered_count = app.filtered_indices().len();
    let selected_original_idx = app.selected_original_idx();
    let (mut tty_bytes, popup) = ui::render::render_popup_to_bytes(app, theme)?;
    let reuse_token = compute_reuse_token_with_hash(&app.prefix, candidates_hash, app, &popup);
    if !scroll_bytes.is_empty() {
        scroll_bytes.extend_from_slice(&tty_bytes);
        tty_bytes = scroll_bytes;
    }
    let metadata = popup.format_metadata(
        cursor_row_final,
        reuse_token,
        filtered_count,
        selected_original_idx,
        None,
    );
    Ok((tty_bytes, metadata))
}

fn ends_chainable(s: &str) -> bool {
    s.ends_with(|c| c == ' ' || std::path::is_separator(c))
}

fn finalize_candidates(
    ctx: &mut EngineContext<'_>,
    ask: &AskInput,
    file_candidates: Arc<[Candidate]>,
    native_candidates: Arc<[Candidate]>,
    candidates_hash: u64,
    allow_accept_single: bool,
) -> EngineInstruction {
    let command_position = ask.lexical.command_position.is_command_word();
    let set = CompletionSet::from_shared(
        ctx.config,
        file_candidates,
        native_candidates,
        command_position,
        ask.lexical.command_context.as_deref(),
    );
    if set.is_empty() {
        return no_popup_instruction(ask.action);
    }

    let taken_fuzzy = std::mem::take(ctx.fuzzy);
    let mut app = set.into_app(
        ask.lexical.prefix_to_cursor.clone(),
        ask.cursor_row,
        ask.cursor_col,
        ask.term_cols,
        ask.term_rows,
        taken_fuzzy,
    );

    if app.filtered_indices().is_empty() {
        *ctx.fuzzy = app.take_fuzzy();
        return no_popup_instruction(ask.action);
    }

    if ask.action == DialogueAction::Tab
        && allow_accept_single
        && !app.match_mode().is_overshoot()
        && app.filtered_indices().len() == 1
    {
        app.select_first();
        if let Some(candidate) = app.selected_candidate() {
            let byte_span = match candidate.replace_span() {
                Some(s) => s.validate_in(&ask.lexical.buffer).ok().map(|()| s),
                None => Some(ask.lexical.word_span),
            };
            if let Some(byte_span) = byte_span
                && let Ok(span) = ask
                    .lexical
                    .offset_encoding
                    .encode_span(&ask.lexical.buffer, byte_span)
                && let Some(payload) = candidate.resolve_insertion_payload(
                    &ctx.config.suffixes,
                    command_position,
                    false,
                )
            {
                let chain = match &payload {
                    InsertionPayload::UnquotedLiteral { text, suffix } => {
                        ends_chainable(suffix)
                            || (candidate.base_kind() == "directory"
                                && suffix.is_empty()
                                && text.ends_with(std::path::is_separator))
                    }
                    InsertionPayload::PreQuotedNative { text }
                    | InsertionPayload::LiteralWithCursor { text, .. } => ends_chainable(text),
                };
                *ctx.fuzzy = app.take_fuzzy();
                return EngineInstruction::Edit {
                    span,
                    payload,
                    chain,
                    execute: false,
                };
            }
        }
    }

    if !app.popup_fits() {
        *ctx.fuzzy = app.take_fuzzy();
        return no_popup_instruction(ask.action);
    }

    let rendered = render_popup_frame(&mut app, ctx.theme, candidates_hash);
    *ctx.fuzzy = app.take_fuzzy();
    match rendered {
        Ok((tty_bytes, metadata)) => EngineInstruction::Draw {
            tty_bytes,
            metadata,
        },
        Err(_) => no_popup_instruction(ask.action),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::candidate::SourceGroup;
    use crate::domain::{EditSpan, OffsetEncoding};

    fn sample_snapshot(session: &str, cwd: &str, before: &str) -> Snapshot {
        Snapshot::from_fields(
            ["zsh", session, cwd, "/home/u", "on:on:off", before, ""]
                .map(|s| s.as_bytes().to_vec()),
        )
    }

    fn sample_ask(
        session_id: &str,
        seq: u64,
        cwd: &str,
        buffer: &str,
        word_span: (usize, usize),
        cmd_pos: CommandPosition,
        action: DialogueAction,
    ) -> AskInput {
        let (word_start, word_end) = word_span;
        let lexical = LexicalFacts::from_encoded(
            buffer.to_string(),
            word_end,
            OffsetEncoding::Utf8Bytes,
            word_start,
            word_end,
            cmd_pos,
            (cmd_pos == CommandPosition::Argument)
                .then(|| buffer.split_whitespace().next().unwrap_or("").to_string()),
            QuoteState::Unquoted,
            TokenTopology::BareWord,
            ContextSupport::Verified,
        )
        .unwrap();
        AskInput {
            session_id: session_id.to_string(),
            seq,
            session_epoch: 1,
            action,
            snapshot: sample_snapshot(session_id, cwd, &buffer[..word_end]),
            lexical,
            fs_options: FilesystemOptions::default(),
            cursor_row: 5,
            cursor_col: 10,
            term_cols: 80,
            term_rows: 24,
            accept_single: true,
        }
    }

    struct Harness {
        config: Config,
        theme: Theme,
        fuzzy: FuzzyMatcher,
        cache: CandidateCache,
        dir_cache: DirectoryListingCache,
        dialogues: DialogueManager,
    }

    impl Harness {
        fn new() -> Self {
            let config = Config::default();
            let theme = config.theme();
            Self {
                config,
                theme,
                fuzzy: FuzzyMatcher::new(),
                cache: CandidateCache::default(),
                dir_cache: DirectoryListingCache::default(),
                dialogues: DialogueManager::default(),
            }
        }

        fn ctx(&mut self) -> EngineContext<'_> {
            EngineContext {
                config: &self.config,
                theme: &self.theme,
                fuzzy: &mut self.fuzzy,
                cache: &mut self.cache,
                directory_cache: &mut self.dir_cache,
                dialogues: &mut self.dialogues,
            }
        }
    }

    #[test]
    fn pending_gather_handles_missing_duplicate_stale_out_of_order_and_superseding_asks() {
        let mut h = Harness::new();
        let now = Instant::now();

        let ask1 = sample_ask(
            "s1",
            1,
            "/tmp",
            "git st",
            (4, 6),
            CommandPosition::Argument,
            DialogueAction::Popup,
        );
        let snap1 = ask1.snapshot.clone();
        let (r1, _) = handle_ask(&mut h.ctx(), ask1, now);
        assert_eq!(
            r1,
            EngineInstruction::Gather {
                seq: 1,
                fallback_cmd_prefix: None
            }
        );
        let tok1 = h.dialogues.active_cancel_token("s1").unwrap();

        let ask2 = sample_ask(
            "s1",
            2,
            "/tmp",
            "git sta",
            (4, 7),
            CommandPosition::Argument,
            DialogueAction::Popup,
        );
        let snap2 = ask2.snapshot.clone();
        let (r2, _) = handle_ask(&mut h.ctx(), ask2, now + Duration::from_millis(5));
        assert!(tok1.is_cancelled());
        assert_eq!(
            r2,
            EngineInstruction::Gather {
                seq: 2,
                fallback_cmd_prefix: None
            }
        );

        let stale_supply = SupplyInput {
            session_id: "s1".into(),
            seq: 1,
            post_snapshot: snap1,
            native_candidates: vec![Candidate::parse_line("status\tdesc\t")],
            fallback_symbols: Vec::new(),
        };
        assert_eq!(
            handle_supply(&mut h.ctx(), stale_supply, now + Duration::from_millis(10)),
            EngineInstruction::Nothing
        );
        assert!(h.dialogues.has_pending("s1"));

        let valid_supply = SupplyInput {
            session_id: "s1".into(),
            seq: 2,
            post_snapshot: snap2.clone(),
            native_candidates: vec![Candidate::parse_line("status\tdesc\t")],
            fallback_symbols: Vec::new(),
        };
        let drawn = handle_supply(
            &mut h.ctx(),
            valid_supply.clone(),
            now + Duration::from_millis(15),
        );
        assert!(matches!(drawn, EngineInstruction::Draw { .. }));
        assert!(!h.dialogues.has_pending("s1"));
        assert_eq!(h.dialogues.pending_count(), 0);
        assert!(h.dialogues.active_cancel_token("s1").is_none());

        assert_eq!(
            handle_supply(&mut h.ctx(), valid_supply, now + Duration::from_millis(20)),
            EngineInstruction::Nothing
        );

        let restart_supply = SupplyInput {
            session_id: "after-restart".into(),
            seq: 1,
            post_snapshot: snap2,
            native_candidates: vec![Candidate::parse_line("status\tdesc\t")],
            fallback_symbols: Vec::new(),
        };
        assert_eq!(
            handle_supply(
                &mut h.ctx(),
                restart_supply,
                now + Duration::from_millis(25)
            ),
            EngineInstruction::Clear
        );
    }

    #[test]
    fn empty_session_id_is_rejected_without_touching_legacy_cache_bucket() {
        let mut h = Harness::new();
        let now = Instant::now();
        h.cache.store(
            "legacy-key",
            CacheStoreEntry {
                session_id: String::new(),
                session_epoch: 0,
                source_prefix: "gi".into(),
                candidates: Arc::from(vec![Candidate::parse_line("git\t\tcommand")]),
                filesystem: Arc::default(),
                reuse_hash: 1,
                reuse_scope: ReuseScope::ExactSnapshotOnly { external_dir: None },
            },
        );

        let empty_ask = sample_ask(
            "",
            1,
            "/tmp",
            "git st",
            (4, 6),
            CommandPosition::Argument,
            DialogueAction::Popup,
        );
        let snap = empty_ask.snapshot.clone();
        assert_eq!(
            handle_ask(&mut h.ctx(), empty_ask, now),
            (EngineInstruction::Nothing, None)
        );
        assert_eq!(
            handle_supply(
                &mut h.ctx(),
                SupplyInput {
                    session_id: String::new(),
                    seq: 1,
                    post_snapshot: snap,
                    native_candidates: vec![Candidate::parse_line("status\t\t")],
                    fallback_symbols: Vec::new(),
                },
                now,
            ),
            EngineInstruction::Clear
        );
        assert_eq!(h.dialogues.cancel_request("", 5, &mut h.cache), None);
        h.dialogues.close_session("", &mut h.cache);
        assert!(h.cache.contains_key("", "legacy-key"));
    }

    #[test]
    fn blank_line_and_native_only_context_return_action_appropriate_instructions() {
        let mut h = Harness::new();
        let now = Instant::now();

        let blank_popup = sample_ask(
            "s1",
            1,
            "/tmp",
            "   ",
            (3, 3),
            CommandPosition::CommandWord,
            DialogueAction::Popup,
        );
        assert_eq!(
            handle_ask(&mut h.ctx(), blank_popup, now).0,
            EngineInstruction::Clear
        );

        let blank_tab = sample_ask(
            "s1",
            2,
            "/tmp",
            "   ",
            (3, 3),
            CommandPosition::CommandWord,
            DialogueAction::Tab,
        );
        assert_eq!(
            handle_ask(&mut h.ctx(), blank_tab, now).0,
            EngineInstruction::UseNative
        );

        let mut native_popup = sample_ask(
            "s1",
            3,
            "/tmp",
            "git st",
            (4, 6),
            CommandPosition::Argument,
            DialogueAction::Popup,
        );
        native_popup.lexical.context_support = ContextSupport::NativeOnly;
        assert_eq!(
            handle_ask(&mut h.ctx(), native_popup, now).0,
            EngineInstruction::Clear
        );

        let mut native_tab = sample_ask(
            "s1",
            4,
            "/tmp",
            "git st",
            (4, 6),
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        native_tab.lexical.context_support = ContextSupport::NativeOnly;
        assert_eq!(
            handle_ask(&mut h.ctx(), native_tab, now).0,
            EngineInstruction::UseNative
        );
    }

    #[test]
    fn rule_8_2_discards_gather_when_post_snapshot_drifts() {
        let mut h = Harness::new();
        let now = Instant::now();
        let ask = sample_ask(
            "s1",
            1,
            "/dir-a",
            "git st",
            (4, 6),
            CommandPosition::Argument,
            DialogueAction::Popup,
        );
        assert!(matches!(
            handle_ask(&mut h.ctx(), ask, now).0,
            EngineInstruction::Gather { .. }
        ));

        let drifted = SupplyInput {
            session_id: "s1".into(),
            seq: 1,
            post_snapshot: sample_snapshot("s1", "/dir-b", "git st"),
            native_candidates: vec![Candidate::parse_line("status\t\t")],
            fallback_symbols: Vec::new(),
        };
        assert!(matches!(
            prepare_supply(&mut h.ctx(), drifted, now + Duration::from_millis(5)),
            SupplyPrep::Immediate(EngineInstruction::Clear)
        ));
        assert!(h.cache.is_empty());
        assert!(h.dialogues.active_cancel_token("s1").is_none());
    }

    #[test]
    fn cancel_during_resolving_cancels_token_and_blocks_finish_supply() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("only.txt"), "").unwrap();
        let cwd = dir.path().to_str().unwrap();

        let mut h = Harness::new();
        let now = Instant::now();
        let ask = sample_ask(
            "s-res",
            1,
            cwd,
            "cat on",
            (4, 6),
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        let snap = ask.snapshot.clone();
        assert!(matches!(
            handle_ask(&mut h.ctx(), ask, now).0,
            EngineInstruction::Gather { seq: 1, .. }
        ));
        let SupplyPrep::Ready(prepared) = prepare_supply(
            &mut h.ctx(),
            SupplyInput {
                session_id: "s-res".into(),
                seq: 1,
                post_snapshot: snap,
                native_candidates: Vec::new(),
                fallback_symbols: Vec::new(),
            },
            now,
        ) else {
            panic!("expected Ready");
        };
        let (_, tok) = prepared.offload_dir_target().unwrap();
        assert!(!tok.is_cancelled());

        // Cancel for the same seq arrives while the supply is resolving off-thread.
        h.dialogues.cancel_request("s-res", 1, &mut h.cache);
        assert!(tok.is_cancelled());
        assert!(!h.dialogues.is_seq_current("s-res", 1));
        assert_eq!(
            finish_supply(&mut h.ctx(), *prepared, None),
            EngineInstruction::Nothing
        );
        assert!(h.cache.is_empty());
    }

    #[test]
    fn engine_computes_fallback_cmd_and_typo_rescue_as_unquoted_literals() {
        let mut h = Harness::new();
        let now = Instant::now();
        let ask = sample_ask(
            "s1",
            1,
            "/tmp",
            "gti",
            (0, 3),
            CommandPosition::CommandWord,
            DialogueAction::Tab,
        );
        let snap = ask.snapshot.clone();
        let (r, _) = handle_ask(&mut h.ctx(), ask, now);
        assert_eq!(
            r,
            EngineInstruction::Gather {
                seq: 1,
                fallback_cmd_prefix: Some("g".into()),
            }
        );

        let supply = SupplyInput {
            session_id: "s1".into(),
            seq: 1,
            post_snapshot: snap,
            native_candidates: Vec::new(),
            fallback_symbols: vec![
                FallbackSymbol {
                    name: "git".into(),
                    kind: "command".into(),
                },
                FallbackSymbol {
                    name: "grep".into(),
                    kind: "command".into(),
                },
            ],
        };
        let out = handle_supply(&mut h.ctx(), supply, now + Duration::from_millis(5));
        assert!(matches!(
            out,
            EngineInstruction::Edit {
                payload: InsertionPayload::UnquotedLiteral { ref text, ref suffix },
                ..
            } if text == "git" && suffix == " "
        ));

        // 2-char prefix without exact match must NOT trigger typo rescue.
        let short_ask = sample_ask(
            "s1",
            2,
            "/tmp",
            "gx",
            (0, 2),
            CommandPosition::CommandWord,
            DialogueAction::Tab,
        );
        let short_snap = short_ask.snapshot.clone();
        assert_eq!(
            handle_ask(&mut h.ctx(), short_ask, now).0,
            EngineInstruction::Gather {
                seq: 2,
                fallback_cmd_prefix: Some("gx".into()),
            }
        );
        assert_eq!(
            handle_supply(
                &mut h.ctx(),
                SupplyInput {
                    session_id: "s1".into(),
                    seq: 2,
                    post_snapshot: short_snap,
                    native_candidates: Vec::new(),
                    fallback_symbols: vec![FallbackSymbol {
                        name: "git".into(),
                        kind: "command".into(),
                    }],
                },
                now,
            ),
            EngineInstruction::UseNative
        );
    }

    #[test]
    fn unsolicited_fallback_symbols_are_ignored_in_argument_position() {
        let mut h = Harness::new();
        let now = Instant::now();
        let ask = sample_ask(
            "s1",
            1,
            "/nonexistent-dir-xyz",
            "echo gti",
            (5, 8),
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        let snap = ask.snapshot.clone();
        assert_eq!(
            handle_ask(&mut h.ctx(), ask, now).0,
            EngineInstruction::Gather {
                seq: 1,
                fallback_cmd_prefix: None,
            }
        );
        let out = handle_supply(
            &mut h.ctx(),
            SupplyInput {
                session_id: "s1".into(),
                seq: 1,
                post_snapshot: snap,
                native_candidates: Vec::new(),
                fallback_symbols: vec![FallbackSymbol {
                    name: "git".into(),
                    kind: "command".into(),
                }],
            },
            now + Duration::from_millis(5),
        );
        assert_eq!(out, EngineInstruction::UseNative);
    }

    #[test]
    fn per_candidate_edit_span_encodes_multibyte_coordinates_and_rejects_invalid_override() {
        let mut h = Harness::new();
        let now = Instant::now();

        // Multibyte UTF-16 buffer: "echo 🦀 --mode=fa"
        // bytes:  "echo " (5) + "🦀" (4 -> 9) + " " (1 -> 10) + "--mode=" (7 -> 17) + "fa" (2 -> 19)
        // utf16:  "echo " (5) + "🦀" (2 -> 7) + " " (1 -> 8)  + "--mode=" (7 -> 15) + "fa" (2 -> 17)
        let buffer = "echo 🦀 --mode=fa";
        let lexical = LexicalFacts::from_encoded(
            buffer.to_string(),
            17,
            OffsetEncoding::Utf16CodeUnits,
            8,
            17,
            CommandPosition::Argument,
            Some("echo".into()),
            QuoteState::Unquoted,
            TokenTopology::BareWord,
            ContextSupport::Verified,
        )
        .unwrap();
        let ask = AskInput {
            session_id: "s1".into(),
            seq: 1,
            session_epoch: 1,
            action: DialogueAction::Tab,
            snapshot: sample_snapshot("s1", "/tmp", buffer),
            lexical,
            fs_options: FilesystemOptions::default(),
            cursor_row: 5,
            cursor_col: 10,
            term_cols: 80,
            term_rows: 24,
            accept_single: true,
        };
        let snap = ask.snapshot.clone();
        assert!(matches!(
            handle_ask(&mut h.ctx(), ask, now).0,
            EngineInstruction::Gather { .. }
        ));

        let mut cand = Candidate::parse_line("fast\tmode\t");
        cand.set_replace_span(Some(EditSpan { start: 17, end: 19 }));
        cand.set_prematched_for_query(Some(Arc::from("--mode=fa")));
        let out = handle_supply(
            &mut h.ctx(),
            SupplyInput {
                session_id: "s1".into(),
                seq: 1,
                post_snapshot: snap,
                native_candidates: vec![cand],
                fallback_symbols: Vec::new(),
            },
            now + Duration::from_millis(5),
        );
        assert_eq!(
            out,
            EngineInstruction::Edit {
                span: EncodedSpan {
                    start: 15,
                    end: 17,
                    encoding: OffsetEncoding::Utf16CodeUnits,
                },
                payload: InsertionPayload::PreQuotedNative {
                    text: "fast".into(),
                },
                chain: false,
                execute: false,
            }
        );

        // Invalid explicit replace_span (mid-UTF-8 or out-of-bounds) must NOT silently fall back
        // to replacing the entire word_span; it falls through to drawing the popup instead.
        let ask_bad = sample_ask(
            "s1",
            2,
            "/tmp",
            "tool --mode=fa",
            (5, 14),
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        let snap_bad = ask_bad.snapshot.clone();
        assert!(matches!(
            handle_ask(&mut h.ctx(), ask_bad, now).0,
            EngineInstruction::Gather { .. }
        ));
        let mut bad_span_cand = Candidate::parse_line("fast\tmode\t");
        bad_span_cand.set_replace_span(Some(EditSpan { start: 12, end: 99 }));
        bad_span_cand.set_prematched_for_query(Some(Arc::from("--mode=fa")));
        let out_bad = handle_supply(
            &mut h.ctx(),
            SupplyInput {
                session_id: "s1".into(),
                seq: 2,
                post_snapshot: snap_bad,
                native_candidates: vec![bad_span_cand],
                fallback_symbols: Vec::new(),
            },
            now + Duration::from_millis(10),
        );
        assert!(matches!(out_bad, EngineInstruction::Draw { .. }));
    }

    #[test]
    fn pending_gather_ttl_exact_boundary_and_session_bounds_are_enforced() {
        let mut h = Harness::new();
        let now = Instant::now();
        // max_sessions == 0 clamps to 1.
        h.dialogues = DialogueManager::new(0);
        let a0 = sample_ask(
            "only",
            1,
            "/tmp",
            "git st",
            (4, 6),
            CommandPosition::Argument,
            DialogueAction::Popup,
        );
        assert_eq!(handle_ask(&mut h.ctx(), a0, now).1, None);
        assert_eq!(h.dialogues.session_count(), 1);
        let a_evict = sample_ask(
            "next",
            1,
            "/tmp",
            "git st",
            (4, 6),
            CommandPosition::Argument,
            DialogueAction::Popup,
        );
        assert_eq!(
            handle_ask(&mut h.ctx(), a_evict, now).1,
            Some("only".into())
        );

        h.dialogues = DialogueManager::new(2);
        let a1 = sample_ask(
            "s1",
            1,
            "/tmp",
            "git st",
            (4, 6),
            CommandPosition::Argument,
            DialogueAction::Popup,
        );
        let snap2 = sample_snapshot("s2", "/tmp", "git st");
        handle_ask(&mut h.ctx(), a1, now);
        let tok1 = h.dialogues.active_cancel_token("s1").unwrap();

        handle_ask(
            &mut h.ctx(),
            sample_ask(
                "s2",
                1,
                "/tmp",
                "git st",
                (4, 6),
                CommandPosition::Argument,
                DialogueAction::Popup,
            ),
            now,
        );
        let (_, evicted) = handle_ask(
            &mut h.ctx(),
            sample_ask(
                "s3",
                1,
                "/tmp",
                "git st",
                (4, 6),
                CommandPosition::Argument,
                DialogueAction::Popup,
            ),
            now,
        );
        assert_eq!(evicted, Some("s1".into()));
        assert_eq!(h.dialogues.session_count(), 2);
        assert_eq!(h.dialogues.pending_count(), 2);
        assert!(tok1.is_cancelled());

        // Just before TTL: still active.
        assert_eq!(
            h.dialogues
                .reap_expired(now + PENDING_GATHER_TTL - Duration::from_millis(1)),
            0
        );
        // At exact TTL boundary: expired.
        let exact_expiry = now + PENDING_GATHER_TTL;
        let res = handle_supply(
            &mut h.ctx(),
            SupplyInput {
                session_id: "s2".into(),
                seq: 1,
                post_snapshot: snap2,
                native_candidates: vec![Candidate::parse_line("status\t\t")],
                fallback_symbols: Vec::new(),
            },
            exact_expiry,
        );
        assert_eq!(res, EngineInstruction::Nothing);
        assert_eq!(h.dialogues.pending_count(), 0);
    }

    #[test]
    fn cancel_before_first_ask_and_epoch_monotonicity_and_reload_reset() {
        let mut h = Harness::new();
        let now = Instant::now();

        // Cancel arriving BEFORE the first Ask for an unseen session must be remembered.
        h.dialogues.cancel_request("unseen", 5, &mut h.cache);
        assert_eq!(
            handle_ask(
                &mut h.ctx(),
                sample_ask(
                    "unseen",
                    5,
                    "/tmp",
                    "git st",
                    (4, 6),
                    CommandPosition::Argument,
                    DialogueAction::Popup,
                ),
                now,
            )
            .0,
            EngineInstruction::Nothing
        );
        // Subsequent seq > 5 is accepted cleanly without dropping anything.
        assert!(matches!(
            handle_ask(
                &mut h.ctx(),
                sample_ask(
                    "unseen",
                    6,
                    "/tmp",
                    "git st",
                    (4, 6),
                    CommandPosition::Argument,
                    DialogueAction::Popup,
                ),
                now,
            )
            .0,
            EngineInstruction::Gather { seq: 6, .. }
        ));

        let mut ask2 = sample_ask(
            "s1",
            2,
            "/tmp",
            "git st",
            (4, 6),
            CommandPosition::Argument,
            DialogueAction::Popup,
        );
        ask2.session_epoch = 5;
        let snap2 = ask2.snapshot.clone();
        assert!(matches!(
            handle_ask(&mut h.ctx(), ask2, now).0,
            EngineInstruction::Gather { seq: 2, .. }
        ));
        let drawn = handle_supply(
            &mut h.ctx(),
            SupplyInput {
                session_id: "s1".into(),
                seq: 2,
                post_snapshot: snap2,
                native_candidates: vec![Candidate::parse_line("status\tdesc\t")],
                fallback_symbols: Vec::new(),
            },
            now + Duration::from_millis(1),
        );
        assert!(matches!(drawn, EngineInstruction::Draw { .. }));
        assert_eq!(h.cache.len(), 1);

        // Stale older-epoch Ask is ignored without resetting epoch or invalidating cache.
        let mut stale_ask = sample_ask(
            "s1",
            1,
            "/tmp",
            "git st",
            (4, 6),
            CommandPosition::Argument,
            DialogueAction::Popup,
        );
        stale_ask.session_epoch = 1;
        assert_eq!(
            handle_ask(&mut h.ctx(), stale_ask, now + Duration::from_millis(2)).0,
            EngineInstruction::Nothing
        );
        assert_eq!(h.cache.len(), 1);

        // Same-epoch stale seq (<= latest_seq) and cancelled seq (<= cancelled_seq) are rejected.
        let mut same_epoch_stale = sample_ask(
            "s1",
            2,
            "/tmp",
            "git st",
            (4, 6),
            CommandPosition::Argument,
            DialogueAction::Popup,
        );
        same_epoch_stale.session_epoch = 5;
        assert_eq!(
            handle_ask(
                &mut h.ctx(),
                same_epoch_stale,
                now + Duration::from_millis(2)
            )
            .0,
            EngineInstruction::Nothing
        );
        h.dialogues.cancel_request("s1", 5, &mut h.cache);
        let mut cancelled_same_epoch = sample_ask(
            "s1",
            4,
            "/tmp",
            "git st",
            (4, 6),
            CommandPosition::Argument,
            DialogueAction::Popup,
        );
        cancelled_same_epoch.session_epoch = 5;
        assert_eq!(
            handle_ask(
                &mut h.ctx(),
                cancelled_same_epoch,
                now + Duration::from_millis(2)
            )
            .0,
            EngineInstruction::Nothing
        );
        let mut post_cancel_same_epoch = sample_ask(
            "s1",
            6,
            "/tmp",
            "cargo ch",
            (6, 8),
            CommandPosition::Argument,
            DialogueAction::Popup,
        );
        post_cancel_same_epoch.session_epoch = 5;
        assert!(matches!(
            handle_ask(
                &mut h.ctx(),
                post_cancel_same_epoch,
                now + Duration::from_millis(2)
            )
            .0,
            EngineInstruction::Gather { seq: 6, .. }
        ));
        assert_eq!(h.cache.len(), 1);

        // Strictly newer epoch (e.g. shell reload resetting seq to 1) invalidates prior cache
        // entries even for unrelated keys and accepts the fresh seq.
        let mut reload_ask = sample_ask(
            "s1",
            1,
            "/tmp",
            "cargo ch",
            (6, 8),
            CommandPosition::Argument,
            DialogueAction::Popup,
        );
        reload_ask.session_epoch = 6;
        assert!(matches!(
            handle_ask(&mut h.ctx(), reload_ask, now + Duration::from_millis(3)).0,
            EngineInstruction::Gather { seq: 1, .. }
        ));
        assert!(h.cache.is_empty());
    }

    #[test]
    fn fallback_filesystem_cache_never_hides_dotfiles_or_suppresses_native_flags_or_collides_quotes()
     {
        let dir = tempfile::tempdir().unwrap();
        let cwd = dir.path().to_str().unwrap();
        std::fs::write(dir.path().join("alpha.txt"), "").unwrap();
        std::fs::write(dir.path().join(".env"), "").unwrap();

        let mut h = Harness::new();
        let now = Instant::now();

        let ask1 = sample_ask(
            "s1",
            1,
            cwd,
            "cat ",
            (4, 4),
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        let snap1 = ask1.snapshot.clone();
        assert!(matches!(
            handle_ask(&mut h.ctx(), ask1, now).0,
            EngineInstruction::Gather { seq: 1, .. }
        ));
        let r1 = handle_supply(
            &mut h.ctx(),
            SupplyInput {
                session_id: "s1".into(),
                seq: 1,
                post_snapshot: snap1,
                native_candidates: Vec::new(),
                fallback_symbols: Vec::new(),
            },
            now + Duration::from_millis(1),
        );
        assert!(matches!(r1, EngineInstruction::Edit { .. }));

        let ask_dot = sample_ask(
            "s1",
            2,
            cwd,
            "cat .",
            (4, 5),
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        let snap_dot = ask_dot.snapshot.clone();
        assert!(matches!(
            handle_ask(&mut h.ctx(), ask_dot, now + Duration::from_millis(2)).0,
            EngineInstruction::Gather { seq: 2, .. }
        ));
        let r_dot = handle_supply(
            &mut h.ctx(),
            SupplyInput {
                session_id: "s1".into(),
                seq: 2,
                post_snapshot: snap_dot,
                native_candidates: Vec::new(),
                fallback_symbols: Vec::new(),
            },
            now + Duration::from_millis(3),
        );
        assert!(matches!(
            r_dot,
            EngineInstruction::Edit {
                payload: InsertionPayload::UnquotedLiteral { ref text, .. },
                ..
            } if text == ".env"
        ));

        let ask_flag = sample_ask(
            "s1",
            3,
            cwd,
            "cat -",
            (4, 5),
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        assert!(matches!(
            handle_ask(&mut h.ctx(), ask_flag, now + Duration::from_millis(4)).0,
            EngineInstruction::Gather { seq: 3, .. }
        ));

        let mut ask_quote = sample_ask(
            "s1",
            4,
            cwd,
            "cat ",
            (4, 4),
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        ask_quote.lexical.quote_state = QuoteState::Single;
        assert!(matches!(
            handle_ask(&mut h.ctx(), ask_quote, now + Duration::from_millis(5)).0,
            EngineInstruction::Gather { seq: 4, .. }
        ));
    }

    #[test]
    fn small_terminal_and_filtered_empty_and_accept_single_controls() {
        let mut h = Harness::new();
        let now = Instant::now();

        let mut ask1 = sample_ask(
            "s1",
            1,
            "/tmp",
            "git st",
            (4, 6),
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        ask1.term_rows = 2;
        ask1.term_cols = 20;
        let snap1 = ask1.snapshot.clone();
        assert!(matches!(
            handle_ask(&mut h.ctx(), ask1, now).0,
            EngineInstruction::Gather { seq: 1, .. }
        ));
        let r1 = handle_supply(
            &mut h.ctx(),
            SupplyInput {
                session_id: "s1".into(),
                seq: 1,
                post_snapshot: snap1,
                native_candidates: vec![
                    Candidate::parse_line("status\t\t"),
                    Candidate::parse_line("status\tshow tree\t"),
                ],
                fallback_symbols: Vec::new(),
            },
            now + Duration::from_millis(1),
        );
        assert!(matches!(r1, EngineInstruction::Edit { .. }));

        let mut ask2 = sample_ask(
            "s1",
            2,
            "/tmp",
            "git s",
            (4, 5),
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        ask2.term_rows = 2;
        ask2.term_cols = 20;
        let snap2 = ask2.snapshot.clone();
        assert!(matches!(
            handle_ask(&mut h.ctx(), ask2, now + Duration::from_millis(2)).0,
            EngineInstruction::Gather { seq: 2, .. }
        ));
        let r2 = handle_supply(
            &mut h.ctx(),
            SupplyInput {
                session_id: "s1".into(),
                seq: 2,
                post_snapshot: snap2,
                native_candidates: vec![
                    Candidate::parse_line("status\t\t"),
                    Candidate::parse_line("stash\t\t"),
                ],
                fallback_symbols: Vec::new(),
            },
            now + Duration::from_millis(3),
        );
        assert_eq!(r2, EngineInstruction::UseNative);

        let mut cached_no_auto = sample_ask(
            "s1",
            3,
            "/tmp",
            "git st",
            (4, 6),
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        cached_no_auto.accept_single = false;
        assert!(matches!(
            handle_ask(&mut h.ctx(), cached_no_auto, now).0,
            EngineInstruction::Draw { .. }
        ));

        let mut no_auto = sample_ask(
            "s1",
            4,
            "/tmp",
            "git ch",
            (4, 6),
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        no_auto.accept_single = false;
        let no_auto_snap = no_auto.snapshot.clone();
        assert!(matches!(
            handle_ask(&mut h.ctx(), no_auto, now).0,
            EngineInstruction::Gather { seq: 4, .. }
        ));
        assert!(matches!(
            handle_supply(
                &mut h.ctx(),
                SupplyInput {
                    session_id: "s1".into(),
                    seq: 4,
                    post_snapshot: no_auto_snap,
                    native_candidates: vec![Candidate::parse_line("checkout\t\t")],
                    fallback_symbols: Vec::new(),
                },
                now,
            ),
            EngineInstruction::Draw { .. }
        ));

        // Non-empty candidates that do not match the filter return UseNative / Clear.
        let no_match = sample_ask(
            "s1",
            5,
            "/tmp",
            "git zzz",
            (4, 7),
            CommandPosition::Argument,
            DialogueAction::Popup,
        );
        let no_match_snap = no_match.snapshot.clone();
        assert!(matches!(
            handle_ask(&mut h.ctx(), no_match, now).0,
            EngineInstruction::Gather { seq: 5, .. }
        ));
        assert_eq!(
            handle_supply(
                &mut h.ctx(),
                SupplyInput {
                    session_id: "s1".into(),
                    seq: 5,
                    post_snapshot: no_match_snap,
                    native_candidates: vec![
                        Candidate::parse_line("status\t\t"),
                        Candidate::parse_line("checkout\t\t"),
                    ],
                    fallback_symbols: Vec::new(),
                },
                now,
            ),
            EngineInstruction::Clear
        );

        // Native overshoot match (not from cache) must not auto-accept on Tab.
        let raw_over = sample_ask(
            "s1",
            6,
            "/tmp",
            "git statusx",
            (4, 11),
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        let raw_over_snap = raw_over.snapshot.clone();
        assert!(matches!(
            handle_ask(&mut h.ctx(), raw_over, now).0,
            EngineInstruction::Gather { seq: 6, .. }
        ));
        assert!(matches!(
            handle_supply(
                &mut h.ctx(),
                SupplyInput {
                    session_id: "s1".into(),
                    seq: 6,
                    post_snapshot: raw_over_snap,
                    native_candidates: vec![Candidate::parse_line("status\t\t")],
                    fallback_symbols: Vec::new(),
                },
                now,
            ),
            EngineInstruction::Draw { .. }
        ));
    }

    #[test]
    fn dialogue_manager_lru_reap_cancel_and_close_lifecycle() {
        let mut h = Harness::new();
        h.dialogues = DialogueManager::new(2);
        let now = Instant::now();
        assert!(h.dialogues.nearest_pending_expiry().is_none());
        assert_eq!(h.dialogues.reap_expired(now), 0);
        assert!(!h.dialogues.is_seq_current("s1", 1));

        let ask1 = sample_ask(
            "s1",
            1,
            "/tmp",
            "git st",
            (4, 6),
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        assert!(matches!(
            handle_ask(&mut h.ctx(), ask1, now).0,
            EngineInstruction::Gather { seq: 1, .. }
        ));
        assert!(h.dialogues.pending_lexical("s1", 1).is_some());
        assert!(h.dialogues.pending_lexical("s1", 2).is_none());
        assert_eq!(
            h.dialogues.nearest_pending_expiry(),
            Some(now + PENDING_GATHER_TTL)
        );

        let ask2 = sample_ask(
            "s2",
            1,
            "/tmp",
            "git st",
            (4, 6),
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        assert!(matches!(
            handle_ask(&mut h.ctx(), ask2, now + Duration::from_secs(1)).0,
            EngineInstruction::Gather { seq: 1, .. }
        ));

        // Reaping after TTL expires both pending gathers and returns 2.
        assert_eq!(
            h.dialogues
                .reap_expired(now + PENDING_GATHER_TTL + Duration::from_secs(2)),
            2
        );
        assert_eq!(h.dialogues.pending_count(), 0);
        assert!(h.dialogues.nearest_pending_expiry().is_none());

        // Touch s1 via seq=2 so s2 is oldest; adding s3 evicts s2 and preserves s1.
        let ask1_b = sample_ask(
            "s1",
            2,
            "/tmp",
            "git st",
            (4, 6),
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        assert!(matches!(
            handle_ask(&mut h.ctx(), ask1_b, now).0,
            EngineInstruction::Gather { seq: 2, .. }
        ));
        let ask3 = sample_ask(
            "s3",
            1,
            "/tmp",
            "git st",
            (4, 6),
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        let (_, evicted) = handle_ask(&mut h.ctx(), ask3, now);
        assert_eq!(evicted, Some("s2".to_string()));
        assert!(h.dialogues.is_seq_current("s1", 2));
        assert!(!h.dialogues.is_seq_current("s2", 1));

        // cancel_request with seq < pending leaves pending active; seq > pending cancels it.
        h.dialogues.cancel_request("s1", 1, &mut h.cache);
        assert!(h.dialogues.pending_lexical("s1", 2).is_some());
        assert!(h.dialogues.is_seq_current("s1", 2));
        h.dialogues.cancel_request("s1", 5, &mut h.cache);
        assert!(h.dialogues.pending_lexical("s1", 2).is_none());
        assert!(!h.dialogues.is_seq_current("s1", 2));

        // close_session removes only the named session and preserves s3 in order.
        h.dialogues.close_session("s1", &mut h.cache);
        assert!(h.dialogues.is_seq_current("s3", 1));
        assert_eq!(h.dialogues.order_session_ids(), vec!["s3"]);

        // Closing an unknown session still invalidates any orphaned cache entries.
        h.cache.store(
            "orphan",
            CacheStoreEntry {
                session_id: "ghost".into(),
                session_epoch: 1,
                source_prefix: "a".into(),
                candidates: Arc::from(vec![Candidate::parse_line("ab\t\t")]),
                filesystem: Arc::default(),
                reuse_hash: 1,
                reuse_scope: ReuseScope::ExactSnapshotOnly { external_dir: None },
            },
        );
        h.dialogues.close_session("ghost", &mut h.cache);
        assert!(!h.cache.contains_key("ghost", "orphan"));
    }

    #[test]
    fn cache_keys_fallback_guards_and_candidate_hashing_are_collision_free() {
        let ask_k1 = sample_ask(
            "s3",
            1,
            "/tmp",
            "git st",
            (4, 6),
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        let ask_k2 = sample_ask(
            "s3",
            1,
            "/var",
            "git st",
            (4, 6),
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        assert_ne!(
            cache_key_for_ask(&ask_k1.snapshot, &ask_k1.lexical, ask_k1.fs_options),
            cache_key_for_ask(&ask_k2.snapshot, &ask_k2.lexical, ask_k2.fs_options),
        );

        // command_context None vs Some("") produce distinct cache keys.
        let mut ctx_none = ask_k1.clone();
        ctx_none.lexical.command_context = None;
        let mut ctx_empty = ask_k1.clone();
        ctx_empty.lexical.command_context = Some(String::new());
        assert_ne!(
            cache_key_for_ask(&ctx_none.snapshot, &ctx_none.lexical, ctx_none.fs_options),
            cache_key_for_ask(
                &ctx_empty.snapshot,
                &ctx_empty.lexical,
                ctx_empty.fs_options
            ),
        );

        // Buffer at exact MAX_KEYED_FIELD_BYTES is keyed; > MAX_KEYED_FIELD_BYTES returns None.
        let mut exact_max = ask_k1.clone();
        exact_max.lexical.buffer = "a".repeat(Snapshot::MAX_KEYED_FIELD_BYTES);
        exact_max.lexical.word_span = EditSpan {
            start: 0,
            end: Snapshot::MAX_KEYED_FIELD_BYTES,
        };
        exact_max.lexical.cursor_byte = Snapshot::MAX_KEYED_FIELD_BYTES;
        assert!(
            cache_key_for_ask(
                &exact_max.snapshot,
                &exact_max.lexical,
                exact_max.fs_options
            )
            .is_some()
        );
        let mut oversized = ask_k1.clone();
        oversized.lexical.buffer = "a".repeat(Snapshot::MAX_KEYED_FIELD_BYTES + 1);
        oversized.lexical.word_span = EditSpan {
            start: 0,
            end: Snapshot::MAX_KEYED_FIELD_BYTES + 1,
        };
        oversized.lexical.cursor_byte = Snapshot::MAX_KEYED_FIELD_BYTES + 1;
        assert_eq!(
            cache_key_for_ask(
                &oversized.snapshot,
                &oversized.lexical,
                oversized.fs_options
            ),
            None
        );

        // compute_fallback_cmd_prefix guards cover every disqualifying field.
        for (lex, expected) in [
            (
                LexicalFacts::from_encoded(
                    "gti".into(),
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
                .unwrap(),
                Some("g".to_string()),
            ),
            (
                LexicalFacts::from_encoded(
                    "gi".into(),
                    2,
                    OffsetEncoding::Utf8Bytes,
                    0,
                    2,
                    CommandPosition::CommandWord,
                    None,
                    QuoteState::Unquoted,
                    TokenTopology::BareWord,
                    ContextSupport::Verified,
                )
                .unwrap(),
                Some("gi".to_string()),
            ),
            (
                LexicalFacts::from_encoded(
                    "'gti".into(),
                    4,
                    OffsetEncoding::Utf8Bytes,
                    0,
                    4,
                    CommandPosition::CommandWord,
                    None,
                    QuoteState::Single,
                    TokenTopology::BareWord,
                    ContextSupport::Verified,
                )
                .unwrap(),
                None,
            ),
            (
                LexicalFacts::from_encoded(
                    "./git".into(),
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
                .unwrap(),
                None,
            ),
            (
                LexicalFacts::from_encoded(
                    "gti".into(),
                    3,
                    OffsetEncoding::Utf8Bytes,
                    0,
                    3,
                    CommandPosition::CommandWord,
                    None,
                    QuoteState::Unquoted,
                    TokenTopology::BareWord,
                    ContextSupport::NativeOnly,
                )
                .unwrap(),
                None,
            ),
            (
                LexicalFacts::from_encoded(
                    "".into(),
                    0,
                    OffsetEncoding::Utf8Bytes,
                    0,
                    0,
                    CommandPosition::CommandWord,
                    None,
                    QuoteState::Unquoted,
                    TokenTopology::BareWord,
                    ContextSupport::Verified,
                )
                .unwrap(),
                None,
            ),
        ] {
            assert_eq!(compute_fallback_cmd_prefix(&lex), expected);
        }

        // compute_candidates_hash distinguishes text, description, extras, insert/cursor,
        // source_group, and native vs files placement.
        let base = Candidate::parse_line("a\td1\tfile");
        let h_base = compute_candidates_hash(std::slice::from_ref(&base), &[]);
        assert_ne!(h_base, 0);
        assert_ne!(h_base, 1);
        assert_ne!(
            h_base,
            compute_candidates_hash(&[], std::slice::from_ref(&base))
        );

        let diff_desc = Candidate::parse_line("a\td2\tfile");
        assert_ne!(h_base, compute_candidates_hash(&[diff_desc], &[]));

        let mut with_insert = base.clone();
        with_insert.insert_text = Some("x".into());
        assert_ne!(h_base, compute_candidates_hash(&[with_insert], &[]));

        let mut with_cursor = base.clone();
        with_cursor.cursor_offset = Some(1);
        assert_ne!(h_base, compute_candidates_hash(&[with_cursor], &[]));

        let mut with_group = base.clone();
        with_group.source_group = SourceGroup {
            index: 1,
            keep_order: true,
            numeric: false,
            reverse: false,
        };
        assert_ne!(h_base, compute_candidates_hash(&[with_group], &[]));

        let mut with_span = base.clone();
        with_span.set_replace_span(Some(EditSpan { start: 0, end: 1 }));
        assert_ne!(h_base, compute_candidates_hash(&[with_span], &[]));

        let mut with_unquoted = base.clone();
        with_unquoted.extras = Some(Box::new(CandidateExtras {
            spelling: Some(PayloadSpelling::Unquoted),
            ..Default::default()
        }));
        assert_ne!(h_base, compute_candidates_hash(&[with_unquoted], &[]));

        let mut with_suffix = base.clone();
        with_suffix.extras = Some(Box::new(CandidateExtras {
            explicit_suffix: Some(":".into()),
            ..Default::default()
        }));
        assert_ne!(h_base, compute_candidates_hash(&[with_suffix], &[]));
    }

    #[test]
    fn offload_target_superseding_seq_overshoot_rescue_and_fallback_rendering() {
        let mut h = Harness::new();
        let now = Instant::now();
        let work = tempfile::tempdir().unwrap();
        std::fs::write(work.path().join("only.txt"), "").unwrap();
        let cwd = work.path().to_str().unwrap();

        // Shell-specific tilde prefix is not probed on the host filesystem.
        let tilde_ask = sample_ask(
            "s3",
            9,
            cwd,
            "cat ~/on",
            (4, 8),
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        let tilde_snap = tilde_ask.snapshot.clone();
        assert!(matches!(
            handle_ask(&mut h.ctx(), tilde_ask, now).0,
            EngineInstruction::Gather { seq: 9, .. }
        ));
        let SupplyPrep::Ready(tilde_prep) = prepare_supply(
            &mut h.ctx(),
            SupplyInput {
                session_id: "s3".into(),
                seq: 9,
                post_snapshot: tilde_snap,
                native_candidates: Vec::new(),
                fallback_symbols: Vec::new(),
            },
            now,
        ) else {
            panic!("expected Ready");
        };
        assert!(tilde_prep.offload_dir_target().is_none());

        let fs_ask = sample_ask(
            "s3",
            10,
            cwd,
            "cat on",
            (4, 6),
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        let fs_snap = fs_ask.snapshot.clone();
        assert!(matches!(
            handle_ask(&mut h.ctx(), fs_ask, now).0,
            EngineInstruction::Gather { seq: 10, .. }
        ));
        let SupplyPrep::Ready(prepared) = prepare_supply(
            &mut h.ctx(),
            SupplyInput {
                session_id: "s3".into(),
                seq: 10,
                post_snapshot: fs_snap,
                native_candidates: Vec::new(),
                fallback_symbols: Vec::new(),
            },
            now,
        ) else {
            panic!("expected Ready");
        };
        assert_eq!(prepared.session_id(), "s3");
        assert_eq!(prepared.seq(), 10);
        assert_eq!(
            prepared.offload_dir_target().map(|(p, _)| p),
            Some(work.path().to_path_buf())
        );

        // Superseding Ask cancels the resolving token and rejects finish_supply.
        let tok10 = Arc::clone(&prepared.pending.cancel_token);
        let stale_ask = sample_ask(
            "s3",
            11,
            cwd,
            "cat on",
            (4, 6),
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        let _ = handle_ask(&mut h.ctx(), stale_ask, now);
        assert!(tok10.is_cancelled());
        assert_eq!(
            finish_supply(&mut h.ctx(), *prepared, None),
            EngineInstruction::Nothing
        );

        // Fallback symbol preserves description and Unquoted spelling; near bottom row prepends scroll bytes.
        let mut cmd_ask = sample_ask(
            "s3",
            12,
            cwd,
            "git",
            (0, 3),
            CommandPosition::CommandWord,
            DialogueAction::Popup,
        );
        cmd_ask.cursor_row = 22;
        cmd_ask.term_rows = 24;
        let cmd_snap = cmd_ask.snapshot.clone();
        assert!(matches!(
            handle_ask(&mut h.ctx(), cmd_ask, now).0,
            EngineInstruction::Gather {
                seq: 12,
                fallback_cmd_prefix: Some(_),
            }
        ));
        let draw_res = handle_supply(
            &mut h.ctx(),
            SupplyInput {
                session_id: "s3".into(),
                seq: 12,
                post_snapshot: cmd_snap,
                native_candidates: Vec::new(),
                fallback_symbols: vec![
                    FallbackSymbol {
                        name: "git".into(),
                        kind: "builtin".into(),
                    },
                    FallbackSymbol {
                        name: "gitk".into(),
                        kind: "command".into(),
                    },
                ],
            },
            now,
        );
        match draw_res {
            EngineInstruction::Draw { tty_bytes, .. } => {
                let rendered = String::from_utf8_lossy(&tty_bytes);
                assert!(rendered.contains("builtin"), "got: {rendered}");
                assert!(rendered.starts_with("\x1b[3S"), "got: {rendered:?}");
            }
            other => panic!("expected Draw, got {other:?}"),
        }

        // Non-empty native_candidates suppresses fallback_symbols even when both are sent.
        let both_ask = sample_ask(
            "s3-both",
            13,
            cwd,
            "git",
            (0, 3),
            CommandPosition::CommandWord,
            DialogueAction::Tab,
        );
        let both_snap = both_ask.snapshot.clone();
        assert!(matches!(
            handle_ask(&mut h.ctx(), both_ask, now).0,
            EngineInstruction::Gather { seq: 13, .. }
        ));
        assert_eq!(
            handle_supply(
                &mut h.ctx(),
                SupplyInput {
                    session_id: "s3-both".into(),
                    seq: 13,
                    post_snapshot: both_snap,
                    native_candidates: vec![Candidate::parse_line("git\t\tcommand")],
                    fallback_symbols: vec![FallbackSymbol {
                        name: "git-other".into(),
                        kind: "command".into(),
                    }],
                },
                now,
            ),
            EngineInstruction::Edit {
                span: EncodedSpan {
                    start: 0,
                    end: 3,
                    encoding: OffsetEncoding::Utf8Bytes,
                },
                payload: InsertionPayload::PreQuotedNative {
                    text: "git ".into(),
                },
                chain: true,
                execute: false,
            }
        );

        // Empty filesystem collection returns UseNative and does not insert an empty cache entry.
        let cache_len_before = h.cache.len();
        let empty_fs_ask = sample_ask(
            "s3",
            14,
            cwd,
            "cat zzz",
            (4, 7),
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        let empty_fs_snap = empty_fs_ask.snapshot.clone();
        assert!(matches!(
            handle_ask(&mut h.ctx(), empty_fs_ask, now).0,
            EngineInstruction::Gather { seq: 14, .. }
        ));
        assert_eq!(
            handle_supply(
                &mut h.ctx(),
                SupplyInput {
                    session_id: "s3".into(),
                    seq: 14,
                    post_snapshot: empty_fs_snap,
                    native_candidates: Vec::new(),
                    fallback_symbols: Vec::new(),
                },
                now,
            ),
            EngineInstruction::UseNative
        );
        assert_eq!(h.cache.len(), cache_len_before);

        // Epoch change invalidates prior session cache entries; overshoot rescue draws without
        // auto-applying or overwriting the original cached entry.
        let mut ep_ask = sample_ask(
            "s3",
            15,
            cwd,
            "cat on",
            (4, 6),
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        ep_ask.session_epoch = 1;
        let ep_snap = ep_ask.snapshot.clone();
        assert!(matches!(
            handle_ask(&mut h.ctx(), ep_ask.clone(), now).0,
            EngineInstruction::Gather { seq: 15, .. }
        ));
        assert!(matches!(
            handle_supply(
                &mut h.ctx(),
                SupplyInput {
                    session_id: "s3".into(),
                    seq: 15,
                    post_snapshot: ep_snap,
                    native_candidates: Vec::new(),
                    fallback_symbols: Vec::new(),
                },
                now,
            ),
            EngineInstruction::Edit { .. }
        ));
        let over_ask = sample_ask(
            "s3",
            16,
            cwd,
            "cat only.txtx",
            (4, 13),
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        let over_snap = over_ask.snapshot.clone();
        assert!(matches!(
            handle_ask(&mut h.ctx(), over_ask, now).0,
            EngineInstruction::Gather { seq: 16, .. }
        ));
        assert!(matches!(
            handle_supply(
                &mut h.ctx(),
                SupplyInput {
                    session_id: "s3".into(),
                    seq: 16,
                    post_snapshot: over_snap,
                    native_candidates: Vec::new(),
                    fallback_symbols: Vec::new(),
                },
                now,
            ),
            EngineInstruction::Draw { .. }
        ));
        ep_ask.seq = 17;
        assert!(matches!(
            handle_ask(&mut h.ctx(), ep_ask.clone(), now).0,
            EngineInstruction::Edit { .. }
        ));
        ep_ask.seq = 18;
        ep_ask.session_epoch = 2;
        assert!(matches!(
            handle_ask(&mut h.ctx(), ep_ask, now).0,
            EngineInstruction::Gather { seq: 18, .. }
        ));
    }

    #[test]
    fn single_accept_chain_policy_across_unquoted_and_prequoted_payloads() {
        let mut h = Harness::new();
        let now = Instant::now();
        let run_single = |h: &mut Harness, seq: u64, buf: &str, start: usize, cand: Candidate| {
            let a = sample_ask(
                "s-chain",
                seq,
                "/tmp",
                buf,
                (start, buf.len()),
                CommandPosition::Argument,
                DialogueAction::Tab,
            );
            let snap = a.snapshot.clone();
            assert!(matches!(
                handle_ask(&mut h.ctx(), a, now).0,
                EngineInstruction::Gather { .. }
            ));
            handle_supply(
                &mut h.ctx(),
                SupplyInput {
                    session_id: "s-chain".into(),
                    seq,
                    post_snapshot: snap,
                    native_candidates: vec![cand],
                    fallback_symbols: Vec::new(),
                },
                now,
            )
        };

        let mut root_cand = Candidate::parse_line("/\t\tdirectory");
        root_cand.extras = Some(Box::new(CandidateExtras {
            spelling: Some(PayloadSpelling::Unquoted),
            ..Default::default()
        }));
        assert!(matches!(
            run_single(&mut h, 1, "cd /", 3, root_cand),
            EngineInstruction::Edit { chain: true, .. }
        ));

        let mut colon_cand = Candidate::parse_line("key\t\t");
        colon_cand.extras = Some(Box::new(CandidateExtras {
            spelling: Some(PayloadSpelling::Unquoted),
            explicit_suffix: Some(":".into()),
            ..Default::default()
        }));
        assert!(matches!(
            run_single(&mut h, 2, "cmd ke", 4, colon_cand),
            EngineInstruction::Edit { chain: false, .. }
        ));

        let mut dir_slash = Candidate::parse_line("sub\t\tdirectory");
        dir_slash.extras = Some(Box::new(CandidateExtras {
            spelling: Some(PayloadSpelling::Unquoted),
            ..Default::default()
        }));
        assert!(matches!(
            run_single(&mut h, 3, "cd su", 3, dir_slash),
            EngineInstruction::Edit { chain: true, .. }
        ));

        let mut file_slash_text = Candidate::parse_line("weird/\t\tfile");
        file_slash_text.extras = Some(Box::new(CandidateExtras {
            spelling: Some(PayloadSpelling::Unquoted),
            explicit_suffix: Some(":".into()),
            ..Default::default()
        }));
        assert!(matches!(
            run_single(&mut h, 4, "cmd we", 4, file_slash_text),
            EngineInstruction::Edit { chain: false, .. }
        ));

        let mut dir_no_slash = Candidate::parse_line("bare\t\tdirectory");
        dir_no_slash.extras = Some(Box::new(CandidateExtras {
            spelling: Some(PayloadSpelling::Unquoted),
            ..Default::default()
        }));
        let saved_suffixes = h.config.suffixes.clone();
        h.config.suffixes = crate::config::SuffixConfig::default().with_override("directory", "");
        assert!(matches!(
            run_single(&mut h, 5, "cd ba", 3, dir_no_slash),
            EngineInstruction::Edit { chain: false, .. }
        ));
        h.config.suffixes = saved_suffixes;

        assert!(matches!(
            run_single(
                &mut h,
                6,
                "cd di",
                3,
                Candidate::parse_line("dir\t\tdirectory")
            ),
            EngineInstruction::Edit { chain: true, .. }
        ));
        assert!(matches!(
            run_single(&mut h, 7, "cmd pl", 4, Candidate::parse_line("plain\t\t")),
            EngineInstruction::Edit { chain: false, .. }
        ));
    }

    #[test]
    fn finish_supply_handles_precomputed_cancellation_and_evicts_cache_on_collection_error() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("alpha.txt"), "").unwrap();
        let cwd = dir.path().to_str().unwrap();
        let mut h = Harness::new();
        let now = Instant::now();

        // Populate cache first so we verify CollectionError evicts the stale key.
        let warm = sample_ask(
            "s-err",
            1,
            cwd,
            "cat a",
            (4, 5),
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        let warm_key = cache_key_for_ask(&warm.snapshot, &warm.lexical, warm.fs_options).unwrap();
        let warm_snap = warm.snapshot.clone();
        assert!(matches!(
            handle_ask(&mut h.ctx(), warm, now).0,
            EngineInstruction::Gather { seq: 1, .. }
        ));
        assert!(matches!(
            handle_supply(
                &mut h.ctx(),
                SupplyInput {
                    session_id: "s-err".into(),
                    seq: 1,
                    post_snapshot: warm_snap,
                    native_candidates: Vec::new(),
                    fallback_symbols: Vec::new(),
                },
                now,
            ),
            EngineInstruction::Edit { .. }
        ));
        assert!(h.cache.contains_key("s-err", &warm_key));

        let ask_cancel = sample_ask(
            "s-err",
            2,
            cwd,
            "cat al",
            (4, 6),
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        let snap_cancel = ask_cancel.snapshot.clone();
        assert!(matches!(
            handle_ask(&mut h.ctx(), ask_cancel, now).0,
            EngineInstruction::Gather { seq: 2, .. }
        ));
        let SupplyPrep::Ready(prep_cancel) = prepare_supply(
            &mut h.ctx(),
            SupplyInput {
                session_id: "s-err".into(),
                seq: 2,
                post_snapshot: snap_cancel,
                native_candidates: Vec::new(),
                fallback_symbols: Vec::new(),
            },
            now,
        ) else {
            panic!("expected Ready");
        };
        assert_eq!(
            finish_supply(
                &mut h.ctx(),
                *prep_cancel,
                Some((dir.path().to_path_buf(), Err(CollectionError::Cancelled))),
            ),
            EngineInstruction::Nothing
        );

        let ask_err = sample_ask(
            "s-err",
            3,
            cwd,
            "cat al",
            (4, 6),
            CommandPosition::Argument,
            DialogueAction::Popup,
        );
        let snap_err = ask_err.snapshot.clone();
        assert!(matches!(
            handle_ask(&mut h.ctx(), ask_err, now).0,
            EngineInstruction::Gather { seq: 3, .. }
        ));
        let SupplyPrep::Ready(prep_limit) = prepare_supply(
            &mut h.ctx(),
            SupplyInput {
                session_id: "s-err".into(),
                seq: 3,
                post_snapshot: snap_err,
                native_candidates: Vec::new(),
                fallback_symbols: Vec::new(),
            },
            now,
        ) else {
            panic!("expected Ready");
        };
        assert_eq!(
            finish_supply(
                &mut h.ctx(),
                *prep_limit,
                Some((
                    dir.path().to_path_buf(),
                    Err(CollectionError::LimitExceeded)
                )),
            ),
            EngineInstruction::Clear
        );
        assert!(!h.cache.contains_key("s-err", &warm_key));
    }
}

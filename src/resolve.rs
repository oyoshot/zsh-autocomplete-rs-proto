//! Engine-led completion orchestration with typed dialogue state (`PendingGather`).

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::app::{App, CompletionSet};
use crate::cache::{CacheStoreEntry, CandidateCache, ReuseScope};
use crate::candidate::{Candidate, CandidateExtras};
use crate::config::{Config, Theme};
use crate::domain::{
    CommandPosition, ContextSupport, InsertionPayload, LexicalFacts, PayloadSpelling, QuoteState,
    TokenTopology,
};
pub use crate::domain::{DialogueAction, EngineInstruction, FallbackSymbol};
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

/// Validated Stage 2 supply that passed session, sequence, TTL, cancellation,
/// and Rule 8.2 (`pre_snapshot == post_snapshot`) checks and consumed its
/// `PendingGather` once.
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
        if !self.native_candidates.is_empty() {
            return None;
        }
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
struct DialogueSession {
    latest_seq: Option<u64>,
    session_epoch: u64,
    pending: Option<PendingGather>,
}

impl DialogueSession {
    fn new(session_epoch: u64) -> Self {
        Self {
            latest_seq: None,
            session_epoch,
            pending: None,
        }
    }

    fn cancel_pending(&mut self) {
        if let Some(pending) = self.pending.take() {
            pending.cancel_token.cancel();
        }
    }
}

/// Bounded per-session dialogue state registry.
#[derive(Debug)]
pub struct DialogueManager {
    sessions: HashMap<String, DialogueSession>,
    order: Vec<String>,
    max_sessions: usize,
}

impl Default for DialogueManager {
    fn default() -> Self {
        Self::new(MAX_DIALOGUE_SESSIONS)
    }
}

impl DialogueManager {
    pub fn new(max_sessions: usize) -> Self {
        Self {
            sessions: HashMap::new(),
            order: Vec::new(),
            max_sessions: max_sessions.max(1),
        }
    }

    #[cfg(test)]
    pub fn session_count(&self) -> usize {
        self.sessions.len()
    }

    #[cfg(test)]
    pub fn has_pending(&self, session_id: &str) -> bool {
        self.sessions
            .get(session_id)
            .is_some_and(|s| s.pending.is_some())
    }

    #[cfg(test)]
    pub fn active_cancel_token(&self, session_id: &str) -> Option<Arc<CancelToken>> {
        self.sessions
            .get(session_id)
            .and_then(|s| s.pending.as_ref())
            .map(|p| Arc::clone(&p.cancel_token))
    }

    pub fn pending_lexical(&self, session_id: &str, seq: u64) -> Option<LexicalFacts> {
        self.sessions
            .get(session_id)
            .and_then(|s| s.pending.as_ref())
            .filter(|p| p.ask.seq == seq)
            .map(|p| p.ask.lexical.clone())
    }

    pub fn is_seq_current(&self, session_id: &str, seq: u64) -> bool {
        self.sessions
            .get(session_id)
            .and_then(|s| s.latest_seq)
            .is_some_and(|latest| seq == latest)
    }

    pub fn nearest_pending_expiry(&self) -> Option<Instant> {
        self.sessions
            .values()
            .filter_map(|s| {
                s.pending
                    .as_ref()
                    .map(|p| p.created_at + PENDING_GATHER_TTL)
            })
            .min()
    }

    fn touch(&mut self, session_id: &str) {
        self.order.retain(|k| k != session_id);
        self.order.push(session_id.to_string());
    }

    /// Ensure `session_id` exists, returning any LRU-evicted session IDs so the
    /// daemon can cancel their offloaded worker jobs as well.
    fn ensure_session(
        &mut self,
        session_id: &str,
        session_epoch: u64,
        cache: &mut CandidateCache,
    ) -> Vec<String> {
        let mut evicted = Vec::new();
        if !self.sessions.contains_key(session_id) {
            let eviction_limit = self.order.len();
            for _ in 0..eviction_limit {
                if self.sessions.len() < self.max_sessions {
                    break;
                }
                let Some(oldest) = self.order.first().cloned() else {
                    break;
                };
                self.close_session(&oldest, cache);
                evicted.push(oldest);
            }
            self.sessions
                .insert(session_id.to_string(), DialogueSession::new(session_epoch));
            self.order.push(session_id.to_string());
        } else {
            self.touch(session_id);
        }
        evicted
    }

    /// Reap any `PendingGather` whose TTL has elapsed.
    pub fn reap_expired(&mut self, now: Instant) -> usize {
        let mut reaped = 0usize;
        for session in self.sessions.values_mut() {
            if session.pending.as_ref().is_some_and(|p| p.is_expired(now)) {
                session.cancel_pending();
                reaped += 1;
            }
        }
        reaped
    }

    /// Record cancellation high-water mark up to `seq` (even for unseen
    /// sessions) and cancel any pending gather up to `seq`.
    pub fn cancel_request(
        &mut self,
        session_id: &str,
        seq: u64,
        cache: &mut CandidateCache,
    ) -> Vec<String> {
        let evicted = self.ensure_session(session_id, 0, cache);
        if let Some(session) = self.sessions.get_mut(session_id) {
            session.latest_seq = Some(session.latest_seq.map_or(seq, |latest| latest.max(seq)));
            if session
                .pending
                .as_ref()
                .is_some_and(|pending| pending.ask.seq <= seq)
            {
                session.cancel_pending();
            }
        }
        evicted
    }

    /// Release all dialogue state, cancel active tokens, and evict cached
    /// candidate sets owned by `session_id`.
    pub fn close_session(&mut self, session_id: &str, cache: &mut CandidateCache) {
        if let Some(mut session) = self.sessions.remove(session_id) {
            session.cancel_pending();
        }
        self.order.retain(|k| k != session_id);
        cache.invalidate_session(session_id);
    }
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
    if lexical.prefix_to_cursor.chars().count() >= TYPO_RESCUE_MIN_CHARS {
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

fn cache_key_for_ask(
    snapshot: &Snapshot,
    lexical: &LexicalFacts,
    fs_options: FilesystemOptions,
) -> Option<String> {
    let buf = lexical.buffer.as_bytes();
    let before_word = &buf[..lexical.word_span.start];
    let after_cursor_in_word = &buf[lexical.cursor_byte..lexical.word_span.end];
    let after_word = &buf[lexical.word_span.end..];
    let cmd_ctx = lexical.command_context.as_deref().unwrap_or("").as_bytes();
    let fs_flags = [
        u8::from(fs_options.ignore_case),
        u8::from(fs_options.ignore_parent_case),
        u8::from(fs_options.include_hidden),
        u8::from(fs_options.absolute_insertion),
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
        &fs_flags,
    ])
}

/// Stage 1: Handle `Ask`, returning the instruction and any LRU-evicted session IDs.
pub fn handle_ask(
    ctx: &mut EngineContext<'_>,
    input: AskInput,
    now: Instant,
) -> (EngineInstruction, Vec<String>) {
    ctx.dialogues.reap_expired(now);

    if let Some(existing) = ctx.dialogues.sessions.get(&input.session_id)
        && existing
            .latest_seq
            .is_some_and(|latest| input.seq <= latest)
    {
        return (EngineInstruction::Nothing, Vec::new());
    }

    let evicted = ctx
        .dialogues
        .ensure_session(&input.session_id, input.session_epoch, ctx.cache);
    let epoch_changed = {
        let session = ctx
            .dialogues
            .sessions
            .get_mut(&input.session_id)
            .expect("session inserted");
        let epoch_changed = session.session_epoch != input.session_epoch;
        if epoch_changed {
            session.session_epoch = input.session_epoch;
        }
        session.latest_seq = Some(input.seq);
        session.cancel_pending();
        epoch_changed
    };
    if epoch_changed {
        ctx.cache.invalidate_session(&input.session_id);
    }

    if input.lexical.context_support == ContextSupport::NativeOnly {
        return (EngineInstruction::UseNative, evicted);
    }
    if input.lexical.is_blank_before_cursor() {
        return (EngineInstruction::Clear, evicted);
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
            ctx.config,
            ctx.theme,
            ctx.fuzzy,
            &input,
            entry.filesystem.to_vec(),
            &entry.candidates,
            entry.reuse_hash,
        );
        return (instr, evicted);
    }

    let seq = input.seq;
    let fallback_cmd_prefix = compute_fallback_cmd_prefix(&input.lexical);
    let session_id = input.session_id.clone();
    let pending = PendingGather {
        ask: input,
        cache_key,
        fallback_cmd_prefix: fallback_cmd_prefix.clone(),
        created_at: now,
        cancel_token: CancelToken::new(),
    };
    if let Some(session) = ctx.dialogues.sessions.get_mut(&session_id) {
        session.pending = Some(pending);
    }
    (
        EngineInstruction::Gather {
            seq,
            fallback_cmd_prefix,
        },
        evicted,
    )
}

/// Stage 2a: Validate session, sequence, TTL, cancellation, and Rule 8.2 before
/// any filesystem I/O or worker offload, consuming `PendingGather` once.
pub fn prepare_supply(ctx: &mut EngineContext<'_>, input: SupplyInput, now: Instant) -> SupplyPrep {
    ctx.dialogues.reap_expired(now);

    let pending = {
        let Some(session) = ctx.dialogues.sessions.get_mut(&input.session_id) else {
            return SupplyPrep::Immediate(EngineInstruction::Clear);
        };
        let Some(active) = session.pending.as_ref() else {
            return SupplyPrep::Immediate(EngineInstruction::Nothing);
        };
        if input.seq != active.ask.seq {
            return SupplyPrep::Immediate(EngineInstruction::Nothing);
        }
        session.pending.take().expect("checked Some")
    };

    if pending.cancel_token.is_cancelled() {
        return SupplyPrep::Immediate(EngineInstruction::Nothing);
    }

    if pending.ask.snapshot != input.post_snapshot {
        return SupplyPrep::Immediate(EngineInstruction::Clear);
    }

    let mut native_candidates = input.native_candidates;
    Candidate::dedup_in_place(&mut native_candidates);

    let fallback_symbols = if pending.fallback_cmd_prefix.is_some() {
        input.fallback_symbols
    } else {
        Vec::new()
    };

    let fs_query = if native_candidates.is_empty() {
        let cwd_str = std::str::from_utf8(&pending.ask.snapshot.cwd).ok();
        let home_str = std::str::from_utf8(&pending.ask.snapshot.home)
            .ok()
            .filter(|s| !s.is_empty());
        cwd_str.and_then(|cwd| {
            FilesystemQuery::from_lexical(
                &pending.ask.lexical,
                Path::new(cwd),
                home_str.map(Path::new),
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

    if pending.cancel_token.is_cancelled()
        || !ctx
            .dialogues
            .is_seq_current(&pending.ask.session_id, pending.ask.seq)
    {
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
                    ctx.cache.remove(key);
                }
                return match pending.ask.action {
                    DialogueAction::Popup => EngineInstruction::Clear,
                    DialogueAction::Tab => EngineInstruction::UseNative,
                };
            }
        }
    }

    if native_candidates.is_empty() && file_candidates.is_empty() && !fallback_symbols.is_empty() {
        let prefix = pending.ask.lexical.prefix_to_cursor.as_str();
        let make_symbol_candidate = |s: &FallbackSymbol, kind: String| Candidate {
            text: s.name.clone(),
            description: s.kind.clone(),
            kind,
            extras: Some(Box::new(CandidateExtras {
                spelling: Some(PayloadSpelling::Unquoted),
                ..Default::default()
            })),
            ..Candidate::default()
        };
        let prefix_matches: Vec<Candidate> = fallback_symbols
            .iter()
            .filter(|s| s.name.starts_with(prefix))
            .map(|s| make_symbol_candidate(s, s.kind.clone()))
            .collect();
        if !prefix_matches.is_empty() {
            native_candidates = prefix_matches;
        } else if prefix.chars().count() >= TYPO_RESCUE_MIN_CHARS {
            native_candidates = fallback_symbols
                .iter()
                .map(|s| make_symbol_candidate(s, format!("{}_rescue", s.kind)))
                .collect();
        }
        Candidate::dedup_in_place(&mut native_candidates);
        reuse_scope = ReuseScope::ExactSnapshotOnly { external_dir: None };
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

    if is_cancelled() {
        return EngineInstruction::Nothing;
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
        ctx.config,
        ctx.theme,
        ctx.fuzzy,
        &pending.ask,
        arc_files.to_vec(),
        &arc_native,
        reuse_hash,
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

fn compute_candidates_hash(native: &[Candidate], files: &[Candidate]) -> u64 {
    let mut hasher = Fnv1aHasher::default();
    for c in native.iter().chain(files.iter()) {
        hasher.write(&c.text.len().to_le_bytes());
        hasher.write(c.text.as_bytes());
        hasher.write(&c.kind.len().to_le_bytes());
        hasher.write(c.kind.as_bytes());
        hasher.write(&c.description.len().to_le_bytes());
        hasher.write(c.description.as_bytes());
    }
    hasher.finish()
}

pub(crate) fn render_popup_frame(
    app: &mut App,
    theme: &Theme,
    candidates_hash: u64,
) -> io::Result<(Vec<u8>, String)> {
    let (scroll_bytes, _) = ui::render::scroll_for_popup(app);
    let cursor_row_final = app.cursor_row;
    let filtered_count = app.filtered_indices().len();
    let selected_original_idx = app.selected_original_idx();
    let (mut tty_bytes, popup) = ui::render::render_popup_to_bytes(app, theme)?;
    let reuse_token = compute_reuse_token_with_hash(&app.prefix, candidates_hash, app, &popup);
    if !scroll_bytes.is_empty() {
        let mut combined = scroll_bytes;
        combined.append(&mut tty_bytes);
        tty_bytes = combined;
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

fn finalize_candidates(
    config: &Config,
    theme: &Theme,
    fuzzy: &mut FuzzyMatcher,
    ask: &AskInput,
    file_candidates: Vec<Candidate>,
    native_candidates: &[Candidate],
    candidates_hash: u64,
) -> EngineInstruction {
    let command_position = ask.lexical.command_position.is_command_word();
    let set = CompletionSet::from_parsed(
        config,
        file_candidates,
        native_candidates,
        command_position,
        ask.lexical.command_context.as_deref(),
    );
    if set.is_empty() {
        return match ask.action {
            DialogueAction::Popup => EngineInstruction::Clear,
            DialogueAction::Tab => EngineInstruction::UseNative,
        };
    }

    let taken_fuzzy = std::mem::take(fuzzy);
    let mut app = set.into_app(
        ask.lexical.prefix_to_cursor.clone(),
        ask.cursor_row,
        ask.cursor_col,
        ask.term_cols,
        ask.term_rows,
        taken_fuzzy,
    );

    if app.filtered_indices().is_empty() {
        *fuzzy = app.take_fuzzy();
        return match ask.action {
            DialogueAction::Popup => EngineInstruction::Clear,
            DialogueAction::Tab => EngineInstruction::UseNative,
        };
    }

    if ask.action == DialogueAction::Tab
        && ask.accept_single
        && !app.match_mode().is_overshoot()
        && app.filtered_indices().len() == 1
    {
        app.select_first();
        if let Some(candidate) = app.selected_candidate() {
            let span = candidate
                .replace_span()
                .filter(|s| s.validate_in(&ask.lexical.buffer).is_ok())
                .unwrap_or(ask.lexical.word_span);
            let payload =
                candidate.resolve_insertion_payload(&config.suffixes, command_position, false);
            let chain = match &payload {
                InsertionPayload::UnquotedLiteral { text, suffix } => {
                    suffix.ends_with(|c| c == ' ' || std::path::is_separator(c))
                        || (candidate.base_kind() == "directory"
                            && suffix.is_empty()
                            && text.ends_with(std::path::is_separator))
                }
                InsertionPayload::PreQuotedNative { text }
                | InsertionPayload::LiteralWithCursor { text, .. } => {
                    text.ends_with(|c| c == ' ' || std::path::is_separator(c))
                }
            };
            *fuzzy = app.take_fuzzy();
            return EngineInstruction::Edit {
                span,
                encoding: ask.lexical.offset_encoding,
                payload,
                chain,
                execute: false,
            };
        }
    }

    if !app.popup_fits() {
        *fuzzy = app.take_fuzzy();
        return match ask.action {
            DialogueAction::Popup => EngineInstruction::Clear,
            DialogueAction::Tab => EngineInstruction::UseNative,
        };
    }

    let rendered = render_popup_frame(&mut app, theme, candidates_hash);
    *fuzzy = app.take_fuzzy();
    match rendered {
        Ok((tty_bytes, metadata)) => EngineInstruction::Draw {
            tty_bytes,
            metadata,
        },
        Err(_) => EngineInstruction::Clear,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{EditSpan, OffsetEncoding};

    fn sample_snapshot(session: &str, cwd: &str, before: &str) -> Snapshot {
        Snapshot::from_fields(
            ["zsh", session, cwd, "/home/u", "on:on:off", before, ""]
                .map(|s| s.as_bytes().to_vec()),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn sample_ask(
        session_id: &str,
        seq: u64,
        cwd: &str,
        buffer: &str,
        word_start: usize,
        word_end: usize,
        cmd_pos: CommandPosition,
        action: DialogueAction,
    ) -> AskInput {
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
            4,
            6,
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
            4,
            7,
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
    fn rule_8_2_discards_gather_when_post_snapshot_drifts() {
        let mut h = Harness::new();
        let now = Instant::now();
        let ask = sample_ask(
            "s1",
            1,
            "/dir-a",
            "git st",
            4,
            6,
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
            0,
            3,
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
            5,
            8,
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
    fn per_candidate_edit_span_overrides_word_span_on_single_accept() {
        let mut h = Harness::new();
        let now = Instant::now();
        let ask = sample_ask(
            "s1",
            1,
            "/tmp",
            "tool --mode=fa",
            5,
            14,
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        let snap = ask.snapshot.clone();
        assert!(matches!(
            handle_ask(&mut h.ctx(), ask, now).0,
            EngineInstruction::Gather { .. }
        ));

        let mut cand = Candidate::parse_line("fast\tmode\t");
        cand.set_replace_span(Some(EditSpan { start: 12, end: 14 }));
        cand.set_prematched_for_query(Some(Arc::from("--mode=fa")));
        let supply = SupplyInput {
            session_id: "s1".into(),
            seq: 1,
            post_snapshot: snap,
            native_candidates: vec![cand],
            fallback_symbols: Vec::new(),
        };
        let out = handle_supply(&mut h.ctx(), supply, now + Duration::from_millis(5));
        assert_eq!(
            out,
            EngineInstruction::Edit {
                span: EditSpan { start: 12, end: 14 },
                encoding: OffsetEncoding::Utf8Bytes,
                payload: InsertionPayload::PreQuotedNative {
                    text: "fast".into(),
                },
                chain: false,
                execute: false,
            }
        );
    }

    #[test]
    fn pending_gather_ttl_and_session_bounds_are_enforced() {
        let mut h = Harness::new();
        let now = Instant::now();
        h.dialogues = DialogueManager::new(2);

        let a1 = sample_ask(
            "s1",
            1,
            "/tmp",
            "git st",
            4,
            6,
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
                4,
                6,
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
                4,
                6,
                CommandPosition::Argument,
                DialogueAction::Popup,
            ),
            now,
        );
        assert_eq!(evicted, vec!["s1"]);
        assert_eq!(h.dialogues.session_count(), 2);
        assert!(tok1.is_cancelled());

        let expired_time = now + PENDING_GATHER_TTL + Duration::from_millis(1);
        let res = handle_supply(
            &mut h.ctx(),
            SupplyInput {
                session_id: "s2".into(),
                seq: 1,
                post_snapshot: snap2,
                native_candidates: vec![Candidate::parse_line("status\t\t")],
                fallback_symbols: Vec::new(),
            },
            expired_time,
        );
        assert_eq!(res, EngineInstruction::Nothing);
    }

    #[test]
    fn cancel_before_first_ask_blocks_delayed_ask_and_stale_ask_preserves_epoch() {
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
                    4,
                    6,
                    CommandPosition::Argument,
                    DialogueAction::Popup,
                ),
                now,
            )
            .0,
            EngineInstruction::Nothing
        );

        let mut ask2 = sample_ask(
            "s1",
            2,
            "/tmp",
            "git st",
            4,
            6,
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

        let mut stale_ask = sample_ask(
            "s1",
            1,
            "/tmp",
            "git st",
            4,
            6,
            CommandPosition::Argument,
            DialogueAction::Popup,
        );
        stale_ask.session_epoch = 1;
        assert_eq!(
            handle_ask(&mut h.ctx(), stale_ask, now + Duration::from_millis(2)).0,
            EngineInstruction::Nothing
        );
        assert_eq!(h.cache.len(), 1);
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
            4,
            4,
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
            4,
            5,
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
            4,
            5,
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
            4,
            4,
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
    fn small_terminal_tab_still_accepts_single_and_falls_back_to_use_native_for_multiple() {
        let mut h = Harness::new();
        let now = Instant::now();

        let mut ask1 = sample_ask(
            "s1",
            1,
            "/tmp",
            "git st",
            4,
            6,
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
            4,
            5,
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
    }

    #[test]
    fn dialogue_manager_lifecycle_helpers_and_supply_edge_cases() {
        let mut h = Harness::new();
        h.dialogues = DialogueManager::new(2);
        let now = Instant::now();
        assert!(h.dialogues.nearest_pending_expiry().is_none());
        assert!(!h.dialogues.is_seq_current("s1", 1));

        // 1. Two sessions with pending gathers -> touch s1 -> adding s3 evicts s2 (not s1).
        let ask1 = sample_ask(
            "s1",
            1,
            "/tmp",
            "git st",
            4,
            6,
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        let snap1 = ask1.snapshot.clone();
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
            4,
            6,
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

        // Touch s1 via seq=2 so s2 is oldest; adding s3 evicts s2 and preserves s1.
        let ask1_b = sample_ask(
            "s1",
            2,
            "/tmp",
            "git st",
            4,
            6,
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        let snap1_b = ask1_b.snapshot.clone();
        assert!(matches!(
            handle_ask(&mut h.ctx(), ask1_b, now).0,
            EngineInstruction::Gather { seq: 2, .. }
        ));
        let ask3 = sample_ask(
            "s3",
            1,
            "/tmp",
            "git st",
            4,
            6,
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        let (_, evicted) = handle_ask(&mut h.ctx(), ask3, now);
        assert_eq!(evicted, vec!["s2".to_string()]);
        assert!(h.dialogues.is_seq_current("s1", 2));
        assert!(!h.dialogues.is_seq_current("s2", 1));

        // cancel_request with seq < pending leaves pending active; seq == pending cancels it;
        // seq < latest_seq does not lower latest_seq.
        h.dialogues.cancel_request("s1", 1, &mut h.cache);
        assert!(h.dialogues.pending_lexical("s1", 2).is_some());
        assert!(h.dialogues.is_seq_current("s1", 2));
        h.dialogues.cancel_request("s1", 2, &mut h.cache);
        assert!(h.dialogues.pending_lexical("s1", 2).is_none());

        // close_session removes only the named session and preserves s3 in order.
        h.dialogues.close_session("s1", &mut h.cache);
        assert!(h.dialogues.is_seq_current("s3", 1));
        assert_eq!(h.dialogues.order, vec!["s3".to_string()]);

        // Distinct asks produce distinct cache keys (no constant-key collision).
        let ask_k1 = sample_ask(
            "s3",
            1,
            "/tmp",
            "git st",
            4,
            6,
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        let ask_k2 = sample_ask(
            "s3",
            1,
            "/var",
            "git st",
            4,
            6,
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        assert_ne!(
            cache_key_for_ask(&ask_k1.snapshot, &ask_k1.lexical, ask_k1.fs_options),
            cache_key_for_ask(&ask_k2.snapshot, &ask_k2.lexical, ask_k2.fs_options),
        );

        // cancel_request raises latest_seq when seq > latest and keeps latest when seq < latest.
        h.dialogues.cancel_request("s3", 5, &mut h.cache);
        assert!(h.dialogues.is_seq_current("s3", 5));
        h.dialogues.cancel_request("s3", 3, &mut h.cache);
        assert!(h.dialogues.is_seq_current("s3", 5));

        // PreparedSupply accessors and offload_dir_target + finish_supply stale seq guard.
        let work = tempfile::tempdir().unwrap();
        std::fs::write(work.path().join("only.txt"), "").unwrap();
        let cwd = work.path().to_str().unwrap();
        let mut fs_ask = sample_ask(
            "s3",
            10,
            cwd,
            "cat ~/on",
            4,
            8,
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        fs_ask.snapshot.home = cwd.as_bytes().to_vec();
        let fs_snap = fs_ask.snapshot.clone();
        assert!(matches!(
            handle_ask(&mut h.ctx(), fs_ask, now).0,
            EngineInstruction::Gather { seq: 10, .. }
        ));
        let prep = prepare_supply(
            &mut h.ctx(),
            SupplyInput {
                session_id: "s3".into(),
                seq: 10,
                post_snapshot: fs_snap.clone(),
                native_candidates: Vec::new(),
                fallback_symbols: Vec::new(),
            },
            now,
        );
        let SupplyPrep::Ready(prepared) = prep else {
            panic!("expected Ready");
        };
        assert_eq!(prepared.session_id(), "s3");
        assert_eq!(prepared.seq(), 10);
        assert_eq!(
            prepared.offload_dir_target().map(|(p, _)| p),
            Some(work.path().to_path_buf())
        );

        // Superseding seq makes finish_supply return Nothing even if token wasn't cancelled yet.
        let mut stale_ask = sample_ask(
            "s3",
            11,
            cwd,
            "cat on",
            4,
            6,
            CommandPosition::Argument,
            DialogueAction::Tab,
        );
        stale_ask.snapshot.home = Vec::new();
        let _ = handle_ask(&mut h.ctx(), stale_ask, now);
        assert_eq!(
            finish_supply(&mut h.ctx(), *prepared, None),
            EngineInstruction::Nothing
        );

        // compute_fallback_cmd_prefix guards.
        for (mut lex, expected) in [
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
            let _ = &mut lex;
            assert_eq!(compute_fallback_cmd_prefix(&lex), expected);
        }

        // compute_candidates_hash differs for different candidate descriptions/text.
        let h1 = compute_candidates_hash(&[Candidate::parse_line("a\td1\tfile")], &[]);
        let h2 = compute_candidates_hash(&[Candidate::parse_line("a\td2\tfile")], &[]);
        assert_ne!(h1, h2);
        assert_ne!(h1, 0);
        assert_ne!(h1, 1);

        // Fallback symbol preserves description and Unquoted spelling; near bottom row prepends scroll bytes.
        let mut cmd_ask = sample_ask(
            "s3",
            12,
            cwd,
            "git",
            0,
            3,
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
                // Near bottom of 24-row terminal, scroll_for_popup emits CSI nS scroll sequence before popup.
                assert!(tty_bytes.starts_with(b"\x1b["), "got: {rendered:?}");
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
            0,
            3,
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
                span: EditSpan { start: 0, end: 3 },
                encoding: OffsetEncoding::Utf8Bytes,
                payload: InsertionPayload::PreQuotedNative {
                    text: "git ".into(),
                },
                chain: true,
                execute: false,
            }
        );

        // Non-empty file_candidates suppresses fallback_symbols; empty FS collection does not cache empty.
        let empty_fs_ask = sample_ask(
            "s3",
            14,
            cwd,
            "cat zzz",
            4,
            7,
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

        // Epoch change invalidates prior session cache entries; same epoch preserves them.
        let mut ep_ask = sample_ask(
            "s3",
            15,
            cwd,
            "cat on",
            4,
            6,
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
                    post_snapshot: ep_snap.clone(),
                    native_candidates: Vec::new(),
                    fallback_symbols: Vec::new(),
                },
                now,
            ),
            EngineInstruction::Edit { .. }
        ));
        // Overshoot rescue hits cached "only.txt" for "only.txtx" without overwriting the cached entry.
        let over_ask = sample_ask(
            "s3",
            16,
            cwd,
            "cat only.txtx",
            4,
            13,
            CommandPosition::Argument,
            DialogueAction::Popup,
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
        // Same epoch still hits original "cat on" cache entry (wasn't overwritten by rescue).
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

        // Chain rules across UnquotedLiteral (root "/", slash suffix, non-space suffix,
        // non-directory ending with "/") and PreQuotedNative (slash, space, plain).
        let run_single = |h: &mut Harness, seq: u64, buf: &str, start: usize, cand: Candidate| {
            let mut a = sample_ask(
                "s3",
                seq,
                cwd,
                buf,
                start,
                buf.len(),
                CommandPosition::Argument,
                DialogueAction::Tab,
            );
            a.session_epoch = 2;
            let snap = a.snapshot.clone();
            assert!(matches!(
                handle_ask(&mut h.ctx(), a, now).0,
                EngineInstruction::Gather { .. }
            ));
            handle_supply(
                &mut h.ctx(),
                SupplyInput {
                    session_id: "s3".into(),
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
            run_single(&mut h, 19, "cd /", 3, root_cand),
            EngineInstruction::Edit { chain: true, .. }
        ));
        let mut colon_cand = Candidate::parse_line("key\t\t");
        colon_cand.extras = Some(Box::new(CandidateExtras {
            spelling: Some(PayloadSpelling::Unquoted),
            explicit_suffix: Some(":".into()),
            ..Default::default()
        }));
        assert!(matches!(
            run_single(&mut h, 20, "cmd ke", 4, colon_cand),
            EngineInstruction::Edit { chain: false, .. }
        ));
        let mut dir_slash = Candidate::parse_line("sub\t\tdirectory");
        dir_slash.extras = Some(Box::new(CandidateExtras {
            spelling: Some(PayloadSpelling::Unquoted),
            ..Default::default()
        }));
        assert!(matches!(
            run_single(&mut h, 21, "cd su", 3, dir_slash),
            EngineInstruction::Edit { chain: true, .. }
        ));
        let mut file_slash_text = Candidate::parse_line("weird/\t\tfile");
        file_slash_text.extras = Some(Box::new(CandidateExtras {
            spelling: Some(PayloadSpelling::Unquoted),
            explicit_suffix: Some(":".into()),
            ..Default::default()
        }));
        assert!(matches!(
            run_single(&mut h, 22, "cmd we", 4, file_slash_text),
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
            run_single(&mut h, 23, "cd ba", 3, dir_no_slash),
            EngineInstruction::Edit { chain: false, .. }
        ));
        h.config.suffixes = saved_suffixes;
        assert!(matches!(
            run_single(
                &mut h,
                24,
                "cd di",
                3,
                Candidate::parse_line("dir\t\tdirectory")
            ),
            EngineInstruction::Edit { chain: true, .. }
        ));
        assert!(matches!(
            run_single(&mut h, 25, "cmd pl", 4, Candidate::parse_line("plain\t\t")),
            EngineInstruction::Edit { chain: false, .. }
        ));

        let _ = snap1;
        let _ = snap1_b;
    }
}

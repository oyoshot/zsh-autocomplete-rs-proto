use crate::candidate::Candidate;
use crate::config::{Config, DEFAULT_MAX_ROWS, KindOrder};
use crate::fuzzy::{FuzzyMatcher, MatchMode};
use crate::ui::popup::Popup;
use std::collections::HashMap;
use std::ops::Deref;
use std::sync::Arc;

struct CachedFilter {
    indices: Vec<usize>,
    mode: MatchMode,
}

pub(crate) enum InitialFilter {
    TypedPrefix(String),
    CommonPrefix(String),
    CollectedFiles(String),
}

impl InitialFilter {
    fn for_completion(prefix: String, expand_common_prefix: bool, collected_files: bool) -> Self {
        if collected_files {
            Self::CollectedFiles(prefix)
        } else if expand_common_prefix {
            Self::CommonPrefix(prefix)
        } else {
            Self::TypedPrefix(prefix)
        }
    }
}

/// Selection and scroll position over a list of `len` rows, of which at most
/// `max_visible` are shown.
///
/// Every operation keeps `is_valid` true. Changing `len` requires `reset`
/// and changing `max_visible` requires `clamp`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Viewport {
    selected: Option<usize>,
    scroll_offset: usize,
}

impl Viewport {
    /// The window shows at least one row and never scrolls past the last
    /// full page. A selected row exists and lies inside the window; without
    /// one the window is at the top.
    #[cfg(test)]
    fn is_valid(self, len: usize, max_visible: usize) -> bool {
        max_visible >= 1
            && self.scroll_offset <= len.saturating_sub(max_visible)
            && match self.selected {
                None => self.scroll_offset == 0,
                Some(sel) => {
                    sel < len && sel >= self.scroll_offset && sel - self.scroll_offset < max_visible
                }
            }
    }

    fn reset(&mut self) {
        *self = Self::default();
    }

    fn move_down(&mut self, len: usize, max_visible: usize) {
        if len == 0 {
            return;
        }
        let sel = match self.selected {
            None => 0,
            Some(s) if s + 1 < len => s + 1,
            Some(_) => {
                self.scroll_offset = 0;
                0
            }
        };
        self.selected = Some(sel);
        if sel >= self.scroll_offset + max_visible {
            self.scroll_offset = sel + 1 - max_visible;
        }
    }

    fn move_up(&mut self, len: usize, max_visible: usize) {
        if len == 0 {
            return;
        }
        let sel = match self.selected {
            None | Some(0) => {
                let last = len - 1;
                self.scroll_offset = last.saturating_sub(max_visible.saturating_sub(1));
                last
            }
            Some(s) => s - 1,
        };
        self.selected = Some(sel);
        if sel < self.scroll_offset {
            self.scroll_offset = sel;
        }
    }

    fn page_down(&mut self, len: usize, max_visible: usize) {
        if len == 0 {
            return;
        }
        let cur = self.selected.unwrap_or(0);
        let sel = cur.saturating_add(max_visible).min(len - 1);
        self.selected = Some(sel);
        if sel >= self.scroll_offset + max_visible {
            self.scroll_offset = sel + 1 - max_visible;
        }
    }

    fn page_up(&mut self, len: usize, max_visible: usize) {
        if len == 0 {
            return;
        }
        let cur = self.selected.unwrap_or(0);
        let sel = cur.saturating_sub(max_visible);
        self.selected = Some(sel);
        if sel < self.scroll_offset {
            self.scroll_offset = sel;
        }
    }

    fn select_first(&mut self, len: usize) {
        self.selected = (len > 0).then_some(0);
        self.scroll_offset = 0;
    }

    fn select(&mut self, idx: usize, len: usize, max_visible: usize) {
        if idx >= len {
            return;
        }
        self.selected = Some(idx);
        if idx < self.scroll_offset {
            self.scroll_offset = idx;
        } else if idx >= self.scroll_offset + max_visible {
            self.scroll_offset = idx + 1 - max_visible;
        }
    }

    /// Restores validity after `len` or `max_visible` changed.
    fn clamp(&mut self, len: usize, max_visible: usize) {
        if len == 0 {
            self.reset();
            return;
        }

        self.scroll_offset = self.scroll_offset.min(len.saturating_sub(max_visible));

        if let Some(sel) = self.selected {
            let sel = sel.min(len - 1);
            self.selected = Some(sel);

            if sel < self.scroll_offset {
                self.scroll_offset = sel;
            }

            if sel >= self.scroll_offset + max_visible {
                self.scroll_offset = sel + 1 - max_visible;
            }
        }
    }

    fn visible_range(self, len: usize, max_visible: usize) -> std::ops::Range<usize> {
        self.scroll_offset..(self.scroll_offset + max_visible).min(len)
    }
}

enum CandidateStorage {
    Owned(Vec<Candidate>),
    Shared(Arc<[Candidate]>),
}

impl Deref for CandidateStorage {
    type Target = [Candidate];

    fn deref(&self) -> &[Candidate] {
        match self {
            Self::Owned(v) => v,
            Self::Shared(s) => s,
        }
    }
}

/// The candidates for one completion request: files the engine collected,
/// the shell's native candidates and the abbreviations eligible at the
/// cursor, ranked with the kind order for the same position.
pub struct CompletionSet {
    candidates: CandidateStorage,
    kind_order: KindOrder,
    collected_files: bool,
    expand_common_prefix: bool,
    max_rows: usize,
}

impl CompletionSet {
    pub fn new(
        config: &Config,
        native_tsv: &str,
        command_position: bool,
        command_context: Option<&str>,
    ) -> Self {
        Self::with_files(
            config,
            Vec::new(),
            native_tsv,
            command_position,
            command_context,
        )
    }

    /// Like `new`, with the files the engine collected for this request.
    pub fn with_files(
        config: &Config,
        files: Vec<Candidate>,
        native_tsv: &str,
        command_position: bool,
        command_context: Option<&str>,
    ) -> Self {
        let collected_files = !files.is_empty();
        let mut candidates = files;
        candidates.extend(Candidate::parse_lines_dedup(native_tsv));
        candidates.extend(
            config
                .abbreviations
                .iter()
                .filter(|abbr| abbr.is_available_at(command_position, command_context))
                .map(Candidate::from),
        );
        Self {
            candidates: CandidateStorage::Owned(candidates),
            kind_order: config.kind_order.at_position(command_position),
            collected_files,
            expand_common_prefix: config.auto_insert_unambiguous,
            max_rows: config.max_rows,
        }
    }

    /// Build a completion set from shared pre-parsed candidates without
    /// reparsing TSV lines. Reuses the backing `Arc<[Candidate]>` without
    /// cloning individual candidates whenever no merging is required.
    pub fn from_shared(
        config: &Config,
        files: Arc<[Candidate]>,
        native: Arc<[Candidate]>,
        command_position: bool,
        command_context: Option<&str>,
    ) -> Self {
        let collected_files = !files.is_empty();
        let has_abbrs = config
            .abbreviations
            .iter()
            .any(|abbr| abbr.is_available_at(command_position, command_context));
        let candidates = if !has_abbrs && files.is_empty() {
            CandidateStorage::Shared(native)
        } else if !has_abbrs && native.is_empty() {
            CandidateStorage::Shared(files)
        } else {
            let mut merged = Vec::with_capacity(files.len() + native.len());
            merged.extend_from_slice(&files);
            merged.extend_from_slice(&native);
            if has_abbrs {
                merged.extend(
                    config
                        .abbreviations
                        .iter()
                        .filter(|abbr| abbr.is_available_at(command_position, command_context))
                        .map(Candidate::from),
                );
            }
            CandidateStorage::Owned(merged)
        };
        Self {
            candidates,
            kind_order: config.kind_order.at_position(command_position),
            collected_files,
            expand_common_prefix: config.auto_insert_unambiguous,
            max_rows: config.max_rows,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.candidates.is_empty()
    }

    /// Builds the popup state for the typed `prefix`, with the configured
    /// row limit. `fuzzy` is reused for its cached matcher; its kind order is
    /// replaced by this set's position-resolved order.
    ///
    /// The filter starts at the candidates' common prefix only when
    /// `auto_insert_unambiguous` is on and no files were collected. Otherwise
    /// it stays at the typed prefix, so cancel and passthrough never return
    /// more than the user typed.
    pub fn into_app(
        self,
        prefix: String,
        cursor_row: u16,
        cursor_col: u16,
        term_cols: u16,
        term_rows: u16,
        fuzzy: FuzzyMatcher,
    ) -> App {
        App::from_storage(
            self.candidates,
            InitialFilter::for_completion(prefix, self.expand_common_prefix, self.collected_files),
            cursor_row,
            cursor_col,
            term_cols,
            term_rows,
            fuzzy.with_kind_order(self.kind_order),
        )
        .with_max_rows(self.max_rows)
    }
}

pub struct App {
    // Nothing changes `all_candidates` after construction, and only `type_char`
    // and `backspace` change `filter_text`, so `cached_filters` stays valid.
    all_candidates: CandidateStorage,
    filtered_indices: Vec<usize>,
    // Unbounded; typical session produces few unique queries so no eviction needed
    cached_filters: HashMap<String, CachedFilter>,
    match_mode: MatchMode,
    filter_text: String,
    viewport: Viewport,
    /// Candidate rows shown at most, as configured.
    max_rows: usize,
    /// Candidate rows shown: `max_rows`, or fewer in a short terminal.
    max_visible: usize,
    pub cursor_row: u16,
    pub cursor_col: u16,
    pub term_cols: u16,
    pub term_rows: u16,
    pub prefix: String,
    fuzzy: FuzzyMatcher,
    /// The parent directory, ending in `/`, shared by every path candidate.
    shared_dir: String,
}

impl App {
    /// Bytes at the start of `candidate.text` that the popup does not show:
    /// the shared parent directory of path candidates, as far as the filter
    /// label shows it, so that no hidden directory goes unseen.
    pub fn hidden_len(&self, candidate: &Candidate) -> usize {
        if !is_path(candidate) {
            return 0;
        }
        let shown = common_prefix_len(&self.shared_dir, [self.filter_text.as_str()], |a, b| a == b);
        through_last_slash(&self.shared_dir, shown)
    }

    /// The part of `candidate.text` that the popup shows.
    pub fn display_text<'a>(&self, candidate: &'a Candidate) -> &'a str {
        &candidate.text[self.hidden_len(candidate)..]
    }

    pub(crate) fn kind_order(&self) -> crate::config::KindOrder {
        self.fuzzy.kind_order()
    }

    pub fn new(
        candidates: Vec<Candidate>,
        prefix: String,
        cursor_row: u16,
        cursor_col: u16,
    ) -> Self {
        let (term_cols, term_rows) = crossterm::terminal::size().unwrap_or((80, 24));
        Self::new_with_term_size(
            candidates, prefix, cursor_row, cursor_col, term_cols, term_rows,
        )
    }

    pub fn new_with_term_size(
        candidates: Vec<Candidate>,
        prefix: String,
        cursor_row: u16,
        cursor_col: u16,
        term_cols: u16,
        term_rows: u16,
    ) -> Self {
        Self::new_with_matcher(
            candidates,
            prefix,
            cursor_row,
            cursor_col,
            term_cols,
            term_rows,
            FuzzyMatcher::new(),
        )
    }

    pub fn new_with_matcher(
        candidates: Vec<Candidate>,
        prefix: String,
        cursor_row: u16,
        cursor_col: u16,
        term_cols: u16,
        term_rows: u16,
        fuzzy: FuzzyMatcher,
    ) -> Self {
        Self::new_with_initial_filter(
            candidates,
            InitialFilter::CommonPrefix(prefix),
            cursor_row,
            cursor_col,
            term_cols,
            term_rows,
            fuzzy,
        )
    }

    pub(crate) fn new_with_initial_filter(
        candidates: Vec<Candidate>,
        initial_filter: InitialFilter,
        cursor_row: u16,
        cursor_col: u16,
        term_cols: u16,
        term_rows: u16,
        fuzzy: FuzzyMatcher,
    ) -> Self {
        Self::from_storage(
            CandidateStorage::Owned(candidates),
            initial_filter,
            cursor_row,
            cursor_col,
            term_cols,
            term_rows,
            fuzzy,
        )
    }

    fn from_storage(
        candidates: CandidateStorage,
        initial_filter: InitialFilter,
        cursor_row: u16,
        cursor_col: u16,
        term_cols: u16,
        term_rows: u16,
        fuzzy: FuzzyMatcher,
    ) -> Self {
        let term_cols = term_cols.max(1);
        let term_rows = term_rows.max(1);
        let cursor_row = cursor_row.min(term_rows.saturating_sub(1));
        let cursor_col = cursor_col.min(term_cols.saturating_sub(1));

        let collected_files = matches!(initial_filter, InitialFilter::CollectedFiles(_));
        let (prefix, filter_text) = match initial_filter {
            InitialFilter::TypedPrefix(prefix) | InitialFilter::CollectedFiles(prefix) => {
                let filter_text = prefix.clone();
                (prefix, filter_text)
            }
            InitialFilter::CommonPrefix(prefix) => {
                let filter_text = compute_common_prefix(&candidates, &prefix);
                (prefix, filter_text)
            }
        };
        let shared_dir = shared_parent_dir(&candidates);
        let mut app = App {
            all_candidates: candidates,
            filtered_indices: Vec::new(),
            cached_filters: HashMap::new(),
            match_mode: MatchMode::default(),
            filter_text,
            viewport: Viewport::default(),
            max_rows: DEFAULT_MAX_ROWS,
            max_visible: DEFAULT_MAX_ROWS,
            cursor_row,
            cursor_col,
            term_cols,
            term_rows,
            prefix,
            fuzzy,
            shared_dir,
        };
        app.sync_max_visible();
        app.update_filter_with_scope(None, collected_files);
        app
    }

    fn update_filter_with_scope(&mut self, fuzzy_scope: Option<&[usize]>, collected_files: bool) {
        let mut result =
            self.fuzzy
                .filter_with_mode(&self.all_candidates, &self.filter_text, fuzzy_scope);
        if collected_files {
            self.fuzzy.include_collected_files(
                &self.all_candidates,
                &self.filter_text,
                &mut result.matches,
            );
        }
        self.filtered_indices = result
            .matches
            .into_iter()
            .map(|s| s.candidate_idx)
            .collect();
        self.match_mode = result.mode;
        self.viewport.reset();
        self.cache_current_filter();
    }

    fn cache_current_filter(&mut self) {
        self.cached_filters.insert(
            self.filter_text.clone(),
            CachedFilter {
                indices: self.filtered_indices.clone(),
                mode: self.match_mode,
            },
        );
    }

    fn restore_cached_filter(&mut self) -> bool {
        let Some(cached) = self.cached_filters.get(&self.filter_text) else {
            return false;
        };
        self.filtered_indices = cached.indices.clone();
        self.match_mode = cached.mode;
        self.viewport.reset();
        true
    }

    pub(crate) fn match_mode(&self) -> MatchMode {
        self.match_mode
    }

    pub fn move_down(&mut self) {
        self.viewport
            .move_down(self.filtered_indices.len(), self.max_visible);
    }

    pub fn move_up(&mut self) {
        self.viewport
            .move_up(self.filtered_indices.len(), self.max_visible);
    }

    pub fn page_down(&mut self) {
        self.viewport
            .page_down(self.filtered_indices.len(), self.max_visible);
    }

    pub fn page_up(&mut self) {
        self.viewport
            .page_up(self.filtered_indices.len(), self.max_visible);
    }

    pub fn type_char(&mut self, c: char) {
        self.filter_text.push(c);
        if self.restore_cached_filter() {
            return;
        }
        let previous = std::mem::take(&mut self.filtered_indices);
        self.update_filter_with_scope(Some(&previous), false);
    }

    pub fn backspace(&mut self) -> bool {
        if self.filter_text.is_empty() {
            return false;
        }
        self.filter_text.pop();
        if self.restore_cached_filter() {
            return true;
        }
        self.update_filter_with_scope(None, false);
        true
    }

    pub fn select_first(&mut self) {
        self.viewport.select_first(self.filtered_indices.len());
    }

    pub fn selected(&self) -> Option<usize> {
        self.viewport.selected
    }

    pub fn all_candidates(&self) -> &[Candidate] {
        &self.all_candidates
    }

    pub fn filter_text(&self) -> &str {
        &self.filter_text
    }

    /// Indices into `all_candidates` that match the filter, best first.
    pub fn filtered_indices(&self) -> &[usize] {
        &self.filtered_indices
    }

    pub fn scroll_offset(&self) -> usize {
        self.viewport.scroll_offset
    }

    pub fn max_visible(&self) -> usize {
        self.max_visible
    }

    pub fn set_selected(&mut self, idx: usize) {
        self.viewport
            .select(idx, self.filtered_indices.len(), self.max_visible);
    }

    /// Returns the index into `all_candidates` for the currently selected item.
    pub fn selected_original_idx(&self) -> Option<usize> {
        let sel = self.viewport.selected?;
        self.filtered_indices.get(sel).copied()
    }

    pub fn selected_candidate(&self) -> Option<&Candidate> {
        let sel = self.viewport.selected?;
        self.filtered_indices
            .get(sel)
            .and_then(|&candidate_idx| self.all_candidates.get(candidate_idx))
    }

    pub fn visible_candidate_indices(&self) -> &[usize] {
        let range = self
            .viewport
            .visible_range(self.filtered_indices.len(), self.max_visible);
        &self.filtered_indices[range]
    }

    pub fn visible_selected_index(&self) -> Option<usize> {
        let sel = self.viewport.selected?;
        Some(sel - self.viewport.scroll_offset)
    }

    pub fn take_fuzzy(self) -> FuzzyMatcher {
        self.fuzzy
    }

    pub fn set_term_size(&mut self, term_cols: u16, term_rows: u16) {
        self.term_cols = term_cols.max(1);
        self.term_rows = term_rows.max(1);
        self.cursor_row = self.cursor_row.min(self.term_rows.saturating_sub(1));
        self.cursor_col = self.cursor_col.min(self.term_cols.saturating_sub(1));
        self.sync_max_visible();
    }

    pub fn set_terminal_state(
        &mut self,
        cursor_row: u16,
        cursor_col: u16,
        term_cols: u16,
        term_rows: u16,
    ) {
        self.term_cols = term_cols.max(1);
        self.term_rows = term_rows.max(1);
        self.cursor_row = cursor_row.min(self.term_rows.saturating_sub(1));
        self.cursor_col = cursor_col.min(self.term_cols.saturating_sub(1));
        self.sync_max_visible();
    }

    pub fn sync_max_visible(&mut self) {
        // Stays at one row even when no popup fits; callers check
        // `popup_fits` before drawing.
        let max_visible = Popup::rows_available(self.term_rows).max(1);
        self.max_visible = self.max_rows.min(max_visible);
        self.clamp_viewport();
    }

    /// Shows at most `max_rows` candidate rows, never fewer than one.
    pub fn with_max_rows(mut self, max_rows: usize) -> Self {
        self.max_rows = max_rows.max(1);
        self.sync_max_visible();
        self
    }

    /// Whether the terminal is large enough to show the popup at all.
    pub fn popup_fits(&self) -> bool {
        Popup::fits_terminal(self.term_cols, self.term_rows)
    }

    fn clamp_viewport(&mut self) {
        self.viewport
            .clamp(self.filtered_indices.len(), self.max_visible);
    }

    /// Returns the extended common prefix if it is longer than the original prefix, else `None`.
    /// Completion may initialize `filter_text` to the common prefix of all candidates.
    pub fn unambiguous_prefix(&self) -> Option<&str> {
        if self.filter_text.len() > self.prefix.len() {
            Some(&self.filter_text)
        } else {
            None
        }
    }
}

fn is_path(candidate: &Candidate) -> bool {
    matches!(candidate.base_kind(), "file" | "directory")
}

/// The part of `text` up to and including the `/` before its last
/// component. A directory's trailing `/` does not start a component.
fn parent_dir(text: &str) -> &str {
    text.trim_end_matches('/')
        .rfind('/')
        .map_or("", |i| &text[..=i])
}

/// Length of the byte prefix that `first` shares with every other item.
fn common_prefix_len<'a>(
    first: &str,
    others: impl IntoIterator<Item = &'a str>,
    eq: impl Fn(u8, u8) -> bool,
) -> usize {
    let mut len = first.len();
    for other in others {
        len = first
            .bytes()
            .zip(other.bytes())
            .take(len)
            .take_while(|&(a, b)| eq(a, b))
            .count();
    }
    len
}

/// Length of `s[..len]` up to and including its last `/`; 0 if it has none.
fn through_last_slash(s: &str, len: usize) -> usize {
    s.as_bytes()[..len]
        .iter()
        .rposition(|&b| b == b'/')
        .map_or(0, |i| i + 1)
}

/// The longest parent directory, ending in `/`, that every path candidate
/// starts with; empty if there is none.
fn shared_parent_dir(candidates: &[Candidate]) -> String {
    let mut parents = candidates
        .iter()
        .filter(|c| is_path(c))
        .map(|c| parent_dir(&c.text));
    let Some(first) = parents.next() else {
        return String::new();
    };
    let len = common_prefix_len(first, parents, |a, b| a == b);
    first[..through_last_slash(first, len)].to_string()
}

pub fn compute_common_prefix(candidates: &[Candidate], prefix: &str) -> String {
    if candidates.is_empty() {
        return prefix.to_string();
    }
    let first = &candidates[0].text;
    let mut len = common_prefix_len(
        first,
        candidates[1..].iter().map(|c| c.text.as_str()),
        |a, b| a.eq_ignore_ascii_case(&b),
    );
    while len > 0 && !first.is_char_boundary(len) {
        len -= 1;
    }
    let lcp = &first[..len];
    if lcp.len() > prefix.len() {
        lcp.to_string()
    } else {
        prefix.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::candidate::Candidate;
    use crate::fuzzy::FuzzyMatcher;

    #[test]
    fn completion_set_adds_eligible_abbreviations_ranked_for_that_position() {
        use crate::config::{Abbreviation, AbbreviationPosition, AbbreviationWhen};
        let abbreviation = |trigger: &str, position| Abbreviation {
            trigger: trigger.to_string(),
            expansion: format!("{trigger} expanded"),
            description: String::new(),
            when: AbbreviationWhen::at_position(position),
        };
        let mut config = Config::default();
        config.abbreviations = vec![
            abbreviation("cmd", AbbreviationPosition::Command),
            abbreviation("arg", AbbreviationPosition::Argument),
            abbreviation("any", AbbreviationPosition::Any),
        ];

        for (command_position, expected) in [
            (true, ["any", "cmd", "status"]),
            (false, ["status", "any", "arg"]),
        ] {
            let app = CompletionSet::new(&config, "status\t\t\n", command_position, None).into_app(
                String::new(),
                5,
                0,
                80,
                24,
                FuzzyMatcher::new(),
            );
            let texts: Vec<&str> = app
                .filtered_indices()
                .iter()
                .map(|&i| app.all_candidates[i].text.as_str())
                .collect();
            assert_eq!(texts, expected, "command_position={command_position}");
        }
        assert!(CompletionSet::new(&Config::default(), "", false, None).is_empty());
    }

    #[test]
    fn completion_set_chooses_the_initial_filter() {
        let app_for = |auto_insert_unambiguous: bool, files: Vec<Candidate>| {
            let mut config = Config::default();
            config.auto_insert_unambiguous = auto_insert_unambiguous;
            CompletionSet::with_files(&config, files, "status\t\t\nstash\t\t\n", false, None)
                .into_app("s".to_string(), 5, 0, 80, 24, FuzzyMatcher::new())
        };
        // A name the typed "s" does not match by itself. The provider already
        // matched it against the path, so it must stay listed.
        let file = || {
            let mut file = Candidate::parse_line("Xy\t\tfile");
            file.literal_path = Some(crate::candidate::LiteralPath {
                path: "Xy".into(),
                ignore_case: false,
            });
            vec![file]
        };
        let lists_file = |app: &App| {
            app.filtered_indices()
                .iter()
                .any(|&i| app.all_candidates[i].text == "Xy")
        };

        // The common prefix "sta" is offered only when asked for.
        assert_eq!(app_for(true, Vec::new()).filter_text, "sta");
        assert_eq!(app_for(false, Vec::new()).filter_text, "s");
        // With collected files the filter stays at what was typed and the
        // files stay listed, whatever the setting.
        for auto_insert_unambiguous in [true, false] {
            let app = app_for(auto_insert_unambiguous, file());
            assert_eq!(app.filter_text, "s", "{auto_insert_unambiguous}");
            assert_eq!(app.prefix, "s", "{auto_insert_unambiguous}");
            assert!(lists_file(&app), "{auto_insert_unambiguous}");
        }
    }

    fn make_candidates(items: &[&str]) -> Vec<Candidate> {
        items
            .iter()
            .map(|s| Candidate {
                literal_path: None,
                text: s.to_string(),
                description: String::new(),
                kind: String::new(),
                insert_text: None,
                cursor_offset: None,
                source_group: Default::default(),
                extras: None,
            })
            .collect()
    }

    fn filtered_texts(app: &App) -> Vec<&str> {
        app.filtered_indices
            .iter()
            .map(|&candidate_idx| app.all_candidates[candidate_idx].text.as_str())
            .collect()
    }

    // --- shown candidate text ---

    fn path_app(lines: &[&str], prefix: &str) -> App {
        let candidates = lines.iter().map(|l| Candidate::parse_line(l)).collect();
        App::new_with_term_size(candidates, prefix.into(), 1, 0, 80, 24)
    }

    fn shown_texts(app: &App) -> Vec<&str> {
        app.all_candidates
            .iter()
            .map(|c| app.display_text(c))
            .collect()
    }

    #[test]
    fn path_rows_omit_their_shared_parent_directory() {
        for (lines, expected) in [
            (
                &["~/写真/a.png\t\tfile", "~/写真/b/\t\tdirectory"][..],
                &["a.png", "b/"][..],
            ),
            // Only whole components are shared, even within a character.
            (&["src/ab/x\t\tfile", "src/ac/y\t\tfile"], &["ab/x", "ac/y"]),
            (&["ab/x\t\tfile", "ac/y\t\tfile"], &["ab/x", "ac/y"]),
            (&["写真/a\t\tfile", "写画/b\t\tfile"], &["写真/a", "写画/b"]),
            // A directory's own name stays visible.
            (&["a/b/\t\tdirectory"], &["b/"]),
            (&["a/\t\tdirectory", "a/b\t\tfile"], &["a/", "a/b"]),
            (&["plain\t\tfile", "dir/x\t\tfile"], &["plain", "dir/x"]),
            // Other candidates are shown whole and do not affect the parent.
            (
                &["d/origin/main\t\t", "d/x\t\tfile", "d/y\t\tfile"],
                &["d/origin/main", "x", "y"],
            ),
            (&["d/x\t\tfile_rescue", "d/y\t\tfile"], &["x", "y"]),
        ] {
            let app = path_app(lines, "");
            assert_eq!(shown_texts(&app), expected, "{lines:?}");
        }
    }

    #[test]
    fn path_rows_hide_only_directories_the_filter_label_shows() {
        let mut app = path_app(&["~/写真/2026/a\t\tfile", "~/写真/2026/b\t\tfile"], "");
        assert_eq!(app.filter_text, "~/写真/2026/");
        assert_eq!(shown_texts(&app), ["a", "b"]);
        // Erasing into the directory shows the part no longer in the label.
        for _ in 0..4 {
            app.backspace();
        }
        assert_eq!(app.filter_text, "~/写真/2");
        assert_eq!(shown_texts(&app), ["2026/a", "2026/b"]);
    }

    // --- compute_common_prefix ---

    #[test]
    fn common_prefix_empty_candidates() {
        let result = compute_common_prefix(&[], "foo");
        assert_eq!(result, "foo");
    }

    #[test]
    fn common_prefix_single_candidate() {
        let candidates = make_candidates(&["foobar"]);
        let result = compute_common_prefix(&candidates, "fo");
        assert_eq!(result, "foobar");
    }

    #[test]
    fn common_prefix_shared() {
        let candidates = make_candidates(&["foobar", "foobaz"]);
        let result = compute_common_prefix(&candidates, "fo");
        assert_eq!(result, "fooba");
    }

    #[test]
    fn common_prefix_no_shared_beyond_prefix() {
        let candidates = make_candidates(&["foo", "bar"]);
        let result = compute_common_prefix(&candidates, "");
        assert_eq!(result, "");
    }

    #[test]
    fn common_prefix_case_insensitive() {
        let candidates = make_candidates(&["Foo", "foo"]);
        let result = compute_common_prefix(&candidates, "f");
        assert_eq!(result, "Foo");
    }

    #[test]
    fn common_prefix_multibyte_shared() {
        let candidates = make_candidates(&["【配布】演習用RFP.pdf", "【配布】提案書.pdf"]);
        let result = compute_common_prefix(&candidates, "~/");
        assert_eq!(result, "【配布】");
    }

    #[test]
    fn common_prefix_multibyte_no_panic() {
        let candidates = make_candidates(&["あいう", "あえお"]);
        let result = compute_common_prefix(&candidates, "");
        assert_eq!(result, "あ");
    }

    #[test]
    fn common_prefix_emoji() {
        let candidates = make_candidates(&["🎉abc", "🎊def"]);
        let result = compute_common_prefix(&candidates, "");
        assert_eq!(result, "");
    }

    #[test]
    fn common_prefix_latin_accented() {
        let candidates = make_candidates(&["café", "cafè"]);
        let result = compute_common_prefix(&candidates, "");
        assert_eq!(result, "caf");
    }

    #[test]
    fn common_prefix_ascii_then_multibyte() {
        let candidates = make_candidates(&["~/Downloads/【配布】演", "~/Downloads/【配布】提"]);
        let result = compute_common_prefix(&candidates, "~/");
        assert_eq!(result, "~/Downloads/【配布】");
    }

    // --- App::new ---

    #[test]
    fn new_sets_filter_to_common_prefix() {
        let candidates = make_candidates(&["foobar", "foobaz"]);
        let app = App::new(candidates, "fo".to_string(), 5, 10);
        assert_eq!(app.filter_text, "fooba");
    }

    #[test]
    fn new_filters_candidates() {
        let candidates = make_candidates(&["foobar", "foobaz", "bar"]);
        let app = App::new(candidates, "fo".to_string(), 5, 10);
        assert_eq!(app.filtered_indices.len(), 2);
        assert!(!filtered_texts(&app).contains(&"bar"));
    }

    #[test]
    fn new_empty_candidates() {
        let app = App::new(Vec::new(), "fo".to_string(), 5, 10);
        assert!(app.filtered_indices.is_empty());
        assert_eq!(app.selected(), None);
    }

    #[test]
    fn initial_selected_is_none() {
        let candidates = make_candidates(&["alpha", "beta", "gamma"]);
        let app = App::new(candidates, "".to_string(), 5, 10);
        assert_eq!(app.selected(), None);
        assert!(app.selected_candidate().is_none());
        assert_eq!(app.visible_selected_index(), None);
    }

    // --- move_down ---

    #[test]
    fn move_down_from_none_selects_first() {
        let candidates = make_candidates(&["a", "b", "c"]);
        let mut app = App::new(candidates, "".to_string(), 5, 10);
        assert_eq!(app.selected(), None);
        app.move_down();
        assert_eq!(app.selected(), Some(0));
    }

    #[test]
    fn move_down_increments() {
        let candidates = make_candidates(&["a", "b", "c"]);
        let mut app = App::new(candidates, "".to_string(), 5, 10);
        app.move_down();
        app.move_down();
        assert_eq!(app.selected(), Some(1));
    }

    #[test]
    fn move_down_wraps() {
        let candidates = make_candidates(&["a", "b", "c"]);
        let mut app = App::new(candidates, "".to_string(), 5, 10);
        app.set_selected(app.filtered_indices.len() - 1);
        app.move_down();
        assert_eq!(app.selected(), Some(0));
    }

    #[test]
    fn move_down_empty_noop() {
        let mut app = App::new(Vec::new(), "".to_string(), 5, 10);
        app.move_down();
        assert_eq!(app.selected(), None);
    }

    // --- move_up ---

    #[test]
    fn move_up_from_none_selects_last() {
        let candidates = make_candidates(&["a", "b", "c"]);
        let mut app = App::new(candidates, "".to_string(), 5, 10);
        assert_eq!(app.selected(), None);
        app.move_up();
        assert_eq!(app.selected(), Some(app.filtered_indices.len() - 1));
    }

    #[test]
    fn move_up_decrements() {
        let candidates = make_candidates(&["a", "b", "c"]);
        let mut app = App::new(candidates, "".to_string(), 5, 10);
        app.set_selected(2);
        app.move_up();
        assert_eq!(app.selected(), Some(1));
    }

    #[test]
    fn move_up_wraps() {
        let candidates = make_candidates(&["a", "b", "c"]);
        let mut app = App::new(candidates, "".to_string(), 5, 10);
        app.move_up();
        assert_eq!(app.selected(), Some(app.filtered_indices.len() - 1));
    }

    #[test]
    fn move_up_empty_noop() {
        let mut app = App::new(Vec::new(), "".to_string(), 5, 10);
        app.move_up();
        assert_eq!(app.selected(), None);
    }

    // --- page_down / page_up ---

    const FIFTEEN_ITEMS: &[&str] = &[
        "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o",
    ];

    #[test]
    fn max_rows_limits_visible_rows_within_the_terminal() {
        let app = |max_rows, term_rows| {
            App::new_with_term_size(
                make_candidates(FIFTEEN_ITEMS),
                String::new(),
                1,
                0,
                80,
                term_rows,
            )
            .with_max_rows(max_rows)
        };
        assert_eq!(app(4, 24).visible_candidate_indices().len(), 4);
        assert_eq!(app(14, 24).visible_candidate_indices().len(), 14);
        // A short terminal shows fewer rows than configured, and zero still
        // shows one.
        assert_eq!(app(14, 8).max_visible(), Popup::rows_available(8));
        assert_eq!(app(0, 24).max_visible(), 1);

        // Paging moves by the configured rows.
        let mut paged = app(4, 24);
        paged.page_down();
        assert_eq!(paged.selected(), Some(4));
    }

    #[test]
    fn completion_set_applies_the_configured_max_rows() {
        let mut config = Config::default();
        config.max_rows = 3;
        let tsv: String = FIFTEEN_ITEMS
            .iter()
            .map(|item| format!("{item}\t\t\n"))
            .collect();
        let app = CompletionSet::new(&config, &tsv, false, None).into_app(
            String::new(),
            1,
            0,
            80,
            24,
            FuzzyMatcher::new(),
        );
        assert_eq!(app.max_visible(), 3);
    }

    #[test]
    fn page_down_by_max_visible() {
        let mut app = App::new(make_candidates(FIFTEEN_ITEMS), "".to_string(), 5, 10);
        app.page_down();
        assert_eq!(app.selected(), Some(10));
    }

    #[test]
    fn page_down_clamps() {
        let mut app = App::new(make_candidates(FIFTEEN_ITEMS), "".to_string(), 5, 10);
        app.set_selected(10);
        app.page_down();
        assert_eq!(app.selected(), Some(14));
    }

    #[test]
    fn page_up_by_max_visible() {
        let mut app = App::new(make_candidates(FIFTEEN_ITEMS), "".to_string(), 5, 10);
        app.set_selected(14);
        app.page_up();
        assert_eq!(app.selected(), Some(4));
    }

    #[test]
    fn page_up_clamps() {
        let mut app = App::new(make_candidates(FIFTEEN_ITEMS), "".to_string(), 5, 10);
        app.set_selected(3);
        app.page_up();
        assert_eq!(app.selected(), Some(0));
    }

    // --- type_char / backspace ---

    #[test]
    fn type_char_narrows() {
        let candidates = make_candidates(&["alpha", "alpine", "zzz"]);
        let mut app = App::new(candidates, "".to_string(), 5, 10);
        let before = app.filtered_indices.len();
        app.type_char('a');
        app.type_char('l');
        app.type_char('p');
        app.type_char('i');
        assert!(app.filtered_indices.len() < before);
    }

    #[test]
    fn backspace_widens() {
        let candidates = make_candidates(&["alpha", "alpine", "zzz"]);
        let mut app = App::new(candidates, "".to_string(), 5, 10);
        app.type_char('a');
        app.type_char('l');
        app.type_char('p');
        app.type_char('i');
        let narrow = app.filtered_indices.len();
        app.backspace();
        assert!(app.filtered_indices.len() > narrow);
    }

    #[test]
    fn backspace_restores_cached_query_results() {
        let candidates = make_candidates(&["alpha", "alpine", "beta", "zzz"]);
        let mut app = App::new(candidates, "".to_string(), 5, 10);

        app.type_char('a');
        let a_results: Vec<String> = filtered_texts(&app)
            .into_iter()
            .map(str::to_string)
            .collect();
        app.type_char('l');
        assert!(app.cached_filters.contains_key("a"));

        app.set_selected(1);
        app.viewport.scroll_offset = 1;
        assert!(app.backspace());

        let restored: Vec<String> = filtered_texts(&app)
            .into_iter()
            .map(str::to_string)
            .collect();
        assert_eq!(restored, a_results);
        assert_eq!(app.selected(), None);
        assert_eq!(app.scroll_offset(), 0);
    }

    #[test]
    fn backspace_cache_miss_falls_back_to_full_rescan() {
        let candidates = make_candidates(&["foobar", "foobaz"]);
        let mut app = App::new(candidates, "fo".to_string(), 5, 10);
        assert_eq!(app.filter_text, "fooba");
        assert!(!app.cached_filters.contains_key("foob"));

        assert!(app.backspace());
        assert_eq!(app.filter_text, "foob");
        assert!(app.cached_filters.contains_key("foob"));

        let mut matcher = FuzzyMatcher::new();
        let expected = matcher.filter(&app.all_candidates, &app.filter_text);
        let expected_texts: Vec<&str> =
            expected.iter().map(|r| r.candidate.text.as_str()).collect();
        assert_eq!(filtered_texts(&app), expected_texts);
    }

    #[test]
    fn backspace_restores_empty_query_from_cache() {
        let candidates = make_candidates(&["add", "bisect", "clone"]);
        let mut app = App::new(candidates, "".to_string(), 5, 10);
        let initial: Vec<String> = filtered_texts(&app)
            .into_iter()
            .map(str::to_string)
            .collect();
        assert!(app.cached_filters.contains_key(""));

        app.type_char('a');
        app.set_selected(1);
        app.viewport.scroll_offset = 1;
        assert!(app.backspace());

        assert_eq!(app.filter_text, "");
        let restored: Vec<String> = filtered_texts(&app)
            .into_iter()
            .map(str::to_string)
            .collect();
        assert_eq!(restored, initial);
        assert_eq!(app.selected(), None);
        assert_eq!(app.scroll_offset(), 0);
    }

    #[test]
    fn type_char_incremental_matches_full_rescan() {
        let candidates = make_candidates(&["alpha", "alpine", "beta", "zzz"]);
        let mut app = App::new(candidates, "".to_string(), 5, 10);

        app.type_char('a');
        app.type_char('l');
        app.type_char('p');

        let mut matcher = FuzzyMatcher::new();
        let expected = matcher.filter(&app.all_candidates, &app.filter_text);
        let expected_texts: Vec<&str> =
            expected.iter().map(|r| r.candidate.text.as_str()).collect();

        assert_eq!(filtered_texts(&app), expected_texts);
    }

    #[test]
    fn type_char_resets_selection() {
        let candidates = make_candidates(&["alpha", "alpine", "zzz"]);
        let mut app = App::new(candidates, "".to_string(), 5, 10);
        app.move_down();
        app.move_down();
        assert!(app.selected().is_some());
        app.type_char('a');
        assert_eq!(app.selected(), None);
        assert_eq!(app.scroll_offset(), 0);
    }

    #[test]
    fn move_down_after_filter_selects_top_filtered_match() {
        let candidates = make_candidates(&["ab", "ax", "b"]);
        let mut app = App::new(candidates, "".to_string(), 5, 10);

        app.type_char('a');
        assert_eq!(app.selected(), None);

        app.move_down();
        assert_eq!(app.selected(), Some(0));
        assert_eq!(app.selected_candidate().unwrap().text, "ab");
    }

    // --- accessors ---

    #[test]
    fn selected_candidate_correct() {
        let candidates = make_candidates(&["alpha", "beta", "gamma"]);
        let mut app = App::new(candidates, "".to_string(), 5, 10);
        app.move_down();
        app.move_down();
        let selected = app.selected_candidate().unwrap();
        assert_eq!(selected.text, filtered_texts(&app)[1]);
    }

    #[test]
    fn selected_candidate_empty_none() {
        let app = App::new(Vec::new(), "".to_string(), 5, 10);
        assert!(app.selected_candidate().is_none());
    }

    #[test]
    fn visible_candidates_respects_scroll() {
        let mut app = App::new(make_candidates(FIFTEEN_ITEMS), "".to_string(), 5, 10);
        app.viewport.scroll_offset = 5;
        let visible: Vec<&str> = app
            .visible_candidate_indices()
            .iter()
            .map(|&candidate_idx| app.all_candidates[candidate_idx].text.as_str())
            .collect();
        assert_eq!(visible.len(), 10);
        assert_eq!(visible[0], "f");
    }

    #[test]
    fn visible_selected_index_offset() {
        let candidates = make_candidates(&["alpha", "beta", "gamma"]);
        let mut app = App::new(candidates, "".to_string(), 5, 10);
        app.set_selected(2);
        app.viewport.scroll_offset = 1;
        assert_eq!(app.visible_selected_index(), Some(1));
    }

    #[test]
    fn visible_selected_index_none_when_no_selection() {
        let candidates = make_candidates(&["alpha", "beta", "gamma"]);
        let app = App::new(candidates, "".to_string(), 5, 10);
        assert_eq!(app.visible_selected_index(), None);
    }

    // --- Backspace on empty filter (Tab-triggered popup regression) ---

    #[test]
    fn backspace_on_empty_filter_is_noop() {
        let candidates = make_candidates(&["add", "bisect", "clone"]);
        let mut app = App::new(candidates, "".to_string(), 5, 10);
        assert_eq!(app.filter_text, "");
        assert!(!app.backspace());
        assert_eq!(app.filter_text, "");
        assert_eq!(app.filtered_indices.len(), 3);
    }

    #[test]
    fn empty_prefix_empty_filter_break_conditions() {
        let candidates = make_candidates(&["add", "bisect", "clone"]);
        let app = App::new(candidates, "".to_string(), 5, 10);
        // Both break conditions in the old Backspace handler are false
        assert!(!app.filtered_indices.is_empty());
        assert!(app.filter_text.len() >= app.prefix.len());
    }

    #[test]
    fn backspace_below_prefix_triggers_break_condition() {
        let candidates = make_candidates(&["log", "ls"]);
        let mut app = App::new(candidates, "l".to_string(), 5, 10);
        assert_eq!(app.filter_text, "l");
        assert!(app.backspace());
        assert_eq!(app.filter_text, "");
        assert!(app.filter_text.len() < app.prefix.len());
    }

    #[test]
    fn set_term_size_clamps_cursor_to_new_bounds() {
        let candidates = make_candidates(&["alpha", "beta", "gamma"]);
        let mut app = App::new_with_term_size(candidates, "".to_string(), 20, 40, 80, 24);

        app.set_term_size(12, 6);

        assert_eq!(app.term_cols, 12);
        assert_eq!(app.term_rows, 6);
        assert_eq!(app.cursor_col, 11);
        assert_eq!(app.cursor_row, 5);
    }

    #[test]
    fn set_term_size_keeps_selection_visible_after_shrink() {
        let mut app = App::new_with_term_size(
            make_candidates(FIFTEEN_ITEMS),
            "".to_string(),
            5,
            10,
            80,
            24,
        );
        app.set_selected(9);
        app.viewport.scroll_offset = 0;

        app.set_term_size(80, 6);

        assert_eq!(app.max_visible, 3);
        let sel = app.selected().unwrap();
        assert!(sel >= app.scroll_offset());
        assert!(sel < app.scroll_offset() + app.max_visible);
    }

    #[test]
    fn set_terminal_state_updates_cursor_for_resized_wrap() {
        let candidates = make_candidates(&["alpha", "beta", "gamma"]);
        let mut app = App::new_with_term_size(candidates, "".to_string(), 5, 35, 40, 24);

        app.set_terminal_state(2, 18, 80, 24);

        assert_eq!(app.term_cols, 80);
        assert_eq!(app.term_rows, 24);
        assert_eq!(app.cursor_row, 2);
        assert_eq!(app.cursor_col, 18);
    }

    #[test]
    fn new_with_term_size_clamps_zero_dimensions() {
        let app = App::new_with_term_size(
            make_candidates(&["alpha", "beta"]),
            "".to_string(),
            7,
            9,
            0,
            0,
        );

        assert_eq!(app.term_cols, 1);
        assert_eq!(app.term_rows, 1);
        assert_eq!(app.cursor_col, 0);
        assert_eq!(app.cursor_row, 0);
        assert_eq!(app.max_visible, 1);
    }

    fn make_test_app(prefix: &str, items: &[&str]) -> App {
        let candidates = make_candidates(items);
        App::new_with_term_size(candidates, prefix.to_string(), 5, 2, 80, 24)
    }

    #[test]
    fn set_selected_clamps_out_of_range() {
        let mut app = make_test_app("gi", &["git", "gist", "gizmo"]);
        app.set_selected(99);
        assert_eq!(app.selected(), None);
    }

    #[test]
    fn set_selected_adjusts_viewport() {
        let mut app = make_test_app("", &["a", "b", "c", "d", "e", "f", "g", "h"]);
        app.max_visible = 3;
        app.set_selected(5);
        assert_eq!(app.selected(), Some(5));
        assert!(app.scroll_offset() <= 5);
        assert!(5 < app.scroll_offset() + app.max_visible);
    }

    #[test]
    fn selected_original_idx_maps_to_all_candidates() {
        let mut app = make_test_app("gi", &["git", "gist", "gizmo"]);
        // filtered_indices[0] is "git" (shortest match), original index 0
        app.set_selected(0);
        let orig = app.selected_original_idx().unwrap();
        assert_eq!(app.all_candidates[orig].text, "git");
        // filtered_indices[1] is "gist", original index 1
        app.set_selected(1);
        let orig = app.selected_original_idx().unwrap();
        assert_eq!(app.all_candidates[orig].text, "gist");
    }

    #[test]
    fn selected_original_idx_none_when_no_selection() {
        let app = make_test_app("gi", &["git", "gist"]);
        assert_eq!(app.selected_original_idx(), None);
    }

    // --- unambiguous_prefix ---

    #[test]
    fn unambiguous_prefix_returns_some_when_filter_text_extends_prefix() {
        // "gi" typed; candidates share "git-" prefix → filter_text extended to "git-"
        let app = make_test_app("gi", &["git-log", "git-status", "git-diff"]);
        assert_eq!(app.unambiguous_prefix(), Some("git-"));
    }

    #[test]
    fn unambiguous_prefix_returns_none_when_no_extension() {
        // candidates only share the typed prefix itself
        let app = make_test_app("git", &["git-log", "git-status"]);
        assert_eq!(app.unambiguous_prefix(), Some("git-"));
        // when filter_text == prefix exactly
        let app2 = make_test_app("abc", &["abcx", "abcy"]);
        // common prefix is "abc" (== typed prefix), so None
        assert_eq!(app2.unambiguous_prefix(), None);
    }

    #[test]
    fn unambiguous_prefix_returns_none_for_empty_candidates() {
        let app = make_test_app("gi", &[]);
        assert_eq!(app.unambiguous_prefix(), None);
    }

    #[test]
    fn unambiguous_prefix_returns_none_for_single_candidate_equal_prefix() {
        let app = make_test_app("git-log", &["git-log"]);
        assert_eq!(app.unambiguous_prefix(), None);
    }

    #[test]
    fn unambiguous_prefix_returns_some_for_single_candidate_longer_than_prefix() {
        let app = make_test_app("gi", &["git-log"]);
        assert_eq!(app.unambiguous_prefix(), Some("git-log"));
    }

    // Kani checks every `usize`. The randomized run draws small values so
    // that short lists and windows near the list length come up.
    #[cfg(kani)]
    type Dim = usize;
    #[cfg(not(kani))]
    type Dim = u8;

    const VIEWPORT_OPS: u8 = 8;

    fn apply_viewport_op(
        viewport: &mut Viewport,
        op: u8,
        idx: usize,
        len: usize,
        max_visible: usize,
    ) {
        match op % VIEWPORT_OPS {
            0 => viewport.move_down(len, max_visible),
            1 => viewport.move_up(len, max_visible),
            2 => viewport.page_down(len, max_visible),
            3 => viewport.page_up(len, max_visible),
            4 => viewport.select_first(len),
            5 => viewport.select(idx, len, max_visible),
            6 => viewport.clamp(len, max_visible),
            _ => viewport.reset(),
        }
    }

    /// Inductive step: from any valid state, every operation yields a valid
    /// state. Runs as a randomized test under `cargo test` and as a proof
    /// over every `usize` under `cargo kani --tests`.
    #[test]
    #[cfg_attr(kani, kani::proof)]
    fn viewport_operations_preserve_validity() {
        bolero::check!()
            .with_type::<(Option<Dim>, Dim, Dim, Dim, u8, Dim)>()
            .cloned()
            .for_each(|(selected, scroll_offset, len, max_visible, op, idx)| {
                let (len, max_visible) = (usize::from(len), usize::from(max_visible));
                let mut viewport = Viewport {
                    selected: selected.map(usize::from),
                    scroll_offset: usize::from(scroll_offset),
                };
                // Few random draws are valid states, so the randomized run
                // repairs its draw first. Kani keeps the raw draw: there the
                // check below alone decides which states are covered.
                #[cfg(not(kani))]
                {
                    if viewport.selected.is_none() {
                        viewport.scroll_offset = 0;
                    }
                    viewport.clamp(len, max_visible.max(1));
                }
                if !viewport.is_valid(len, max_visible) {
                    return;
                }

                apply_viewport_op(&mut viewport, op, usize::from(idx), len, max_visible);

                assert!(viewport.is_valid(len, max_visible));
                let visible = viewport.visible_range(len, max_visible);
                assert_eq!(visible.len(), len.min(max_visible));
                assert!(visible.end <= len);
            });
    }

    /// `clamp` repairs a state for any new list length and window size,
    /// keeps the selection on the same row or the last row if that row is
    /// gone, and leaves an already valid state untouched. The window must
    /// show at least one row. The state may be arbitrary
    /// except that an unselected window is at the top, which `clamp` keeps
    /// but does not establish.
    #[test]
    #[cfg_attr(kani, kani::proof)]
    fn viewport_clamp_restores_validity_after_any_resize() {
        bolero::check!()
            .with_type::<(Option<Dim>, Dim, Dim, Dim)>()
            .cloned()
            .for_each(|(selected, scroll_offset, len, max_visible)| {
                let (len, max_visible) = (usize::from(len), usize::from(max_visible));
                let before = Viewport {
                    selected: selected.map(usize::from),
                    scroll_offset: usize::from(scroll_offset),
                };
                if max_visible == 0 || (before.selected.is_none() && before.scroll_offset != 0) {
                    return;
                }

                let mut after = before;
                after.clamp(len, max_visible);

                assert!(after.is_valid(len, max_visible));
                let kept = before.selected.filter(|_| len > 0);
                assert_eq!(after.selected, kept.map(|sel| sel.min(len - 1)));
                if before.is_valid(len, max_visible) {
                    assert_eq!(after, before);
                }
            });
    }

    /// Randomized only: drives one viewport through a sequence of
    /// operations, list changes and resizes, as `App` does.
    #[test]
    fn viewport_stays_valid_across_operation_sequences() {
        bolero::check!()
            .with_type::<(u8, u8, Vec<(u8, u8)>)>()
            .for_each(|(len, max_visible, steps)| {
                let mut len = usize::from(*len);
                let mut max_visible = usize::from(*max_visible).max(1);
                let mut viewport = Viewport::default();

                for &(op, arg) in steps {
                    let arg = usize::from(arg);
                    match op % (VIEWPORT_OPS + 2) {
                        op if op < VIEWPORT_OPS => {
                            apply_viewport_op(&mut viewport, op, arg, len, max_visible);
                        }
                        VIEWPORT_OPS => {
                            len = arg;
                            viewport.reset();
                        }
                        _ => {
                            max_visible = arg.max(1);
                            viewport.clamp(len, max_visible);
                        }
                    }
                    assert!(viewport.is_valid(len, max_visible));
                }
            });
    }

    #[test]
    fn completion_set_from_shared_reuses_arc_when_unmerged_and_merges_with_files_or_abbrs() {
        let mut config = Config::default();
        let native: Arc<[Candidate]> = Arc::from(vec![Candidate::parse_line("git\t\tcommand")]);
        let files: Arc<[Candidate]> = Arc::from(vec![Candidate::parse_line("README.md\t\tfile")]);

        // Native-only without abbreviations shares the Arc directly.
        let set_native =
            CompletionSet::from_shared(&config, Arc::default(), Arc::clone(&native), true, None);
        assert!(matches!(
            set_native.candidates,
            CandidateStorage::Shared(ref arc) if Arc::ptr_eq(arc, &native)
        ));
        assert!(!set_native.collected_files);

        // Files-only without abbreviations shares the Arc directly.
        let set_files =
            CompletionSet::from_shared(&config, Arc::clone(&files), Arc::default(), false, None);
        assert!(matches!(
            set_files.candidates,
            CandidateStorage::Shared(ref arc) if Arc::ptr_eq(arc, &files)
        ));
        assert!(set_files.collected_files);

        // Merging files + native + abbreviations preserves order (files, native, abbrs).
        config.abbreviations.push(crate::config::Abbreviation {
            trigger: "gs".into(),
            expansion: "git status".into(),
            description: String::new(),
            when: crate::config::AbbreviationWhen::default(),
        });
        let merged = CompletionSet::from_shared(
            &config,
            Arc::clone(&files),
            Arc::clone(&native),
            true,
            None,
        );
        let texts: Vec<&str> = merged.candidates.iter().map(|c| c.text.as_str()).collect();
        assert_eq!(texts, ["README.md", "git", "gs"]);
        assert!(merged.collected_files);
    }
}

use crate::config::{Abbreviation, SuffixConfig};
use crate::domain::{EditSpan, InsertionPayload, PayloadSpelling};
use std::collections::HashMap;
use std::path::{MAIN_SEPARATOR_STR, Path, PathBuf, is_separator};
use std::sync::Arc;

/// Optional per-candidate dialogue metadata boxed behind a single pointer so
/// common native candidates incur no extra heap allocation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CandidateExtras {
    /// Optional per-candidate replacement span (validated UTF-8 byte offsets)
    /// when a candidate replaces a different range than the token's default
    /// `word_span` (for example Zsh `compset -P '--mode='`).
    pub replace_span: Option<EditSpan>,
    /// Optional explicit spelling mode for native candidates supplied over
    /// the dialogue protocol. Suffix policy (`SuffixConfig`, command-position
    /// space, dismiss) still applies unless `explicit_suffix` overrides it.
    pub spelling: Option<PayloadSpelling>,
    /// Optional adapter-supplied suffix override for a native candidate.
    pub explicit_suffix: Option<String>,
    /// Query-bound prematched marker: this candidate was already verified by
    /// its source ONLY for this exact query string. Shared via `Arc<str>` across
    /// candidates from the same query to prevent per-candidate prefix amplification.
    pub prematched_for_query: Option<Arc<str>>,
}

impl CandidateExtras {
    pub fn is_empty(&self) -> bool {
        self.replace_span.is_none()
            && self.spelling.is_none()
            && self.explicit_suffix.is_none()
            && self.prematched_for_query.is_none()
    }

    pub fn retained_bytes(&self) -> usize {
        // `prematched_for_query` is an `Arc<str>` shared across candidates from
        // the same query, so its backing buffer is intentionally not charged per row.
        size_of::<Self>() + self.explicit_suffix.as_ref().map_or(0, String::capacity)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Candidate {
    pub text: String,
    pub description: String,
    pub kind: String,
    pub insert_text: Option<String>,
    pub cursor_offset: Option<usize>,
    /// Filesystem identity without presentation separators or configured suffixes.
    pub literal_path: Option<LiteralPath>,
    pub source_group: SourceGroup,
    pub extras: Option<Box<CandidateExtras>>,
}

/// Where a candidate's source placed it, for ordering empty queries.
///
/// Groups are listed by `index`. Within a group, candidates keep the order in
/// which the source listed them when `keep_order` is set. Otherwise they are
/// sorted by text, comparing runs of digits by value when `numeric` is set,
/// in descending order when `reverse` is set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct SourceGroup {
    pub index: u32,
    pub keep_order: bool,
    pub numeric: bool,
    pub reverse: bool,
}

impl SourceGroup {
    pub(crate) fn from_index_and_order(index: u32, order: &str) -> Self {
        let mut group = Self {
            index,
            ..Self::default()
        };
        for item in order.split(',') {
            match item {
                "keep" => group.keep_order = true,
                "numeric" => group.numeric = true,
                "reverse" => group.reverse = true,
                _ => {}
            }
        }
        group
    }

    /// Parses a group number and a comma-separated order: `keep`, or any of
    /// `numeric` and `reverse`. Unknown orders are ignored.
    pub(crate) fn parse(index: Option<&str>, order: Option<&str>) -> Self {
        Self::from_index_and_order(
            index.and_then(|i| i.parse().ok()).unwrap_or(0),
            order.unwrap_or(""),
        )
    }
}

#[derive(Clone, Debug)]
pub struct LiteralPath {
    pub path: PathBuf,
    pub ignore_case: bool,
}

impl std::ops::Deref for LiteralPath {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.path
    }
}

#[cfg(test)]
impl From<PathBuf> for LiteralPath {
    fn from(path: PathBuf) -> Self {
        Self {
            path,
            ignore_case: false,
        }
    }
}

impl Candidate {
    pub(crate) fn filesystem_ignores_case(&self) -> bool {
        self.literal_path
            .as_ref()
            .is_some_and(|file| file.ignore_case)
    }

    fn update_extras(&mut self, allocate: bool, update: impl FnOnce(&mut CandidateExtras)) {
        if allocate {
            update(
                self.extras
                    .get_or_insert_with(|| Box::new(CandidateExtras::default())),
            );
        } else if let Some(extras) = self.extras.as_deref_mut() {
            update(extras);
            if extras.is_empty() {
                self.extras = None;
            }
        }
    }

    pub fn replace_span(&self) -> Option<EditSpan> {
        self.extras.as_deref().and_then(|e| e.replace_span)
    }

    pub fn set_replace_span(&mut self, span: Option<EditSpan>) {
        self.update_extras(span.is_some(), |e| e.replace_span = span);
    }

    pub fn prematched_for_query(&self) -> Option<&str> {
        self.prematched_for_query_arc().map(Arc::as_ref)
    }

    pub(crate) fn prematched_for_query_arc(&self) -> Option<&Arc<str>> {
        self.extras
            .as_deref()
            .and_then(|e| e.prematched_for_query.as_ref())
    }

    pub fn set_prematched_for_query(&mut self, query: Option<Arc<str>>) {
        self.update_extras(query.is_some(), |e| e.prematched_for_query = query);
    }

    pub fn is_prematched_for(&self, query: &str) -> bool {
        self.prematched_for_query()
            .is_some_and(|bound| bound == query)
    }

    fn split_base_and_suffix(
        &self,
        suffixes: &SuffixConfig,
        is_command_position: bool,
        dismiss: bool,
        spelling: PayloadSpelling,
    ) -> (&str, String) {
        let is_unquoted = spelling == PayloadSpelling::Unquoted;
        let (base_text, mut suffix) = if let Some(sfx) = self
            .extras
            .as_deref()
            .and_then(|e| e.explicit_suffix.as_deref())
        {
            (self.text.as_str(), sfx.to_string())
        } else if is_command_position && self.kind.is_empty() && !self.text.contains(is_separator) {
            let command_suffix = suffixes.suffix_for_kind("command").unwrap_or(" ");
            let already_present = !is_unquoted && self.text.ends_with(command_suffix);
            let suffix = if command_suffix.is_empty() || already_present {
                String::new()
            } else {
                command_suffix.to_string()
            };
            (self.text.as_str(), suffix)
        } else {
            let configured_suffix = suffixes.suffix_for_kind(self.base_kind());
            let base_text = (self.kind == "directory" && configured_suffix.is_some())
                .then(|| self.text.strip_suffix(is_separator))
                .flatten()
                .filter(|base| !base.is_empty())
                .unwrap_or(&self.text);
            let suffix = match configured_suffix {
                Some(sfx)
                    if !sfx.is_empty()
                        && (!base_text.ends_with(sfx) || (is_unquoted && sfx == " ")) =>
                {
                    sfx.to_string()
                }
                _ => String::new(),
            };
            (base_text, suffix)
        };
        // For Unquoted literals, a trailing space in `base_text` is literal data
        // (never a separator), matching `literal_insertion`.
        let base_already_terminates = if is_unquoted {
            base_text.ends_with(is_separator)
        } else {
            base_text.ends_with(|c| c == ' ' || is_separator(c))
        };
        if dismiss
            && !suffix.ends_with(|c| c == ' ' || is_separator(c))
            && !(suffix.is_empty() && base_already_terminates)
        {
            suffix.push(' ');
        }
        (base_text, suffix)
    }

    pub fn resolve_insertion_payload(
        &self,
        suffixes: &SuffixConfig,
        is_command_position: bool,
        dismiss: bool,
    ) -> Option<InsertionPayload> {
        if self.literal_path.is_some() {
            let configured = self
                .extras
                .as_deref()
                .and_then(|e| e.explicit_suffix.as_deref())
                .or_else(|| suffixes.suffix_for_kind(self.base_kind()));
            let (path, suffix) = self.literal_insertion(configured, dismiss)?;
            return path.to_str().map(|text| InsertionPayload::UnquotedLiteral {
                text: text.to_owned(),
                suffix,
            });
        }
        if self.insert_text.is_some() {
            let text = if dismiss {
                self.text_for_dismiss_with_space(suffixes, is_command_position)
            } else {
                self.text_with_suffix_for_command_position(suffixes, is_command_position)
            };
            return Some(InsertionPayload::LiteralWithCursor {
                text,
                cursor_offset: self.cursor_offset,
            });
        }
        let spelling = self
            .extras
            .as_deref()
            .and_then(|e| e.spelling)
            .unwrap_or(PayloadSpelling::PreQuoted);
        let (base_text, suffix) =
            self.split_base_and_suffix(suffixes, is_command_position, dismiss, spelling);
        Some(match spelling {
            PayloadSpelling::Unquoted => InsertionPayload::UnquotedLiteral {
                text: base_text.to_string(),
                suffix,
            },
            PayloadSpelling::Literal => InsertionPayload::LiteralWithCursor {
                text: format!("{base_text}{suffix}"),
                cursor_offset: self.cursor_offset,
            },
            PayloadSpelling::PreQuoted => InsertionPayload::PreQuotedNative {
                text: format!("{base_text}{suffix}"),
            },
        })
    }

    /// Borrow the filesystem path and compute its separate shell insertion suffix.
    /// Default directory presentation follows the host; explicit suffixes remain policy.
    pub fn literal_insertion(
        &self,
        configured_suffix: Option<&str>,
        dismiss: bool,
    ) -> Option<(&Path, String)> {
        let path = self.literal_path.as_deref()?;
        let directory = self.base_kind() == "directory";
        let root = directory && path.has_root() && path.parent().is_none();
        let mut suffix = configured_suffix
            .unwrap_or(if directory { MAIN_SEPARATOR_STR } else { "" })
            .to_string();
        if root && suffix == MAIN_SEPARATOR_STR {
            suffix.clear();
        }
        // A quoted filename's trailing space is data, never a separator.
        if dismiss
            && !suffix.ends_with(|c| c == ' ' || is_separator(c))
            && !(root && suffix.is_empty())
        {
            suffix.push(' ');
        }
        Some((path, suffix))
    }

    pub fn kind_priority(&self) -> u8 {
        match self.base_kind() {
            "directory" => 0,
            "file" => 1,
            "abbreviation" => 2,
            "command" => 3,
            "alias" => 4,
            "builtin" => 5,
            "function" => 6,
            _ => 7,
        }
    }

    pub fn base_kind(&self) -> &str {
        self.kind.strip_suffix("_rescue").unwrap_or(&self.kind)
    }

    pub fn is_typo_rescue(&self) -> bool {
        self.kind.ends_with("_rescue")
    }

    pub fn is_user_defined(&self) -> bool {
        self.base_kind() == "abbreviation"
    }

    pub fn text_with_suffix(&self, suffixes: &SuffixConfig) -> String {
        let Some(suffix) = suffixes.suffix_for_kind(self.base_kind()) else {
            return self.text.clone();
        };
        let base_text = self
            .kind
            .eq("directory")
            .then(|| self.text.strip_suffix(is_separator))
            .flatten()
            .filter(|base| !base.is_empty())
            .unwrap_or(&self.text);

        if suffix.is_empty() || base_text.ends_with(suffix) {
            base_text.to_string()
        } else {
            format!("{}{}", base_text, suffix)
        }
    }

    pub fn text_with_suffix_for_command_position(
        &self,
        suffixes: &SuffixConfig,
        is_command_position: bool,
    ) -> String {
        if let Some(insert_text) = &self.insert_text {
            return insert_text.clone();
        }
        if is_command_position
            && self.kind.is_empty()
            && !self.text.ends_with(is_separator)
            && !self.text.contains(is_separator)
        {
            let command_suffix = suffixes.suffix_for_kind("command").unwrap_or(" ");
            if command_suffix.is_empty() || self.text.ends_with(command_suffix) {
                return self.text.clone();
            }
            return format!("{}{}", self.text, command_suffix);
        }

        self.text_with_suffix(suffixes)
    }

    pub fn text_for_dismiss_with_space(
        &self,
        suffixes: &SuffixConfig,
        is_command_position: bool,
    ) -> String {
        let text = self.text_with_suffix_for_command_position(suffixes, is_command_position);
        if text.ends_with(|c| c == ' ' || is_separator(c)) {
            text
        } else {
            format!("{text} ")
        }
    }

    /// Parses `text\tdescription\tkind\tgroup\torder`. Every field after
    /// the text is optional. `group` and `order` describe the source group
    /// (see [`SourceGroup`]); without them the candidate is in group 0,
    /// sorted by text.
    pub fn parse_line(line: &str) -> Self {
        let mut parts = line.splitn(5, '\t');
        let text = parts.next().unwrap_or("").to_string();
        let description = parts.next().unwrap_or("").to_string();
        let kind = parts.next().unwrap_or("").to_string();
        let source_group = SourceGroup::parse(parts.next(), parts.next());
        Candidate {
            text,
            description,
            kind,
            insert_text: None,
            cursor_offset: None,
            literal_path: None,
            source_group,
            extras: None,
        }
    }

    /// Deduplicate candidates in-place while preserving first-occurrence order
    /// and filling missing descriptions or query-bound `prematched` metadata
    /// from merged duplicates.
    pub fn dedup_in_place(candidates: &mut Vec<Self>) {
        use std::collections::hash_map::Entry;

        if candidates.len() <= 1 {
            return;
        }

        #[derive(Hash, PartialEq, Eq)]
        struct DedupKey<'a> {
            text: &'a str,
            kind: &'a str,
            insert_text: Option<&'a str>,
            cursor_offset: Option<usize>,
            literal_path: Option<&'a Path>,
            replace_span: Option<EditSpan>,
            spelling: PayloadSpelling,
            explicit_suffix: Option<&'a str>,
        }

        let mut indices_by_identity: HashMap<DedupKey<'_>, usize> =
            HashMap::with_capacity(candidates.len());
        let mut merges: Vec<(usize, usize)> = Vec::new();
        for (idx, candidate) in candidates.iter().enumerate() {
            let (replace_span, spelling, explicit_suffix) =
                candidate
                    .extras
                    .as_deref()
                    .map_or((None, PayloadSpelling::PreQuoted, None), |e| {
                        (
                            e.replace_span,
                            e.spelling.unwrap_or(PayloadSpelling::PreQuoted),
                            e.explicit_suffix.as_deref(),
                        )
                    });
            let identity = DedupKey {
                text: candidate.text.as_str(),
                kind: candidate.kind.as_str(),
                insert_text: candidate.insert_text.as_deref(),
                cursor_offset: candidate.cursor_offset,
                literal_path: candidate.literal_path.as_deref(),
                replace_span,
                spelling,
                explicit_suffix,
            };
            match indices_by_identity.entry(identity) {
                Entry::Occupied(existing) => merges.push((*existing.get(), idx)),
                Entry::Vacant(slot) => {
                    slot.insert(idx);
                }
            }
        }
        drop(indices_by_identity);

        if merges.is_empty() {
            return;
        }

        let mut keep = vec![true; candidates.len()];
        for (dst, src) in merges {
            keep[src] = false;
            if candidates[dst].description.is_empty() {
                candidates[dst].description = std::mem::take(&mut candidates[src].description);
            }
            if candidates[dst].prematched_for_query().is_none()
                && let Some(query) = candidates[src]
                    .extras
                    .as_deref_mut()
                    .and_then(|e| e.prematched_for_query.take())
            {
                candidates[dst].set_prematched_for_query(Some(query));
            }
        }
        let mut keep_iter = keep.into_iter();
        candidates.retain(|_| keep_iter.next().unwrap_or(true));
    }

    pub fn parse_lines_dedup(input: &str) -> Vec<Self> {
        let mut candidates: Vec<Self> = Vec::new();
        let mut indices_by_identity: HashMap<(String, String), usize> = HashMap::new();
        for line in input.lines().filter(|line| !line.is_empty()) {
            let candidate = Self::parse_line(line);
            let identity = (candidate.text.clone(), candidate.kind.clone());
            if let Some(&index) = indices_by_identity.get(&identity) {
                let existing = &mut candidates[index];
                if existing.description.is_empty() {
                    existing.description = candidate.description;
                }
            } else {
                indices_by_identity.insert(identity, candidates.len());
                candidates.push(candidate);
            }
        }
        candidates
    }

    pub fn abbreviation(trigger: String, expansion: String, description: String) -> Self {
        const CURSOR_MARKER: &str = "{{cursor}}";
        let (insert_text, cursor_offset) = match expansion.find(CURSOR_MARKER) {
            Some(offset) => (
                expansion.replacen(CURSOR_MARKER, "", 1),
                Some(expansion[..offset].chars().count()),
            ),
            None => (expansion, None),
        };
        let expansion_preview = insert_text
            .replace('\r', "\\r")
            .replace('\n', "\\n")
            .replace('\t', "\\t");
        let description = if description.is_empty() {
            expansion_preview
        } else {
            format!("{expansion_preview} — {description}")
        };
        Self {
            text: trigger,
            description,
            kind: "abbreviation".to_string(),
            insert_text: Some(insert_text),
            cursor_offset,
            literal_path: None,
            source_group: SourceGroup::default(),
            extras: None,
        }
    }
}

impl From<&Abbreviation> for Candidate {
    fn from(abbreviation: &Abbreviation) -> Self {
        Self::abbreviation(
            abbreviation.trigger.clone(),
            abbreviation.expansion.clone(),
            abbreviation.description.clone(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn literal_filename_trailing_space_never_consumes_a_separator() {
        let mut candidate = Candidate::parse_line("filename \tfile\tfile");
        candidate.literal_path = Some(PathBuf::from("filename ").into());
        assert_eq!(
            candidate.literal_insertion(Some(" "), false),
            Some((Path::new("filename "), " ".into()))
        );
        assert_eq!(
            candidate.literal_insertion(Some(" "), true),
            Some((Path::new("filename "), " ".into()))
        );
        assert_eq!(
            candidate.literal_insertion(Some(""), false),
            Some((Path::new("filename "), "".into()))
        );
        assert_eq!(
            candidate.literal_insertion(Some(""), true),
            Some((Path::new("filename "), " ".into()))
        );
    }

    #[test]
    fn literal_directory_suffixes_are_separate_from_the_path() {
        let mut candidate = Candidate::parse_line("./directory/\tdirectory\tdirectory");
        candidate.literal_path = Some(PathBuf::from("./directory").into());
        for (configured, dismiss, expected) in [
            (None, false, MAIN_SEPARATOR_STR),
            (None, true, MAIN_SEPARATOR_STR),
            (Some("/"), false, "/"),
            (Some("/"), true, "/"),
            (Some(""), false, ""),
            (Some(""), true, " "),
            (Some("!"), false, "!"),
            (Some("!"), true, "! "),
            (Some(" "), false, " "),
            (Some(" "), true, " "),
        ] {
            let (path, suffix) = candidate.literal_insertion(configured, dismiss).unwrap();
            assert_eq!(path.as_os_str(), std::ffi::OsStr::new("./directory"));
            assert_eq!(suffix, expected);
        }
        candidate.literal_path = Some(PathBuf::from(std::path::MAIN_SEPARATOR_STR).into());
        assert_eq!(candidate.literal_insertion(None, true).unwrap().1, "");
        assert_eq!(
            candidate
                .literal_insertion(Some(MAIN_SEPARATOR_STR), false)
                .unwrap()
                .1,
            ""
        );
        assert_eq!(
            candidate.literal_insertion(Some("!"), true).unwrap().1,
            "! "
        );
    }

    #[test]
    fn host_directory_separator_is_metadata_and_explicit_override_is_preserved() {
        let mut candidate = Candidate::parse_line("directory\t\tdirectory");
        candidate.literal_path = Some(PathBuf::from("directory").into());
        assert_eq!(
            candidate.literal_insertion(None, false).unwrap().1,
            MAIN_SEPARATOR_STR
        );
        assert_eq!(
            candidate
                .literal_insertion(Some(MAIN_SEPARATOR_STR), true)
                .unwrap()
                .1,
            MAIN_SEPARATOR_STR
        );
        assert_eq!(candidate.literal_insertion(Some("/"), true).unwrap().1, "/");
        assert_eq!(
            candidate.literal_insertion(Some("\\"), true).unwrap().1,
            if is_separator('\\') { "\\" } else { "\\ " }
        );
        let suffixed =
            Candidate::parse_line(&format!("directory{MAIN_SEPARATOR_STR}\t\tdirectory"));
        assert_eq!(
            suffixed.text_with_suffix(&SuffixConfig::default().with_override("directory", "")),
            "directory"
        );
    }

    #[test]
    fn parse_with_description_and_kind() {
        let c = Candidate::parse_line("git\tcommand\tcommand");
        assert_eq!(c.text, "git");
        assert_eq!(c.description, "command");
        assert_eq!(c.kind, "command");
    }

    #[test]
    fn parse_with_description_only() {
        let c = Candidate::parse_line("git\tcommand");
        assert_eq!(c.text, "git");
        assert_eq!(c.description, "command");
        assert_eq!(c.kind, "");
    }

    #[test]
    fn parse_without_description() {
        let c = Candidate::parse_line("git");
        assert_eq!(c.text, "git");
        assert_eq!(c.description, "");
        assert_eq!(c.kind, "");
    }

    #[test]
    fn parse_three_fields() {
        let c = Candidate::parse_line("src/\tdirectory\tdirectory");
        assert_eq!(c.text, "src/");
        assert_eq!(c.description, "directory");
        assert_eq!(c.kind, "directory");
        assert_eq!(c.source_group, SourceGroup::default());
    }

    #[test]
    fn parse_source_group() {
        let group = |line| Candidate::parse_line(line).source_group;
        let sorted = Candidate::parse_line("add\t\t\t2\t");
        assert_eq!(sorted.kind, "");
        assert_eq!(
            sorted.source_group,
            SourceGroup {
                index: 2,
                ..SourceGroup::default()
            }
        );
        assert_eq!(
            group("HEAD~1\t\t\t3\tkeep"),
            SourceGroup {
                index: 3,
                keep_order: true,
                ..SourceGroup::default()
            }
        );
        assert_eq!(
            group("10\t\t\t1\tnumeric,reverse"),
            SourceGroup {
                index: 1,
                numeric: true,
                reverse: true,
                ..SourceGroup::default()
            }
        );
    }

    #[test]
    fn parse_invalid_source_group_falls_back_to_the_default_group() {
        let c = Candidate::parse_line("add\t\t\tx\tunknown");
        assert_eq!(c.source_group, SourceGroup::default());
    }

    #[test]
    fn parse_lines_dedup_keeps_first_occurrence_order() {
        let candidates = Candidate::parse_lines_dedup(
            "src/main.rs\tmodified\tfile\nCargo.toml\tmodified\tfile\nsrc/main.rs\tuntracked\tfile\n",
        );

        assert_eq!(candidates.len(), 2);
        assert_eq!(candidates[0].text, "src/main.rs");
        assert_eq!(candidates[0].description, "modified");
        assert_eq!(candidates[1].text, "Cargo.toml");
    }

    #[test]
    fn parse_lines_dedup_fills_missing_metadata_from_duplicate() {
        let candidates =
            Candidate::parse_lines_dedup("src/main.rs\t\tfile\nsrc/main.rs\tmodified\tfile\n");

        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].description, "modified");
        assert_eq!(candidates[0].kind, "file");
    }

    #[test]
    fn parse_lines_dedup_preserves_different_insertion_semantics() {
        let candidates =
            Candidate::parse_lines_dedup("foo\tdirectory\tdirectory\nfoo\tcommand\tcommand\n");

        assert_eq!(candidates.len(), 2);
        assert_eq!(
            candidates[0].text_with_suffix(&SuffixConfig::default()),
            format!("foo{MAIN_SEPARATOR_STR}")
        );
        assert_eq!(
            candidates[1].text_with_suffix(&SuffixConfig::default()),
            "foo "
        );
    }

    #[test]
    fn abbreviation_separates_trigger_from_insert_text() {
        let c = Candidate::abbreviation(
            "gcm".to_string(),
            "git commit -m '{{cursor}}'".to_string(),
            "commit with a message".to_string(),
        );
        assert_eq!(c.text, "gcm");
        assert_eq!(c.insert_text.as_deref(), Some("git commit -m ''"));
        assert_eq!(c.cursor_offset, Some(15));
        assert_eq!(c.description, "git commit -m '' — commit with a message");
        assert_eq!(c.kind, "abbreviation");
    }

    #[test]
    fn abbreviation_uses_expansion_as_description_when_label_is_absent() {
        let c = Candidate::abbreviation("gs".into(), "git status".into(), String::new());
        assert_eq!(c.description, "git status");
    }

    #[test]
    fn abbreviation_escapes_control_whitespace_in_description() {
        let c = Candidate::abbreviation("multi".into(), "printf 'a\tb\n'".into(), String::new());
        assert_eq!(c.description, "printf 'a\\tb\\n'");
    }

    #[test]
    fn abbreviation_dismiss_with_space_expands_and_appends_space() {
        let c = Candidate::abbreviation("gs".into(), "git status".into(), String::new());
        assert_eq!(
            c.text_for_dismiss_with_space(&SuffixConfig::default(), true),
            "git status "
        );
    }

    #[test]
    fn text_with_suffix_directory() {
        let c = Candidate::parse_line("src\t\tdirectory");
        assert_eq!(
            c.text_with_suffix(&SuffixConfig::default()),
            format!("src{MAIN_SEPARATOR_STR}")
        );
    }

    #[test]
    fn text_with_suffix_directory_already_slashed() {
        let c = Candidate::parse_line("src/\t\tdirectory");
        assert_eq!(
            c.text_with_suffix(&SuffixConfig::default()),
            format!("src{MAIN_SEPARATOR_STR}")
        );
    }

    #[test]
    fn text_with_suffix_directory_empty_override_removes_trailing_slash() {
        let c = Candidate::parse_line("src/\t\tdirectory");
        let suffixes = SuffixConfig::default().with_override("directory", "");
        assert_eq!(c.text_with_suffix(&suffixes), "src");
    }

    #[test]
    fn text_with_suffix_directory_custom_override_replaces_trailing_slash() {
        let c = Candidate::parse_line("src/\t\tdirectory");
        let suffixes = SuffixConfig::default().with_override("directory", " ");
        assert_eq!(c.text_with_suffix(&suffixes), "src ");
    }

    #[test]
    fn text_with_suffix_command() {
        let c = Candidate::parse_line("git\t\tcommand");
        assert_eq!(c.text_with_suffix(&SuffixConfig::default()), "git ");
    }

    #[test]
    fn text_with_suffix_file_keeps_path_and_appends_file_suffix() {
        let c = Candidate::parse_line("notes.txt\t\tfile");
        assert_eq!(c.text_with_suffix(&SuffixConfig::default()), "notes.txt ");
    }

    #[test]
    fn path_kinds_keep_file_and_directory_suffixes_distinct() {
        let directory = Candidate::parse_line("src\t\tdirectory");
        let file = Candidate::parse_line("src/main.rs\t\tfile");
        let suffixes = SuffixConfig::default();

        assert_eq!(
            directory.text_with_suffix(&suffixes),
            format!("src{MAIN_SEPARATOR_STR}")
        );
        assert_eq!(file.text_with_suffix(&suffixes), "src/main.rs ");
    }

    #[test]
    fn text_with_suffix_command_rescue_uses_command_suffix() {
        let c = Candidate::parse_line("git\t\tcommand_rescue");
        let command = Candidate::parse_line("git\t\tcommand");
        assert_eq!(c.kind_priority(), command.kind_priority());
        assert_eq!(c.text_with_suffix(&SuffixConfig::default()), "git ");
    }

    #[test]
    fn text_with_suffix_unknown_kind() {
        let c = Candidate::parse_line("foo\t\tother");
        assert_eq!(c.text_with_suffix(&SuffixConfig::default()), "foo");
    }

    #[test]
    fn text_with_suffix_uses_custom_config() {
        let c = Candidate::parse_line("git\t\tcommand");
        let custom = SuffixConfig::default().with_override("command", "!");
        assert_eq!(c.text_with_suffix(&custom), "git!");
    }

    #[test]
    fn text_with_suffix_for_command_position_adds_space_for_empty_kind() {
        let c = Candidate::parse_line("git\t\t");
        assert_eq!(
            c.text_with_suffix_for_command_position(&SuffixConfig::default(), true),
            "git "
        );
    }

    #[test]
    fn text_with_suffix_for_command_position_uses_command_override_for_empty_kind() {
        let c = Candidate::parse_line("git\t\t");
        let suffixes = SuffixConfig::default().with_override("command", "!");
        assert_eq!(
            c.text_with_suffix_for_command_position(&suffixes, true),
            "git!"
        );
    }

    #[test]
    fn text_with_suffix_for_command_position_honors_empty_command_override() {
        let c = Candidate::parse_line("git\t\t");
        let suffixes = SuffixConfig::default().with_override("command", "");
        assert_eq!(
            c.text_with_suffix_for_command_position(&suffixes, true),
            "git"
        );
    }

    #[test]
    fn text_with_suffix_for_command_position_keeps_paths_without_space() {
        let c = Candidate::parse_line("./script\t\t");
        assert_eq!(
            c.text_with_suffix_for_command_position(&SuffixConfig::default(), true),
            "./script"
        );
    }

    #[test]
    fn text_for_dismiss_with_space_unknown_kind() {
        let c = Candidate::parse_line("git\t\t");
        assert_eq!(
            c.text_for_dismiss_with_space(&SuffixConfig::default(), false),
            "git "
        );
    }

    #[test]
    fn text_for_dismiss_with_space_directory_keeps_slash() {
        let c = Candidate::parse_line("src\t\tdirectory");
        assert_eq!(
            c.text_for_dismiss_with_space(&SuffixConfig::default(), false),
            format!("src{MAIN_SEPARATOR_STR}")
        );
    }

    #[test]
    fn text_for_dismiss_with_space_uses_command_override_for_empty_kind() {
        let c = Candidate::parse_line("git\t\t");
        let suffixes = SuffixConfig::default().with_override("command", "!");
        assert_eq!(c.text_for_dismiss_with_space(&suffixes, true), "git! ");
    }

    #[test]
    fn candidate_extras_is_empty_and_retained_bytes_account_for_all_fields() {
        let empty = CandidateExtras::default();
        assert!(empty.is_empty());
        assert_eq!(empty.retained_bytes(), size_of::<CandidateExtras>());

        assert!(
            !CandidateExtras {
                replace_span: Some(EditSpan { start: 0, end: 1 }),
                ..Default::default()
            }
            .is_empty()
        );
        assert!(
            !CandidateExtras {
                spelling: Some(PayloadSpelling::Unquoted),
                ..Default::default()
            }
            .is_empty()
        );
        let with_sfx = CandidateExtras {
            explicit_suffix: Some(String::from(" -> ")),
            prematched_for_query: Some(Arc::from("prefix")),
            ..Default::default()
        };
        assert!(!with_sfx.is_empty());
        assert!(
            !CandidateExtras {
                explicit_suffix: Some(String::from(" ")),
                ..Default::default()
            }
            .is_empty()
        );
        assert!(
            !CandidateExtras {
                prematched_for_query: Some(Arc::from("p")),
                ..Default::default()
            }
            .is_empty()
        );
        assert_eq!(
            with_sfx.retained_bytes(),
            size_of::<CandidateExtras>() + with_sfx.explicit_suffix.as_ref().unwrap().capacity()
        );

        // Setters allocate lazily and release the Box once every field becomes None.
        let mut c = Candidate::parse_line("git\t\tcommand");
        assert!(c.extras.is_none());
        c.set_replace_span(None);
        assert!(c.extras.is_none());
        c.set_prematched_for_query(None);
        assert!(c.extras.is_none());

        let span = EditSpan { start: 2, end: 5 };
        c.set_replace_span(Some(span));
        assert_eq!(c.replace_span(), Some(span));
        c.set_prematched_for_query(Some(Arc::from("gi")));
        assert_eq!(c.prematched_for_query(), Some("gi"));
        assert!(c.is_prematched_for("gi"));
        assert!(!c.is_prematched_for("g"));
        c.set_replace_span(None);
        assert_eq!(c.replace_span(), None);
        assert!(c.extras.is_some());
        c.set_prematched_for_query(None);
        assert_eq!(c.prematched_for_query(), None);
        assert!(!c.is_prematched_for("gi"));
        assert!(c.extras.is_none());
    }

    #[test]
    fn resolve_insertion_payload_splits_explicit_command_and_directory_suffixes() {
        let defaults = SuffixConfig::default();

        // Explicit suffix with and without dismiss.
        let mut with_colon = Candidate::parse_line("key\t\t");
        with_colon.extras = Some(Box::new(CandidateExtras {
            spelling: Some(PayloadSpelling::Unquoted),
            explicit_suffix: Some(":".into()),
            ..Default::default()
        }));
        assert_eq!(
            with_colon.resolve_insertion_payload(&defaults, false, false),
            Some(InsertionPayload::UnquotedLiteral {
                text: "key".into(),
                suffix: ":".into(),
            })
        );
        assert_eq!(
            with_colon.resolve_insertion_payload(&defaults, false, true),
            Some(InsertionPayload::UnquotedLiteral {
                text: "key".into(),
                suffix: ": ".into(),
            })
        );

        // Command-position empty kind: Unquoted preserves trailing space as data; PreQuoted does not double it.
        let mut cmd = Candidate::parse_line("echo\t\t");
        cmd.extras = Some(Box::new(CandidateExtras {
            spelling: Some(PayloadSpelling::Unquoted),
            ..Default::default()
        }));
        assert_eq!(
            cmd.resolve_insertion_payload(&defaults, true, false),
            Some(InsertionPayload::UnquotedLiteral {
                text: "echo".into(),
                suffix: " ".into(),
            })
        );
        let mut cmd_unquoted_space = Candidate::parse_line("echo \t\t");
        cmd_unquoted_space.extras = Some(Box::new(CandidateExtras {
            spelling: Some(PayloadSpelling::Unquoted),
            ..Default::default()
        }));
        assert_eq!(
            cmd_unquoted_space.resolve_insertion_payload(&defaults, true, true),
            Some(InsertionPayload::UnquotedLiteral {
                text: "echo ".into(),
                suffix: " ".into(),
            })
        );
        let cmd_prequoted_plain = Candidate::parse_line("echo\t\t");
        assert_eq!(
            cmd_prequoted_plain.resolve_insertion_payload(&defaults, true, false),
            Some(InsertionPayload::PreQuotedNative {
                text: "echo ".into(),
            })
        );
        let cmd_prequoted_space = Candidate::parse_line("echo \t\t");
        assert_eq!(
            cmd_prequoted_space.resolve_insertion_payload(&defaults, true, true),
            Some(InsertionPayload::PreQuotedNative {
                text: "echo ".into(),
            })
        );
        let file_trailing_slash = Candidate::parse_line("dir/\t\tfile");
        assert_eq!(
            file_trailing_slash.resolve_insertion_payload(&defaults, false, false),
            Some(InsertionPayload::PreQuotedNative {
                text: "dir/ ".into(),
            })
        );
        let mut cmd_path = Candidate::parse_line("./run\t\t");
        cmd_path.extras = Some(Box::new(CandidateExtras {
            spelling: Some(PayloadSpelling::Unquoted),
            ..Default::default()
        }));
        assert_eq!(
            cmd_path.resolve_insertion_payload(&defaults, true, true),
            Some(InsertionPayload::UnquotedLiteral {
                text: "./run".into(),
                suffix: " ".into(),
            })
        );
        let mut cmd_dir_path = Candidate::parse_line("dir/\t\t");
        cmd_dir_path.extras = Some(Box::new(CandidateExtras {
            spelling: Some(PayloadSpelling::Unquoted),
            ..Default::default()
        }));
        assert_eq!(
            cmd_dir_path.resolve_insertion_payload(&defaults, true, true),
            Some(InsertionPayload::UnquotedLiteral {
                text: "dir/".into(),
                suffix: String::new(),
            })
        );

        // Directory root "/" keeps "/" as base; "sub/" strips "/" and uses override.
        let mut root_dir = Candidate::parse_line("/\t\tdirectory");
        root_dir.extras = Some(Box::new(CandidateExtras {
            spelling: Some(PayloadSpelling::Unquoted),
            ..Default::default()
        }));
        assert_eq!(
            root_dir.resolve_insertion_payload(&defaults, false, true),
            Some(InsertionPayload::UnquotedLiteral {
                text: "/".into(),
                suffix: String::new(),
            })
        );
        let mut sub_dir = Candidate::parse_line("my dir/\t\tdirectory");
        sub_dir.extras = Some(Box::new(CandidateExtras {
            spelling: Some(PayloadSpelling::Unquoted),
            ..Default::default()
        }));
        let space_dir = SuffixConfig::default().with_override("directory", " ");
        assert_eq!(
            sub_dir.resolve_insertion_payload(&space_dir, false, false),
            Some(InsertionPayload::UnquotedLiteral {
                text: "my dir".into(),
                suffix: " ".into(),
            })
        );
        let empty_dir = SuffixConfig::default().with_override("directory", "");
        assert_eq!(
            sub_dir.resolve_insertion_payload(&empty_dir, false, false),
            Some(InsertionPayload::UnquotedLiteral {
                text: "my dir".into(),
                suffix: String::new(),
            })
        );
        assert_eq!(
            sub_dir.resolve_insertion_payload(&empty_dir, false, true),
            Some(InsertionPayload::UnquotedLiteral {
                text: "my dir".into(),
                suffix: " ".into(),
            })
        );

        // Trailing space in an Unquoted filename is data (still gets separator), while PreQuoted suppresses doubling.
        let mut unquoted_trailing = Candidate::parse_line("foo \t\tfile");
        unquoted_trailing.extras = Some(Box::new(CandidateExtras {
            spelling: Some(PayloadSpelling::Unquoted),
            ..Default::default()
        }));
        assert_eq!(
            unquoted_trailing.resolve_insertion_payload(&defaults, false, true),
            Some(InsertionPayload::UnquotedLiteral {
                text: "foo ".into(),
                suffix: " ".into(),
            })
        );
        let prequoted_trailing = Candidate::parse_line("foo \t\t");
        assert_eq!(
            prequoted_trailing.resolve_insertion_payload(&defaults, false, true),
            Some(InsertionPayload::PreQuotedNative {
                text: "foo ".into(),
            })
        );

        // Suffix already ending with separator ("/") or space (" ") does not get another space on dismiss.
        assert_eq!(
            sub_dir.resolve_insertion_payload(&defaults, false, true),
            Some(InsertionPayload::UnquotedLiteral {
                text: "my dir".into(),
                suffix: std::path::MAIN_SEPARATOR_STR.into(),
            })
        );
        let mut cmd_spaced = Candidate::parse_line("git\t\tcommand");
        cmd_spaced.extras = Some(Box::new(CandidateExtras {
            spelling: Some(PayloadSpelling::Unquoted),
            ..Default::default()
        }));
        assert_eq!(
            cmd_spaced.resolve_insertion_payload(&defaults, true, true),
            Some(InsertionPayload::UnquotedLiteral {
                text: "git".into(),
                suffix: " ".into(),
            })
        );

        // Literal spelling, insert_text with cursor_offset, and literal_path (including explicit_suffix & non-UTF-8).
        let mut lit_spelling = Candidate::parse_line("abbr\t\t");
        lit_spelling.cursor_offset = Some(2);
        lit_spelling.extras = Some(Box::new(CandidateExtras {
            spelling: Some(PayloadSpelling::Literal),
            ..Default::default()
        }));
        assert_eq!(
            lit_spelling.resolve_insertion_payload(&defaults, false, true),
            Some(InsertionPayload::LiteralWithCursor {
                text: "abbr ".into(),
                cursor_offset: Some(2),
            })
        );

        let mut with_insert = Candidate::parse_line("gc\t\tabbreviation");
        with_insert.insert_text = Some("git commit -m ''".into());
        with_insert.cursor_offset = Some(15);
        assert_eq!(
            with_insert.resolve_insertion_payload(&defaults, true, false),
            Some(InsertionPayload::LiteralWithCursor {
                text: "git commit -m ''".into(),
                cursor_offset: Some(15),
            })
        );
        assert_eq!(
            with_insert.resolve_insertion_payload(&defaults, true, true),
            Some(InsertionPayload::LiteralWithCursor {
                text: "git commit -m '' ".into(),
                cursor_offset: Some(15),
            })
        );

        let mut file_cand = Candidate::parse_line("readme.md\t\tfile");
        file_cand.literal_path = Some(LiteralPath {
            path: PathBuf::from("readme.md"),
            ignore_case: false,
        });
        file_cand.extras = Some(Box::new(CandidateExtras {
            explicit_suffix: Some(":".into()),
            ..Default::default()
        }));
        assert_eq!(
            file_cand.resolve_insertion_payload(&defaults, false, false),
            Some(InsertionPayload::UnquotedLiteral {
                text: "readme.md".into(),
                suffix: ":".into(),
            })
        );

        #[cfg(unix)]
        {
            use std::ffi::OsStr;
            use std::os::unix::ffi::OsStrExt;
            let mut bad_utf8 = Candidate::parse_line("bad\\xff\t\tfile");
            bad_utf8.literal_path = Some(LiteralPath {
                path: PathBuf::from(OsStr::from_bytes(b"bad\xff")),
                ignore_case: false,
            });
            assert_eq!(
                bad_utf8.resolve_insertion_payload(&defaults, false, true),
                None
            );
        }
    }

    #[test]
    fn dedup_in_place_normalizes_spelling_fills_metadata_and_keeps_distinct_semantics() {
        let mut implicit_prequoted = Candidate::parse_line("status\t\t");
        let mut explicit_prequoted = Candidate::parse_line("status\tshow tree\t");
        explicit_prequoted.extras = Some(Box::new(CandidateExtras {
            spelling: Some(PayloadSpelling::PreQuoted),
            prematched_for_query: Some(Arc::from("st")),
            ..Default::default()
        }));

        let mut distinct_span = Candidate::parse_line("status\tpartial\t");
        distinct_span.set_replace_span(Some(EditSpan { start: 4, end: 6 }));

        let mut distinct_unquoted = Candidate::parse_line("status\tunquoted\t");
        distinct_unquoted.extras = Some(Box::new(CandidateExtras {
            spelling: Some(PayloadSpelling::Unquoted),
            ..Default::default()
        }));

        let mut distinct_suffix = Candidate::parse_line("status\tcolon\t");
        distinct_suffix.extras = Some(Box::new(CandidateExtras {
            explicit_suffix: Some(":".into()),
            ..Default::default()
        }));

        // First candidate already has description and prematched; duplicate must not overwrite them.
        let mut keep_first = Candidate::parse_line("commit\trecord changes\t");
        keep_first.set_prematched_for_query(Some(Arc::from("co")));
        let mut dup_second = Candidate::parse_line("commit\tignored\t");
        dup_second.set_prematched_for_query(Some(Arc::from("com")));

        // Distinct insert_text, cursor_offset, and literal_path stay separate.
        let mut abbr_a = Candidate::parse_line("gs\t\tabbreviation");
        abbr_a.insert_text = Some("git status".into());
        let mut abbr_b = Candidate::parse_line("gs\t\tabbreviation");
        abbr_b.insert_text = Some("git stash".into());
        let mut abbr_c = Candidate::parse_line("gs\t\tabbreviation");
        abbr_c.insert_text = Some("git status".into());
        abbr_c.cursor_offset = Some(3);
        let mut path_a = Candidate::parse_line("file\t\tfile");
        path_a.literal_path = Some(PathBuf::from("a/file").into());
        let mut path_b = Candidate::parse_line("file\t\tfile");
        path_b.literal_path = Some(PathBuf::from("b/file").into());

        // Single-element and all-unique fast paths preserve input unchanged.
        let mut single = vec![Candidate::parse_line("only\tdesc\t")];
        Candidate::dedup_in_place(&mut single);
        assert_eq!(single.len(), 1);
        let mut all_unique = vec![
            Candidate::parse_line("alpha\t\t"),
            Candidate::parse_line("beta\t\t"),
        ];
        Candidate::dedup_in_place(&mut all_unique);
        assert_eq!(all_unique.len(), 2);

        implicit_prequoted.source_group = SourceGroup::default();
        let mut candidates = vec![
            implicit_prequoted,
            explicit_prequoted,
            distinct_span,
            distinct_unquoted,
            distinct_suffix,
            keep_first,
            dup_second,
            abbr_a,
            abbr_b,
            abbr_c,
            path_a,
            path_b,
        ];
        Candidate::dedup_in_place(&mut candidates);

        assert_eq!(candidates.len(), 10);
        assert_eq!(candidates[0].text, "status");
        assert_eq!(candidates[0].description, "show tree");
        assert_eq!(candidates[0].prematched_for_query(), Some("st"));
        assert_eq!(
            candidates[1].replace_span(),
            Some(EditSpan { start: 4, end: 6 })
        );
        assert_eq!(
            candidates[2].extras.as_deref().and_then(|e| e.spelling),
            Some(PayloadSpelling::Unquoted)
        );
        assert_eq!(
            candidates[3]
                .extras
                .as_deref()
                .and_then(|e| e.explicit_suffix.as_deref()),
            Some(":")
        );
        assert_eq!(candidates[4].text, "commit");
        assert_eq!(candidates[4].description, "record changes");
        assert_eq!(candidates[4].prematched_for_query(), Some("co"));
        assert_eq!(candidates[5].insert_text.as_deref(), Some("git status"));
        assert_eq!(candidates[6].insert_text.as_deref(), Some("git stash"));
        assert_eq!(candidates[7].cursor_offset, Some(3));
        assert_eq!(
            candidates[8].literal_path.as_deref(),
            Some(Path::new("a/file"))
        );
        assert_eq!(
            candidates[9].literal_path.as_deref(),
            Some(Path::new("b/file"))
        );
    }
}

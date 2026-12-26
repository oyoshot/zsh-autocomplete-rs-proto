use std::ops::Range;
use std::sync::Arc;
use std::{borrow::Cow, cmp::Ordering};

use crate::candidate::Candidate;
use crate::config::KindOrder;
use any_ascii::any_ascii_char;
use frizbee::{CaseMatching, Config as MatchConfig, Matcher, SortStrategy, UnicodeMatching};
use unicode_casefold::{Locale, UnicodeCaseFold, Variant};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};
use unicode_segmentation::UnicodeSegmentation;

pub struct FuzzyMatcher {
    kind_order: KindOrder,
    matcher: Matcher,
    config: MatchConfig,
    last_query: String,
    last_max_typos: u16,
}

pub struct ScoredCandidate {
    pub candidate: Candidate,
    pub score: u32,
}

pub struct ScoredMatch {
    pub candidate_idx: usize,
    pub score: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct MatchMode {
    max_typos: u16,
    /// No candidate matched, so the result lists candidates that the query
    /// starts with: the user typed past them (`README.mdx` for `README.md`).
    overshoot: bool,
}

impl MatchMode {
    pub(crate) fn is_overshoot(self) -> bool {
        self.overshoot
    }
}

pub(crate) struct FilterResult {
    pub matches: Vec<ScoredMatch>,
    pub mode: MatchMode,
}

impl Default for FuzzyMatcher {
    fn default() -> Self {
        Self::new()
    }
}

impl FuzzyMatcher {
    /// Return original UTF-8 ranges for display, including whole graphemes after folding.
    /// This is only needed for visible rows; filtering keeps its cheaper score-only path.
    pub(crate) fn highlight_ranges(
        &mut self,
        candidate: &Candidate,
        query: &str,
        mode: MatchMode,
    ) -> Vec<std::ops::Range<usize>> {
        // An overshoot candidate is the typed text minus its tail; marking it
        // as matched would hide the difference that the user has to notice.
        if query.is_empty() || mode.overshoot {
            return Vec::new();
        }
        let max_typos = mode.max_typos;
        let normalize = normalize_for_matching(query) == query;
        let file_ignores_case = candidate.filesystem_ignores_case();
        let fold_case =
            file_ignores_case || !(max_typos == 0 && query.chars().any(char::is_uppercase));
        let match_query = normalize_case_for_matching(query, fold_case);
        let mut graphemes = Vec::new();
        let normalized = if candidate.text.is_ascii() {
            Cow::Borrowed(candidate.text.as_str())
        } else {
            let (text, origins) = normalize_with_origins(&candidate.text, normalize, fold_case);
            graphemes = origins;
            Cow::Owned(text)
        };
        // Typo traceback must preserve whole characters around substitutions.
        // Strict matches use the cheaper byte traceback, validated below.
        // Score-only filtering retains its byte matcher and existing ranking.
        let unicode = if max_typos > 0 && !match_query.is_ascii() {
            UnicodeMatching::Always
        } else {
            UnicodeMatching::Ignore
        };
        self.ensure_matcher(&match_query, max_typos, unicode, file_ignores_case);
        let mut indices = match self.matcher.match_one_indices(normalized.as_ref(), 0) {
            Some(matched) => matched.indices,
            None if !match_query.is_ascii() => Vec::new(),
            None => return Vec::new(),
        };
        indices.sort_unstable();
        indices.dedup();
        let case_sensitive = match self.config.casing {
            CaseMatching::Ignore => false,
            CaseMatching::Smart => match_query.chars().any(char::is_uppercase),
            CaseMatching::Respect => true,
        };
        // Frizbee's long-haystack fallback can still return byte alignments,
        // even in Unicode mode. Reject split characters and unrelated scalars.
        let invalid_unicode = !match_query.is_ascii()
            && !character_alignment_matches(
                &match_query,
                &normalized,
                &indices,
                case_sensitive,
                max_typos > 0,
            );
        // Frizbee can accept a match but lose its traceback across a long gap.
        // Recover a complete subsequence in the same normalized text, without
        // altering candidate eligibility or scores. Never show a partial guess.
        // With typo rescue, a shorter alignment can be intentional.
        let incomplete =
            indices.is_empty() || (max_typos == 0 && indices.len() < match_query.len());
        if incomplete || invalid_unicode {
            if let Some(recovered) = subsequence_indices(&match_query, &normalized, case_sensitive)
            {
                indices = recovered;
            } else if invalid_unicode {
                indices.clear();
            }
        }

        if candidate.text.is_ascii() {
            return indices
                .into_iter()
                .map(|i| i as usize..i as usize + 1)
                .collect();
        }
        let mut ranges = Vec::new();
        let mut idx = indices.iter().copied().peekable();
        for g in graphemes {
            while idx
                .peek()
                .is_some_and(|&i| (i as usize) < g.normalized.start)
            {
                idx.next();
            }
            if idx.peek().is_some_and(|&i| (i as usize) < g.normalized.end) {
                ranges.push(g.original);
            }
        }
        ranges
    }

    pub fn new() -> Self {
        let config = MatchConfig {
            max_typos: Some(0),
            sort: SortStrategy::IndexAsc,
            unicode: UnicodeMatching::Ignore,
            ..MatchConfig::default()
        };
        Self {
            kind_order: KindOrder::default(),
            matcher: Matcher::new("", &config),
            config,
            last_query: String::new(),
            last_max_typos: 0,
        }
    }

    /// Apply the session's ordering before constructing its App and filter cache.
    pub fn with_kind_order(mut self, kind_order: KindOrder) -> Self {
        self.kind_order = kind_order;
        self
    }

    pub(crate) fn kind_order(&self) -> KindOrder {
        self.kind_order
    }

    fn ensure_matcher(
        &mut self,
        query: &str,
        max_typos: u16,
        unicode: UnicodeMatching,
        ignore_case: bool,
    ) {
        let casing = if ignore_case {
            CaseMatching::Ignore
        } else {
            CaseMatching::Smart
        };
        if self.last_max_typos != max_typos
            || self.config.unicode != unicode
            || self.config.casing != casing
        {
            self.config.casing = casing;
            self.config.max_typos = Some(max_typos);
            self.config.unicode = unicode;
            self.matcher.set_config(self.config.clone());
            self.last_max_typos = max_typos;
        }

        if self.last_query != query {
            self.matcher.set_pattern(query);
            self.last_query.clear();
            self.last_query.push_str(query);
        }
    }

    pub fn filter_matches(
        &mut self,
        candidates: &[Candidate],
        query: &str,
        fuzzy_scope: Option<&[usize]>,
    ) -> Vec<ScoredMatch> {
        self.filter_with_mode(candidates, query, fuzzy_scope)
            .matches
    }

    /// Keep the matching policy with the result, including when the scope no
    /// longer contains rescue commands or the result itself contains none.
    pub(crate) fn filter_with_mode(
        &mut self,
        candidates: &[Candidate],
        query: &str,
        fuzzy_scope: Option<&[usize]>,
    ) -> FilterResult {
        if query.is_empty() {
            let mut results: Vec<ScoredMatch> = candidates
                .iter()
                .enumerate()
                .map(|(candidate_idx, _)| ScoredMatch {
                    candidate_idx,
                    score: 0,
                })
                .collect();
            sort_empty_query_matches(&mut results, candidates, &self.kind_order);
            return FilterResult {
                matches: results,
                mode: MatchMode::default(),
            };
        }

        let max_typos =
            if query.chars().count() >= 3 && has_typo_rescue_candidates(candidates, fuzzy_scope) {
                typo_rescue_max_typos(query)
            } else {
                0
            };
        let matches = self.filter_frizbee_matches(candidates, query, fuzzy_scope, max_typos);
        if matches.is_empty() {
            let overshoot =
                self.filter_overshoot_matches(candidates, query, fuzzy_scope, max_typos);
            if !overshoot.is_empty() {
                return FilterResult {
                    matches: overshoot,
                    mode: MatchMode {
                        max_typos: 0,
                        overshoot: true,
                    },
                };
            }
        }
        FilterResult {
            matches,
            mode: MatchMode {
                max_typos,
                overshoot: false,
            },
        }
    }

    /// Fallback for a query that matches nothing: keep candidates whose text
    /// the query extends, longest first, so the closest one is on top.
    /// Kept out of line so the ordinary matching path compiles as before.
    #[cold]
    #[inline(never)]
    fn filter_overshoot_matches(
        &self,
        candidates: &[Candidate],
        query: &str,
        fuzzy_scope: Option<&[usize]>,
        max_typos: u16,
    ) -> Vec<ScoredMatch> {
        let overshoot = OvershootQuery::new(query, max_typos > 0);
        let matched = |candidate_idx: usize| {
            overshoot
                .score(&candidates[candidate_idx].text)
                .map(|score| ScoredMatch {
                    candidate_idx,
                    score,
                })
        };
        let mut results: Vec<ScoredMatch> = match fuzzy_scope {
            Some(scope) => scope.iter().filter_map(|&idx| matched(idx)).collect(),
            None => (0..candidates.len()).filter_map(matched).collect(),
        };
        sort_scored_matches(&mut results, candidates, &self.kind_order);
        results
    }

    pub fn filter(&mut self, candidates: &[Candidate], query: &str) -> Vec<ScoredCandidate> {
        self.filter_matches(candidates, query, None)
            .into_iter()
            .map(|m| ScoredCandidate {
                candidate: candidates[m.candidate_idx].clone(),
                score: m.score,
            })
            .collect()
    }

    /// The provider already checked the initial literal prefix. Keep those
    /// matches even if smart case or display escaping obscures the prefix,
    /// while respecting query-bound `prematched_for_query` so reused file sets
    /// never resurrect non-matching entries under a different query.
    pub(crate) fn include_collected_files(
        &self,
        candidates: &[Candidate],
        query: &str,
        matches: &mut Vec<ScoredMatch>,
    ) {
        if matches.len() == candidates.len() {
            return;
        }
        let mut matched = vec![false; candidates.len()];
        for row in matches.iter() {
            matched[row.candidate_idx] = true;
        }
        let previous_len = matches.len();
        let mut prematched_cache = PrematchedQueryCache::new(query);
        matches.extend(
            candidates
                .iter()
                .enumerate()
                .filter_map(|(index, candidate)| {
                    (!matched[index]
                        && candidate.literal_path.is_some()
                        && candidate
                            .prematched_for_query_arc()
                            .is_none_or(|bound| prematched_cache.matches(bound)))
                    .then_some(ScoredMatch {
                        candidate_idx: index,
                        score: 0,
                    })
                }),
        );
        if matches.len() != previous_len {
            sort_scored_matches(matches, candidates, &self.kind_order);
        }
    }
}

fn has_typo_rescue_candidates(candidates: &[Candidate], fuzzy_scope: Option<&[usize]>) -> bool {
    match fuzzy_scope {
        Some(scope) => scope
            .iter()
            .any(|&candidate_idx| candidates[candidate_idx].is_typo_rescue()),
        None => candidates.iter().any(Candidate::is_typo_rescue),
    }
}

fn typo_rescue_max_typos(query: &str) -> u16 {
    if query.chars().count() >= 5 { 2 } else { 1 }
}

impl FuzzyMatcher {
    fn filter_frizbee_matches(
        &mut self,
        candidates: &[Candidate],
        query: &str,
        fuzzy_scope: Option<&[usize]>,
        max_typos: u16,
    ) -> Vec<ScoredMatch> {
        let normalize_candidates = normalize_for_matching(query) == query;
        let smart_case = max_typos == 0 && query.chars().any(char::is_uppercase);
        let scope_len = fuzzy_scope.map_or(candidates.len(), <[usize]>::len);
        let indices = (0..scope_len).map(|i| fuzzy_scope.map_or(i, |scope| scope[i]));
        let mut results = Vec::new();
        // An uppercase query normally uses smart case. Case-insensitive
        // filesystem rows use a second batch with the folded query.
        let mut has_folded_files = false;
        let mut prematched_indices = Vec::new();
        let mut prematched_cache = PrematchedQueryCache::new(query);
        for folded_files in [false, true] {
            if folded_files && !has_folded_files {
                break;
            }
            let fold_case = !smart_case || folded_files;
            let match_query = normalize_case_for_matching(query, fold_case);
            let query_len = match_query.chars().count();
            let mut candidate_indices = Vec::new();
            let mut haystacks = Vec::new();
            for candidate_idx in indices.clone() {
                let candidate = &candidates[candidate_idx];
                if !folded_files
                    && candidate
                        .prematched_for_query_arc()
                        .is_some_and(|bound| prematched_cache.matches(bound))
                {
                    prematched_indices.push(candidate_idx);
                }
                if smart_case {
                    let ignore_case = candidate.filesystem_ignores_case();
                    has_folded_files |= ignore_case;
                    if ignore_case != folded_files {
                        continue;
                    }
                }
                let normalized_text = normalize_candidate_for_matching(
                    &candidate.text,
                    normalize_candidates,
                    fold_case,
                );
                if should_match_candidate(
                    candidate,
                    &normalized_text,
                    &match_query,
                    query_len,
                    max_typos > 0,
                    usize::from(max_typos),
                    !fold_case,
                ) {
                    candidate_indices.push(candidate_idx);
                    haystacks.push(normalized_text);
                }
            }
            if haystacks.is_empty() {
                continue;
            }
            self.ensure_matcher(
                &match_query,
                max_typos,
                UnicodeMatching::Ignore,
                folded_files,
            );
            results.extend(self.matcher.match_iter(&haystacks).filter_map(|m| {
                candidate_indices
                    .get(m.index as usize)
                    .copied()
                    .map(|candidate_idx| ScoredMatch {
                        candidate_idx,
                        score: u32::from(m.score),
                    })
            }));
        }

        if !prematched_indices.is_empty() {
            let mut matched = vec![false; candidates.len()];
            for row in &results {
                matched[row.candidate_idx] = true;
            }
            for idx in prematched_indices {
                if !matched[idx] {
                    matched[idx] = true;
                    results.push(ScoredMatch {
                        candidate_idx: idx,
                        score: 0,
                    });
                }
            }
        }

        sort_scored_matches(&mut results, candidates, &self.kind_order);
        results
    }
}

/// Caches the last checked `Arc<str>` pointer for one query so candidates
/// sharing a single query-bound `Arc<str>` avoid repeated O(Q) comparisons.
struct PrematchedQueryCache<'q, 'c> {
    query: &'q str,
    last: Option<(&'c Arc<str>, bool)>,
}

impl<'q, 'c> PrematchedQueryCache<'q, 'c> {
    fn new(query: &'q str) -> Self {
        Self { query, last: None }
    }

    fn matches(&mut self, bound: &'c Arc<str>) -> bool {
        if let Some((prev, matched)) = self.last
            && Arc::ptr_eq(prev, bound)
        {
            return matched;
        }
        let matched = bound.as_ref() == self.query;
        self.last = Some((bound, matched));
        matched
    }
}

/// Recognizes candidates that a query extends, using the same case and Latin
/// folding as ordinary matching so `readme.mdx` still reaches `README.md`.
pub(crate) struct OvershootQuery<'a> {
    query: Cow<'a, str>,
    normalize: bool,
    fold_case: bool,
    /// Byte offset in `query` right after the last non-name character (0 if all
    /// characters are name characters). A candidate matched as a prefix of
    /// `query` was typed past with name characters iff `text.len() > name_tail_start`.
    name_tail_start: usize,
}

impl<'a> OvershootQuery<'a> {
    /// `fold_case` matches ordinary matching, which ignores case whenever
    /// typo rescue is active and otherwise uses smart case.
    pub(crate) fn new(query: &'a str, typo_rescue: bool) -> Self {
        let normalize = normalize_for_matching(query) == query;
        let fold_case = typo_rescue || !query.chars().any(char::is_uppercase);
        let query = normalize_case_for_matching(query, fold_case);
        let name_tail_start = query
            .char_indices()
            .rfind(|&(_, c)| !is_name_char(c))
            .map_or(0, |(idx, c)| idx + c.len_utf8());
        Self {
            query,
            normalize,
            fold_case,
            name_tail_start,
        }
    }

    /// Returns the candidate's length in characters when the query starts with
    /// it and continues past it with name characters only, so a longer, closer
    /// candidate scores higher.
    pub(crate) fn score(&self, text: &str) -> Option<u32> {
        if self.name_tail_start == self.query.len() {
            return None;
        }
        // Reject most candidates before normalizing all of them. ASCII
        // normalizes to itself, and normalizing the first character alone
        // yields the first normalized character, since combining marks only
        // follow a base character.
        let first = text.chars().next()?;
        let first_matches = |a: char| {
            self.query.chars().next().is_none_or(|b| {
                if self.fold_case {
                    a.eq_ignore_ascii_case(&b)
                } else {
                    a == b
                }
            })
        };
        if first.is_ascii() {
            if !first_matches(first) {
                return None;
            }
        } else {
            let head = normalize_candidate_for_matching(
                &text[..first.len_utf8()],
                self.normalize,
                self.fold_case,
            );
            if !head.chars().next().is_none_or(first_matches) {
                return None;
            }
        }
        // ASCII text keeps its length through normalization.
        if text.is_ascii() && text.len() >= self.query.len() {
            return None;
        }
        let text = normalize_candidate_for_matching(text, self.normalize, self.fold_case);
        if text.len() >= self.query.len() {
            return None;
        }
        // Only a name extended by more of a name was typed past. A separator
        // or shell syntax means the user went on to something else: a path
        // inside a directory (`dir/file`), an option value (`of=file`), or a
        // glob or brace expansion that Tab must still expand (`log*`).
        // Since `query[name_tail_start..]` consists solely of name characters
        // and any character ending at `name_tail_start` is a non-name character,
        // `text.len() > name_tail_start` is equivalent to `text` ending with a
        // name character and `query[text.len()..]` containing only name chars.
        if text.len() <= self.name_tail_start {
            return None;
        }
        let head = self.query.get(..text.len())?;
        let matches = if self.fold_case {
            head.eq_ignore_ascii_case(&text)
        } else {
            head == text
        };
        if !matches {
            return None;
        }
        Some(u32::try_from(text.chars().count()).unwrap_or(u32::MAX))
    }
}

fn is_name_char(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '.' | '-' | '_' | '+')
}

fn should_match_candidate(
    candidate: &Candidate,
    normalized_text: &str,
    normalized_query: &str,
    query_len: usize,
    rescue_only: bool,
    max_typos: usize,
    smart_case: bool,
) -> bool {
    if rescue_only {
        if candidate.is_user_defined() {
            // User abbreviations remain eligible when command typo rescue is
            // active; they are injected independently of the rescue source.
        } else if !candidate.is_typo_rescue()
            || normalized_text.chars().count().abs_diff(query_len) > max_typos
        {
            return false;
        }
    }

    !smart_case || case_sensitive_subsequence_matches(normalized_query, normalized_text)
}

fn normalize_for_matching(text: &str) -> Cow<'_, str> {
    if text.is_ascii() {
        Cow::Borrowed(text)
    } else {
        let mut normalized = String::with_capacity(text.len());
        let mut changed = false;

        for c in text.nfd() {
            let mapped = latin_normalized_char(c);
            changed |= mapped != Some(c);
            if let Some(mapped) = mapped {
                normalized.push(mapped);
            }
        }

        if changed {
            Cow::Owned(normalized)
        } else {
            Cow::Borrowed(text)
        }
    }
}

fn latin_normalized_char(c: char) -> Option<char> {
    (!is_combining_mark(c)).then(|| latin_ascii_equivalent(c))
}

struct GraphemeOrigin {
    normalized: Range<usize>,
    original: Range<usize>,
}

/// Emit the matching text and its source ranges together. The decision to keep
/// NFD output is global, just as in normalize_for_matching: an accent elsewhere
/// can cause Hangul to stay decomposed when smart case skips the NFC pass.
fn normalize_with_origins(
    text: &str,
    normalize: bool,
    fold_case: bool,
) -> (String, Vec<GraphemeOrigin>) {
    let decompose = normalize && text.nfd().any(|c| latin_normalized_char(c) != Some(c));
    let mut normalized = String::with_capacity(text.len());
    let mut origins = Vec::new();
    for (offset, grapheme) in text.grapheme_indices(true) {
        let latin = if decompose {
            Cow::Owned(
                grapheme
                    .nfd()
                    .filter_map(latin_normalized_char)
                    .collect::<String>(),
            )
        } else {
            Cow::Borrowed(grapheme)
        };
        let folded = if fold_case {
            normalize_case_for_matching(&latin, true)
        } else {
            Cow::Borrowed(latin.as_ref())
        };
        let start = normalized.len();
        normalized.push_str(&folded);
        origins.push(GraphemeOrigin {
            normalized: start..normalized.len(),
            original: offset..offset + grapheme.len(),
        });
    }
    (normalized, origins)
}

fn normalize_case_for_matching(text: &str, fold_case: bool) -> Cow<'_, str> {
    if text.is_ascii() {
        return Cow::Borrowed(text);
    }

    // frizbee folds ASCII bytes only, so fold non-ASCII before matching.
    let mut normalized = String::with_capacity(text.len());
    let mut changed = false;
    for c in text.chars() {
        if c.is_ascii() {
            normalized.push(c);
            continue;
        }

        let folded_char = if fold_case {
            let mut chars = c.case_fold_with(Variant::Simple, Locale::NonTurkic);
            let folded_char = chars.next().unwrap_or(c);
            debug_assert!(chars.next().is_none());
            folded_char
        } else {
            c
        };
        changed |= folded_char != c;
        normalized.push(folded_char);
    }

    let canonical: String = normalized.nfc().collect();
    changed |= canonical != normalized;

    if changed {
        Cow::Owned(canonical)
    } else {
        Cow::Borrowed(text)
    }
}

fn normalize_candidate_for_matching(text: &str, normalize: bool, fold_case: bool) -> Cow<'_, str> {
    match (normalize, fold_case) {
        (false, false) => Cow::Borrowed(text),
        (false, true) => normalize_case_for_matching(text, true),
        (true, false) => normalize_for_matching(text),
        (true, true) => {
            let normalized = normalize_for_matching(text);
            match normalize_case_for_matching(&normalized, true) {
                Cow::Borrowed(_) => normalized,
                Cow::Owned(folded) => Cow::Owned(folded),
            }
        }
    }
}

// Match Nucleo-style Latin ASCII folding without romanizing non-Latin scripts.
fn latin_ascii_equivalent(c: char) -> char {
    match c {
        'ß' => 's',
        'ẞ' => 'S',
        _ if is_latin_ascii_fold_candidate(c) => {
            let folded = any_ascii_char(c);
            let mut chars = folded.chars();
            match (chars.next(), chars.next()) {
                (Some(ascii), None) if ascii.is_ascii_alphabetic() => ascii,
                _ => c,
            }
        }
        _ => c,
    }
}

fn is_latin_ascii_fold_candidate(c: char) -> bool {
    matches!(
        c as u32,
        0x00C0..=0x02AF | 0x1D00..=0x1EFF | 0x2071 | 0x2095..=0x209C | 0x2184
    )
}

fn case_sensitive_subsequence_matches(query: &str, haystack: &str) -> bool {
    let mut chars = haystack.chars();
    query
        .chars()
        .all(|query_char| chars.any(|c| c == query_char))
}

fn character_alignment_matches(
    query: &str,
    haystack: &str,
    mut indices: &[u32],
    case_sensitive: bool,
    allow_typos: bool,
) -> bool {
    let mut query_chars = query.chars();
    while let Some(&start) = indices.first() {
        let Some(c) = haystack
            .get(start as usize..)
            .and_then(|s| s.chars().next())
        else {
            return false;
        };
        let len = c.len_utf8();
        if indices.len() < len || !(0..len).all(|i| indices[i] == start + i as u32) {
            return false;
        }
        let matches = |q: char| q == c || (!case_sensitive && q.eq_ignore_ascii_case(&c));
        let matched = if allow_typos {
            query_chars.any(matches)
        } else {
            query_chars.next().is_some_and(matches)
        };
        if !matched {
            return false;
        }
        indices = &indices[len..];
    }
    allow_typos || query_chars.next().is_none()
}

fn subsequence_indices(query: &str, haystack: &str, case_sensitive: bool) -> Option<Vec<u32>> {
    let mut chars = haystack.char_indices();
    let mut indices = Vec::with_capacity(query.len());
    for query_char in query.chars() {
        let (offset, matched) = chars.find(|&(_, c)| {
            c == query_char || (!case_sensitive && c.eq_ignore_ascii_case(&query_char))
        })?;
        indices.extend((offset..offset + matched.len_utf8()).map(|i| i as u32));
    }
    Some(indices)
}

fn compare_scored_candidates(
    a: &Candidate,
    a_score: u32,
    b: &Candidate,
    b_score: u32,
    order: &KindOrder,
) -> Ordering {
    b_score
        .cmp(&a_score)
        .then_with(|| a.text.len().cmp(&b.text.len()))
        .then_with(|| {
            order
                .priority(a.kind_priority())
                .cmp(&order.priority(b.kind_priority()))
        })
        .then_with(|| a.text.cmp(&b.text))
}

/// Orders by kind, then by source group, then by text within groups that
/// are sorted. The sort is stable, so groups that keep their order list
/// candidates as the source gave them.
fn compare_empty_candidates(a: &Candidate, b: &Candidate, order: &KindOrder) -> Ordering {
    // The whole group, not only its index, identifies it, so candidates
    // with different orders never compare by different rules.
    let group = a.source_group;
    order
        .priority(a.kind_priority())
        .cmp(&order.priority(b.kind_priority()))
        .then(group.cmp(&b.source_group))
        .then_with(|| {
            if group.keep_order {
                return Ordering::Equal;
            }
            let by_text = if group.numeric {
                compare_numeric_text(&a.text, &b.text)
            } else {
                a.text.cmp(&b.text)
            };
            if group.reverse {
                by_text.reverse()
            } else {
                by_text
            }
        })
}

/// Compares runs of ASCII digits by value and everything else by character,
/// so "file2" sorts before "file10". Equal values fall back to the text.
fn compare_numeric_text(a: &str, b: &str) -> Ordering {
    let (mut a_rest, mut b_rest) = (a, b);
    loop {
        match (a_rest.chars().next(), b_rest.chars().next()) {
            (None, None) => return a.cmp(b),
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(ac), Some(bc)) if ac.is_ascii_digit() && bc.is_ascii_digit() => {
                let a_len = a_rest.bytes().take_while(u8::is_ascii_digit).count();
                let b_len = b_rest.bytes().take_while(u8::is_ascii_digit).count();
                let a_num = a_rest[..a_len].trim_start_matches('0');
                let b_num = b_rest[..b_len].trim_start_matches('0');
                let by_value = a_num.len().cmp(&b_num.len()).then(a_num.cmp(b_num));
                if by_value != Ordering::Equal {
                    return by_value;
                }
                a_rest = &a_rest[a_len..];
                b_rest = &b_rest[b_len..];
            }
            (Some(ac), Some(bc)) => {
                if ac != bc {
                    return ac.cmp(&bc);
                }
                a_rest = &a_rest[ac.len_utf8()..];
                b_rest = &b_rest[bc.len_utf8()..];
            }
        }
    }
}

fn sort_empty_query_matches(
    results: &mut [ScoredMatch],
    candidates: &[Candidate],
    order: &KindOrder,
) {
    results.sort_by(|a, b| {
        compare_empty_candidates(
            &candidates[a.candidate_idx],
            &candidates[b.candidate_idx],
            order,
        )
    });
}

fn sort_scored_matches(results: &mut [ScoredMatch], candidates: &[Candidate], order: &KindOrder) {
    results.sort_unstable_by(|a, b| {
        compare_scored_candidates(
            &candidates[a.candidate_idx],
            a.score,
            &candidates[b.candidate_idx],
            b.score,
            order,
        )
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folded_files_and_smart_case_rows_keep_separate_matching_rules() {
        let mut file = Candidate::parse_line("Report\t\tfile");
        file.literal_path = Some(crate::candidate::LiteralPath {
            path: "Report".into(),
            ignore_case: true,
        });
        let candidates = [
            file,
            Candidate::parse_line("report\t\tabbreviation"),
            Candidate::parse_line("rEPo\t\tabbreviation"),
        ];
        let mut matcher = FuzzyMatcher::new();
        let result = matcher.filter_with_mode(&candidates, "rEPo", Some(&[0, 1, 2]));
        assert_eq!(result.matches.len(), 2);
        assert!(result.matches.iter().any(|row| row.candidate_idx == 0));
        assert!(result.matches.iter().any(|row| row.candidate_idx == 2));
        assert_eq!(
            matcher.highlight_ranges(&candidates[0], "rEPo", result.mode),
            [0..1, 1..2, 2..3, 3..4]
        );
    }

    #[test]
    fn query_typed_past_names_lists_them_longest_first_without_highlight() {
        let candidates = vec![
            Candidate::parse_line("READ\t\tfile"),
            Candidate::parse_line("README.md\t\tfile"),
            Candidate::parse_line("Rakefile\t\tfile"),
        ];
        let mut matcher = FuzzyMatcher::new();

        let result = matcher.filter_with_mode(&candidates, "readme.mdx", None);

        assert!(result.mode.is_overshoot());
        let texts: Vec<_> = result
            .matches
            .iter()
            .map(|m| candidates[m.candidate_idx].text.as_str())
            .collect();
        assert_eq!(texts, ["README.md", "READ"]);
        assert!(
            matcher
                .highlight_ranges(&candidates[1], "readme.mdx", result.mode)
                .is_empty()
        );
    }

    #[test]
    fn overshoot_is_only_a_fallback_when_nothing_matches() {
        let candidates = vec![
            Candidate::parse_line("README.md\t\tfile"),
            Candidate::parse_line("README.mdx\t\tfile"),
        ];
        let mut matcher = FuzzyMatcher::new();

        let result = matcher.filter_with_mode(&candidates, "README.mdx", None);

        assert!(!result.mode.is_overshoot());
        assert_eq!(result.matches.len(), 1);
        assert_eq!(
            candidates[result.matches[0].candidate_idx].text,
            "README.mdx"
        );
    }

    #[test]
    fn overshoot_respects_smart_case_and_scope() {
        let candidates = vec![
            Candidate::parse_line("readme.md\t\tfile"),
            Candidate::parse_line("README.md\t\tfile"),
        ];
        let mut matcher = FuzzyMatcher::new();

        let result = matcher.filter_with_mode(&candidates, "README.mdx", None);
        let texts: Vec<_> = result
            .matches
            .iter()
            .map(|m| candidates[m.candidate_idx].text.as_str())
            .collect();
        assert_eq!(texts, ["README.md"]);

        let scoped = matcher.filter_with_mode(&candidates, "readme.mdx", Some(&[0]));
        assert_eq!(scoped.matches.len(), 1);
        assert_eq!(scoped.matches[0].candidate_idx, 0);
    }

    #[test]
    fn overshoot_skips_directories_the_query_continues_into() {
        let candidates = vec![
            Candidate::parse_line("newdir\t\tdirectory"),
            Candidate::parse_line("newdir/\t\tdirectory"),
            Candidate::parse_line("src/main.rs\t\tfile"),
        ];
        let mut matcher = FuzzyMatcher::new();

        let result = matcher.filter_with_mode(&candidates, "newdir/file.txt", None);
        assert!(result.matches.is_empty());
        // The typed name's own segment can still be rescued below a directory.
        let result = matcher.filter_with_mode(&candidates, "src/main.rsx", None);
        assert!(result.mode.is_overshoot());
        assert_eq!(
            candidates[result.matches[0].candidate_idx].text,
            "src/main.rs"
        );
    }

    #[test]
    fn overshoot_skips_names_followed_by_separators_or_shell_syntax() {
        let candidates = vec![
            Candidate::parse_line("file.txt\t\tfile"),
            Candidate::parse_line("log\t\tfile"),
            Candidate::parse_line("of=\t\t"),
            Candidate::parse_line("--output=\t\toption"),
            Candidate::parse_line("host:\t\t"),
        ];
        let mut matcher = FuzzyMatcher::new();

        for query in [
            "file.txt{,.bak}",
            "file.txt.bak*",
            "log*",
            "log$HOME",
            "of=newfile",
            "--output=out.txt",
            "host:path",
        ] {
            let result = matcher.filter_with_mode(&candidates, query, None);
            assert!(!result.mode.is_overshoot(), "{query}");
        }
        // Name characters after the name are still typed past it.
        let result = matcher.filter_with_mode(&candidates, "file.txt.bak-2_x+y", None);
        assert!(result.mode.is_overshoot());
        assert_eq!(candidates[result.matches[0].candidate_idx].text, "file.txt");
    }

    #[test]
    fn overshoot_ignores_case_while_typo_rescue_does() {
        let candidates = vec![Candidate::parse_line("claude\tcommand\tcommand_rescue")];
        let mut matcher = FuzzyMatcher::new();

        let result = matcher.filter_with_mode(&candidates, "Claudecode", None);

        assert!(result.mode.is_overshoot());
        assert_eq!(result.matches.len(), 1);
    }

    #[test]
    fn command_typed_past_is_rescued_beyond_typo_budget() {
        let candidates = vec![
            Candidate::parse_line("claude\tcommand\tcommand_rescue"),
            Candidate::parse_line("clang\tcommand\tcommand_rescue"),
        ];
        let mut matcher = FuzzyMatcher::new();

        let result = matcher.filter_with_mode(&candidates, "claudecode", None);

        assert!(result.mode.is_overshoot());
        assert_eq!(result.matches.len(), 1);
        assert_eq!(candidates[result.matches[0].candidate_idx].text, "claude");
    }

    #[test]
    fn custom_kind_order_applies_to_empty_and_scored_queries_including_other_and_rescue() {
        let candidates = vec![
            Candidate::parse_line("gs\t\tdirectory"),
            Candidate::parse_line("gs\t\tfile"),
            Candidate::abbreviation("gs".into(), "git status".into(), String::new()),
            Candidate::parse_line("gs\t\tcommand"),
            Candidate::parse_line("gs\t\toption"),
            Candidate::parse_line("gs\t\tcommand_rescue"),
        ];
        let mut matcher =
            FuzzyMatcher::new().with_kind_order(KindOrder::new(&["other", "command"]).unwrap());
        for query in ["", "gs"] {
            let matches = matcher.filter(&candidates, query);
            let kinds: Vec<_> = matches.iter().map(|r| r.candidate.kind.as_str()).collect();
            assert_eq!(kinds[0], "option");
            assert!(kinds[1..3].contains(&"command"));
            assert!(kinds[1..3].contains(&"command_rescue"));
            assert_eq!(&kinds[3..], ["directory", "file", "abbreviation"]);
        }
    }

    #[test]
    fn custom_kind_order_preserves_score_and_length_precedence() {
        let order = KindOrder::new(&["abbreviation"]).unwrap();
        let command = Candidate::parse_line("gs\t\tcommand");
        let abbreviation =
            Candidate::abbreviation("gstatus".into(), "git status".into(), String::new());
        let candidates = vec![abbreviation.clone(), command.clone()];
        let results = FuzzyMatcher::new()
            .with_kind_order(order)
            .filter(&candidates, "gs");
        assert_eq!(results[0].candidate.kind, "command");
        assert!(results[0].score > results[1].score);
        assert_eq!(
            compare_scored_candidates(&command, 100, &abbreviation, 100, &order),
            Ordering::Less
        );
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
                ..Candidate::default()
            })
            .collect()
    }

    #[test]
    fn filter_result_records_mode_from_the_input_scope() {
        let candidates = vec![
            Candidate::abbreviation("gti-σΣ".into(), "git status".into(), String::new()),
            Candidate::parse_line("git\t\tcommand_rescue"),
        ];
        let mut matcher = FuzzyMatcher::new();
        for (query, scope, max_typos) in [
            ("", None, 0),
            ("gt", None, 0),
            ("gti", None, 1),
            ("gti-Σ", None, 2),
            ("gti-Σ", Some([0].as_slice()), 0),
        ] {
            let result = matcher.filter_with_mode(&candidates, query, scope);
            assert_eq!(result.mode.max_typos, max_typos, "{query} / {scope:?}");
            if query == "gti-Σ" {
                assert_eq!(result.matches.len(), 1);
                assert_eq!(result.matches[0].candidate_idx, 0);
            }
        }
    }

    #[test]
    fn highlight_ranges_follow_fuzzy_alignment_and_unicode_folding() {
        let mut matcher = FuzzyMatcher::new();
        for (text, query, expected) in [
            ("git-log", "gtl", vec![0..1, 2..3, 4..5]),
            ("café", "cafe", vec![0..1, 1..2, 2..3, 3..5]),
            ("cafe\u{301}", "café", vec![0..1, 1..2, 2..3, 3..6]),
            ("日本語.txt", "本", std::iter::once(3..6).collect()),
            ("Σ.txt", "σ", std::iter::once(0..2).collect()),
            ("git", "", vec![]),
            ("git", "G", vec![]),
        ] {
            let candidate = make_candidates(&[text]).remove(0);
            assert_eq!(
                matcher.highlight_ranges(&candidate, query, MatchMode::default()),
                expected,
                "{text} / {query}"
            );
        }
    }

    #[test]
    fn highlight_ranges_trace_complete_unicode_characters() {
        let mut matcher = FuzzyMatcher::new();
        for (text, query, expected) in [
            ("日本語入力.txt", "日.t", "日.t"),
            ("日本語入力.txt", "本.t", "本.t"),
            ("日本語入力.txt", "語.t", "語.t"),
            ("日本語入力.txt", "入力.t", "入力.t"),
            ("日本語入力.txt", "日力.t", "日力.t"),
            ("😀😃.txt", "😀.t", "😀.t"),
        ] {
            let candidate = make_candidates(&[text]).remove(0);
            let result = matcher.filter_with_mode(std::slice::from_ref(&candidate), query, None);
            assert_eq!(result.matches.len(), 1, "{text} / {query}");
            let score = result.matches[0].score;
            let ranges = matcher.highlight_ranges(&candidate, query, result.mode);
            let highlighted: String = ranges.iter().map(|r| &text[r.clone()]).collect();
            assert_eq!(highlighted, expected, "{text} / {query}");
            let filtered = matcher.filter_matches(std::slice::from_ref(&candidate), query, None);
            assert_eq!(filtered.len(), 1);
            assert_eq!(
                filtered[0].score, score,
                "highlighting changed filtering for {query}"
            );
        }
    }

    #[test]
    fn unicode_highlighting_rejects_byte_only_matches_in_long_candidates() {
        let mut matcher = FuzzyMatcher::new();
        for padding in [0, 4096] {
            for (suffix, expected) in [("本早入.txt", ""), ("本早入日.txt", "日.t")] {
                let text = format!("{}{suffix}", "x".repeat(padding));
                let candidate = make_candidates(&[&text]).remove(0);
                let result =
                    matcher.filter_with_mode(std::slice::from_ref(&candidate), "日.t", None);
                assert_eq!(result.matches.len(), 1, "{padding} / {suffix}");
                let ranges = matcher.highlight_ranges(&candidate, "日.t", result.mode);
                let highlighted: String = ranges.iter().map(|r| &text[r.clone()]).collect();
                assert_eq!(highlighted, expected, "{padding} / {suffix}");
            }
        }
    }

    #[test]
    fn highlight_ranges_recover_widely_separated_matches() {
        let mut matcher = FuzzyMatcher::new();
        for (text, query, expected) in [
            ("src/really-long-component-name/main.rs", "sm", "sm"),
            ("SRC/really-long-component-name/Main.rs", "sm", "Sm"),
            ("SRC/really-long-component-name/Main.rs", "SM", "SM"),
            ("śrc/really-long-component-name/main.rs", "sm", "śm"),
            ("śrc/really-long-component-name/main.rs", "śm", "śm"),
            ("한śrc/really-long-component-name/main.rs", "sm", "śm"),
            (
                "s\u{301}rc/really-long-component-name/main.rs",
                "sm",
                "s\u{301}m",
            ),
            ("Śrc/really-long-component-name/Main.rs", "SM", "ŚM"),
            ("日/really-long-component-name/本.rs", "日本", "日本"),
        ] {
            let candidate = make_candidates(&[text]).remove(0);
            assert_eq!(
                matcher
                    .filter_matches(std::slice::from_ref(&candidate), query, None)
                    .len(),
                1,
                "{text} / {query}"
            );
            let ranges = matcher.highlight_ranges(&candidate, query, MatchMode::default());
            let highlighted: String = ranges.iter().map(|r| &text[r.clone()]).collect();
            assert_eq!(highlighted, expected, "{text} / {query}");
        }
    }

    #[test]
    fn highlight_fallback_requires_a_complete_case_consistent_subsequence() {
        assert_eq!(
            subsequence_indices("sm", "Src/Main", false),
            Some(vec![0, 4])
        );
        assert_eq!(subsequence_indices("sm", "Src/Main", true), None);
        assert_eq!(subsequence_indices("SM", "src/main", true), None);
        assert_eq!(
            subsequence_indices("SM", "Src/Main", true),
            Some(vec![0, 4])
        );
        assert_eq!(subsequence_indices("ssm", "src/main", false), None);
        assert_eq!(subsequence_indices("gti", "git", false), None);
    }

    #[test]
    fn highlight_normalization_matches_filter_normalization() {
        for text in [
            "한ÉchoABCDEFG",
            "한Écho",
            "한Echo",
            "한E\u{301}cho",
            "한Écho",
            "Σίσυφος.txt",
            "İstanbul",
            "cafe\u{301}",
            "日本語.txt",
            "\u{301}É",
            "👩‍💻Écho",
        ] {
            for normalize in [false, true] {
                for fold_case in [false, true] {
                    let (normalized, origins) = normalize_with_origins(text, normalize, fold_case);
                    assert_eq!(
                        normalized,
                        normalize_candidate_for_matching(text, normalize, fold_case),
                        "{text}: normalize={normalize}, fold_case={fold_case}"
                    );
                    assert!(
                        origins
                            .iter()
                            .all(|g| text.get(g.original.clone()).is_some()
                                && normalized.get(g.normalized.clone()).is_some())
                    );
                }
            }
        }
    }

    #[test]
    fn highlight_ranges_keep_offsets_after_hangul_decomposition() {
        let mut matcher = FuzzyMatcher::new();
        for text in ["한ÉchoABCDEFG", "한Écho", "한E\u{301}cho"] {
            let candidate = make_candidates(&[text]).remove(0);
            assert!(
                !matcher
                    .filter_matches(std::slice::from_ref(&candidate), "E", None)
                    .is_empty()
            );
            let ranges = matcher.highlight_ranges(&candidate, "E", MatchMode::default());
            let highlighted: Vec<_> = ranges.iter().map(|range| &text[range.clone()]).collect();
            assert_eq!(
                highlighted,
                vec![if text.contains('É') {
                    "É"
                } else {
                    "E\u{301}"
                }],
                "{text}"
            );
        }
    }

    #[test]
    fn highlight_ranges_include_typo_rescue_matches() {
        let mut candidate = make_candidates(&["git"]).remove(0);
        candidate.kind = "command_rescue".into();
        let mut matcher = FuzzyMatcher::new();
        assert!(
            !matcher
                .filter_matches(&[candidate.clone()], "gti", None)
                .is_empty()
        );
        let ranges = matcher.highlight_ranges(
            &candidate,
            "gti",
            MatchMode {
                max_typos: 1,
                overshoot: false,
            },
        );
        assert!(!ranges.is_empty());
        assert!(
            ranges
                .iter()
                .all(|r| candidate.text.get(r.clone()).is_some())
        );
    }

    #[test]
    fn unicode_highlighting_keeps_typo_rescue_character_matches() {
        let mut matcher = FuzzyMatcher::new();
        for (text, query, expected) in [
            ("日本", "日x本", "日本"),
            ("日本語", "日木語", "日語"),
            ("😀😃x", "😀😄x", "😀x"),
        ] {
            let mut candidate = make_candidates(&[text]).remove(0);
            candidate.kind = "command_rescue".into();
            let result = matcher.filter_with_mode(std::slice::from_ref(&candidate), query, None);
            assert_eq!(result.matches.len(), 1, "{text} / {query}");
            let ranges = matcher.highlight_ranges(&candidate, query, result.mode);
            let highlighted: String = ranges.iter().map(|r| &text[r.clone()]).collect();
            assert_eq!(highlighted, expected, "{text} / {query}");
        }
    }

    #[test]
    fn empty_query_returns_all() {
        let mut m = FuzzyMatcher::new();
        let candidates = make_candidates(&["foo", "bar", "baz"]);
        let results = m.filter(&candidates, "");
        assert_eq!(results.len(), 3);
    }

    #[test]
    fn fuzzy_match_filters() {
        let mut m = FuzzyMatcher::new();
        let candidates = make_candidates(&["foo", "foobar", "bar", "baz"]);
        let results = m.filter(&candidates, "foo");
        assert!(results.iter().all(|r| r.candidate.text.contains("foo")));
        assert!(!results.is_empty());
    }

    #[test]
    fn no_match_returns_empty() {
        let mut m = FuzzyMatcher::new();
        let candidates = make_candidates(&["foo", "bar"]);
        let results = m.filter(&candidates, "zzz");
        assert_eq!(results.len(), 0);
    }

    #[test]
    fn normal_matching_strips_accents() {
        let mut m = FuzzyMatcher::new();
        let candidates = make_candidates(&["café", "cacao", "São-Paulo"]);

        let cafe_results = m.filter(&candidates, "cafe");
        let cafe_texts: Vec<&str> = cafe_results
            .iter()
            .map(|r| r.candidate.text.as_str())
            .collect();
        assert!(cafe_texts.contains(&"café"), "results: {cafe_texts:?}");

        let sao_results = m.filter(&candidates, "sao-paulo");
        let sao_texts: Vec<&str> = sao_results
            .iter()
            .map(|r| r.candidate.text.as_str())
            .collect();
        assert_eq!(
            sao_texts.first(),
            Some(&"São-Paulo"),
            "results: {sao_texts:?}"
        );
    }

    #[test]
    fn ascii_query_matches_non_decomposing_latin_letters() {
        let mut m = FuzzyMatcher::new();
        let candidates = make_candidates(&["Søren", "Łódź", "resume"]);

        let soren_results = m.filter(&candidates, "soren");
        let soren_texts: Vec<&str> = soren_results
            .iter()
            .map(|r| r.candidate.text.as_str())
            .collect();
        assert!(soren_texts.contains(&"Søren"), "results: {soren_texts:?}");

        let lodz_results = m.filter(&candidates, "lodz");
        let lodz_texts: Vec<&str> = lodz_results
            .iter()
            .map(|r| r.candidate.text.as_str())
            .collect();
        assert!(lodz_texts.contains(&"Łódź"), "results: {lodz_texts:?}");
    }

    #[test]
    fn accented_query_keeps_smart_normalization_asymmetric() {
        let mut m = FuzzyMatcher::new();
        let candidates = make_candidates(&["resume", "résumé", "RÉSUMÉ"]);

        let accented_results = m.filter(&candidates, "résumé");
        let accented_texts: Vec<&str> = accented_results
            .iter()
            .map(|r| r.candidate.text.as_str())
            .collect();
        assert!(
            !accented_texts.contains(&"resume"),
            "results: {accented_texts:?}"
        );
        assert!(
            accented_texts.contains(&"résumé"),
            "results: {accented_texts:?}"
        );
        assert!(
            accented_texts.contains(&"RÉSUMÉ"),
            "results: {accented_texts:?}"
        );

        let plain_results = m.filter(&candidates, "resume");
        let plain_texts: Vec<&str> = plain_results
            .iter()
            .map(|r| r.candidate.text.as_str())
            .collect();
        assert!(plain_texts.contains(&"resume"), "results: {plain_texts:?}");
        assert!(plain_texts.contains(&"résumé"), "results: {plain_texts:?}");
        assert!(plain_texts.contains(&"RÉSUMÉ"), "results: {plain_texts:?}");
    }

    #[test]
    fn decomposed_accented_query_matches_canonical_equivalents_only() {
        let mut m = FuzzyMatcher::new();
        let decomposed = "cafe\u{301}";
        let candidates = make_candidates(&["cafe", "café", decomposed]);

        let accented_results = m.filter(&candidates, decomposed);
        let accented_texts: Vec<&str> = accented_results
            .iter()
            .map(|r| r.candidate.text.as_str())
            .collect();
        assert!(
            !accented_texts.contains(&"cafe"),
            "results: {accented_texts:?}"
        );
        assert!(
            accented_texts.contains(&"café"),
            "results: {accented_texts:?}"
        );
        assert!(
            accented_texts.contains(&decomposed),
            "results: {accented_texts:?}"
        );

        let plain_results = m.filter(&candidates, "cafe");
        let plain_texts: Vec<&str> = plain_results
            .iter()
            .map(|r| r.candidate.text.as_str())
            .collect();
        assert!(plain_texts.contains(&"cafe"), "results: {plain_texts:?}");
        assert!(plain_texts.contains(&"café"), "results: {plain_texts:?}");
        assert!(
            plain_texts.contains(&decomposed),
            "results: {plain_texts:?}"
        );
    }

    #[test]
    fn uppercase_query_filters_case_sensitively() {
        let mut m = FuzzyMatcher::new();
        let candidates = make_candidates(&["foo", "Foo", "FooBar", "fool"]);

        let uppercase_results = m.filter(&candidates, "Foo");
        let uppercase_texts: Vec<&str> = uppercase_results
            .iter()
            .map(|r| r.candidate.text.as_str())
            .collect();
        assert!(
            !uppercase_texts.contains(&"foo"),
            "results: {uppercase_texts:?}"
        );
        assert!(
            !uppercase_texts.contains(&"fool"),
            "results: {uppercase_texts:?}"
        );
        assert!(
            uppercase_texts.contains(&"Foo"),
            "results: {uppercase_texts:?}"
        );
        assert!(
            uppercase_texts.contains(&"FooBar"),
            "results: {uppercase_texts:?}"
        );

        let lowercase_results = m.filter(&candidates, "foo");
        let lowercase_texts: Vec<&str> = lowercase_results
            .iter()
            .map(|r| r.candidate.text.as_str())
            .collect();
        assert!(
            lowercase_texts.contains(&"foo"),
            "results: {lowercase_texts:?}"
        );
        assert!(
            lowercase_texts.contains(&"Foo"),
            "results: {lowercase_texts:?}"
        );
    }

    #[test]
    fn typo_rescue_surfaces_transposed_command() {
        let mut m = FuzzyMatcher::new();
        let candidates = make_candidates_with_kind(&[
            ("clang-include-fixer", "command_rescue"),
            ("clang-include-cleaner", "command_rescue"),
            ("cargo-install-update", "command_rescue"),
            ("claude", "command_rescue"),
        ]);

        let results = m.filter(&candidates, "calude");
        let texts: Vec<&str> = results.iter().map(|r| r.candidate.text.as_str()).collect();

        assert_eq!(texts.first(), Some(&"claude"), "results: {texts:?}");
    }

    #[test]
    fn typo_rescue_requires_rescue_candidate_kind() {
        let mut m = FuzzyMatcher::new();
        let candidates = make_candidates_with_kind(&[
            ("clang-include-fixer", "command"),
            ("clang-include-cleaner", "command"),
            ("cargo-install-update", "command"),
            ("claude", "command"),
        ]);

        let results = m.filter(&candidates, "calude");
        let texts: Vec<&str> = results.iter().map(|r| r.candidate.text.as_str()).collect();

        assert_ne!(texts.first(), Some(&"claude"), "results: {texts:?}");
    }

    fn make_candidates_with_kind(items: &[(&str, &str)]) -> Vec<Candidate> {
        items
            .iter()
            .map(|(text, kind)| Candidate {
                literal_path: None,
                text: text.to_string(),
                description: String::new(),
                kind: kind.to_string(),
                insert_text: None,
                cursor_offset: None,
                source_group: Default::default(),
                ..Candidate::default()
            })
            .collect()
    }

    #[test]
    fn short_options_before_long_options() {
        let mut m = FuzzyMatcher::new();
        let candidates = make_candidates(&["--release", "--verbose", "-j", "-v"]);
        let results = m.filter(&candidates, "-");
        let texts: Vec<&str> = results.iter().map(|r| r.candidate.text.as_str()).collect();
        // Short options (-j, -v) should come before long options (--release, --verbose)
        let first_long = texts.iter().position(|t| t.starts_with("--")).unwrap();
        let last_short = texts.iter().rposition(|t| !t.starts_with("--")).unwrap();
        assert!(
            last_short < first_long,
            "short options should precede long: {texts:?}"
        );
    }

    #[test]
    fn shorter_command_preferred() {
        let mut m = FuzzyMatcher::new();
        let candidates = make_candidates(&["gi-compile-repository", "git", "gitk"]);
        let results = m.filter(&candidates, "gi");
        let texts: Vec<&str> = results.iter().map(|r| r.candidate.text.as_str()).collect();
        assert_eq!(texts[0], "git", "git should be first: {texts:?}");
    }

    #[test]
    fn paths_precede_abbreviation_before_commands_with_same_trigger() {
        let mut m = FuzzyMatcher::new();
        let candidates = vec![
            Candidate::abbreviation("gs".into(), "git status".into(), String::new()),
            Candidate::parse_line("gs\tcommand\tcommand"),
            Candidate::parse_line("gs\t\tfile"),
            Candidate::parse_line("gs\t\tdirectory"),
            Candidate::parse_line("gs\t\talias"),
            Candidate::parse_line("gs\t\tbuiltin"),
            Candidate::parse_line("gs\t\tfunction"),
        ];

        let results = m.filter(&candidates, "gs");

        assert!(
            results
                .windows(2)
                .all(|pair| pair[0].score == pair[1].score)
        );
        let kinds: Vec<&str> = results.iter().map(|r| r.candidate.kind.as_str()).collect();
        assert_eq!(
            kinds,
            [
                "directory",
                "file",
                "abbreviation",
                "command",
                "alias",
                "builtin",
                "function"
            ]
        );
    }

    #[test]
    fn abbreviation_precedes_same_command_for_partial_and_exact_queries() {
        let mut m = FuzzyMatcher::new();
        for (trigger, expansion, queries) in [
            ("mkdir", "mkdir -p", ["mkd", "mkdir"]),
            ("rm", "trash-put", ["r", "rm"]),
        ] {
            let candidates = vec![
                Candidate::parse_line(&format!("{trigger}\t\tcommand")),
                Candidate::abbreviation(trigger.into(), expansion.into(), String::new()),
            ];
            for query in queries {
                let results = m.filter(&candidates, query);
                assert_eq!(results.len(), 2);
                assert_eq!(results[0].score, results[1].score);
                assert_eq!(results[0].candidate.insert_text.as_deref(), Some(expansion));
                assert_eq!(results[1].candidate.kind, "command");
            }
        }
    }

    #[test]
    fn better_matching_native_candidate_precedes_abbreviation() {
        let mut m = FuzzyMatcher::new();
        let candidates = vec![
            Candidate::abbreviation("gstatus".into(), "git status".into(), String::new()),
            Candidate::parse_line("gs\t\tcommand"),
        ];

        let results = m.filter(&candidates, "gs");

        assert_eq!(results.len(), 2);
        assert_eq!(results[0].candidate.kind, "command");
        assert!(results[0].score > results[1].score);
    }

    #[test]
    fn equal_score_keeps_shorter_native_candidate_before_abbreviation() {
        let command = Candidate::parse_line("git\t\tcommand");
        let abbreviation =
            Candidate::abbreviation("git-status".into(), "git status".into(), String::new());
        assert_eq!(
            compare_scored_candidates(&command, 100, &abbreviation, 100, &KindOrder::default()),
            Ordering::Less
        );
    }

    #[test]
    fn better_matching_abbreviation_precedes_paths_and_commands() {
        let mut m = FuzzyMatcher::new();
        let candidates = vec![
            Candidate::parse_line("gs-backup\t\tdirectory"),
            Candidate::parse_line("gs.txt\t\tfile"),
            Candidate::parse_line("gstatus\t\tcommand"),
            Candidate::abbreviation("gs".into(), "git status".into(), String::new()),
        ];

        let results = m.filter(&candidates, "gs");

        assert_eq!(results.len(), 4);
        assert_eq!(results[0].candidate.kind, "abbreviation");
        assert!(results[0].score > results[1].score);
    }

    #[test]
    fn user_defined_abbreviation_remains_visible_with_typo_rescue_candidates() {
        let mut m = FuzzyMatcher::new();
        let candidates = vec![
            Candidate::parse_line("go\tcommand\tcommand_rescue"),
            Candidate::parse_line("gpg\tcommand\tcommand_rescue"),
            Candidate::abbreviation("gpo".into(), "git push origin HEAD".into(), String::new()),
        ];

        let results = m.filter(&candidates, "gpo");

        assert_eq!(results[0].candidate.kind, "abbreviation");
        assert_eq!(results[0].candidate.text, "gpo");
    }

    #[test]
    fn empty_query_keeps_paths_before_abbreviations_and_commands() {
        let mut m = FuzzyMatcher::new();
        let candidates = vec![
            Candidate::abbreviation("gs".into(), "git status".into(), String::new()),
            Candidate::parse_line("git\tcommand\tcommand"),
            Candidate::parse_line("Cargo.toml\t\tfile"),
            Candidate::parse_line("src\t\tdirectory"),
        ];

        let results = m.filter(&candidates, "");

        let kinds: Vec<&str> = results.iter().map(|r| r.candidate.kind.as_str()).collect();
        assert_eq!(kinds, ["directory", "file", "abbreviation", "command"]);
    }

    #[test]
    fn empty_query_sorts_ungrouped_candidates_by_kind_then_text() {
        let mut m = FuzzyMatcher::new();
        let candidates = make_candidates_with_kind(&[
            ("longcmd", "command"),
            ("ab", "command"),
            ("z", "file"),
            ("abc", "command"),
        ]);
        let results = m.filter(&candidates, "");
        let texts: Vec<&str> = results.iter().map(|r| r.candidate.text.as_str()).collect();
        // Files before commands, then by text rather than length.
        assert_eq!(texts, ["z", "ab", "abc", "longcmd"]);
    }

    #[test]
    fn empty_query_lists_source_groups_in_order_and_sorts_within_them() {
        use crate::candidate::SourceGroup;
        let mut m = FuzzyMatcher::new();
        let group = |index, keep_order| SourceGroup {
            index,
            keep_order,
            ..SourceGroup::default()
        };
        let mut candidates = make_candidates(&[
            "commit", "stash", "add", "zip", "HEAD~2", "HEAD~10", "bisect",
        ]);
        let groups = [
            group(1, false),
            group(2, false),
            group(1, false),
            group(0, false),
            group(3, true),
            group(3, true),
            group(1, false),
        ];
        for (candidate, group) in candidates.iter_mut().zip(groups) {
            candidate.source_group = group;
        }
        let results = m.filter(&candidates, "");
        let texts: Vec<&str> = results.iter().map(|r| r.candidate.text.as_str()).collect();
        // Groups split across sources merge, sort, and keep the group order;
        // a group that keeps its order is listed as given.
        assert_eq!(
            texts,
            [
                "zip", "add", "bisect", "commit", "stash", "HEAD~2", "HEAD~10"
            ]
        );
    }

    #[test]
    fn empty_query_sorts_numeric_and_reverse_groups() {
        use crate::candidate::SourceGroup;
        let mut m = FuzzyMatcher::new();
        let texts = ["file10", "file2", "file02", "file1", "a"];
        for (numeric, reverse, expected) in [
            (true, false, ["a", "file1", "file02", "file2", "file10"]),
            (false, true, ["file2", "file10", "file1", "file02", "a"]),
            (true, true, ["file10", "file2", "file02", "file1", "a"]),
        ] {
            let mut candidates = make_candidates(&texts);
            for candidate in &mut candidates {
                candidate.source_group = SourceGroup {
                    index: 1,
                    numeric,
                    reverse,
                    ..SourceGroup::default()
                };
            }
            let results = m.filter(&candidates, "");
            let actual: Vec<&str> = results.iter().map(|r| r.candidate.text.as_str()).collect();
            assert_eq!(actual, expected, "numeric={numeric} reverse={reverse}");
        }
    }

    #[test]
    fn numeric_text_sorts_digit_runs_by_value() {
        let mut texts = vec![
            "b", "a10", "a2", "a02", "a", "10", "9", "", "a2b", "a2a", "日本1",
        ];
        texts.sort_by(|a, b| compare_numeric_text(a, b));
        assert_eq!(
            texts,
            [
                "", "9", "10", "a", "a02", "a2", "a2a", "a2b", "a10", "b", "日本1"
            ]
        );
    }

    /// `sort_by` may panic when its comparison is not a total order. Checks
    /// every string of up to four characters drawn from characters before,
    /// among and after the digits, including multibyte ones. Kani cannot
    /// check this function (see `docs/development.md`).
    #[test]
    fn numeric_text_order_is_total_on_short_strings() {
        const CHARS: [char; 7] = ['/', '0', '1', '9', 'a', 'é', 'あ'];
        let mut texts = vec![String::new()];
        let mut level = texts.clone();
        for _ in 0..4 {
            level = level
                .iter()
                .flat_map(|text| CHARS.map(|c| format!("{text}{c}")))
                .collect();
            texts.extend_from_slice(&level);
        }
        texts.sort_by(|a, b| compare_numeric_text(a, b));
        // Each text is below every later one, from either side: the order is
        // the order of this sequence, so it is total.
        for (i, a) in texts.iter().enumerate() {
            assert_eq!(compare_numeric_text(a, a), Ordering::Equal);
            for b in &texts[i + 1..] {
                assert_eq!(compare_numeric_text(a, b), Ordering::Less, "{a:?} {b:?}");
                assert_eq!(compare_numeric_text(b, a), Ordering::Greater, "{a:?} {b:?}");
            }
        }
    }

    #[test]
    fn filter_matches_scope_matches_full_rescan_for_append_query() {
        let mut m = FuzzyMatcher::new();
        let candidates = make_candidates(&["alpha", "alpine", "beta", "zzz"]);

        let scoped_a = m.filter_matches(&candidates, "a", None);
        let scoped_a_idx: Vec<usize> = scoped_a.iter().map(|r| r.candidate_idx).collect();
        let scoped = m.filter_matches(&candidates, "alp", Some(&scoped_a_idx));
        let full = m.filter_matches(&candidates, "alp", None);

        let scoped_texts: Vec<&str> = scoped
            .iter()
            .map(|r| candidates[r.candidate_idx].text.as_str())
            .collect();
        let full_texts: Vec<&str> = full
            .iter()
            .map(|r| candidates[r.candidate_idx].text.as_str())
            .collect();
        assert_eq!(scoped_texts, full_texts);
    }

    #[test]
    fn query_bound_prematched_candidate_survives_only_for_its_exact_query() {
        let mut m = FuzzyMatcher::new();
        let mut norm = Candidate::parse_line("'./sub/hello world.txt'\tfile\tfile");
        norm.set_prematched_for_query(Some(std::sync::Arc::from("sub\\hel")));
        let mut high_priority = Candidate::parse_line("'./sub/aaa.txt'\tcommand\tcommand");
        high_priority.set_prematched_for_query(Some(std::sync::Arc::from("sub\\hel")));
        let unrelated = Candidate::parse_line("unrelated\tfile\tfile");
        let mut already_matched = Candidate::parse_line("sub\\hel_exact\tfile\tfile");
        already_matched.set_prematched_for_query(Some(std::sync::Arc::from("sub\\hel")));
        let candidates = vec![norm, high_priority, unrelated, already_matched];

        for scope in [
            None,
            Some([0usize, 1, 2, 3].as_slice()),
            Some([0usize, 0, 1, 2, 3].as_slice()),
        ] {
            let exact = m.filter_matches(&candidates, "sub\\hel", scope);
            assert_eq!(exact.len(), 3);
            assert!(exact.iter().all(|r| r.candidate_idx != 2));
            assert_eq!(exact.iter().filter(|r| r.candidate_idx == 0).count(), 1);
            assert_eq!(exact.iter().filter(|r| r.candidate_idx == 3).count(), 1);
            let pos_cmd = exact.iter().position(|r| r.candidate_idx == 1).unwrap();
            let pos_file = exact.iter().position(|r| r.candidate_idx == 0).unwrap();
            assert!(pos_cmd < pos_file);
        }

        let drifted = m.filter_matches(&candidates, "sub\\xyz", None);
        assert!(drifted.is_empty());
    }

    #[test]
    fn include_collected_files_respects_query_bound_prematched() {
        let m = FuzzyMatcher::new();
        let mut file_a = Candidate::parse_line("alpha.txt\tfile\tfile");
        file_a.literal_path = Some(crate::candidate::LiteralPath {
            path: std::path::PathBuf::from("alpha.txt"),
            ignore_case: false,
        });
        file_a.set_prematched_for_query(Some(std::sync::Arc::from("al")));
        let mut file_b = Candidate::parse_line("beta.txt\tfile\tfile");
        file_b.literal_path = Some(crate::candidate::LiteralPath {
            path: std::path::PathBuf::from("beta.txt"),
            ignore_case: false,
        });
        file_b.set_prematched_for_query(Some(std::sync::Arc::from("be")));
        let candidates = vec![file_a, file_b];

        let mut matches = Vec::new();
        m.include_collected_files(&candidates, "al", &mut matches);
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].candidate_idx, 0);
    }

    #[test]
    fn overshoot_tracks_multibyte_non_name_separator_boundary() {
        let query = OvershootQuery::new("a§bc", false);
        assert_eq!(query.score("a"), None);
        assert_eq!(query.score("a§"), None);
        assert_eq!(query.score("a§b"), Some(3));
        assert_eq!(query.score("a§bc"), None);

        let trailing_sep = OvershootQuery::new("abc§", false);
        assert_eq!(trailing_sep.score("abc"), None);
    }

    #[test]
    fn highlight_ranges_two_pointer_skips_empty_normalized_graphemes() {
        let mut matcher = FuzzyMatcher::new();
        // Whole-grapheme highlighting preserves combining marks on matched base characters.
        let candidate = Candidate::parse_line("a\u{0301}b\u{0301}é\t\tfile");
        let ranges = matcher.highlight_ranges(&candidate, "be", MatchMode::default());
        let highlighted: Vec<&str> = ranges.iter().map(|r| &candidate.text[r.clone()]).collect();
        assert_eq!(highlighted, vec!["b\u{0301}", "é"]);

        // Leading standalone combining mark produces an empty `normalized` range at offset 0.
        let leading = Candidate::parse_line("\u{0301}cafe\t\tfile");
        let ranges = matcher.highlight_ranges(&leading, "cf", MatchMode::default());
        let highlighted: Vec<&str> = ranges.iter().map(|r| &leading.text[r.clone()]).collect();
        assert_eq!(highlighted, vec!["c", "f"]);

        // Control character before a combining mark creates an interior empty `normalized` range.
        let interior = Candidate::parse_line("a\n\u{0301}é\t\tfile");
        let ranges = matcher.highlight_ranges(&interior, "ae", MatchMode::default());
        let highlighted: Vec<&str> = ranges.iter().map(|r| &interior.text[r.clone()]).collect();
        assert_eq!(highlighted, vec!["a", "é"]);
    }

    #[test]
    fn prematched_shared_and_distinct_arc_queries_switch_cleanly() {
        let shared_match: Arc<str> = Arc::from("sub/long-query");
        let shared_other: Arc<str> = Arc::from("sub/different");
        let distinct_match: Arc<str> = Arc::from("sub/long-query");

        let make_file = |name: &str, bound: Option<Arc<str>>| {
            let mut c = Candidate::parse_line(&format!("{name}\tfile\tfile"));
            c.literal_path = Some(crate::candidate::LiteralPath {
                path: std::path::PathBuf::from(name),
                ignore_case: false,
            });
            c.set_prematched_for_query(bound);
            c
        };

        let candidates = vec![
            make_file("first_unmatched", Some(Arc::clone(&shared_match))),
            make_file("second_shared_match", Some(Arc::clone(&shared_match))),
            make_file("third_other", Some(Arc::clone(&shared_other))),
            make_file("fourth_other_shared", Some(Arc::clone(&shared_other))),
            make_file("fifth_distinct_match", Some(distinct_match)),
        ];

        let mut matcher = FuzzyMatcher::new();
        let filtered = matcher.filter_matches(&candidates, "sub/long-query", None);
        let idxs: Vec<usize> = filtered.iter().map(|m| m.candidate_idx).collect();
        assert_eq!(idxs.len(), 3);
        assert!(idxs.contains(&0) && idxs.contains(&1) && idxs.contains(&4));

        // Pre-populate index 0 as already matched so `include_collected_files` skips it first.
        let mut collected = vec![ScoredMatch {
            candidate_idx: 0,
            score: 100,
        }];
        matcher.include_collected_files(&candidates, "sub/long-query", &mut collected);
        let idxs: Vec<usize> = collected.iter().map(|m| m.candidate_idx).collect();
        assert_eq!(idxs.len(), 3);
        assert_eq!(idxs.iter().filter(|&&i| i == 0).count(), 1);
        assert!(idxs.contains(&1) && idxs.contains(&4));
    }
}

use crate::app::App;
use crate::ui::popup::Popup;

const FNV_OFFSET_BASIS: u64 = 0xcbf29ce484222325;
const FNV_PRIME: u64 = 0x100000001b3;

/// Streaming 64-bit FNV-1a hasher over a raw byte stream. Callers that feed
/// multiple fields must insert their own framing or delimiters.
#[derive(Debug, Clone, Copy)]
pub struct Fnv1aHasher(u64);

impl Default for Fnv1aHasher {
    fn default() -> Self {
        Self(FNV_OFFSET_BASIS)
    }
}

impl Fnv1aHasher {
    pub fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.0 ^= u64::from(byte);
            self.0 = self.0.wrapping_mul(FNV_PRIME);
        }
    }

    pub fn finish(self) -> u64 {
        self.0
    }
}

fn stable_hash_bytes(bytes: &[u8]) -> u64 {
    let mut hasher = Fnv1aHasher::default();
    hasher.write(bytes);
    hasher.finish()
}

pub fn stable_hash_text(payload: &str) -> u64 {
    stable_hash_bytes(payload.as_bytes())
}

pub fn compute_reuse_token(prefix: &str, candidates_tsv: &str, app: &App, popup: &Popup) -> u64 {
    compute_reuse_token_with_hash(prefix, stable_hash_text(candidates_tsv), app, popup)
}

pub fn compute_reuse_token_with_hash(
    prefix: &str,
    candidates_hash: u64,
    app: &App,
    popup: &Popup,
) -> u64 {
    let signature = format!(
        "prefix={prefix}\ncandidates={candidates_hash:016x}\ncursor_row={}\ncursor_col={}\nterm_cols={}\nterm_rows={}\npopup_row={}\npopup_col={}\npopup_width={}\npopup_height={}\nfilter_text={}\nkind_order={:?}\n",
        app.cursor_row,
        app.cursor_col,
        app.term_cols,
        app.term_rows,
        popup.row,
        popup.col,
        popup.width,
        popup.height,
        app.filter_text(),
        app.kind_order(),
    );
    // Avoid 0 so the shell can distinguish "has token" from "no token"
    // via a simple non-empty string check on the variable.
    stable_hash_bytes(signature.as_bytes()).max(1)
}

#[cfg(test)]
mod tests {
    use super::{compute_reuse_token, stable_hash_text};
    use crate::app::App;
    use crate::candidate::Candidate;
    use crate::ui::popup::Popup;

    fn make_app(prefix: &str, cursor_row: u16, cursor_col: u16) -> App {
        let candidates = vec![
            Candidate::parse_line("git\tcommand\tcommand"),
            Candidate::parse_line("gizmo\tcommand\tcommand"),
        ];
        App::new_with_term_size(
            candidates,
            prefix.to_string(),
            cursor_row,
            cursor_col,
            80,
            24,
        )
    }

    #[test]
    fn stable_hash_text_is_deterministic() {
        assert_eq!(stable_hash_text("git"), stable_hash_text("git"));
        assert_ne!(stable_hash_text("git"), stable_hash_text("gizmo"));
    }

    #[test]
    fn reuse_token_changes_when_kind_order_changes_with_the_same_popup_dimensions() {
        use crate::config::KindOrder;
        use crate::fuzzy::FuzzyMatcher;
        let tsv = "same\t\tcommand\nsame\t\talias\n";
        let mut tokens = Vec::new();
        for order in [KindOrder::default(), KindOrder::new(&["alias"]).unwrap()] {
            let app = App::new_with_matcher(
                Candidate::parse_lines_dedup(tsv),
                "same".into(),
                5,
                2,
                80,
                24,
                FuzzyMatcher::new().with_kind_order(order),
            );
            tokens.push(compute_reuse_token(
                "same",
                tsv,
                &app,
                &Popup::compute(&app),
            ));
        }
        assert_ne!(tokens[0], tokens[1]);
    }

    #[test]
    fn reuse_token_changes_when_popup_signature_changes() {
        let app = make_app("gi", 5, 2);
        let popup = Popup::compute(&app);
        let base = compute_reuse_token("gi", "git\tcommand\tcommand\n", &app, &popup);

        let moved_app = make_app("gi", 6, 2);
        let moved_popup = Popup::compute(&moved_app);
        let moved = compute_reuse_token("gi", "git\tcommand\tcommand\n", &moved_app, &moved_popup);

        assert_ne!(base, moved);
    }

    #[test]
    fn fnv1a_streaming_write_matches_single_shot_hash_and_reuse_token() {
        use super::{Fnv1aHasher, compute_reuse_token_with_hash};
        let payload = "git\tcommand\tcommand\nstatus\tsubcommand\t\n";
        let mut streamed = Fnv1aHasher::default();
        streamed.write(&payload.as_bytes()[..7]);
        streamed.write(&payload.as_bytes()[7..]);
        let digest = streamed.finish();
        assert_eq!(digest, stable_hash_text(payload));

        let app = make_app("gi", 5, 2);
        let popup = Popup::compute(&app);
        assert_eq!(
            compute_reuse_token("gi", payload, &app, &popup),
            compute_reuse_token_with_hash("gi", digest, &app, &popup)
        );
    }
}

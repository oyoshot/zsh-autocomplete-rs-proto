//! Splits what the shell writes into what the terminal should see and what
//! the adapter reported to the proxy.
//!
//! The adapter reports through an escape sequence in the shell's own output:
//! `OSC 59269672 ; <key> ; <text> BEL` (or `ST`). The number is "zacrs" read
//! in base 36, so that it does not meet a sequence some terminal gives a
//! meaning to. The key is one the proxy made up and gave the shell: anything
//! a program prints goes through here too, and a report without the key, such
//! as one in a file shown with `cat`, is not the adapter's.
//! Reports are taken out of the stream; every other byte comes out unchanged
//! and in order, however the stream is cut into reads.

/// The OSC number of a report and its separator. The key follows.
const REPORT_NUMBER: &[u8] = b"59269672;";
/// A report longer than this is dropped.
pub const MAX_REPORT: usize = 64 * 1024;

const ESC: u8 = 0x1b;
const BEL: u8 = 0x07;
/// The unit separator, between the fields of a frame's request.
pub const US: u8 = 0x1f;
const CAN: u8 = 0x18;
const SUB: u8 = 0x1a;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum State {
    Ground,
    /// After ESC. The ESC is held back until the next byte says whether a
    /// report follows.
    Escape,
    EscapeIntermediate,
    Csi,
    /// In an OSC whose number is not yet known. Its bytes are held back.
    OscUndecided,
    /// In an OSC that is not ours; it passes through.
    OscForeign,
    /// In a report; nothing of it passes through.
    OscReport,
    /// In a DCS, APC, PM or SOS string; it passes through.
    StringBody,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Segment {
    /// Bytes for the terminal.
    Bytes(Vec<u8>),
    /// The payload of a report.
    Report(Vec<u8>),
}

/// One read, as bytes and reports in the order they came.
#[derive(Default, Debug, PartialEq, Eq)]
pub struct Scanned {
    pub segments: Vec<Segment>,
}

impl Scanned {
    fn push(&mut self, byte: u8) {
        match self.segments.last_mut() {
            Some(Segment::Bytes(bytes)) => bytes.push(byte),
            _ => self.segments.push(Segment::Bytes(vec![byte])),
        }
    }

    fn push_all(&mut self, bytes: &[u8]) {
        match self.segments.last_mut() {
            Some(Segment::Bytes(kept)) => kept.extend_from_slice(bytes),
            _ => self.segments.push(Segment::Bytes(bytes.to_vec())),
        }
    }

    fn append(&mut self, held: &mut Vec<u8>) {
        self.push_all(held);
        held.clear();
    }

    /// The bytes for the terminal, without the reports between them.
    #[cfg(test)]
    fn bytes(&self) -> Vec<u8> {
        let mut all = Vec::new();
        for segment in &self.segments {
            if let Segment::Bytes(bytes) = segment {
                all.extend(bytes);
            }
        }
        all
    }
}

pub struct Scanner {
    /// What a report's payload starts with: the number and the key.
    prefix: Vec<u8>,
    state: State,
    /// The previous byte was an ESC inside a string.
    string_esc: bool,
    held: Vec<u8>,
    report: Vec<u8>,
    report_overflow: bool,
    /// Continuation bytes still expected of a UTF-8 character.
    utf8_pending: u8,
}

impl Scanner {
    /// A scanner that takes reports carrying `key` for the adapter's.
    pub fn new(key: &[u8]) -> Self {
        let mut prefix = REPORT_NUMBER.to_vec();
        prefix.extend_from_slice(key);
        prefix.push(b';');
        Self {
            prefix,
            state: State::Ground,
            string_esc: false,
            held: Vec::new(),
            report: Vec::new(),
            report_overflow: false,
            utf8_pending: 0,
        }
    }

    /// Whether the bytes passed on so far end between sequences and between
    /// characters. Only there may the proxy write bytes of its own.
    pub fn at_boundary(&self) -> bool {
        self.state == State::Ground && self.utf8_pending == 0
    }

    pub fn feed(&mut self, input: &[u8]) -> Scanned {
        let mut scanned = Scanned::default();
        let mut rest = input;
        while let Some(&byte) = rest.first() {
            // Most of what a shell writes is text: take it a run at a time.
            let run = match self.state {
                State::Ground => rest.iter().position(|&b| b == ESC).unwrap_or(rest.len()),
                _ => 0,
            };
            if run == 0 {
                self.step(byte, &mut scanned);
                rest = &rest[1..];
                continue;
            }
            let (text, after) = rest.split_at(run);
            scanned.push_all(text);
            // No character is longer than four bytes, so the last four say
            // whether the run ends inside one.
            let tail = &text[text.len().saturating_sub(4)..];
            if tail.len() == 4 {
                self.utf8_pending = 0;
            }
            for &b in tail {
                self.utf8_pending = Self::utf8_after(self.utf8_pending, b);
            }
            rest = after;
        }
        scanned
    }

    /// Continuation bytes still expected after `byte`.
    fn utf8_after(pending: u8, byte: u8) -> u8 {
        match byte {
            0xc2..=0xdf => 1,
            0xe0..=0xef => 2,
            0xf0..=0xf4 => 3,
            0x80..=0xbf => pending.saturating_sub(1),
            _ => 0,
        }
    }

    fn after_escape(byte: u8) -> State {
        match byte {
            b'[' => State::Csi,
            b'P' | b'^' | b'_' | b'X' => State::StringBody,
            0x20..=0x2f => State::EscapeIntermediate,
            _ => State::Ground,
        }
    }

    fn step(&mut self, byte: u8, scanned: &mut Scanned) {
        match self.state {
            State::Ground => {
                if byte == ESC {
                    self.hold_escape();
                    return;
                }
                scanned.push(byte);
                self.utf8_pending = Self::utf8_after(self.utf8_pending, byte);
            }
            State::Escape => match byte {
                b']' => {
                    self.held.push(byte);
                    self.state = State::OscUndecided;
                }
                ESC => scanned.push(ESC),
                // A terminal carries out a control character and goes on
                // with the sequence. Passed on ahead of the held ESC, it
                // leaves the terminal in the same place.
                0x00..=0x1f if byte != CAN && byte != SUB => scanned.push(byte),
                _ => {
                    scanned.append(&mut self.held);
                    scanned.push(byte);
                    self.state = Self::after_escape(byte);
                }
            },
            State::EscapeIntermediate | State::Csi => {
                if byte == ESC {
                    self.hold_escape();
                    return;
                }
                scanned.push(byte);
                let done = match self.state {
                    State::Csi => matches!(byte, 0x40..=0x7e),
                    _ => matches!(byte, 0x30..=0x7e),
                };
                if done || byte == CAN || byte == SUB {
                    self.state = State::Ground;
                }
            }
            State::OscUndecided => {
                let payload = self.held.len() - 2;
                if payload < self.prefix.len() && byte == self.prefix[payload] {
                    self.held.push(byte);
                    if payload + 1 == self.prefix.len() {
                        self.held.clear();
                        self.report.clear();
                        self.report_overflow = false;
                        self.state = State::OscReport;
                    }
                } else {
                    scanned.append(&mut self.held);
                    self.state = State::OscForeign;
                    self.step(byte, scanned);
                }
            }
            State::OscForeign | State::StringBody => {
                if self.string_esc {
                    self.string_esc = false;
                    match byte {
                        b'\\' => self.state = State::Ground,
                        ESC => self.string_esc = true,
                        // An ESC that does not end the string starts a new
                        // sequence. It has been passed on already, so a
                        // report starting here is not recognized.
                        b']' => self.state = State::OscForeign,
                        _ => self.state = Self::after_escape(byte),
                    }
                    scanned.push(byte);
                    return;
                }
                scanned.push(byte);
                match byte {
                    ESC => self.string_esc = true,
                    BEL if self.state == State::OscForeign => self.state = State::Ground,
                    CAN | SUB => self.state = State::Ground,
                    _ => {}
                }
            }
            State::OscReport => {
                if self.string_esc {
                    self.string_esc = false;
                    if byte == b'\\' {
                        self.finish_report(scanned);
                    } else {
                        // Cut short by another sequence: drop the report.
                        self.report.clear();
                        self.hold_escape();
                        self.step(byte, scanned);
                    }
                    return;
                }
                match byte {
                    BEL => self.finish_report(scanned),
                    ESC => self.string_esc = true,
                    CAN | SUB => {
                        self.report.clear();
                        self.state = State::Ground;
                    }
                    _ if self.report.len() < MAX_REPORT => self.report.push(byte),
                    _ => self.report_overflow = true,
                }
            }
        }
    }

    fn hold_escape(&mut self) {
        self.held.clear();
        self.held.push(ESC);
        self.utf8_pending = 0;
        self.state = State::Escape;
    }

    fn finish_report(&mut self, scanned: &mut Scanned) {
        let report = std::mem::take(&mut self.report);
        if !self.report_overflow {
            scanned.segments.push(Segment::Report(report));
        }
        self.state = State::Ground;
    }
}

/// The bytes of a report with `key`, as the adapter or the daemon writes one.
pub fn report(key: &[u8], payload: &[u8]) -> Vec<u8> {
    let mut bytes = b"\x1b]".to_vec();
    bytes.extend_from_slice(REPORT_NUMBER);
    bytes.extend_from_slice(key);
    bytes.push(b';');
    bytes.extend_from_slice(payload);
    bytes.push(BEL);
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &[u8] = b"k3y";

    fn feed_all(chunks: &[&[u8]]) -> (Vec<u8>, Vec<Vec<u8>>, bool) {
        let mut scanner = Scanner::new(KEY);
        let mut bytes = Vec::new();
        let mut reports = Vec::new();
        for chunk in chunks {
            for segment in scanner.feed(chunk).segments {
                match segment {
                    Segment::Bytes(mut more) => bytes.append(&mut more),
                    Segment::Report(report) => reports.push(report),
                }
            }
        }
        (bytes, reports, scanner.at_boundary())
    }

    fn sample() -> Vec<u8> {
        let mut input = b"P> \x1b[1mgi\x1b[0m".to_vec();
        input.extend(report(KEY, b"word=gi"));
        input.extend(b"\x1b]0;title\x07\x1b]8;;http://x\x1b\\link");
        input.extend(report(KEY, b"idle"));
        input.extend("日本語\x1bP+q\x1b\\\x1b(B\r\n".as_bytes());
        input
    }

    #[test]
    fn reports_are_taken_out_and_everything_else_passes_unchanged() {
        let (bytes, reports, boundary) = feed_all(&[&sample()]);
        let expected = "P> \x1b[1mgi\x1b[0m\x1b]0;title\x07\x1b]8;;http://x\x1b\\link日本語\x1bP+q\x1b\\\x1b(B\r\n";
        assert_eq!(bytes, expected.as_bytes());
        assert_eq!(reports, vec![b"word=gi".to_vec(), b"idle".to_vec()]);
        assert!(boundary);
    }

    #[test]
    fn the_result_does_not_depend_on_where_reads_are_cut() {
        let input = sample();
        let whole = feed_all(&[&input]);
        for cut in 0..=input.len() {
            let (a, b) = input.split_at(cut);
            assert_eq!(feed_all(&[a, b]), whole, "cut at {cut}");
        }
        let bytewise: Vec<&[u8]> = input.chunks(1).collect();
        assert_eq!(feed_all(&bytewise), whole);
    }

    #[test]
    fn bytes_and_reports_keep_their_order() {
        let mut input = b"a".to_vec();
        input.extend(report(KEY, b"one"));
        input.extend(b"b\x1b[mc");
        input.extend(report(KEY, b"two"));
        let scanned = Scanner::new(KEY).feed(&input);
        assert_eq!(
            scanned.segments,
            vec![
                Segment::Bytes(b"a".to_vec()),
                Segment::Report(b"one".to_vec()),
                Segment::Bytes(b"b\x1b[mc".to_vec()),
                Segment::Report(b"two".to_vec()),
            ]
        );
        assert_eq!(scanned.bytes(), b"ab\x1b[mc");
    }

    #[test]
    fn a_report_may_end_in_st() {
        let (bytes, reports, _) = feed_all(&[b"a\x1b]59269672;k3y;idle\x1b\\b"]);
        assert_eq!(bytes, b"ab");
        assert_eq!(reports, vec![b"idle".to_vec()]);
    }

    #[test]
    fn another_number_or_another_key_is_not_a_report() {
        let input = b"\x1b]5926;x\x07\x1b]592696720;y\x07\x1b]59269672;other;idle\x07\x1b]59269672;idle\x07";
        let (bytes, reports, _) = feed_all(&[input]);
        assert_eq!(bytes, input);
        assert!(reports.is_empty());
    }

    #[test]
    fn a_report_cut_short_is_dropped_and_the_next_sequence_survives() {
        let (bytes, reports, boundary) = feed_all(&[b"\x1b]59269672;k3y;wor\x1b[1mX"]);
        assert_eq!(bytes, b"\x1b[1mX");
        assert!(reports.is_empty());
        assert!(boundary);
    }

    #[test]
    fn the_boundary_is_between_sequences_and_between_characters() {
        let cases: [(&[u8], bool); 10] = [
            (b"abc", true),
            (b"abc\x1b", false),
            (b"abc\x1b[1", false),
            (b"abc\x1b[1m", true),
            (b"\x1b]0;title", false),
            (b"\x1b]59269672;k3y;wo", false),
            (b"\x1b\x07", false),
            (b"\x1b\x07[1m", true),
            (b"\xe6\x97", false),
            (b"\xe6\x97\xa5", true),
        ];
        for (input, expected) in cases {
            assert_eq!(feed_all(&[input]).2, expected, "{input:?}");
        }
    }

    #[test]
    fn an_oversized_report_is_dropped() {
        let mut input = b"\x1b]59269672;k3y;".to_vec();
        input.extend(std::iter::repeat_n(b'x', MAX_REPORT + 1));
        input.push(BEL);
        input.extend(b"ok");
        let (bytes, reports, _) = feed_all(&[&input]);
        assert_eq!(bytes, b"ok");
        assert!(reports.is_empty());
    }
}

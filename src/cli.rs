use crate::domain::{
    CommandPosition, ContextSupport, DialogueAction, OffsetEncoding, PayloadSpelling, QuoteState,
    TokenTopology,
};
use crate::filesystem::{FilesystemOptions, FilesystemQuery};
use clap::{Args, Parser, Subcommand};

#[derive(Parser)]
#[command(name = "zsh-autocomplete-rs")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Popup session, opened by Tab
    Complete {
        #[command(flatten)]
        filesystem: FilesystemArgs,
        #[arg(long, default_value = "", allow_hyphen_values = true)]
        prefix: String,

        #[arg(long, default_value_t = 0)]
        cursor_row: u16,

        #[arg(long, default_value_t = 0)]
        cursor_col: u16,

        #[arg(long)]
        shift_tab_hex: Option<String>,

        #[arg(long, default_value_t = false)]
        daemon: bool,

        #[arg(long, default_value_t = false)]
        command_position: bool,

        #[arg(long)]
        command_context: Option<String>,

        #[arg(long, default_value_t = false)]
        accept_single: bool,

        #[arg(long, default_value_t = false)]
        candidates_present: bool,

        #[arg(long)]
        stale_hex: Option<String>,

        #[arg(long)]
        reuse_token: Option<String>,

        #[arg(long)]
        context_key: Option<String>,

        /// The seven fields of the adapter's snapshot, in protocol order.
        #[arg(long, num_args = 7, allow_hyphen_values = true)]
        snapshot: Option<Vec<std::ffi::OsString>>,

        #[arg(long)]
        popup_key: Option<String>,

        #[arg(long)]
        prev_popup_row: Option<u16>,

        #[arg(long)]
        prev_popup_height: Option<u16>,

        #[arg(long, default_value_t = 80)]
        cols: u16,

        #[arg(long, default_value_t = 24)]
        rows: u16,
    },
    /// Draw a popup and exit at once, for the automatic popup
    Render {
        #[command(flatten)]
        filesystem: FilesystemArgs,
        #[arg(long, default_value = "", allow_hyphen_values = true)]
        prefix: String,

        #[arg(long, default_value_t = 0)]
        cursor_row: u16,

        #[arg(long, default_value_t = 0)]
        cursor_col: u16,

        #[arg(long, default_value_t = false)]
        command_position: bool,

        #[arg(long)]
        command_context: Option<String>,

        /// Pre-select the N-th filtered candidate (0-indexed)
        #[arg(long)]
        selected: Option<usize>,
    },
    /// Clear a previously rendered popup
    Clear {
        #[arg(long)]
        popup_row: u16,

        #[arg(long)]
        popup_height: u16,

        #[arg(long)]
        cursor_row: u16,
    },
    /// Daemon management
    Daemon {
        #[command(subcommand)]
        action: DaemonAction,
    },
    /// Shell-neutral staged dialogue client (for adapters without built-in socket I/O)
    Dialogue {
        #[command(subcommand)]
        action: DialogueCliAction,
    },
}

#[derive(Subcommand)]
pub enum DialogueCliAction {
    /// Stage 1: send snapshot + normalized LexicalFacts and print Engine instruction
    Ask {
        #[arg(long)]
        session_id: String,
        #[arg(long)]
        seq: u64,
        #[arg(long, default_value_t = 0)]
        epoch: u64,
        #[arg(long, default_value = "popup")]
        action: DialogueAction,
        #[arg(long, default_value = "scalar")]
        encoding: OffsetEncoding,
        #[arg(long, default_value_t = 0)]
        cursor_row: u16,
        #[arg(long, default_value_t = 0)]
        cursor_col: u16,
        #[arg(long, default_value_t = 80)]
        cols: u16,
        #[arg(long, default_value_t = 24)]
        rows: u16,
        #[arg(long, default_value_t = false)]
        accept_single: bool,
        /// Do not write popup ANSI frames directly to `/dev/tty` (for adapters
        /// without an interactive picker loop that fall back on `OK`)
        #[arg(long, default_value_t = false)]
        no_tty_draw: bool,
        #[arg(long, default_value = "shell")]
        shell: String,
        #[arg(long, allow_hyphen_values = true)]
        cwd: String,
        #[arg(long, default_value = "", allow_hyphen_values = true)]
        home: String,
        #[arg(long, default_value = "", allow_hyphen_values = true)]
        options: String,
        #[arg(long, allow_hyphen_values = true)]
        buffer: String,
        #[arg(long)]
        cursor: usize,
        #[arg(long)]
        word_start: usize,
        #[arg(long)]
        word_end: usize,
        #[arg(long, default_value = "unknown")]
        command_position: CommandPosition,
        #[arg(long, allow_hyphen_values = true)]
        command_context: Option<String>,
        #[arg(long, default_value = "unquoted")]
        quote_state: QuoteState,
        #[arg(long, default_value = "bare")]
        token_topology: TokenTopology,
        #[arg(long, default_value = "verified")]
        context_support: ContextSupport,
        #[arg(long, default_value_t = false)]
        filesystem_ignore_case: bool,
        #[arg(long, default_value_t = false)]
        filesystem_ignore_parent_case: bool,
        #[arg(long, default_value_t = false)]
        filesystem_include_hidden: bool,
    },
    /// Stage 2: send post_snapshot + gathered candidates (stdin) and print Engine instruction
    Supply {
        #[arg(long)]
        session_id: String,
        #[arg(long)]
        seq: u64,
        #[arg(long, default_value = "shell")]
        shell: String,
        #[arg(long, allow_hyphen_values = true)]
        cwd: String,
        #[arg(long, default_value = "", allow_hyphen_values = true)]
        home: String,
        #[arg(long, default_value = "", allow_hyphen_values = true)]
        options: String,
        #[arg(long, default_value = "", allow_hyphen_values = true)]
        before_cursor: String,
        #[arg(long, default_value = "", allow_hyphen_values = true)]
        after_cursor: String,
        /// Treat stdin lines as raw `name\tkind` fallback symbols instead of native candidates
        #[arg(long, default_value_t = false)]
        fallback_symbols: bool,
        /// Mark supplied native candidates as prematched for this query
        #[arg(long, default_value_t = false)]
        prematched: bool,
        /// Payload spelling mode for stdin candidates (`prequoted`, `unquoted`, `literal`)
        #[arg(long, default_value = "prequoted")]
        payload_kind: PayloadSpelling,
        /// Do not write popup ANSI frames directly to `/dev/tty`
        #[arg(long, default_value_t = false)]
        no_tty_draw: bool,
    },
    /// Cancel an in-flight dialogue request
    Cancel {
        #[arg(long)]
        session_id: String,
        #[arg(long)]
        seq: u64,
    },
    /// Close a shell session and release its daemon state and cache entries
    Close {
        #[arg(long)]
        session_id: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complete_accepts_shift_tab_hex() {
        let cli = Cli::parse_from([
            "zsh-autocomplete-rs",
            "complete",
            "--shift-tab-hex",
            "1b5b32373b323b397e",
            "--daemon",
            "--command-position",
            "--accept-single",
            "--candidates-present",
            "--stale-hex",
            "1b5b44",
            "--reuse-token",
            "123",
            "--context-key",
            "ctx",
            "--prev-popup-row",
            "6",
            "--prev-popup-height",
            "12",
        ]);

        match cli.command {
            Command::Complete {
                shift_tab_hex,
                daemon,
                command_position,
                accept_single,
                candidates_present,
                stale_hex,
                reuse_token,
                context_key,
                popup_key,
                prev_popup_row,
                prev_popup_height,
                ..
            } => {
                assert_eq!(shift_tab_hex.as_deref(), Some("1b5b32373b323b397e"));
                assert!(daemon);
                assert!(command_position);
                assert!(accept_single);
                assert!(candidates_present);
                assert_eq!(stale_hex.as_deref(), Some("1b5b44"));
                assert_eq!(reuse_token.as_deref(), Some("123"));
                assert_eq!(context_key.as_deref(), Some("ctx"));
                assert_eq!(popup_key, None);
                assert_eq!(prev_popup_row, Some(6));
                assert_eq!(prev_popup_height, Some(12));
            }
            _ => panic!("unexpected command"),
        }
    }

    #[test]
    fn complete_accepts_hyphenated_prefix() {
        let cli = Cli::parse_from(["zsh-autocomplete-rs", "complete", "--prefix", "--watch"]);

        match cli.command {
            Command::Complete { prefix, .. } => {
                assert_eq!(prefix, "--watch");
            }
            _ => panic!("unexpected command"),
        }
    }
}

#[derive(Subcommand)]
pub enum DaemonAction {
    /// Start a missing daemon; print shell capabilities
    Ensure,
    /// Alias for stop (kept for older update hooks)
    Retire,
    /// Start daemon in foreground
    Start,
    /// Stop running daemon
    Stop,
    /// Check if daemon is running (exit 0 = running, 1 = not)
    Status,
}

#[derive(Args, Debug, Clone, Default)]
pub struct FilesystemArgs {
    #[arg(long, requires_all=["filesystem_prefix", "filesystem_insertion_prefix"])]
    pub filesystem_cwd: Option<String>,
    #[arg(long, requires = "filesystem_cwd", allow_hyphen_values = true)]
    pub filesystem_prefix: Option<String>,
    #[arg(long, requires = "filesystem_cwd", allow_hyphen_values = true)]
    pub filesystem_insertion_prefix: Option<String>,
    #[arg(long, requires = "filesystem_cwd")]
    pub filesystem_ignore_case: bool,
    #[arg(long, requires = "filesystem_cwd")]
    pub filesystem_ignore_parent_case: bool,
    #[arg(long, requires = "filesystem_cwd")]
    pub filesystem_include_hidden: bool,
    #[arg(long, requires = "filesystem_cwd")]
    pub filesystem_absolute_insertion: bool,
}
impl FilesystemArgs {
    pub fn query(self) -> std::io::Result<Option<FilesystemQuery>> {
        match (
            self.filesystem_cwd,
            self.filesystem_prefix,
            self.filesystem_insertion_prefix,
        ) {
            (None, None, None) => Ok(None),
            (Some(cwd), Some(path_prefix), Some(insertion_prefix))
                if std::path::Path::new(&cwd).is_absolute() =>
            {
                Ok(Some(FilesystemQuery {
                    cwd: cwd.into(),
                    path_prefix,
                    insertion_prefix,
                    options: FilesystemOptions {
                        ignore_case: self.filesystem_ignore_case,
                        ignore_parent_case: self.filesystem_ignore_parent_case,
                        include_hidden: self.filesystem_include_hidden,
                        absolute_insertion: self.filesystem_absolute_insertion,
                    },
                }))
            }
            _ => Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "invalid filesystem query",
            )),
        }
    }
}

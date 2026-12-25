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

    #[test]
    fn filesystem_args_query_returns_none_when_unset() {
        let query = FilesystemArgs::default().query().expect("empty args");
        assert!(query.is_none());
    }

    #[test]
    fn filesystem_args_query_builds_query_for_absolute_cwd() {
        let abs_cwd = std::env::temp_dir();
        let abs_cwd_str = abs_cwd.to_string_lossy().into_owned();
        let args = FilesystemArgs {
            filesystem_cwd: Some(abs_cwd_str),
            filesystem_prefix: Some("src/".to_string()),
            filesystem_insertion_prefix: Some("src/".to_string()),
            filesystem_ignore_case: true,
            filesystem_ignore_parent_case: true,
            filesystem_include_hidden: true,
            filesystem_absolute_insertion: true,
        };

        let query = args
            .query()
            .expect("valid absolute filesystem query")
            .expect("some query");
        assert_eq!(query.cwd, abs_cwd);
        assert_eq!(query.path_prefix, "src/");
        assert_eq!(query.insertion_prefix, "src/");
        assert!(query.options.ignore_case);
        assert!(query.options.ignore_parent_case);
        assert!(query.options.include_hidden);
        assert!(query.options.absolute_insertion);
    }

    #[test]
    fn filesystem_args_query_rejects_relative_or_incomplete_args() {
        let relative = FilesystemArgs {
            filesystem_cwd: Some("relative/dir".to_string()),
            filesystem_prefix: Some("foo".to_string()),
            filesystem_insertion_prefix: Some("foo".to_string()),
            ..FilesystemArgs::default()
        };
        let err = relative
            .query()
            .expect_err("relative cwd should be rejected");
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);

        let incomplete = FilesystemArgs {
            filesystem_cwd: Some(std::env::temp_dir().to_string_lossy().into_owned()),
            ..FilesystemArgs::default()
        };
        let err = incomplete
            .query()
            .expect_err("incomplete filesystem args should be rejected");
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
    }
}

use zsh_autocomplete_rs::app::CompletionSet;
use zsh_autocomplete_rs::cli::{Cli, Command, DaemonAction, DialogueCliAction};
use zsh_autocomplete_rs::domain::{FallbackSymbol, LexicalFacts};
use zsh_autocomplete_rs::filesystem::FilesystemOptions;
use zsh_autocomplete_rs::handoff::compute_reuse_token;
use zsh_autocomplete_rs::protocol::{
    Snapshot, TextAskRequest, TextCompleteResult, WireCandidate, WireDialogueReply,
};
use zsh_autocomplete_rs::{client, config, daemon, protocol, tty, ui};

use clap::Parser;
use std::io::{self, BufRead, BufWriter, Read, Write};
use std::os::unix::net::UnixStream;
use std::process;
use std::thread;

fn trim_line_end(line: &str) -> &str {
    line.trim_end_matches(['\r', '\n'])
}

fn write_done_result(
    mut writer: impl Write,
    result: &TextCompleteResult,
    unread: &[u8],
) -> io::Result<()> {
    result.write_to(&mut writer)?;
    protocol::write_unread_input(writer, unread)
}

struct CompleteCommand {
    filesystem: Option<zsh_autocomplete_rs::filesystem::FilesystemQuery>,
    prefix: String,
    cursor_row: u16,
    cursor_col: u16,
    cols: u16,
    rows: u16,
    daemon_mode: bool,
    command_position: bool,
    command_context: Option<String>,
    accept_single: bool,
    candidates_present: bool,
    shift_tab_sequence: Option<Vec<u8>>,
    stale_bytes: Vec<u8>,
    reuse_token: Option<String>,
    context_key: Option<String>,
    snapshot: Option<protocol::Snapshot>,
    popup_key: Option<String>,
    prev_popup_row: Option<u16>,
    prev_popup_height: Option<u16>,
}

fn run_complete(command: CompleteCommand) -> io::Result<()> {
    let CompleteCommand {
        filesystem,
        prefix,
        cursor_row,
        cursor_col,
        cols,
        rows,
        daemon_mode,
        command_position,
        command_context,
        accept_single,
        candidates_present,
        shift_tab_sequence,
        stale_bytes,
        reuse_token,
        context_key,
        snapshot,
        popup_key,
        prev_popup_row,
        prev_popup_height,
    } = command;

    let stdin = io::stdin();
    let mut reader = io::BufReader::new(stdin.lock());
    // The only failure is a candidate set over the limit; no path selects from one.
    let Ok(tsv) = daemon::read_tsv_payload(&mut reader) else {
        return write_done_result(
            io::stdout().lock(),
            &TextCompleteResult::no_candidates(),
            &stale_bytes,
        );
    };

    if daemon_mode {
        let stdout = io::stdout();
        let mut writer = BufWriter::new(stdout.lock());
        match client::try_daemon_complete(
            &prefix,
            cursor_row,
            cursor_col,
            &tsv,
            command_position,
            command_context.as_deref(),
            accept_single,
            candidates_present,
            shift_tab_sequence,
            stale_bytes,
            prev_popup_row.zip(prev_popup_height),
            reuse_token.as_deref(),
            context_key.as_deref(),
            snapshot.as_ref(),
            popup_key.as_deref(),
            filesystem.as_ref(),
        ) {
            Ok(client::CompleteSessionOutcome::Done(result, unread)) => {
                write_done_result(&mut writer, &result, &unread)?
            }
            Ok(client::CompleteSessionOutcome::CacheMiss) => {
                writeln!(writer, "CACHE_MISS")?;
                writer.flush()?;
            }
            Err(e) => return Err(io::Error::other(e.to_string())),
        }
        return Ok(());
    }

    let stdout = io::stdout();
    let mut stdout_writer = BufWriter::new(stdout.lock());
    let files = match zsh_autocomplete_rs::filesystem::FilesystemQuery::collect_optional(filesystem)
    {
        Ok(files) => files,
        Err(_) => {
            return write_done_result(
                &mut stdout_writer,
                &TextCompleteResult::rejected_edit(),
                &stale_bytes,
            );
        }
    };
    let (server_stream, client_stream) = UnixStream::pair()?;
    let prefix_for_thread = prefix;
    let tsv_for_thread = tsv;
    let shift_tab_for_thread = shift_tab_sequence;
    let handle = thread::spawn(move || {
        let server_reader = match server_stream.try_clone() {
            Ok(stream) => stream,
            Err(_) => return,
        };
        let mut session_reader = io::BufReader::new(server_reader);
        let mut session_writer = server_stream;
        daemon::run_stdio_complete(
            &mut session_reader,
            &mut session_writer,
            prefix_for_thread,
            cursor_row,
            cursor_col,
            cols,
            rows,
            command_position,
            command_context,
            accept_single,
            shift_tab_for_thread,
            prev_popup_row,
            prev_popup_height,
            &tsv_for_thread,
            files,
        );
    });
    let mut session_reader = io::BufReader::new(client_stream.try_clone()?);
    let mut session_writer = client_stream;
    let mut initial_header = String::new();
    session_reader.read_line(&mut initial_header)?;
    let (result, unread) = client::run_text_popup_session(
        &mut session_reader,
        &mut session_writer,
        trim_line_end(&initial_header),
        stale_bytes,
        prev_popup_row.zip(prev_popup_height),
        cursor_row,
        cursor_col,
    )
    .map_err(|e| io::Error::other(e.to_string()))?;
    write_done_result(&mut stdout_writer, &result, &unread)?;
    handle
        .join()
        .map_err(|_| io::Error::other("complete session thread panicked"))?;
    Ok(())
}

struct RenderCommand {
    filesystem: Option<zsh_autocomplete_rs::filesystem::FilesystemQuery>,
    prefix: String,
    cursor_row: u16,
    cursor_col: u16,
    selected: Option<usize>,
    command_position: bool,
    command_context: Option<String>,
}

fn run_render(command: RenderCommand, config: &config::Config) -> io::Result<i32> {
    let RenderCommand {
        filesystem,
        prefix,
        cursor_row,
        cursor_col,
        selected,
        command_position,
        command_context,
    } = command;
    // Read raw stdin before trying daemon (we need it for both paths)
    let raw_stdin: Vec<u8> = {
        let mut buf = Vec::new();
        io::stdin().lock().read_to_end(&mut buf)?;
        buf
    };

    // Tab refuses a set over the limit, so do not draw a popup for one.
    // The adapter sends this input without the final newline that the other
    // paths count, so the limit falls one byte earlier here.
    if raw_stdin.len() >= daemon::MAX_CANDIDATE_BYTES {
        return Ok(1);
    }

    // Try daemon first
    if filesystem.is_none()
        && let Ok(resp) = client::try_daemon_render(
            &prefix,
            cursor_row,
            cursor_col,
            selected,
            command_position,
            command_context.as_deref(),
            &raw_stdin,
        )
    {
        let mut tty = tty::open_tty_write()?;
        tty.write_all(&resp.tty_bytes)?;
        tty.flush()?;
        if let Some(meta) = resp.metadata {
            println!("{}", meta);
        }
        return Ok(0);
    }
    // Fallback: direct execution
    let files = match zsh_autocomplete_rs::filesystem::FilesystemQuery::collect_optional(filesystem)
    {
        Ok(files) => files,
        Err(_) => return Ok(1),
    };
    let set = CompletionSet::with_files(
        config,
        files,
        std::str::from_utf8(&raw_stdin).unwrap_or(""),
        command_position,
        command_context.as_deref(),
    );

    if set.is_empty() {
        return Ok(1);
    }

    let (cols, rows) = crossterm::terminal::size().unwrap_or((80, 24));
    let mut app = set.into_app(
        prefix,
        cursor_row,
        cursor_col,
        cols,
        rows,
        zsh_autocomplete_rs::fuzzy::FuzzyMatcher::new(),
    );
    if app.filtered_indices().is_empty() {
        return Ok(1);
    }

    if !app.popup_fits() {
        return Ok(1);
    }

    let mut tty = tty::open_tty_write()?;
    ui::render::ensure_space(&mut tty, &mut app)?;

    if let Some(idx) = selected {
        app.set_selected(idx);
    }

    ui::render::draw_popup_only(&mut tty, &app, &config.theme())?;

    let popup = ui::popup::Popup::compute(&app);
    let candidates_tsv = std::str::from_utf8(&raw_stdin).unwrap_or("");
    let reuse_token = compute_reuse_token(&app.prefix, candidates_tsv, &app, &popup);
    // Render metadata is for popup position only; auto-insert is handled
    // exclusively via FRAME headers in the complete (interactive) path.
    let meta = popup.format_metadata(
        app.cursor_row,
        reuse_token,
        app.filtered_indices().len(),
        app.selected_original_idx(),
        None,
    );
    println!("{}", meta);

    Ok(0)
}

fn run_clear(popup_row: u16, popup_height: u16, cursor_row: u16) -> io::Result<i32> {
    // Try daemon first
    if let Ok(tty_bytes) = client::try_daemon_clear(popup_row, popup_height, cursor_row) {
        if !tty_bytes.is_empty() {
            let mut tty = tty::open_tty_write()?;
            tty.write_all(&tty_bytes)?;
            tty.flush()?;
        }
        return Ok(0);
    }

    // Fallback: direct execution
    let mut tty = tty::open_tty_write()?;
    ui::render::clear_rect(&mut tty, popup_row, popup_height, cursor_row)?;
    Ok(0)
}

fn emit_dialogue_reply(reply: WireDialogueReply, no_tty_draw: bool) -> io::Result<()> {
    if !no_tty_draw && let WireDialogueReply::Draw { ref tty_bytes, .. } = reply {
        let mut tty = tty::open_tty_write()?;
        tty.write_all(tty_bytes)?;
        tty.flush()?;
    }
    let mut stdout = io::stdout().lock();
    writeln!(stdout, "{}", reply.format_header_line())?;
    stdout.flush()
}

fn run_dialogue(action: DialogueCliAction) -> io::Result<()> {
    match action {
        DialogueCliAction::Ask {
            session_id,
            seq,
            epoch,
            action,
            encoding,
            cursor_row,
            cursor_col,
            cols,
            rows,
            accept_single,
            no_tty_draw,
            shell,
            cwd,
            home,
            options,
            buffer,
            cursor,
            word_start,
            word_end,
            command_position,
            command_context,
            quote_state,
            token_topology,
            context_support,
            filesystem_ignore_case,
            filesystem_ignore_parent_case,
            filesystem_include_hidden,
        } => {
            let lexical = LexicalFacts::from_encoded(
                buffer,
                cursor,
                encoding,
                word_start,
                word_end,
                command_position,
                command_context.filter(|s| !s.is_empty()),
                quote_state,
                token_topology,
                context_support,
            )
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;
            let before = lexical.buffer.as_bytes()[..lexical.cursor_byte].to_vec();
            let after = lexical.buffer.as_bytes()[lexical.cursor_byte..].to_vec();
            let snapshot = Snapshot::from_fields([
                shell.into_bytes(),
                session_id.as_bytes().to_vec(),
                cwd.into_bytes(),
                home.into_bytes(),
                options.into_bytes(),
                before,
                after,
            ]);
            let header = TextAskRequest {
                session_id,
                seq,
                session_epoch: epoch,
                action,
                encoding,
                cursor_row,
                cursor_col,
                term_cols: cols,
                term_rows: rows,
                accept_single,
                filesystem_options: FilesystemOptions {
                    ignore_case: filesystem_ignore_case,
                    ignore_parent_case: filesystem_ignore_parent_case,
                    include_hidden: filesystem_include_hidden,
                    absolute_insertion: false,
                },
            };
            let reply = client::try_daemon_ask(&header, &snapshot, &lexical)
                .map_err(|e| io::Error::other(e.to_string()))?;
            emit_dialogue_reply(reply, no_tty_draw)
        }
        DialogueCliAction::Supply {
            session_id,
            seq,
            shell,
            cwd,
            home,
            options,
            before_cursor,
            after_cursor,
            fallback_symbols,
            prematched,
            payload_kind,
            no_tty_draw,
        } => {
            let max_stdin = protocol::MAX_DIALOGUE_BODY_BYTES * 2;
            let mut stdin_buf = String::new();
            io::stdin()
                .take((max_stdin + 1) as u64)
                .read_to_string(&mut stdin_buf)?;
            if stdin_buf.len() > max_stdin {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "dialogue supply stdin exceeds maximum size",
                ));
            }
            let mut candidates = Vec::new();
            let mut symbols = Vec::new();
            for line in stdin_buf.lines().filter(|l| !l.is_empty()) {
                if fallback_symbols {
                    let mut parts = line.splitn(2, '\t');
                    let name = parts.next().unwrap_or("").to_string();
                    let kind = parts.next().unwrap_or("command").to_string();
                    if !name.is_empty() {
                        symbols.push(FallbackSymbol { name, kind });
                    }
                } else {
                    let mut parts = line.splitn(5, '\t');
                    let text = parts.next().unwrap_or("").to_string();
                    let description = parts.next().unwrap_or("").to_string();
                    let kind = parts.next().unwrap_or("").to_string();
                    let group_index = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
                    let group_order = parts.next().unwrap_or("").to_string();
                    if !text.is_empty() {
                        candidates.push(WireCandidate {
                            text,
                            description,
                            kind,
                            group_index,
                            group_order,
                            raw_replace_span: None,
                            prematched,
                            payload_kind: Some(payload_kind),
                            suffix: String::new(),
                        });
                    }
                }
            }
            let post_snapshot = Snapshot::from_fields([
                shell.into_bytes(),
                session_id.as_bytes().to_vec(),
                cwd.into_bytes(),
                home.into_bytes(),
                options.into_bytes(),
                before_cursor.into_bytes(),
                after_cursor.into_bytes(),
            ]);
            let reply =
                client::try_daemon_supply(&session_id, seq, &post_snapshot, &candidates, &symbols)
                    .map_err(|e| io::Error::other(e.to_string()))?;
            emit_dialogue_reply(reply, no_tty_draw)
        }
        DialogueCliAction::Cancel { session_id, seq } => {
            client::try_daemon_cancel(&session_id, seq)
                .map_err(|e| io::Error::other(e.to_string()))?;
            println!("OK");
            Ok(())
        }
        DialogueCliAction::Close { session_id } => {
            client::try_daemon_session_close(&session_id)
                .map_err(|e| io::Error::other(e.to_string()))?;
            println!("OK");
            Ok(())
        }
    }
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Command::Complete {
            filesystem,
            prefix,
            cursor_row,
            cursor_col,
            daemon,
            command_position,
            command_context,
            accept_single,
            candidates_present,
            shift_tab_hex,
            stale_hex,
            reuse_token,
            context_key,
            snapshot,
            popup_key,
            prev_popup_row,
            prev_popup_height,
            cols,
            rows,
        } => match run_complete(CompleteCommand {
            filesystem: filesystem.query().unwrap_or_else(|e| {
                eprintln!("{e}");
                process::exit(1)
            }),
            prefix,
            cursor_row,
            cursor_col,
            cols,
            rows,
            daemon_mode: daemon,
            command_position,
            command_context,
            accept_single,
            candidates_present,
            shift_tab_sequence: shift_tab_hex
                .as_deref()
                .and_then(protocol::decode_hex_bytes),
            stale_bytes: stale_hex
                .as_deref()
                .and_then(protocol::decode_hex_bytes)
                .unwrap_or_default(),
            reuse_token,
            context_key,
            snapshot: snapshot.and_then(|fields| {
                use std::os::unix::ffi::OsStringExt;
                let fields: Vec<Vec<u8>> = fields.into_iter().map(|f| f.into_vec()).collect();
                fields.try_into().ok().map(protocol::Snapshot::from_fields)
            }),
            popup_key,
            prev_popup_row,
            prev_popup_height,
        }) {
            Ok(()) => process::exit(0),
            Err(e) => {
                eprintln!("error: {}", e);
                process::exit(1);
            }
        },
        Command::Render {
            filesystem,
            prefix,
            cursor_row,
            cursor_col,
            selected,
            command_position,
            command_context,
        } => {
            let cfg = config::Config::load();
            match run_render(
                RenderCommand {
                    filesystem: filesystem.query().unwrap_or_else(|e| {
                        eprintln!("{e}");
                        process::exit(1)
                    }),
                    prefix,
                    cursor_row,
                    cursor_col,
                    selected,
                    command_position,
                    command_context,
                },
                &cfg,
            ) {
                Ok(code) => process::exit(code),
                Err(e) => {
                    eprintln!("error: {}", e);
                    process::exit(1);
                }
            }
        }
        Command::Clear {
            popup_row,
            popup_height,
            cursor_row,
        } => match run_clear(popup_row, popup_height, cursor_row) {
            Ok(code) => process::exit(code),
            Err(e) => {
                eprintln!("error: {}", e);
                process::exit(1);
            }
        },
        Command::Daemon { action } => match action {
            DaemonAction::Retire => {
                if let Err(error) = daemon::stop() {
                    eprintln!("daemon retire error: {error}");
                    process::exit(1);
                }
            }
            DaemonAction::Ensure => match zsh_autocomplete_rs::lifecycle::ensure() {
                Ok(handshake) => println!("{handshake}"),
                Err(error) => {
                    eprintln!("daemon ensure error: {error}");
                    process::exit(1);
                }
            },
            DaemonAction::Start => match daemon::start() {
                Ok(()) => process::exit(0),
                Err(e) => {
                    eprintln!("daemon error: {}", e);
                    process::exit(1);
                }
            },
            DaemonAction::Stop => match daemon::stop() {
                Ok(()) => process::exit(0),
                Err(e) => {
                    eprintln!("daemon stop error: {}", e);
                    process::exit(1);
                }
            },
            DaemonAction::Status => {
                if daemon::status() {
                    println!("running");
                    process::exit(0);
                } else {
                    println!("stopped");
                    process::exit(1);
                }
            }
        },
        Command::Dialogue { action } => match run_dialogue(action) {
            Ok(()) => process::exit(0),
            Err(e) => {
                eprintln!("dialogue error: {e}");
                process::exit(1);
            }
        },
    }
}

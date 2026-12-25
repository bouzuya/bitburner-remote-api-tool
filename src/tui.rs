/// The maximum number of log lines to keep.
const MAX_LOG_LINES: usize = 1000;

/// What the user asks for with a key.
#[derive(Debug, PartialEq)]
enum Action {
    Download,
    Quit,
    ToggleAutoPush,
    Upload,
}

/// Runs the TUI until the user quits. Blocks the current thread.
///
/// Shows the files received from `files_rx`, log lines received from `log_rx`
/// and whether Bitburner is connected (`client_rx`), and sends commands for keys to `command_tx`.
/// `auto_push` is the state of auto-push at the start.
pub fn run(
    mut log_rx: ::tokio::sync::mpsc::UnboundedReceiver<String>,
    client_rx: ::tokio::sync::watch::Receiver<Option<std::sync::Arc<crate::api_client::ApiClient>>>,
    command_tx: ::tokio::sync::mpsc::Sender<crate::Command>,
    files_rx: ::tokio::sync::watch::Receiver<crate::Files>,
    auto_push: bool,
) -> std::io::Result<()> {
    let mut terminal = ::ratatui::try_init()?;
    let result = run_loop(
        &mut terminal,
        &mut log_rx,
        &client_rx,
        &command_tx,
        &files_rx,
        auto_push,
    );
    ::ratatui::restore();
    result
}

fn run_loop(
    terminal: &mut ::ratatui::DefaultTerminal,
    log_rx: &mut ::tokio::sync::mpsc::UnboundedReceiver<String>,
    client_rx: &::tokio::sync::watch::Receiver<
        Option<std::sync::Arc<crate::api_client::ApiClient>>,
    >,
    command_tx: &::tokio::sync::mpsc::Sender<crate::Command>,
    files_rx: &::tokio::sync::watch::Receiver<crate::Files>,
    mut auto_push: bool,
) -> std::io::Result<()> {
    let mut logs = std::collections::VecDeque::new();
    loop {
        recv_logs(log_rx, &mut logs);
        let connected = client_rx.borrow().is_some();
        // The lock of `files_rx` is held only while drawing.
        let files = files_rx.borrow();
        terminal.draw(|frame| draw(frame, &files, &logs, auto_push, connected))?;
        drop(files);
        // Wait for an event for a while, so that new log lines are shown without a key press.
        match ::ratatui::crossterm::event::poll(std::time::Duration::from_millis(100))? {
            false => {
                // do nothing
            }
            true => {
                let event = ::ratatui::crossterm::event::read()?;
                match to_action(&event) {
                    None => {
                        // do nothing
                    }
                    Some(Action::Download) => send_command(command_tx, crate::Command::Download),
                    Some(Action::Quit) => break,
                    Some(Action::ToggleAutoPush) => {
                        auto_push = !auto_push;
                        send_command(command_tx, crate::Command::SetAutoPush(auto_push));
                    }
                    Some(Action::Upload) => send_command(command_tx, crate::Command::Upload),
                }
            }
        }
    }
    Ok(())
}

fn send_command(command_tx: &::tokio::sync::mpsc::Sender<crate::Command>, command: crate::Command) {
    match command_tx.blocking_send(command) {
        Err(e) => ::tracing::error!("{:?} not sent (watch_loop has stopped)", e.0),
        Ok(()) => {
            // do nothing
        }
    }
}

/// Moves the log lines received so far into `logs`, keeping at most `MAX_LOG_LINES` lines.
fn recv_logs(
    log_rx: &mut ::tokio::sync::mpsc::UnboundedReceiver<String>,
    logs: &mut std::collections::VecDeque<String>,
) {
    loop {
        match log_rx.try_recv() {
            Err(
                ::tokio::sync::mpsc::error::TryRecvError::Empty
                | ::tokio::sync::mpsc::error::TryRecvError::Disconnected,
            ) => break,
            Ok(line) => {
                logs.push_back(line);
                match logs.len() > MAX_LOG_LINES {
                    false => {
                        // do nothing
                    }
                    true => {
                        logs.pop_front();
                    }
                }
            }
        }
    }
}

fn draw(
    frame: &mut ::ratatui::Frame,
    files: &crate::Files,
    logs: &std::collections::VecDeque<String>,
    auto_push: bool,
    connected: bool,
) {
    // Files on the top (local on the left, remote on the right), logs below them.
    let [files_area, logs_area, help_area] = ::ratatui::layout::Layout::vertical([
        ::ratatui::layout::Constraint::Fill(1),
        ::ratatui::layout::Constraint::Fill(1),
        ::ratatui::layout::Constraint::Length(1),
    ])
    .areas(frame.area());
    let [local_area, remote_area] = ::ratatui::layout::Layout::horizontal([
        ::ratatui::layout::Constraint::Fill(1),
        ::ratatui::layout::Constraint::Fill(1),
    ])
    .areas(files_area);
    // Rows are aligned by filename. A file on only one side leaves the other side blank.
    let rows = to_rows(files);
    let local_lines = rows
        .iter()
        .map(|(local, _)| ::ratatui::text::Line::raw(local.unwrap_or("")))
        .collect::<Vec<_>>();
    let remote_lines = rows
        .iter()
        .map(|(_, remote)| ::ratatui::text::Line::raw(remote.unwrap_or("")))
        .collect::<Vec<_>>();
    frame.render_widget(
        ::ratatui::widgets::Paragraph::new(local_lines)
            .block(::ratatui::widgets::Block::bordered().title("local")),
        local_area,
    );
    frame.render_widget(
        ::ratatui::widgets::Paragraph::new(remote_lines)
            .block(::ratatui::widgets::Block::bordered().title("remote")),
        remote_area,
    );
    let block = ::ratatui::widgets::Block::bordered().title("logs");
    // Show the latest lines that fit.
    let height = usize::from(block.inner(logs_area).height);
    let lines = logs
        .iter()
        .skip(logs.len().saturating_sub(height))
        .map(|it| ::ratatui::text::Line::raw(it.as_str()))
        .collect::<Vec<_>>();
    frame.render_widget(
        ::ratatui::widgets::Paragraph::new(lines).block(block),
        logs_area,
    );
    // Pads each state to its longest value ("disconnected", "(off)") so the keys after it do not move.
    let help = format!(
        "{:<12}  a: auto-push {:<5}  d: download  u: upload  q: quit",
        match connected {
            false => "disconnected",
            true => "connected",
        },
        match auto_push {
            false => "(off)",
            true => "(on)",
        }
    );
    frame.render_widget(::ratatui::widgets::Paragraph::new(help), help_area);
}

/// Returns the rows of the file panes, one for each filename on either side, sorted by filename.
///
/// Each row is `(local, remote)`, which is the filename if the file exists on that side.
fn to_rows(files: &crate::Files) -> Vec<(Option<&str>, Option<&str>)> {
    let remote = files.remote.as_ref();
    files
        .local
        .keys()
        .chain(remote.into_iter().flat_map(|it| it.keys()))
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .map(|filename| {
            (
                files
                    .local
                    .contains_key(filename)
                    .then_some(filename.as_str()),
                remote.and_then(|it| it.contains_key(filename).then_some(filename.as_str())),
            )
        })
        .collect()
}

/// Returns the action that the user asks for with `event`.
fn to_action(event: &::ratatui::crossterm::event::Event) -> Option<Action> {
    match event {
        ::ratatui::crossterm::event::Event::FocusGained
        | ::ratatui::crossterm::event::Event::FocusLost
        | ::ratatui::crossterm::event::Event::Mouse(_)
        | ::ratatui::crossterm::event::Event::Paste(_)
        | ::ratatui::crossterm::event::Event::Resize(_, _) => None,
        ::ratatui::crossterm::event::Event::Key(key) => match key.kind {
            ::ratatui::crossterm::event::KeyEventKind::Repeat
            | ::ratatui::crossterm::event::KeyEventKind::Release => None,
            ::ratatui::crossterm::event::KeyEventKind::Press => match key.code {
                ::ratatui::crossterm::event::KeyCode::Char(c) => match key
                    .modifiers
                    .contains(::ratatui::crossterm::event::KeyModifiers::CONTROL)
                {
                    false => match c {
                        'a' => Some(Action::ToggleAutoPush),
                        'd' => Some(Action::Download),
                        'q' => Some(Action::Quit),
                        'u' => Some(Action::Upload),
                        _ => None,
                    },
                    // Ctrl+C does not send SIGINT in the raw mode.
                    true => match c {
                        'c' => Some(Action::Quit),
                        _ => None,
                    },
                },
                ::ratatui::crossterm::event::KeyCode::Backspace
                | ::ratatui::crossterm::event::KeyCode::Enter
                | ::ratatui::crossterm::event::KeyCode::Left
                | ::ratatui::crossterm::event::KeyCode::Right
                | ::ratatui::crossterm::event::KeyCode::Up
                | ::ratatui::crossterm::event::KeyCode::Down
                | ::ratatui::crossterm::event::KeyCode::Home
                | ::ratatui::crossterm::event::KeyCode::End
                | ::ratatui::crossterm::event::KeyCode::PageUp
                | ::ratatui::crossterm::event::KeyCode::PageDown
                | ::ratatui::crossterm::event::KeyCode::Tab
                | ::ratatui::crossterm::event::KeyCode::BackTab
                | ::ratatui::crossterm::event::KeyCode::Delete
                | ::ratatui::crossterm::event::KeyCode::Insert
                | ::ratatui::crossterm::event::KeyCode::F(_)
                | ::ratatui::crossterm::event::KeyCode::Null
                | ::ratatui::crossterm::event::KeyCode::Esc
                | ::ratatui::crossterm::event::KeyCode::CapsLock
                | ::ratatui::crossterm::event::KeyCode::ScrollLock
                | ::ratatui::crossterm::event::KeyCode::NumLock
                | ::ratatui::crossterm::event::KeyCode::PrintScreen
                | ::ratatui::crossterm::event::KeyCode::Pause
                | ::ratatui::crossterm::event::KeyCode::Menu
                | ::ratatui::crossterm::event::KeyCode::KeypadBegin
                | ::ratatui::crossterm::event::KeyCode::Media(_)
                | ::ratatui::crossterm::event::KeyCode::Modifier(_) => None,
            },
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_recv_logs() {
        let (tx, mut rx) = ::tokio::sync::mpsc::unbounded_channel();
        let mut logs = std::collections::VecDeque::new();
        for i in 0..MAX_LOG_LINES + 2 {
            let _ = tx.send(i.to_string());
        }
        recv_logs(&mut rx, &mut logs);
        assert_eq!(logs.len(), MAX_LOG_LINES);
        // The oldest lines are dropped.
        assert_eq!(logs.front().map(|it| it.as_str()), Some("2"));
        assert_eq!(
            logs.back().map(|it| it.as_str()),
            Some((MAX_LOG_LINES + 1).to_string().as_str())
        );
    }

    #[test]
    fn test_draw() -> ::anyhow::Result<()> {
        let mut terminal = ::ratatui::Terminal::new(::ratatui::backend::TestBackend::new(66, 11))?;
        let logs = ["a", "b", "c", "d"]
            .into_iter()
            .map(|it| it.to_string())
            .collect::<std::collections::VecDeque<String>>();
        let to_map = |filenames: &[&str]| {
            filenames
                .iter()
                .map(|it| (it.to_string(), String::new()))
                .collect::<std::collections::BTreeMap<String, String>>()
        };
        let mut files = crate::Files {
            local: to_map(&["a.js", "b.js"]),
            remote: None,
        };
        terminal.draw(|frame| draw(frame, &files, &logs, false, false))?;
        // Only the latest log lines that fit are shown.
        terminal.backend().assert_buffer_lines([
            "┌local──────────────────────────┐┌remote─────────────────────────┐",
            "│a.js                           ││                               │",
            "│b.js                           ││                               │",
            "│                               ││                               │",
            "└───────────────────────────────┘└───────────────────────────────┘",
            "┌logs────────────────────────────────────────────────────────────┐",
            "│b                                                               │",
            "│c                                                               │",
            "│d                                                               │",
            "└────────────────────────────────────────────────────────────────┘",
            "disconnected  a: auto-push (off)  d: download  u: upload  q: quit ",
        ]);
        files.remote = Some(to_map(&["b.js", "c.js"]));
        terminal.draw(|frame| draw(frame, &files, &logs, true, true))?;
        // Rows are aligned by filename.
        terminal.backend().assert_buffer_lines([
            "┌local──────────────────────────┐┌remote─────────────────────────┐",
            "│a.js                           ││                               │",
            "│b.js                           ││b.js                           │",
            "│                               ││c.js                           │",
            "└───────────────────────────────┘└───────────────────────────────┘",
            "┌logs────────────────────────────────────────────────────────────┐",
            "│b                                                               │",
            "│c                                                               │",
            "│d                                                               │",
            "└────────────────────────────────────────────────────────────────┘",
            "connected     a: auto-push (on)   d: download  u: upload  q: quit ",
        ]);
        Ok(())
    }

    #[test]
    fn test_to_action() {
        use ::ratatui::crossterm::event::Event;
        use ::ratatui::crossterm::event::KeyCode;
        use ::ratatui::crossterm::event::KeyEvent;
        use ::ratatui::crossterm::event::KeyEventKind;
        use ::ratatui::crossterm::event::KeyEventState;
        use ::ratatui::crossterm::event::KeyModifiers;
        let key = |code, kind| {
            Event::Key(KeyEvent {
                code,
                kind,
                modifiers: KeyModifiers::NONE,
                state: KeyEventState::NONE,
            })
        };
        let press = |c| key(KeyCode::Char(c), KeyEventKind::Press);
        let ctrl = |c| {
            Event::Key(KeyEvent {
                code: KeyCode::Char(c),
                kind: KeyEventKind::Press,
                modifiers: KeyModifiers::CONTROL,
                state: KeyEventState::NONE,
            })
        };
        assert_eq!(to_action(&ctrl('c')), Some(Action::Quit));
        // Keys with Ctrl other than Ctrl+C do nothing.
        assert_eq!(to_action(&ctrl('a')), None);
        assert_eq!(to_action(&ctrl('q')), None);
        assert_eq!(to_action(&press('a')), Some(Action::ToggleAutoPush));
        assert_eq!(to_action(&press('d')), Some(Action::Download));
        assert_eq!(to_action(&press('q')), Some(Action::Quit));
        assert_eq!(to_action(&press('u')), Some(Action::Upload));
        assert_eq!(to_action(&press('x')), None);
        assert_eq!(
            to_action(&key(KeyCode::Char('q'), KeyEventKind::Release)),
            None
        );
        assert_eq!(to_action(&key(KeyCode::Esc, KeyEventKind::Press)), None);
        assert_eq!(to_action(&Event::Resize(80, 24)), None);
    }
}

/// The maximum number of log lines to keep.
const MAX_LOG_LINES: usize = 1000;

/// Runs the TUI until the user quits. Blocks the current thread.
///
/// Shows log lines received from `log_rx`.
pub fn run(mut log_rx: ::tokio::sync::mpsc::UnboundedReceiver<String>) -> std::io::Result<()> {
    let mut terminal = ::ratatui::try_init()?;
    let result = run_loop(&mut terminal, &mut log_rx);
    ::ratatui::restore();
    result
}

fn run_loop(
    terminal: &mut ::ratatui::DefaultTerminal,
    log_rx: &mut ::tokio::sync::mpsc::UnboundedReceiver<String>,
) -> std::io::Result<()> {
    let mut logs = std::collections::VecDeque::new();
    loop {
        recv_logs(log_rx, &mut logs);
        terminal.draw(|frame| draw(frame, &logs))?;
        // Wait for an event for a while, so that new log lines are shown without a key press.
        match ::ratatui::crossterm::event::poll(std::time::Duration::from_millis(100))? {
            false => {
                // do nothing
            }
            true => {
                let event = ::ratatui::crossterm::event::read()?;
                match should_quit(&event) {
                    false => {
                        // do nothing
                    }
                    true => break,
                }
            }
        }
    }
    Ok(())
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

fn draw(frame: &mut ::ratatui::Frame, logs: &std::collections::VecDeque<String>) {
    let [logs_area, help_area] = ::ratatui::layout::Layout::vertical([
        ::ratatui::layout::Constraint::Min(0),
        ::ratatui::layout::Constraint::Length(1),
    ])
    .areas(frame.area());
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
    frame.render_widget(::ratatui::widgets::Paragraph::new("q: quit"), help_area);
}

/// Returns `true` if `event` is a request to quit.
fn should_quit(event: &::ratatui::crossterm::event::Event) -> bool {
    match event {
        ::ratatui::crossterm::event::Event::FocusGained
        | ::ratatui::crossterm::event::Event::FocusLost
        | ::ratatui::crossterm::event::Event::Mouse(_)
        | ::ratatui::crossterm::event::Event::Paste(_)
        | ::ratatui::crossterm::event::Event::Resize(_, _) => false,
        ::ratatui::crossterm::event::Event::Key(key) => match key.kind {
            ::ratatui::crossterm::event::KeyEventKind::Repeat
            | ::ratatui::crossterm::event::KeyEventKind::Release => false,
            ::ratatui::crossterm::event::KeyEventKind::Press => match key.code {
                ::ratatui::crossterm::event::KeyCode::Char(c) => c == 'q',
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
                | ::ratatui::crossterm::event::KeyCode::Modifier(_) => false,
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
        let mut terminal = ::ratatui::Terminal::new(::ratatui::backend::TestBackend::new(20, 5))?;
        let logs = ["a", "b", "c"]
            .into_iter()
            .map(|it| it.to_string())
            .collect::<std::collections::VecDeque<String>>();
        terminal.draw(|frame| draw(frame, &logs))?;
        // Only the latest lines that fit are shown.
        terminal.backend().assert_buffer_lines([
            "┌logs──────────────┐",
            "│b                 │",
            "│c                 │",
            "└──────────────────┘",
            "q: quit             ",
        ]);
        Ok(())
    }

    #[test]
    fn test_should_quit() {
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
        assert!(should_quit(&key(KeyCode::Char('q'), KeyEventKind::Press)));
        assert!(!should_quit(&key(
            KeyCode::Char('q'),
            KeyEventKind::Release
        )));
        assert!(!should_quit(&key(KeyCode::Char('a'), KeyEventKind::Press)));
        assert!(!should_quit(&key(KeyCode::Esc, KeyEventKind::Press)));
        assert!(!should_quit(&Event::Resize(80, 24)));
    }
}

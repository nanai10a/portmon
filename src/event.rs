//! Keyboard event handling

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// Application messages
pub enum Message {
    Quit,
    Refresh,
    ToggleProcesses,
}

/// Handle key events and return appropriate message
pub fn handle_key(key: KeyEvent) -> Option<Message> {
    match key.code {
        KeyCode::Char('q') | KeyCode::Char('Q') => Some(Message::Quit),
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => Some(Message::Quit),
        KeyCode::Esc => Some(Message::Quit),
        KeyCode::Char('r') | KeyCode::Char('R') => Some(Message::Refresh),
        KeyCode::Char('p') | KeyCode::Char('P') => Some(Message::ToggleProcesses),
        _ => None,
    }
}

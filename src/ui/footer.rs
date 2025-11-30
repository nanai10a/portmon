//! Footer component

use ratatui::{
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

use crate::app::App;

pub fn render(app: &App, frame: &mut Frame, area: Rect) {
    let dim = Style::default().fg(Color::DarkGray);
    let info = Style::default().fg(Color::Cyan);
    let key = Style::default().fg(Color::Yellow);

    let p_label = if app.settings.show_processes {
        Span::styled("p", Style::default().fg(Color::Cyan))
    } else {
        Span::styled("p", key)
    };

    let line = Line::from(vec![
        Span::styled("MSL: ", dim),
        Span::styled(format!("{}ms", app.metrics.tcp_msl), info),
        Span::styled(" │ ", dim),
        Span::styled("Refresh: ", dim),
        Span::styled(format!("{}s", app.settings.interval), info),
        Span::styled(" │ ", dim),
        Span::styled("q", key),
        Span::styled(": quit │ ", dim),
        Span::styled("r", key),
        Span::styled(": refresh │ ", dim),
        p_label,
        Span::styled(": processes", dim),
    ]);

    let paragraph = Paragraph::new(line);
    frame.render_widget(paragraph, area);
}

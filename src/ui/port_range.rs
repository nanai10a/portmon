//! Port range panel

use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, Paragraph},
    Frame,
};

use crate::app::App;
use super::status_color;

pub fn render(app: &App, frame: &mut Frame, area: Rect) {
    let block = Block::default()
        .title(" PORT RANGE ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    // Split into info section and utilization section
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(4), // Port info
            Constraint::Length(1), // Spacer
            Constraint::Min(3),    // Utilization
        ])
        .split(inner);

    // Port range info
    let info_style = Style::default().fg(Color::Cyan);
    let label_style = Style::default().fg(Color::White);

    let info_lines = vec![
        Line::from(vec![
            Span::styled("First:     ", label_style),
            Span::styled(format!("{}", app.metrics.port_range.first), info_style),
        ]),
        Line::from(vec![
            Span::styled("Last:      ", label_style),
            Span::styled(format!("{}", app.metrics.port_range.last), info_style),
        ]),
        Line::from(vec![
            Span::styled("Available: ", label_style),
            Span::styled(format!("{}", app.metrics.port_range.available), info_style),
        ]),
        Line::from(vec![
            Span::styled("HiFirst:   ", label_style),
            Span::styled(format!("{}", app.metrics.port_range.hifirst), info_style),
        ]),
    ];

    let info_paragraph = Paragraph::new(info_lines);
    frame.render_widget(info_paragraph, chunks[0]);

    // Utilization section
    let util_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // Label
            Constraint::Length(1), // Gauge
            Constraint::Length(1), // Status
        ])
        .split(chunks[2]);

    // Utilization label
    let util_label = Paragraph::new(Line::from(Span::styled(
        "UTILIZATION",
        Style::default().add_modifier(Modifier::BOLD),
    )));
    frame.render_widget(util_label, util_chunks[0]);

    // Utilization gauge
    let color = status_color(app.metrics.utilization);
    let gauge = Gauge::default()
        .gauge_style(Style::default().fg(color))
        .ratio(app.metrics.utilization as f64 / 100.0)
        .label(format!("{}%", app.metrics.utilization));

    frame.render_widget(gauge, util_chunks[1]);

    // Status label
    let (status_text, status_style) = match app.metrics.utilization {
        0..=49 => ("[HEALTHY]", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
        50..=79 => ("[WARNING]", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        _ => ("[CRITICAL]", Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)),
    };

    let status = Paragraph::new(Line::from(Span::styled(status_text, status_style)));
    frame.render_widget(status, util_chunks[2]);
}

//! TCP states panel

use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::app::App;
use super::status_color;

pub fn render(app: &App, frame: &mut Frame, area: Rect) {
    let block = Block::default()
        .title(" TCP STATES ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let info_style = Style::default().fg(Color::Cyan);
    let label_style = Style::default().fg(Color::White);
    let tw_style = Style::default().fg(Color::Yellow);
    let est_style = Style::default().fg(Color::Green);

    // Split for states and TIME_WAIT progress bar
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0)])
        .split(inner);

    // Create state lines with TIME_WAIT progress bar inline
    let tw_percent = app.metrics.tw_percent;
    let tw_color = status_color(tw_percent);
    let tw_bar = create_progress_bar(tw_percent, 10);

    let lines = vec![
        Line::from(vec![
            Span::styled("pcbcount:    ", label_style),
            Span::styled(format!("{:>6}", app.metrics.tcp_pcbcount), info_style),
        ]),
        Line::from(vec![
            Span::styled("TIME_WAIT:   ", label_style),
            Span::styled(format!("{:>6}", app.metrics.tcp_states.time_wait), tw_style),
            Span::raw("  "),
            Span::styled(tw_bar, Style::default().fg(tw_color)),
            Span::styled(format!(" {:>3}%", tw_percent), Style::default().fg(tw_color)),
        ]),
        Line::from(vec![
            Span::styled("ESTABLISHED: ", label_style),
            Span::styled(format!("{:>6}", app.metrics.tcp_states.established), est_style),
        ]),
        Line::from(vec![
            Span::styled("CLOSE_WAIT:  ", label_style),
            Span::styled(
                format!("{:>6}", app.metrics.tcp_states.close_wait),
                if app.metrics.tcp_states.close_wait > 5 {
                    Style::default().fg(Color::Red)
                } else {
                    info_style
                },
            ),
        ]),
        Line::from(vec![
            Span::styled("FIN_WAIT_1:  ", label_style),
            Span::styled(format!("{:>6}", app.metrics.tcp_states.fin_wait_1), info_style),
        ]),
        Line::from(vec![
            Span::styled("FIN_WAIT_2:  ", label_style),
            Span::styled(format!("{:>6}", app.metrics.tcp_states.fin_wait_2), info_style),
        ]),
        Line::from(vec![
            Span::styled("LISTEN:      ", label_style),
            Span::styled(format!("{:>6}", app.metrics.tcp_states.listen), info_style),
        ]),
        Line::from(vec![
            Span::styled("SYN_SENT:    ", label_style),
            Span::styled(format!("{:>6}", app.metrics.tcp_states.syn_sent), info_style),
        ]),
    ];

    let paragraph = Paragraph::new(lines);
    frame.render_widget(paragraph, chunks[0]);
}

/// Create a simple text-based progress bar
fn create_progress_bar(percent: u16, width: usize) -> String {
    let filled = (percent as usize * width / 100).min(width);
    let empty = width - filled;
    format!("{}{}", "█".repeat(filled), "░".repeat(empty))
}

//! Top TIME_WAIT destinations table

use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Cell, Row, Table},
    Frame,
};

use crate::app::App;

pub fn render(app: &App, frame: &mut Frame, area: Rect) {
    let header_style = Style::default()
        .fg(Color::White)
        .add_modifier(Modifier::BOLD);

    let header = Row::new(vec![
        Cell::from("#"),
        Cell::from("Destination IP"),
        Cell::from("Count"),
    ])
    .style(header_style);

    let rows: Vec<Row> = app
        .metrics
        .top_timewait
        .iter()
        .enumerate()
        .map(|(i, (ip, count))| {
            Row::new(vec![
                Cell::from(format!("{}.", i + 1)).style(Style::default().fg(Color::DarkGray)),
                Cell::from(ip.clone()).style(Style::default().fg(Color::White)),
                Cell::from(format!("{} connections", count))
                    .style(Style::default().fg(Color::Yellow)),
            ])
        })
        .collect();

    // Fill remaining slots if less than 5
    let mut all_rows = rows;
    while all_rows.len() < 5 {
        let i = all_rows.len();
        all_rows.push(Row::new(vec![
            Cell::from(format!("{}.", i + 1)).style(Style::default().fg(Color::DarkGray)),
            Cell::from("-").style(Style::default().fg(Color::DarkGray)),
            Cell::from("").style(Style::default().fg(Color::DarkGray)),
        ]));
    }

    let widths = [
        ratatui::layout::Constraint::Length(3),
        ratatui::layout::Constraint::Min(20),
        ratatui::layout::Constraint::Length(20),
    ];

    let table = Table::new(all_rows, widths)
        .header(header)
        .block(
            Block::default()
                .title(" TOP TIME_WAIT DESTINATIONS ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::DarkGray)),
        );

    frame.render_widget(table, area);
}

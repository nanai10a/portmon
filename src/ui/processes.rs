//! Process analysis table

use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table},
    Frame,
};

use crate::app::App;

pub fn render(app: &App, frame: &mut Frame, area: Rect) {
    let Some(ref pd) = app.metrics.process_data else {
        return;
    };

    // Split area for table and summary
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(8),    // Table
            Constraint::Length(5), // Summary
        ])
        .split(area);

    render_table(pd, frame, chunks[0]);
    render_summary(pd, frame, chunks[1]);
}

fn render_table(pd: &crate::data::ProcessData, frame: &mut Frame, area: Rect) {
    let header_style = Style::default()
        .fg(Color::White)
        .add_modifier(Modifier::BOLD);

    let header = Row::new(vec![
        Cell::from("PROCESS"),
        Cell::from("PID"),
        Cell::from("ESTAB"),
        Cell::from("CL_W"),
        Cell::from("FIN_W"),
        Cell::from("LISTN"),
        Cell::from("TW"),
        Cell::from("TOTAL"),
    ])
    .style(header_style);

    let rows: Vec<Row> = pd
        .connections
        .iter()
        .map(|conn| {
            let cw_style = if conn.close_wait > 5 {
                Style::default().fg(Color::Red)
            } else if conn.close_wait > 0 {
                Style::default().fg(Color::Yellow)
            } else {
                Style::default()
            };

            Row::new(vec![
                Cell::from(conn.command.clone()).style(Style::default().fg(Color::White)),
                Cell::from(conn.pid.to_string()).style(Style::default().fg(Color::DarkGray)),
                Cell::from(conn.established.to_string()).style(Style::default().fg(Color::Green)),
                Cell::from(conn.close_wait.to_string()).style(cw_style),
                Cell::from(conn.fin_wait.to_string()),
                Cell::from(conn.listen.to_string()),
                Cell::from(conn.time_wait.to_string()),
                Cell::from(conn.total.to_string()).style(Style::default().fg(Color::Cyan)),
            ])
        })
        .collect();

    let widths = [
        Constraint::Length(15),
        Constraint::Length(8),
        Constraint::Length(6),
        Constraint::Length(6),
        Constraint::Length(6),
        Constraint::Length(6),
        Constraint::Length(6),
        Constraint::Length(6),
    ];

    let sudo_indicator = if pd.is_root {
        Span::styled(" (sudo) ", Style::default().fg(Color::Green))
    } else {
        Span::styled(" (user only) ", Style::default().fg(Color::Yellow))
    };

    let title = Line::from(vec![
        Span::raw(" PROCESS CONNECTION ANALYSIS"),
        sudo_indicator,
    ]);

    let table = Table::new(rows, widths)
        .header(header)
        .block(
            Block::default()
                .title(title)
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::DarkGray)),
        );

    frame.render_widget(table, area);
}

fn render_summary(pd: &crate::data::ProcessData, frame: &mut Frame, area: Rect) {
    let label_style = Style::default().fg(Color::White);
    let info_style = Style::default().fg(Color::Cyan);
    let warn_style = Style::default().fg(Color::Yellow);

    let lsof_percent = if pd.netstat_total > 0 {
        (pd.lsof_visible as u64 * 100 / pd.netstat_total as u64) as u16
    } else {
        0
    };

    let lines = vec![
        Line::from(vec![
            Span::styled("Total TCP sockets (netstat):  ", label_style),
            Span::styled(format!("{:>8}", pd.netstat_total), info_style),
        ]),
        Line::from(vec![
            Span::styled("Process-owned (lsof visible): ", label_style),
            Span::styled(format!("{:>8}", pd.lsof_visible), Style::default().fg(Color::Green)),
            Span::styled(format!("  ({:>3}%)", lsof_percent), Style::default().fg(Color::DarkGray)),
        ]),
        Line::from(vec![
            Span::styled("Orphaned (kernel TIME_WAIT):  ", label_style),
            Span::styled(format!("{:>8}", pd.orphaned), warn_style),
            Span::styled(format!("  ({:>3}%)", pd.orphan_percent), Style::default().fg(Color::DarkGray)),
        ]),
    ];

    let paragraph = Paragraph::new(lines).block(
        Block::default()
            .title(" SOCKET OWNERSHIP SUMMARY ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::DarkGray)),
    );

    frame.render_widget(paragraph, area);
}

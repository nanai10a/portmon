//! UI rendering module

mod footer;
mod header;
mod port_range;
mod processes;
mod tcp_states;
mod timewait;

use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::Color,
    Frame,
};

use crate::app::App;

/// Color scheme based on utilization percentage
pub fn status_color(percent: u16) -> Color {
    match percent {
        0..=49 => Color::Green,
        50..=79 => Color::Yellow,
        _ => Color::Red,
    }
}

/// Main render function
pub fn render(app: &App, frame: &mut Frame) {
    let area = frame.area();

    // Determine layout based on mode
    let chunks = if app.settings.processes_only {
        // Processes-only mode
        Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),  // Header
                Constraint::Min(10),    // Process table
                Constraint::Length(2),  // Footer
            ])
            .split(area)
    } else if app.settings.show_processes {
        // Full mode with processes
        Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),  // Header
                Constraint::Length(10), // Main panels
                Constraint::Length(8),  // TIME_WAIT destinations
                Constraint::Min(10),    // Process table
                Constraint::Length(2),  // Footer
            ])
            .split(area)
    } else {
        // Standard mode without processes
        Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),  // Header
                Constraint::Length(10), // Main panels
                Constraint::Length(8),  // TIME_WAIT destinations
                Constraint::Min(0),     // Spacer
                Constraint::Length(2),  // Footer
            ])
            .split(area)
    };

    if app.settings.processes_only {
        header::render(app, frame, chunks[0]);
        processes::render(app, frame, chunks[1]);
        footer::render(app, frame, chunks[2]);
    } else {
        header::render(app, frame, chunks[0]);
        render_main_panels(app, frame, chunks[1]);
        timewait::render(app, frame, chunks[2]);

        if app.settings.show_processes {
            processes::render(app, frame, chunks[3]);
            footer::render(app, frame, chunks[4]);
        } else {
            footer::render(app, frame, chunks[4]);
        }
    }
}

/// Render main panels (port range + TCP states side by side)
fn render_main_panels(app: &App, frame: &mut Frame, area: Rect) {
    let panels = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(35), Constraint::Percentage(65)])
        .split(area);

    port_range::render(app, frame, panels[0]);
    tcp_states::render(app, frame, panels[1]);
}

/// Print one-shot output (for -1 flag)
pub fn print_oneshot(app: &App) {
    println!("=== macOS Ephemeral Port Monitor ===");
    println!("Timestamp: {}", app.metrics.timestamp);
    println!();

    println!("PORT RANGE:");
    println!("  First:     {}", app.metrics.port_range.first);
    println!("  Last:      {}", app.metrics.port_range.last);
    println!("  Available: {}", app.metrics.port_range.available);
    println!();

    println!("TCP STATES:");
    println!("  pcbcount:    {}", app.metrics.tcp_pcbcount);
    println!("  TIME_WAIT:   {}", app.metrics.tcp_states.time_wait);
    println!("  ESTABLISHED: {}", app.metrics.tcp_states.established);
    println!("  CLOSE_WAIT:  {}", app.metrics.tcp_states.close_wait);
    println!("  FIN_WAIT_1:  {}", app.metrics.tcp_states.fin_wait_1);
    println!("  FIN_WAIT_2:  {}", app.metrics.tcp_states.fin_wait_2);
    println!("  LISTEN:      {}", app.metrics.tcp_states.listen);
    println!();

    let status = match app.metrics.utilization {
        0..=49 => "HEALTHY",
        50..=79 => "WARNING",
        _ => "CRITICAL",
    };
    println!("UTILIZATION: {}% [{}]", app.metrics.utilization, status);
    println!();

    println!("TOP TIME_WAIT DESTINATIONS:");
    for (i, (ip, count)) in app.metrics.top_timewait.iter().enumerate() {
        println!("  {}. {} - {} connections", i + 1, ip, count);
    }

    if let Some(ref pd) = app.metrics.process_data {
        println!();
        println!("PROCESS ANALYSIS:");
        println!("  Total sockets:  {}", pd.netstat_total);
        println!("  Process-owned:  {}", pd.lsof_visible);
        println!("  Orphaned:       {} ({}%)", pd.orphaned, pd.orphan_percent);
    }

    println!();
    println!("MSL: {}ms (TIME_WAIT duration: ~{}ms)", app.metrics.tcp_msl, app.metrics.tcp_msl * 2);
}

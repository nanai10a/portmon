//! portmon - macOS Ephemeral Port Monitor
//!
//! A TUI tool to monitor and analyze ephemeral port exhaustion on macOS.
//! Helps diagnose "Can't assign requested address" errors caused by TIME_WAIT accumulation.

mod app;
mod data;
mod event;
mod ui;

use std::time::{Duration, Instant};

use anyhow::Result;
use clap::Parser;
use ratatui::crossterm::event::{self as crossterm_event, Event};

use app::App;
use event::Message;

/// macOS Ephemeral Port Monitor
#[derive(Parser, Debug)]
#[command(name = "portmon")]
#[command(author, version, about, long_about = None)]
pub struct Args {
    /// Refresh interval in seconds
    #[arg(short = 'i', long, default_value = "2")]
    pub interval: u64,

    /// Run once and exit (no TUI)
    #[arg(short = '1', long)]
    pub once: bool,

    /// Include process analysis
    #[arg(short = 'p', long)]
    pub processes: bool,

    /// Show only process analysis
    #[arg(short = 'P', long)]
    pub processes_only: bool,
}

fn main() -> Result<()> {
    // Check platform
    #[cfg(not(target_os = "macos"))]
    {
        anyhow::bail!("This tool is designed for macOS only");
    }

    let args = Args::parse();

    // Handle one-shot mode
    if args.once {
        let mut app = App::new(&args);
        app.refresh_metrics();
        ui::print_oneshot(&app);
        return Ok(());
    }

    // Initialize terminal
    let mut terminal = ratatui::init();

    // Run the application
    let result = run(&mut terminal, args);

    // Restore terminal
    ratatui::restore();

    result
}

fn run(terminal: &mut ratatui::DefaultTerminal, args: Args) -> Result<()> {
    let mut app = App::new(&args);
    let tick_rate = Duration::from_secs(app.settings.interval);
    let mut last_tick = Instant::now();

    // Initial data collection
    app.refresh_metrics();

    loop {
        // Render
        terminal.draw(|frame| ui::render(&app, frame))?;

        // Calculate timeout until next tick
        let timeout = tick_rate.saturating_sub(last_tick.elapsed());

        // Poll for events with timeout
        if crossterm_event::poll(timeout)? {
            if let Event::Key(key) = crossterm_event::read()? {
                match event::handle_key(key) {
                    Some(Message::Quit) => break,
                    Some(Message::Refresh) => {
                        app.refresh_metrics();
                        last_tick = Instant::now();
                    }
                    Some(Message::ToggleProcesses) => {
                        app.toggle_processes();
                    }
                    None => {}
                }
            }
        }

        // Tick-based refresh
        if last_tick.elapsed() >= tick_rate {
            app.refresh_metrics();
            last_tick = Instant::now();
        }
    }

    Ok(())
}

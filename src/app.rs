//! Application state and settings

use crate::data::{self, PortMetrics};
use crate::Args;

/// Application settings
pub struct Settings {
    pub interval: u64,
    pub show_processes: bool,
    pub processes_only: bool,
}

/// Main application state
pub struct App {
    pub metrics: PortMetrics,
    pub settings: Settings,
    #[allow(dead_code)]
    pub running: bool,
    #[allow(dead_code)]
    pub last_error: Option<String>,
}

impl App {
    pub fn new(args: &Args) -> Self {
        Self {
            metrics: PortMetrics::default(),
            settings: Settings {
                interval: args.interval,
                show_processes: args.processes || args.processes_only,
                processes_only: args.processes_only,
            },
            running: true,
            last_error: None,
        }
    }

    /// Refresh all metrics from system
    pub fn refresh_metrics(&mut self) {
        self.last_error = None;

        // Collect port range (native sysctl)
        self.metrics.port_range = data::sysctl::get_port_range();
        self.metrics.tcp_pcbcount = data::sysctl::get_pcbcount();
        self.metrics.tcp_msl = data::sysctl::get_msl();

        // Collect TCP states (netstat)
        match data::netstat::get_tcp_states() {
            Ok(states) => self.metrics.tcp_states = states,
            Err(e) => self.last_error = Some(format!("netstat error: {}", e)),
        }

        // Collect top TIME_WAIT destinations
        match data::netstat::get_top_timewait(5) {
            Ok(top) => self.metrics.top_timewait = top,
            Err(_) => self.metrics.top_timewait = Vec::new(),
        }

        // Calculate utilization
        if self.metrics.port_range.available > 0 {
            let total = self.metrics.tcp_states.total_ephemeral();
            self.metrics.utilization =
                ((total as u32 * 100) / self.metrics.port_range.available as u32) as u16;
            self.metrics.tw_percent = ((self.metrics.tcp_states.time_wait as u32 * 100)
                / self.metrics.port_range.available as u32)
                as u16;
        }

        // Collect process data if enabled
        if self.settings.show_processes {
            self.metrics.process_data = Some(data::lsof::get_process_connections());
        } else {
            self.metrics.process_data = None;
        }

        // Update timestamp
        self.metrics.timestamp = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    }

    /// Toggle process view
    pub fn toggle_processes(&mut self) {
        self.settings.show_processes = !self.settings.show_processes;
        if self.settings.show_processes && self.metrics.process_data.is_none() {
            self.metrics.process_data = Some(data::lsof::get_process_connections());
        }
    }
}

//! Data collection and structures

pub mod lsof;
pub mod netstat;
pub mod sysctl;

/// Port range configuration
#[derive(Default, Clone)]
pub struct PortRange {
    pub first: u16,
    pub last: u16,
    pub hifirst: u16,
    pub available: u16,
}

/// TCP connection state counts
#[derive(Default, Clone)]
pub struct TcpStates {
    pub time_wait: u32,
    pub established: u32,
    pub close_wait: u32,
    pub fin_wait_1: u32,
    pub fin_wait_2: u32,
    pub listen: u32,
    pub syn_sent: u32,
    pub syn_received: u32,
    pub last_ack: u32,
    pub closing: u32,
}

impl TcpStates {
    /// Total connections consuming ephemeral ports (excludes LISTEN)
    pub fn total_ephemeral(&self) -> u32 {
        self.time_wait
            + self.established
            + self.close_wait
            + self.fin_wait_1
            + self.fin_wait_2
            + self.syn_sent
            + self.syn_received
            + self.last_ack
            + self.closing
    }
}

/// Process connection information
#[derive(Default, Clone)]
pub struct ProcessConnection {
    pub command: String,
    pub pid: u32,
    pub established: u32,
    pub close_wait: u32,
    pub fin_wait: u32,
    pub listen: u32,
    pub time_wait: u32,
    pub other: u32,
    pub total: u32,
}

/// Process analysis data
#[derive(Default, Clone)]
pub struct ProcessData {
    pub connections: Vec<ProcessConnection>,
    pub netstat_total: u32,
    pub lsof_visible: u32,
    pub orphaned: u32,
    pub orphan_percent: u16,
    pub is_root: bool,
}

/// All collected metrics
#[derive(Default, Clone)]
pub struct PortMetrics {
    pub timestamp: String,
    pub port_range: PortRange,
    pub tcp_pcbcount: u32,
    pub tcp_msl: u32,
    pub tcp_states: TcpStates,
    pub utilization: u16,
    pub tw_percent: u16,
    pub top_timewait: Vec<(String, u32)>,
    pub process_data: Option<ProcessData>,
}

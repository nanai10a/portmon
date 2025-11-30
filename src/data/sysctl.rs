//! Native sysctl data collection

use super::PortRange;
use sysctl::Sysctl;

/// Get ephemeral port range from sysctl
pub fn get_port_range() -> PortRange {
    let first = get_sysctl_u16("net.inet.ip.portrange.first").unwrap_or(49152);
    let last = get_sysctl_u16("net.inet.ip.portrange.last").unwrap_or(65535);
    let hifirst = get_sysctl_u16("net.inet.ip.portrange.hifirst").unwrap_or(first);

    PortRange {
        first,
        last,
        hifirst,
        available: last.saturating_sub(first).saturating_add(1),
    }
}

/// Get TCP PCB count
pub fn get_pcbcount() -> u32 {
    get_sysctl_u32("net.inet.tcp.pcbcount").unwrap_or(0)
}

/// Get MSL (Maximum Segment Lifetime) in milliseconds
pub fn get_msl() -> u32 {
    get_sysctl_u32("net.inet.tcp.msl").unwrap_or(15000)
}

fn get_sysctl_u16(name: &str) -> Option<u16> {
    sysctl::Ctl::new(name)
        .ok()?
        .value_string()
        .ok()?
        .trim()
        .parse()
        .ok()
}

fn get_sysctl_u32(name: &str) -> Option<u32> {
    sysctl::Ctl::new(name)
        .ok()?
        .value_string()
        .ok()?
        .trim()
        .parse()
        .ok()
}

//! lsof data parsing for process analysis

use std::collections::HashMap;
use std::process::Command;

use super::{netstat, ProcessConnection, ProcessData};

/// Get process connection analysis via lsof
pub fn get_process_connections() -> ProcessData {
    let is_root = unsafe { libc::geteuid() } == 0;

    let output = Command::new("lsof")
        .args(["-nP", "-iTCP"])
        .output()
        .ok();

    let mut process_map: HashMap<String, ProcessConnection> = HashMap::new();
    let mut lsof_visible: u32 = 0;

    if let Some(out) = output {
        let stdout = String::from_utf8_lossy(&out.stdout);

        for line in stdout.lines().skip(1) {
            // Skip header
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() < 2 {
                continue;
            }

            let command = parts[0].to_string();
            let pid: u32 = parts[1].parse().unwrap_or(0);
            let key = format!("{}|{}", command, pid);

            let entry = process_map.entry(key).or_insert_with(|| ProcessConnection {
                command: truncate(&command, 15),
                pid,
                ..Default::default()
            });

            entry.total += 1;
            lsof_visible += 1;

            // Detect state from line
            if line.contains("(ESTABLISHED)") {
                entry.established += 1;
            } else if line.contains("(CLOSE_WAIT)") {
                entry.close_wait += 1;
            } else if line.contains("(FIN_WAIT") {
                entry.fin_wait += 1;
            } else if line.contains("(LISTEN)") {
                entry.listen += 1;
            } else if line.contains("(TIME_WAIT)") {
                entry.time_wait += 1;
            } else {
                entry.other += 1;
            }
        }
    }

    // Convert to sorted vector
    let mut connections: Vec<ProcessConnection> = process_map.into_values().collect();
    connections.sort_by(|a, b| b.total.cmp(&a.total));
    connections.truncate(10);

    // Calculate orphaned sockets
    let netstat_total = netstat::get_total_count();
    let orphaned = netstat_total.saturating_sub(lsof_visible);
    let orphan_percent = if netstat_total > 0 {
        ((orphaned as u64 * 100) / netstat_total as u64) as u16
    } else {
        0
    };

    ProcessData {
        connections,
        netstat_total,
        lsof_visible,
        orphaned,
        orphan_percent,
        is_root,
    }
}

fn truncate(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else {
        format!("{}...", &s[..max_len - 3])
    }
}

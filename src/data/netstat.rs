//! netstat data parsing

use std::collections::HashMap;
use std::process::Command;

use anyhow::Result;

use super::TcpStates;

/// Get TCP connection states from netstat
pub fn get_tcp_states() -> Result<TcpStates> {
    let output = Command::new("netstat").args(["-anp", "tcp"]).output()?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut states = TcpStates::default();

    for line in stdout.lines() {
        if line.contains("TIME_WAIT") {
            states.time_wait += 1;
        } else if line.contains("ESTABLISHED") {
            states.established += 1;
        } else if line.contains("CLOSE_WAIT") {
            states.close_wait += 1;
        } else if line.contains("FIN_WAIT_1") {
            states.fin_wait_1 += 1;
        } else if line.contains("FIN_WAIT_2") {
            states.fin_wait_2 += 1;
        } else if line.contains("LISTEN") {
            states.listen += 1;
        } else if line.contains("SYN_SENT") {
            states.syn_sent += 1;
        } else if line.contains("SYN_RECEIVED") || line.contains("SYN_RCVD") {
            states.syn_received += 1;
        } else if line.contains("LAST_ACK") {
            states.last_ack += 1;
        } else if line.contains("CLOSING") {
            states.closing += 1;
        }
    }

    Ok(states)
}

/// Get top TIME_WAIT destinations by count
pub fn get_top_timewait(limit: usize) -> Result<Vec<(String, u32)>> {
    let output = Command::new("netstat").args(["-anp", "tcp"]).output()?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut ip_counts: HashMap<String, u32> = HashMap::new();

    for line in stdout.lines() {
        if !line.contains("TIME_WAIT") {
            continue;
        }

        // Parse the foreign address (5th column typically)
        // Format: tcp4  0  0  192.168.1.100.54321  142.250.185.78.443  TIME_WAIT
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 5 {
            // Extract IP from address:port format (e.g., "142.250.185.78.443")
            if let Some(ip) = extract_ip(parts[4]) {
                *ip_counts.entry(ip).or_insert(0) += 1;
            }
        }
    }

    // Sort by count descending
    let mut results: Vec<(String, u32)> = ip_counts.into_iter().collect();
    results.sort_by(|a, b| b.1.cmp(&a.1));
    results.truncate(limit);

    Ok(results)
}

/// Get total connection count from netstat (for orphan calculation)
pub fn get_total_count() -> u32 {
    let output = Command::new("netstat")
        .args(["-anp", "tcp"])
        .output()
        .ok();

    match output {
        Some(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            // Count lines after header (skip first 2 lines)
            stdout.lines().skip(2).count() as u32
        }
        None => 0,
    }
}

/// Extract IP address from netstat address format
/// e.g., "142.250.185.78.443" -> "142.250.185.78"
fn extract_ip(addr: &str) -> Option<String> {
    let parts: Vec<&str> = addr.split('.').collect();
    if parts.len() >= 5 {
        // IPv4: first 4 parts are the IP
        Some(parts[..4].join("."))
    } else if addr.contains(':') {
        // IPv6 or other format - extract everything before last :
        addr.rsplit_once(':').map(|(ip, _)| ip.to_string())
    } else {
        None
    }
}

//! Ports & ghost processes: who is listening, especially on the ports
//! dev servers squat on. Read-only; processes are never killed here.

use serde::Serialize;
use std::collections::HashMap;

pub const DEV_PORTS: &[u16] = &[
    3000, 3001, 4200, 5000, 5173, 8000, 8080, 8888, 9000, 5432, 6379, 27017,
];

#[derive(Debug, Clone, Serialize)]
pub struct Listener {
    pub port: u16,
    pub pid: u32,
    pub process: String,
    pub address: String,
    pub is_dev_port: bool,
}

/// Parse `netstat -ano` output (Windows). Pure function, unit-tested.
pub fn parse_netstat(output: &str) -> Vec<(u16, u32, String)> {
    let mut listeners = Vec::new();
    for line in output.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        // Proto  Local Address  Foreign Address  State  PID
        if parts.len() < 5 || parts[0] != "TCP" || parts[3] != "LISTENING" {
            continue;
        }
        let local = parts[1];
        let Some(port_str) = local.rsplit(':').next() else {
            continue;
        };
        let (Ok(port), Ok(pid)) = (port_str.parse::<u16>(), parts[4].parse::<u32>()) else {
            continue;
        };
        listeners.push((port, pid, local.to_string()));
    }
    listeners
}

/// Parse `tasklist /fo csv /nh` output into pid -> image name.
pub fn parse_tasklist(output: &str) -> HashMap<u32, String> {
    let mut map = HashMap::new();
    for line in output.lines() {
        let fields: Vec<&str> = line.split("\",\"").collect();
        if fields.len() < 2 {
            continue;
        }
        let name = fields[0].trim_matches('"').to_string();
        if let Ok(pid) = fields[1].trim_matches('"').trim().parse::<u32>() {
            map.insert(pid, name);
        }
    }
    map
}

#[cfg(windows)]
pub fn scan() -> Vec<Listener> {
    let netstat = std::process::Command::new("netstat")
        .args(["-ano"]) // no -p TCP: that hides IPv6 listeners
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default();
    let tasklist = std::process::Command::new("tasklist")
        .args(["/fo", "csv", "/nh"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default();
    let names = parse_tasklist(&tasklist);
    let mut seen = std::collections::HashSet::new();
    let mut listeners: Vec<Listener> = parse_netstat(&netstat)
        .into_iter()
        .filter(|(port, pid, _)| seen.insert((*port, *pid)))
        .map(|(port, pid, address)| Listener {
            port,
            pid,
            process: names.get(&pid).cloned().unwrap_or_else(|| "unknown".into()),
            address,
            is_dev_port: DEV_PORTS.contains(&port),
        })
        .collect();
    listeners.sort_by_key(|l| l.port);
    listeners
}

#[cfg(not(windows))]
pub fn scan() -> Vec<Listener> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_netstat_listeners() {
        let sample = "\
Active Connections\n\
  Proto  Local Address          Foreign Address        State           PID\n\
  TCP    0.0.0.0:3000           0.0.0.0:0              LISTENING       1234\n\
  TCP    127.0.0.1:5173         127.0.0.1:60000        ESTABLISHED     1234\n\
  TCP    [::]:8080              [::]:0                 LISTENING       5678\n";
        let parsed = parse_netstat(sample);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0], (3000, 1234, "0.0.0.0:3000".to_string()));
        assert_eq!(parsed[1].0, 8080);
    }

    #[test]
    fn parses_tasklist_csv() {
        let sample = "\"node.exe\",\"1234\",\"Console\",\"1\",\"80,000 K\"\n\"Code.exe\",\"99\",\"Console\",\"1\",\"10,000 K\"\n";
        let map = parse_tasklist(sample);
        assert_eq!(map.get(&1234).map(String::as_str), Some("node.exe"));
        assert_eq!(map.get(&99).map(String::as_str), Some("Code.exe"));
    }
}

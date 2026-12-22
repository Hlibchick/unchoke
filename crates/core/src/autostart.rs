//! Autostart report: Run-key entries and Startup-folder items.
//! Read-only in v0.1; disabling is a later, reversible action.

use serde::Serialize;
use std::path::Path;

#[derive(Debug, Clone, Serialize)]
pub struct AutostartEntry {
    pub name: String,
    pub command: String,
    pub source: String,
}

/// Parse `reg query <key>` output. Pure function, unit-tested.
pub fn parse_reg_query(output: &str, source: &str) -> Vec<AutostartEntry> {
    let mut entries = Vec::new();
    for line in output.lines() {
        let line = line.trim();
        // Format:  Name    REG_SZ    Command
        for marker in ["REG_SZ", "REG_EXPAND_SZ"] {
            if let Some(idx) = line.find(marker) {
                let name = line[..idx].trim().to_string();
                let command = line[idx + marker.len()..].trim().to_string();
                if !name.is_empty() && !name.starts_with("HKEY") {
                    entries.push(AutostartEntry {
                        name,
                        command,
                        source: source.to_string(),
                    });
                }
                break;
            }
        }
    }
    entries
}

#[cfg(windows)]
pub fn scan(home: &Path) -> Vec<AutostartEntry> {
    let mut entries = Vec::new();
    for (key, source) in [
        (
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
            "Run (user)",
        ),
        (
            r"HKLM\Software\Microsoft\Windows\CurrentVersion\Run",
            "Run (machine)",
        ),
        (
            r"HKLM\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run",
            "Run (machine, 32-bit)",
        ),
    ] {
        if let Ok(out) = std::process::Command::new("reg")
            .args(["query", key])
            .output()
        {
            entries.extend(parse_reg_query(
                &String::from_utf8_lossy(&out.stdout),
                source,
            ));
        }
    }
    let startup = home
        .join("AppData")
        .join("Roaming")
        .join("Microsoft")
        .join("Windows")
        .join("Start Menu")
        .join("Programs")
        .join("Startup");
    let common = Path::new(r"C:\ProgramData\Microsoft\Windows\Start Menu\Programs\Startup");
    for (dir, source) in [
        (startup.as_path(), "Startup folder"),
        (common, "Startup folder (all users)"),
    ] {
        if let Ok(read) = std::fs::read_dir(dir) {
            for entry in read.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name != "desktop.ini" {
                    entries.push(AutostartEntry {
                        name,
                        command: entry.path().to_string_lossy().to_string(),
                        source: source.to_string(),
                    });
                }
            }
        }
    }
    entries
}

#[cfg(not(windows))]
pub fn scan(_home: &Path) -> Vec<AutostartEntry> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_reg_query() {
        let sample = "\r\nHKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Run\r\n    OneDrive    REG_SZ    \"C:\\Program Files\\OneDrive.exe\" /background\r\n    Teams    REG_EXPAND_SZ    %LOCALAPPDATA%\\Teams\\Update.exe\r\n";
        let entries = parse_reg_query(sample, "Run (user)");
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].name, "OneDrive");
        assert!(entries[1].command.contains("Teams"));
    }
}

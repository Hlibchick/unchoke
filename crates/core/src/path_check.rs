//! PATH & toolchains: broken entries, duplicates, and shadowing
//! (two Pythons, and the wrong one wins). Read-only.

use serde::Serialize;
use std::path::{Path, PathBuf};

pub const TRACKED_TOOLS: &[&str] = &[
    "python.exe",
    "python3.exe",
    "node.exe",
    "npm.cmd",
    "git.exe",
    "cargo.exe",
    "rustc.exe",
    "docker.exe",
    "java.exe",
    "go.exe",
    "code.cmd",
];

#[derive(Debug, Clone, Serialize)]
pub struct PathReport {
    pub entries: Vec<String>,
    pub missing: Vec<String>,
    pub duplicates: Vec<String>,
    /// tool -> every PATH directory containing it, in resolution order.
    pub shadowed: Vec<Shadowed>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Shadowed {
    pub tool: String,
    pub winner: String,
    /// Paths hidden behind `winner` (same tool, later in PATH).
    pub shadowed_paths: Vec<String>,
}

pub fn analyze(entries: &[String], exists: impl Fn(&Path) -> bool) -> PathReport {
    let mut seen: Vec<String> = Vec::new();
    let mut duplicates = Vec::new();
    let mut missing = Vec::new();
    for entry in entries {
        let normalized = entry.trim().trim_end_matches(['\\', '/']).to_lowercase();
        if normalized.is_empty() {
            continue;
        }
        if seen.contains(&normalized) {
            duplicates.push(entry.clone());
        } else {
            seen.push(normalized.clone());
        }
        // Entries with %VAR% are expanded by Windows; don't judge them here.
        if !entry.contains('%')
            && !exists(Path::new(entry.trim()))
            && !missing.iter().any(|m: &String| {
                m.trim().trim_end_matches(['\\', '/']).to_lowercase() == normalized
            })
        {
            missing.push(entry.clone());
        }
    }

    let mut shadowed = Vec::new();
    for tool in TRACKED_TOOLS {
        let mut hits: Vec<String> = Vec::new();
        let mut seen_dirs: Vec<String> = Vec::new();
        for e in entries.iter().filter(|e| !e.contains('%')) {
            // Same directory with/without trailing slash is not shadowing.
            let norm = e.trim().trim_end_matches(['\\', '/']).to_lowercase();
            if norm.is_empty() || seen_dirs.contains(&norm) {
                continue;
            }
            // WindowsApps entries are Store alias stubs, not real tools;
            // real Python before them is the intended configuration.
            // Roaming\\npm holds global npm shims; nodejs dir first is standard.
            let lower = norm.replace('/', "\\");
            if lower.ends_with(r"microsoft\windowsapps") {
                continue;
            }
            if *tool == "npm.cmd" && lower.ends_with(r"appdata\roaming\npm") {
                continue;
            }
            if exists(&PathBuf::from(e.trim()).join(tool)) {
                seen_dirs.push(norm);
                hits.push(e.clone());
            }
        }
        if hits.len() > 1 {
            shadowed.push(Shadowed {
                tool: tool.to_string(),
                winner: hits[0].clone(),
                shadowed_paths: hits[1..].to_vec(),
            });
        }
    }

    PathReport {
        entries: entries.to_vec(),
        missing,
        duplicates,
        shadowed,
    }
}

pub fn scan() -> PathReport {
    let raw = std::env::var("PATH").unwrap_or_default();
    let separator = if cfg!(windows) { ';' } else { ':' };
    let entries: Vec<String> = raw.split(separator).map(str::to_string).collect();
    analyze(&entries, |p| p.exists())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_missing_and_duplicates() {
        let entries = vec![
            r"C:\Tools".to_string(),
            r"C:\tools\".to_string(),
            r"C:\DoesNotExist".to_string(),
            r"%JAVA_HOME%\bin".to_string(),
        ];
        let report = analyze(&entries, |p| {
            p.to_string_lossy().to_lowercase().contains("tools")
        });
        assert_eq!(report.duplicates.len(), 1);
        assert_eq!(report.missing, vec![r"C:\DoesNotExist".to_string()]);
    }

    #[test]
    fn same_dir_with_slash_is_not_shadowing() {
        let entries = vec![r"C:\Python312".to_string(), r"c:\python312\".to_string()];
        let report = analyze(&entries, |_| true);
        assert!(report.shadowed.is_empty());
        assert_eq!(report.duplicates.len(), 1);
    }

    #[test]
    fn windowsapps_stub_is_not_shadowing() {
        let entries = vec![
            r"C:\Python\Python312".to_string(),
            r"C:\Users\x\AppData\Local\Microsoft\WindowsApps".to_string(),
        ];
        let report = analyze(&entries, |_| true);
        assert!(report.shadowed.is_empty());
    }

    #[test]
    fn finds_shadowed_python() {
        let entries = vec![r"C:\Python312".to_string(), r"C:\Python311".to_string()];
        let report = analyze(&entries, |p| {
            p.to_string_lossy().to_lowercase().contains("python")
        });
        let python = report
            .shadowed
            .iter()
            .find(|s| s.tool == "python.exe")
            .expect("python shadowing detected");
        assert_eq!(python.winner, r"C:\Python312");
        assert_eq!(python.shadowed_paths, vec![r"C:\Python311".to_string()]);
    }
}

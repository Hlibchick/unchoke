//! Unchoke core: read-only health scanners for a Windows dev machine.
//!
//! Safety contract (enforced here, not in the UI):
//! - Every scanner in this crate is **read-only**. Nothing is deleted,
//!   moved, killed or reconfigured.
//! - Personal files are never candidates for anything. Scanners only
//!   report known, rebuildable developer artifacts and machine state.
//! - If something is not recognized, it is reported and left alone.
//! - No network access, no telemetry, no accounts.

pub mod autostart;
pub mod defender;
pub mod disk;
pub mod path_check;
pub mod ports;
pub mod vhdx;

use serde::Serialize;

/// One finding from any scanner, in a shape both the GUI and CLI render.
#[derive(Debug, Clone, Serialize)]
pub struct Finding {
    pub scanner: &'static str,
    pub title: String,
    pub detail: String,
    /// Bytes that could be reclaimed, when measurable. 0 when not.
    pub reclaimable_bytes: u64,
    pub risk: Risk,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Risk {
    /// Safe, rebuildable, well understood.
    Low,
    /// Understandable, but look before touching.
    Medium,
    /// Report only. Never act automatically.
    Info,
}

/// Human-readable byte size, binary units labelled honestly, e.g. `1.4 GiB`.
pub fn human_bytes(bytes: u64) -> String {
    const UNITS: [&str; 6] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

/// Total size of a directory tree. Symlinks/junctions are not followed:
/// following them is how cleaners delete the wrong thing.
pub fn dir_size(path: &std::path::Path) -> u64 {
    let mut total = 0u64;
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if file_type.is_symlink() {
                continue;
            } else if file_type.is_dir() {
                stack.push(entry.path());
            } else if let Ok(meta) = entry.metadata() {
                total = total.saturating_add(meta.len());
            }
        }
    }
    total
}

/// Create a Command that never flashes a console window on Windows.
/// The GUI runs with windows_subsystem = "windows", so child processes
/// (netstat, reg, powershell) would otherwise pop up visible consoles.
pub(crate) fn hidden_command(program: &str) -> std::process::Command {
    #[allow(unused_mut)]
    let mut cmd = std::process::Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn human_bytes_formats() {
        assert_eq!(human_bytes(0), "0 B");
        assert_eq!(human_bytes(512), "512 B");
        assert_eq!(human_bytes(2048), "2.0 KiB");
        assert_eq!(human_bytes(1_610_612_736), "1.5 GiB");
    }

    #[test]
    fn dir_size_sums_files() {
        let dir = std::env::temp_dir().join("unchoke-test-dirsize");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        std::fs::write(dir.join("a.bin"), vec![0u8; 100]).unwrap();
        std::fs::write(dir.join("sub/b.bin"), vec![0u8; 50]).unwrap();
        assert_eq!(dir_size(&dir), 150);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

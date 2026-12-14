//! WSL / Docker VHDX report. These virtual disks only ever grow;
//! Unchoke reports their size and explains reclaiming. Compaction
//! itself is deliberately not done in v0.1 (it needs admin rights
//! and stopping Docker/WSL — a separate level of risk).

use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize)]
pub struct VhdxFile {
    pub path: String,
    pub bytes: u64,
    pub owner: String,
}

/// Places WSL2 distros and Docker Desktop keep their VHDX files.
pub fn candidate_roots(home: &Path) -> Vec<(String, PathBuf)> {
    let local = home.join("AppData").join("Local");
    vec![
        ("Docker Desktop".into(), local.join("Docker")),
        ("WSL".into(), local.join("Packages")),
        ("WSL".into(), local.join("wsl")),
    ]
}

pub fn scan(home: &Path) -> Vec<VhdxFile> {
    let mut found = Vec::new();
    for (owner, root) in candidate_roots(home) {
        collect_vhdx(&root, &owner, 0, &mut found);
    }
    found.sort_by_key(|a| std::cmp::Reverse(a.bytes));
    found
}

fn collect_vhdx(dir: &Path, owner: &str, depth: usize, out: &mut Vec<VhdxFile>) {
    if depth > 4 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_symlink() {
            continue;
        }
        if file_type.is_dir() {
            // Packages contains every Store app; only descend into
            // folders that look like Linux distros to stay fast.
            let name = entry.file_name().to_string_lossy().to_lowercase();
            let looks_like_distro = depth > 0
                || name.contains("ubuntu")
                || name.contains("debian")
                || name.contains("linux")
                || name.contains("docker")
                || name.contains("wsl");
            if looks_like_distro {
                collect_vhdx(&path, owner, depth + 1, out);
            }
        } else if path
            .extension()
            .map(|e| e.eq_ignore_ascii_case("vhdx"))
            .unwrap_or(false)
        {
            if let Ok(meta) = entry.metadata() {
                out.push(VhdxFile {
                    path: path.to_string_lossy().to_string(),
                    bytes: meta.len(),
                    owner: owner.to_string(),
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_vhdx_under_docker() {
        let home = std::env::temp_dir().join("unchoke-test-vhdx");
        let _ = std::fs::remove_dir_all(&home);
        let docker = home.join("AppData/Local/Docker/wsl/data");
        std::fs::create_dir_all(&docker).unwrap();
        std::fs::write(docker.join("ext4.vhdx"), vec![0u8; 2048]).unwrap();
        let found = scan(&home);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].bytes, 2048);
        assert_eq!(found[0].owner, "Docker Desktop");
        let _ = std::fs::remove_dir_all(&home);
    }
}

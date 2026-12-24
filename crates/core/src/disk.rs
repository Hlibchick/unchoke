//! Disk & projects scanner: known rebuildable artifact folders and
//! package-manager caches. Read-only; reports size and how to rebuild.

use crate::{dir_size, Finding, Risk};
use serde::Serialize;
use std::path::{Path, PathBuf};

/// Directory names that are always rebuildable build output / dependencies.
pub const ARTIFACT_DIRS: &[(&str, &str)] = &[
    ("node_modules", "npm install"),
    ("target", "cargo build"),
    (".venv", "python -m venv .venv"),
    ("venv", "python -m venv venv"),
    (".next", "next build"),
    (".nuxt", "nuxt build"),
    ("dist", "your build command"),
    ("build", "your build command"),
    ("__pycache__", "python (regenerated on import)"),
    (".gradle", "gradle build"),
    (".turbo", "turbo build"),
    (".parcel-cache", "parcel build"),
];

#[derive(Debug, Clone, Serialize)]
pub struct Artifact {
    pub path: String,
    pub kind: String,
    pub bytes: u64,
    pub rebuild_with: String,
}

/// Scan `roots` recursively (bounded depth) for artifact directories.
/// Does not descend into a found artifact, and never follows symlinks.
pub fn scan_artifacts(roots: &[PathBuf], max_depth: usize) -> Vec<Artifact> {
    let mut found = Vec::new();
    for root in roots {
        let mut stack: Vec<(PathBuf, usize)> = vec![(root.clone(), 0)];
        while let Some((dir, depth)) = stack.pop() {
            let Ok(entries) = std::fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let Ok(file_type) = entry.file_type() else {
                    continue;
                };
                if !file_type.is_dir() || file_type.is_symlink() {
                    continue;
                }
                let name = entry.file_name().to_string_lossy().to_string();
                if let Some((_, rebuild)) = ARTIFACT_DIRS.iter().find(|(n, _)| *n == name) {
                    if !is_safe_artifact(&entry.path(), &name) {
                        continue;
                    }
                    let path = entry.path();
                    found.push(Artifact {
                        bytes: dir_size(&path),
                        path: path.to_string_lossy().to_string(),
                        kind: name,
                        rebuild_with: rebuild.to_string(),
                    });
                    // Do not descend into artifacts: nested node_modules
                    // are part of the parent, not separate findings.
                } else if depth < max_depth
                    && !name.starts_with('.')
                    && !name.starts_with('$')
                    && name != "System Volume Information"
                {
                    stack.push((entry.path(), depth + 1));
                }
            }
        }
    }
    found.sort_by_key(|a| std::cmp::Reverse(a.bytes));
    found
}

/// Safety guards: some look-alike folders are NOT rebuildable junk.
/// - Global npm packages (`AppData\\Roaming\\npm\\node_modules`) hold
///   installed CLI tools; deleting them breaks commands.
/// - `build`/`dist` directly in the home root are ambiguous (packager
///   output, downloads); only flag them inside a project folder.
/// - `__pycache__` inside a virtualenv (pyvenv.cfg nearby) is noise.
fn is_safe_artifact(path: &Path, name: &str) -> bool {
    let lower = path.to_string_lossy().to_lowercase().replace('/', "\\");
    if name == "node_modules" && lower.contains(r"appdata\roaming\npm\node_modules") {
        return false;
    }
    // Inside an installed application bundle (VS Code/Electron
    // resources\\app, Program Files trees): deleting breaks the app.
    if lower.contains(r"\resources\app\")
        || lower.contains(r"\program files\")
        || lower.contains(r"\program files (x86)\")
        || lower.contains(r"\$recycle.bin\")
    {
        return false;
    }
    if name == "build" || name == "dist" {
        // e.g. C:\\Users\\name\\dist - too ambiguous to call rebuildable.
        if depth_of(path) <= 4 {
            return false;
        }
        // Only flag when the parent looks like a project root; installed
        // apps also ship dist folders (e.g. D:\\bizagi\\...\\dist).
        let manifests = [
            "package.json",
            "Cargo.toml",
            "pyproject.toml",
            "go.mod",
            "pom.xml",
            "build.gradle",
        ];
        let has_manifest = path
            .parent()
            .map(|parent| {
                !parent.as_os_str().is_empty() && manifests.iter().any(|m| parent.join(m).exists())
            })
            .unwrap_or(false);
        if !has_manifest {
            return false;
        }
    }
    if name == "target" {
        // Cargo and Maven output; any other "target" may be user data.
        let is_project = path
            .parent()
            .is_some_and(|p| p.join("Cargo.toml").exists() || p.join("pom.xml").exists());
        if !is_project {
            return false;
        }
    }
    if name == "__pycache__" {
        let mut anc = path.parent();
        for _ in 0..3 {
            match anc {
                Some(p) if p.join("pyvenv.cfg").exists() => return false,
                Some(p) => anc = p.parent(),
                None => break,
            }
        }
    }
    true
}

fn depth_of(path: &Path) -> usize {
    // Count separators so Windows paths behave the same in tests anywhere.
    path.to_string_lossy()
        .split(['\\', '/'])
        .filter(|seg| !seg.is_empty())
        .count()
}

/// Known package-manager cache locations, relative to the user profile.
pub fn known_caches(home: &Path) -> Vec<(String, PathBuf)> {
    let local = home.join("AppData").join("Local");
    let roaming = home.join("AppData").join("Roaming");
    vec![
        ("npm cache".into(), local.join("npm-cache")),
        ("Yarn cache".into(), local.join("Yarn").join("Cache")),
        ("pnpm store".into(), local.join("pnpm").join("store")),
        (
            "Cargo registry".into(),
            home.join(".cargo").join("registry"),
        ),
        ("pip cache".into(), local.join("pip").join("Cache")),
        ("Gradle caches".into(), home.join(".gradle").join("caches")),
        (
            "NuGet packages".into(),
            home.join(".nuget").join("packages"),
        ),
        (
            "Go module cache".into(),
            home.join("go").join("pkg").join("mod"),
        ),
        ("uv cache".into(), local.join("uv").join("cache")),
        ("VS Code cache".into(), roaming.join("Code").join("Cache")),
    ]
}

pub fn scan_caches(home: &Path) -> Vec<Artifact> {
    let mut found: Vec<Artifact> = known_caches(home)
        .into_iter()
        .filter(|(_, p)| p.is_dir())
        .map(|(kind, path)| Artifact {
            bytes: dir_size(&path),
            path: path.to_string_lossy().to_string(),
            kind,
            rebuild_with: "re-downloaded on demand".to_string(),
        })
        .filter(|a| a.bytes > 0)
        .collect();
    found.sort_by_key(|a| std::cmp::Reverse(a.bytes));
    found
}

pub fn findings(artifacts: &[Artifact]) -> Vec<Finding> {
    artifacts
        .iter()
        .map(|a| Finding {
            scanner: "disk",
            title: format!("{} — {}", a.kind, crate::human_bytes(a.bytes)),
            detail: format!("{} (rebuild: {})", a.path, a.rebuild_with),
            reclaimable_bytes: a.bytes,
            risk: Risk::Low,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_artifacts_without_descending() {
        let dir = std::env::temp_dir().join("unchoke-test-artifacts");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("proj/node_modules/pkg/node_modules")).unwrap();
        std::fs::write(dir.join("proj/node_modules/a.js"), vec![0u8; 10]).unwrap();
        std::fs::create_dir_all(dir.join("proj/src")).unwrap();
        std::fs::write(dir.join("proj/src/main.rs"), b"fn main(){}").unwrap();

        let found = scan_artifacts(std::slice::from_ref(&dir), 4);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].kind, "node_modules");
        assert_eq!(found[0].bytes, 10);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn global_npm_and_home_dist_are_not_artifacts() {
        assert!(!is_safe_artifact(
            Path::new(r"C:\Users\x\AppData\Roaming\npm\node_modules"),
            "node_modules"
        ));
        assert!(!is_safe_artifact(Path::new(r"C:\Users\x\dist"), "dist"));
        assert!(!is_safe_artifact(
            Path::new(r"D:\bizagi\Web\js\bizagi\dist"),
            "dist"
        ));
        assert!(!is_safe_artifact(
            Path::new(r"D:\Microsoft VS Code\5333c1dd67\resources\app\node_modules"),
            "node_modules"
        ));
        assert!(!is_safe_artifact(
            Path::new(r"D:\$RECYCLE.BIN\S-1-5-21\$R2D7UCE\node_modules"),
            "node_modules"
        ));
    }

    #[test]
    fn target_needs_a_project_manifest() {
        let dir = std::env::temp_dir().join("unchoke-test-target");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("photos/target")).unwrap();
        std::fs::create_dir_all(dir.join("proj/target")).unwrap();
        std::fs::write(dir.join("proj/Cargo.toml"), b"[package]").unwrap();
        let found = scan_artifacts(std::slice::from_ref(&dir), 4);
        assert_eq!(found.len(), 1);
        assert!(found[0].path.contains("proj"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn source_files_are_never_artifacts() {
        let dir = std::env::temp_dir().join("unchoke-test-src");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("documents/photos")).unwrap();
        std::fs::write(dir.join("documents/photos/cat.jpg"), vec![0u8; 99]).unwrap();
        assert!(scan_artifacts(std::slice::from_ref(&dir), 4).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

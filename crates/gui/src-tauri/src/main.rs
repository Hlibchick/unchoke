#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use unchoke_core::{autostart, defender, disk, path_check, ports, vhdx};

fn home() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Full health report for the window. Same core scanners as the CLI —
/// GUI/CLI parity is architectural, not a promise.
/// `async` keeps the scan off the main thread so the window stays responsive.
#[tauri::command(async)]
fn doctor() -> serde_json::Value {
    let home = home();
    let artifacts = disk::scan_artifacts(std::slice::from_ref(&home), 3);
    let caches = disk::scan_caches(&home);
    let reclaimable: u64 = artifacts.iter().map(|a| a.bytes).sum::<u64>()
        + caches.iter().map(|a| a.bytes).sum::<u64>();
    serde_json::json!({
        "reclaimable_bytes": reclaimable,
        "artifacts": artifacts,
        "caches": caches,
        "vhdx": vhdx::scan(&home),
        "listeners": ports::scan(),
        "path": path_check::scan(),
        "autostart": autostart::scan(&home),
        "defender": defender::scan(),
    })
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![doctor])
        .run(tauri::generate_context!())
        .expect("error while running Unchoke");
}

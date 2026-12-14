//! Unchoke CLI: thin shell over unchoke-core. Every command is
//! read-only in v0.1 — scans report, nothing is changed.

use std::path::PathBuf;
use std::process::ExitCode;
use unchoke_core::{autostart, defender, disk, human_bytes, path_check, ports, vhdx};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let json = args.iter().any(|a| a == "--json");
    let positional: Vec<&String> = args.iter().filter(|a| !a.starts_with("--")).collect();
    let command = positional.first().map(|s| s.as_str()).unwrap_or("doctor");

    match command {
        "doctor" => doctor(json),
        "scan" => {
            let roots: Vec<PathBuf> = positional[1..].iter().map(PathBuf::from).collect();
            scan_disk(roots, json)
        }
        "ports" => scan_ports(json),
        "path" => scan_path(json),
        "vhdx" => scan_vhdx(json),
        "autostart" => scan_autostart(json),
        "defender" => scan_defender(json),
        "--version" | "version" => {
            println!("unchoke {VERSION}");
            ExitCode::SUCCESS
        }
        "help" | "--help" | "-h" => {
            print_help();
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("unchoke: unknown command '{other}'\n");
            print_help();
            ExitCode::from(2)
        }
    }
}

fn print_help() {
    println!(
        "unchoke {VERSION} — unchoke your Windows dev machine\n\n\
         USAGE:\n    unchoke <command> [--json]\n\n\
         COMMANDS:\n    \
         doctor      Full health report (all scanners)\n    \
         scan [dir…] Rebuildable artifacts & caches (default: home)\n    \
         ports       Who is listening, dev ports highlighted\n    \
         path        Broken, duplicated and shadowed PATH entries\n    \
         vhdx        WSL / Docker virtual disk sizes\n    \
         autostart   What launches with Windows\n    \
         defender    Defender & Dev Drive status\n    \
         version     Print version\n\n\
         Every command is read-only: Unchoke reports, it does not delete,\n\
         kill or reconfigure anything. No account, no telemetry, offline."
    );
}

fn home() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn print_json<T: serde::Serialize>(value: &T) {
    println!(
        "{}",
        serde_json::to_string_pretty(value).unwrap_or_else(|_| "null".into())
    );
}

fn doctor(json: bool) -> ExitCode {
    let home = home();
    let artifacts = disk::scan_artifacts(std::slice::from_ref(&home), 3);
    let caches = disk::scan_caches(&home);
    let vhdx_files = vhdx::scan(&home);
    let listeners = ports::scan();
    let path_report = path_check::scan();
    let autostart_entries = autostart::scan(&home);
    let defender_report = defender::scan();

    let reclaimable: u64 = artifacts.iter().map(|a| a.bytes).sum::<u64>()
        + caches.iter().map(|a| a.bytes).sum::<u64>();
    let dev_listeners = listeners.iter().filter(|l| l.is_dev_port).count();

    if json {
        print_json(&serde_json::json!({
            "version": VERSION,
            "reclaimable_bytes": reclaimable,
            "artifacts": artifacts,
            "caches": caches,
            "vhdx": vhdx_files,
            "listeners": listeners,
            "path": path_report,
            "autostart": autostart_entries,
            "defender": defender_report,
        }));
        return ExitCode::SUCCESS;
    }

    println!("Unchoke — dev machine health report\n");
    println!(
        "  Reclaimable (artifacts + caches)  {}",
        human_bytes(reclaimable)
    );
    println!("  Artifact folders found            {}", artifacts.len());
    println!("  Package caches found              {}", caches.len());
    for v in &vhdx_files {
        println!(
            "  {:<22} {}",
            format!("{} VHDX", v.owner),
            human_bytes(v.bytes)
        );
    }
    println!(
        "  Listening ports                   {} ({dev_listeners} dev ports)",
        listeners.len()
    );
    println!(
        "  PATH problems                     {} missing, {} duplicates, {} shadowed tools",
        path_report.missing.len(),
        path_report.duplicates.len(),
        path_report.shadowed.len()
    );
    println!(
        "  Autostart entries                 {}",
        autostart_entries.len()
    );
    if defender_report.available {
        println!(
            "  Defender real-time protection     {}",
            if defender_report.real_time_protection == Some(true) {
                "on"
            } else {
                "off"
            }
        );
        println!(
            "  Defender exclusion paths          {}",
            defender_report.exclusion_paths.len()
        );
    }
    println!("\nNothing was changed. Run `unchoke scan`, `unchoke ports` or");
    println!("`unchoke path` for details, add --json for scripts.");
    ExitCode::SUCCESS
}

fn scan_disk(roots: Vec<PathBuf>, json: bool) -> ExitCode {
    let home = home();
    let roots = if roots.is_empty() {
        vec![home.clone()]
    } else {
        roots
    };
    let artifacts = disk::scan_artifacts(&roots, 4);
    let caches = disk::scan_caches(&home);
    if json {
        print_json(&serde_json::json!({ "artifacts": artifacts, "caches": caches }));
        return ExitCode::SUCCESS;
    }
    let total: u64 = artifacts.iter().map(|a| a.bytes).sum::<u64>()
        + caches.iter().map(|a| a.bytes).sum::<u64>();
    println!(
        "Rebuildable artifacts & caches — {} total\n",
        human_bytes(total)
    );
    for a in artifacts.iter().chain(caches.iter()) {
        println!("  {:>10}  {:<18} {}", human_bytes(a.bytes), a.kind, a.path);
    }
    if artifacts.is_empty() && caches.is_empty() {
        println!("  Nothing found. This machine is already breathing.");
    }
    println!("\nReport only — nothing was deleted.");
    ExitCode::SUCCESS
}

fn scan_ports(json: bool) -> ExitCode {
    let listeners = ports::scan();
    if json {
        print_json(&listeners);
        return ExitCode::SUCCESS;
    }
    println!("Listening ports\n");
    for l in &listeners {
        let marker = if l.is_dev_port { "dev" } else { "   " };
        println!(
            "  [{marker}] {:<6} {:<24} pid {:<7} {}",
            l.port, l.process, l.pid, l.address
        );
    }
    if listeners.is_empty() {
        println!("  No listeners found (port scanning runs on Windows).");
    }
    ExitCode::SUCCESS
}

fn scan_path(json: bool) -> ExitCode {
    let report = path_check::scan();
    if json {
        print_json(&report);
        return ExitCode::SUCCESS;
    }
    println!("PATH — {} entries\n", report.entries.len());
    for entry in &report.missing {
        println!("  missing    {entry}");
    }
    for entry in &report.duplicates {
        println!("  duplicate  {entry}");
    }
    for s in &report.shadowed {
        println!(
            "  shadowed   {} resolves to {}, hiding {}",
            s.tool,
            s.winner,
            s.shadowed_by.join(", ")
        );
    }
    if report.missing.is_empty() && report.duplicates.is_empty() && report.shadowed.is_empty() {
        println!("  Clean. No broken, duplicated or shadowed entries.");
    }
    ExitCode::SUCCESS
}

fn scan_vhdx(json: bool) -> ExitCode {
    let files = vhdx::scan(&home());
    if json {
        print_json(&files);
        return ExitCode::SUCCESS;
    }
    println!("WSL / Docker virtual disks\n");
    for v in &files {
        println!("  {:>10}  {:<16} {}", human_bytes(v.bytes), v.owner, v.path);
    }
    if files.is_empty() {
        println!("  No VHDX files found.");
    } else {
        println!("\nVHDX files only grow. Reclaiming space needs compaction");
        println!("(stopping WSL/Docker + diskpart); Unchoke reports in v0.1.");
    }
    ExitCode::SUCCESS
}

fn scan_autostart(json: bool) -> ExitCode {
    let entries = autostart::scan(&home());
    if json {
        print_json(&entries);
        return ExitCode::SUCCESS;
    }
    println!("Autostart — {} entries\n", entries.len());
    for e in &entries {
        println!("  {:<28} [{}]", e.name, e.source);
        println!("  {:<28} {}", "", e.command);
    }
    ExitCode::SUCCESS
}

fn scan_defender(json: bool) -> ExitCode {
    let report = defender::scan();
    if json {
        print_json(&report);
        return ExitCode::SUCCESS;
    }
    if !report.available {
        println!("Defender status unavailable on this machine.");
        return ExitCode::SUCCESS;
    }
    println!(
        "Defender real-time protection: {}",
        if report.real_time_protection == Some(true) {
            "on"
        } else {
            "off"
        }
    );
    println!("Exclusion paths: {}", report.exclusion_paths.len());
    for p in &report.exclusion_paths {
        println!("  {p}");
    }
    if report.dev_drives.is_empty() {
        println!("Dev Drive: none detected");
    } else {
        println!("Dev Drive: {}", report.dev_drives.join(", "));
    }
    println!("\n{}", report.note);
    ExitCode::SUCCESS
}

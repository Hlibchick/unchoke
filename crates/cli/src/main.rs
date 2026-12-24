//! Unchoke CLI: thin shell over unchoke-core. Every command is
//! read-only in v0.1 — scans report, nothing is changed.

use std::path::PathBuf;
use std::process::ExitCode;
use unchoke_core::{autostart, defender, disk, human_bytes, path_check, ports, vhdx};

const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Version of the `doctor --json` output shape. Bump only on a
/// breaking change; additive fields keep the same schema version.
const DOCTOR_JSON_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, PartialEq, Eq)]
enum Command {
    Doctor,
    Scan,
    Ports,
    Path,
    Vhdx,
    Autostart,
    Defender,
    Version,
    Help,
}

#[derive(Debug, PartialEq, Eq)]
struct Parsed {
    command: Command,
    json: bool,
    roots: Vec<PathBuf>,
}

/// Parse CLI arguments. `--help`/`-h` and `--version`/`-V` are commands
/// of their own wherever they appear (before `--`), unknown flags are an
/// error instead of being silently ignored, and only `scan` takes
/// positional arguments. Everything after `--` is a scan root, even if
/// it starts with a dash.
fn parse_args(args: &[String]) -> Result<Parsed, String> {
    let mut json = false;
    let mut command: Option<Command> = None;
    let mut roots: Vec<PathBuf> = Vec::new();
    let mut only_roots = false;

    for arg in args {
        if only_roots {
            roots.push(PathBuf::from(arg));
            continue;
        }
        match arg.as_str() {
            "--" => only_roots = true,
            "--json" => json = true,
            "--help" | "-h" => command = Some(Command::Help),
            "--version" | "-V" => command = Some(Command::Version),
            "help" if command.is_none() => command = Some(Command::Help),
            "version" if command.is_none() => command = Some(Command::Version),
            flag if flag.starts_with('-') && flag.len() > 1 => {
                return Err(format!("unknown flag '{flag}'"));
            }
            name if command.is_none() => {
                command = Some(match name {
                    "doctor" => Command::Doctor,
                    "scan" => Command::Scan,
                    "ports" => Command::Ports,
                    "path" => Command::Path,
                    "vhdx" => Command::Vhdx,
                    "autostart" => Command::Autostart,
                    "defender" => Command::Defender,
                    other => return Err(format!("unknown command '{other}'")),
                });
            }
            root => roots.push(PathBuf::from(root)),
        }
    }

    let command = command.unwrap_or(Command::Doctor);
    if !matches!(command, Command::Scan | Command::Help | Command::Version) && !roots.is_empty() {
        return Err(format!(
            "unexpected argument '{}' (only `scan` takes directories)",
            roots[0].display()
        ));
    }
    Ok(Parsed {
        command,
        json,
        roots,
    })
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let parsed = match parse_args(&args) {
        Ok(parsed) => parsed,
        Err(message) => {
            eprintln!("unchoke: {message}\n");
            print_help();
            return ExitCode::from(2);
        }
    };

    match parsed.command {
        Command::Doctor => doctor(parsed.json),
        Command::Scan => scan_disk(parsed.roots, parsed.json),
        Command::Ports => scan_ports(parsed.json),
        Command::Path => scan_path(parsed.json),
        Command::Vhdx => scan_vhdx(parsed.json),
        Command::Autostart => scan_autostart(parsed.json),
        Command::Defender => scan_defender(parsed.json),
        Command::Version => {
            println!("unchoke {VERSION}");
            ExitCode::SUCCESS
        }
        Command::Help => {
            print_help();
            ExitCode::SUCCESS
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
         version     Print version (also -V / --version)\n\n\
         OPTIONS:\n    \
         --json      Machine-readable output\n    \
         -h, --help  Print this help\n\n\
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
            "schema_version": DOCTOR_JSON_SCHEMA_VERSION,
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
            exclusion_count(&defender_report)
        );
    }
    println!("\nNothing was changed. Run `unchoke scan`, `unchoke ports` or");
    println!("`unchoke path` for details, add --json for scripts.");
    ExitCode::SUCCESS
}

fn scan_disk(roots: Vec<PathBuf>, json: bool) -> ExitCode {
    let home = home();
    let default_scan = roots.is_empty();
    let roots = if default_scan {
        vec![home.clone()]
    } else {
        roots
    };
    for root in &roots {
        if !root.is_dir() {
            eprintln!(
                "unchoke: scan path does not exist or is not a directory: {}",
                root.display()
            );
            return ExitCode::from(2);
        }
    }
    let artifacts = disk::scan_artifacts(&roots, 4);
    // Global caches belong to the default (home) scan only; scanning a
    // specific folder must not silently add machine-wide caches.
    let caches = if default_scan {
        disk::scan_caches(&home)
    } else {
        Vec::new()
    };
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
            s.shadowed_paths.join(", ")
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

fn exclusion_count(report: &defender::DefenderReport) -> String {
    if report.exclusions_need_admin {
        "unknown (needs administrator)".into()
    } else {
        report.exclusion_paths.len().to_string()
    }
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
    println!("Exclusion paths: {}", exclusion_count(&report));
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

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Parsed, String> {
        parse_args(&args.iter().map(|a| a.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn no_args_is_doctor() {
        assert_eq!(parse(&[]).unwrap().command, Command::Doctor);
        let json = parse(&["--json"]).unwrap();
        assert_eq!(json.command, Command::Doctor);
        assert!(json.json);
    }

    #[test]
    fn help_and_version_flags_do_not_run_a_scan() {
        for flag in ["--help", "-h", "help"] {
            assert_eq!(parse(&[flag]).unwrap().command, Command::Help, "{flag}");
        }
        for flag in ["--version", "-V", "version"] {
            assert_eq!(parse(&[flag]).unwrap().command, Command::Version, "{flag}");
        }
        assert_eq!(parse(&["scan", "--help"]).unwrap().command, Command::Help);
    }

    #[test]
    fn unknown_flags_and_commands_are_errors() {
        assert!(parse(&["doctor", "--bogus"]).is_err());
        assert!(parse(&["--bogus"]).is_err());
        assert!(parse(&["frobnicate"]).is_err());
        assert!(parse(&["ports", "extra"]).is_err());
    }

    #[test]
    fn scan_takes_roots_and_json_in_any_order() {
        let parsed = parse(&["scan", "--json", "D:\\projects", "D:\\work"]).unwrap();
        assert_eq!(parsed.command, Command::Scan);
        assert!(parsed.json);
        assert_eq!(
            parsed.roots,
            vec![PathBuf::from("D:\\projects"), PathBuf::from("D:\\work")]
        );
        // After `--`, even a dash-prefixed name is a directory.
        let parsed = parse(&["scan", "--", "-weird-dir"]).unwrap();
        assert_eq!(parsed.roots, vec![PathBuf::from("-weird-dir")]);
    }
}

<div align="center">

# Unchoke

**Unchoke your Windows dev machine.**

A safe, read-only health report for the machine you build on —
disk artifacts and caches, WSL/Docker disks, ghost ports, a broken
PATH, autostart, Defender. From your terminal today; a fast
native window is in the repo and ships in a later release.

[![CI](https://github.com/Hlibchick/unchoke/actions/workflows/ci.yml/badge.svg)](https://github.com/Hlibchick/unchoke/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.75%2B-orange.svg)](https://www.rust-lang.org)

</div>

---

Your laptop is not slow. It is buried: gigabytes of `node_modules`
from projects you forgot, a Docker VHDX that only ever grows, a ghost
process squatting on port 3000, a PATH with three Pythons where the
wrong one wins, and Defender scanning every file your build touches.

Unchoke finds all of it and explains it in plain language.

## Why another cleaner?

Disk cleaners delete caches. Unchoke is a dev-machine doctor:

- **The whole machine.** Disk and project artifacts, WSL/Docker VHDX,
  ghost ports and processes, broken PATH and toolchains, autostart,
  Defender/Dev Drive — one health report, not six tools.
- **Safe by design.** Every scan is read-only. Nothing is deleted,
  killed or reconfigured. Personal files are never touched; if
  Unchoke does not recognize something, it reports it and leaves it
  alone. Junctions and symlinks are never followed.
- **GUI + CLI parity (planned).** The CLI ships today with
  `--json` and real exit codes. The Tauri window in the repo calls
  the same core crate, so parity is architectural, not duplicated.
- **Truly offline.** No account, no telemetry, no network calls in
  the core. Rust plus the system WebView2 — no Electron.

## Scanners

| Scanner | What it reports |
|---|---|
| Disk & projects | `node_modules`, `target`, `.venv`, build output and package-manager caches, with sizes and rebuild commands |
| WSL / Docker VHDX | Virtual disk sizes and why they never shrink on their own |
| Ports & ghosts | Who is listening, dev ports (3000, 5173, 8080…) highlighted |
| PATH & toolchains | Missing entries, duplicates, shadowed tools |
| Autostart | Run-key entries and Startup-folder items |
| Defender / Dev Drive | Real-time protection, exclusion paths, Dev Drive presence |

## Install

Download the latest Windows binary from
[Releases](https://github.com/Hlibchick/unchoke/releases) — no Rust
or compiler needed:

1. Download `unchoke-v0.1.1-windows-x64.zip` (CLI) and unzip it anywhere.
2. Run `.\unchoke.exe doctor` from that folder.

### Build from source (developers)

Building needs more than Rust. On Windows the MSVC target links with
`link.exe`, which ships with the Visual Studio Build Tools — VS Code
alone is not enough, and without the linker the build fails with
`error: linker 'link.exe' not found`.

Prerequisites:

- [Rust](https://rustup.rs/) (stable, MSVC toolchain)
- Visual Studio Build Tools 2022 with the **Desktop development with
  C++** workload (MSVC compiler + Windows SDK). Install it with winget:

  ```powershell
  winget install Microsoft.VisualStudio.2022.BuildTools --override "--passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
  ```

Then:

```powershell
git clone https://github.com/Hlibchick/unchoke.git
cd unchoke
cargo build --release
.\target\release\unchoke.exe doctor
```

PowerShell notes: run the exe with the `.\` prefix (PowerShell does
not run programs from the current folder by bare name), and if
Windows SmartScreen warns about the unsigned binary, choose
**More info -> Run anyway**. No admin rights are needed.

The GUI shell is a separate Tauri crate; build it explicitly:

```powershell
cargo build --release --manifest-path crates/gui/src-tauri/Cargo.toml
```

Requires Windows 10/11 x64 for the full report. The core crate and
its tests run anywhere.

## Usage

```powershell
unchoke doctor            # full health report
unchoke scan D:\projects  # artifacts & caches under a folder
unchoke ports             # who is listening
unchoke path --json       # PATH problems, machine-readable
unchoke vhdx              # WSL / Docker disk sizes
unchoke autostart
unchoke defender
```

Every command is read-only. `--json` is available on all of them.

`unchoke doctor --json` is the stable scripting interface. Its
top-level keys are `version` (the Unchoke release), `schema_version`
(currently `1`), `reclaimable_bytes`, and one section per scanner:
`artifacts`, `caches`, `vhdx`, `listeners`, `path`, `autostart` and
`defender`. Within a schema version, fields are only added, never
renamed or removed, so scripts can rely on the keys above; check
`schema_version` before assuming a newer shape.

## Safety rules

These are not settings. They are the product:

1. Read-only first — scans never change anything.
2. Personal files are never candidates: documents, photos, source
   code, git repositories, `.env` files and keys are out of scope.
3. Unknown means untouched — unrecognized configurations are
   reported, never guessed at.
4. No admin rights by default, no telemetry, no network in the core.
5. Honest numbers — reclaimable space is measured on disk, never
   promised speedup that was not measured.

Future fix actions will follow the same contract: explicit
confirmation, Recycle Bin instead of permanent deletion, backups and
one-click undo for PATH and autostart changes, and a journal of
everything done.

## Roadmap

- **v0.1** — six read-only scanners, CLI release; Tauri window in repo, ships later
- **v0.2** — confirmed fixes: Recycle-Bin cleanup with journal,
  PATH repair with backup/undo, autostart toggles
- **Later** — scheduled cleanup reports, one-click WSL/Docker
  compaction with backup, team presets (Pro)

## Contributing

Issues and pull requests are welcome. Start with
[CONTRIBUTING.md](CONTRIBUTING.md). Scanner reports that look wrong
are especially valuable — use the "Scanner got it wrong" template.

## License

MIT — free for personal and commercial use. The core stays free and
open source; a Pro edition with scheduled cleanup and one-click
WSL/Docker compaction is planned.

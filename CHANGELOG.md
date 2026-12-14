# Changelog

All notable changes to Unchoke are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com),
and versions follow [Semantic Versioning](https://semver.org).

## [0.1.0] - 2026-12-14

### Added

- Six read-only scanners: disk artifacts & package caches, WSL/Docker
  VHDX, listening ports with dev-port highlighting, PATH problems
  (missing, duplicated, shadowed), autostart entries, and
  Defender/Dev Drive status.
- CLI with GUI parity: `doctor`, `scan`, `ports`, `path`, `vhdx`,
  `autostart`, `defender`, all with `--json` output.
- Tauri 2 desktop window over the same core crate.
- Safety contract: read-only scans, personal files never touched,
  junctions/symlinks never followed, no telemetry, fully offline.

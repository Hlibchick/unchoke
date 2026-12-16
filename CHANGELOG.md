# Changelog

All notable changes to Unchoke are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/),
and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added
- Issue templates (bug report, scanner got it wrong, feature request)
  and a pull request template.
- This changelog.

### Fixed
- CLI argument parsing: `--help`/`-h` and `--version`/`-V` now print
  help/version instead of running a full `doctor` scan, unknown flags
  and stray arguments are errors (exit 2) instead of being silently
  ignored, and `scan -- <dir>` accepts directories starting with a dash.

### Changed
- README install section now leads with the ready-made release zip
  and warns that building from source needs the Visual Studio Build
  Tools linker (`link.exe`); CONTRIBUTING says the same.

## [0.1.0] - 2026-12-15

### Added
- Six read-only scanners: disk artifacts and caches, WSL/Docker
  VHDX, listening ports and ghost processes, PATH and toolchains,
  autostart, Defender / Dev Drive.
- CLI with `doctor`, `scan`, `ports`, `path`, `vhdx`, `autostart`
  and `defender` commands, `--json` output and real exit codes.
- Tauri window scaffold sharing the same core crate as the CLI.
- CI and release workflows; Windows x64 zip with SHA-256 checksum.

[Unreleased]: https://github.com/Hlibchick/unchoke/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/Hlibchick/unchoke/releases/tag/v0.1.0

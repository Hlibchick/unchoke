# Changelog

All notable changes to Unchoke are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/),
and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.1.1] - 2026-12-24

### Added
- `doctor --json` now carries `schema_version: 1`, and the README
  documents the stable top-level keys for scripts (additive changes
  only within a schema version).
- Issue templates (bug report, scanner got it wrong, feature request)
  and a pull request template.
- This changelog.

### Fixed
- `target` folders are only reported next to a `Cargo.toml` or
  `pom.xml`; any other folder with that name is left alone.
- Without admin rights, Windows' "must be an administrator" message
  was counted as a Defender exclusion. It is now reported as unknown
  (`exclusions_need_admin` in `--json`).
- GUI: scanning no longer blocks the window, scan errors are shown,
  Defender has its own section, and sizes are labelled KiB/MiB/GiB.
- QA pass on a real machine: `scan <nonexistent>` is now an error
  (exit 2); `scan <dir>` no longer adds global caches; zero-byte
  caches are hidden; global npm packages and `build`/`dist` in the
  home root are no longer flagged as rebuildable; `__pycache__`
  inside virtualenvs is skipped; PATH self-shadowing from trailing
  slashes/duplicates fixed, `shadowed_by` renamed to
  `shadowed_paths`; sizes labelled GiB/MiB honestly; ports include
  IPv6 listeners; autostart also reads WOW6432Node Run key and the
  all-users Startup folder.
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

[Unreleased]: https://github.com/Hlibchick/unchoke/compare/v0.1.1...HEAD
[0.1.1]: https://github.com/Hlibchick/unchoke/releases/tag/v0.1.1
[0.1.0]: https://github.com/Hlibchick/unchoke/releases/tag/v0.1.0

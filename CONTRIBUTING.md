# Contributing to Unchoke

Thanks for helping developers reclaim their machines.

## Ground rules

- **Safety first.** Scanners are read-only. Any future fix action must
  require explicit confirmation, be reversible (Recycle Bin, backup,
  undo), and be journaled. A pull request that deletes without
  confirmation will not be merged.
- **Never touch personal files.** Only known, rebuildable developer
  artifacts may ever be reported as reclaimable. Unknown means
  untouched.
- **No telemetry, no network in the core.** This is a brand promise,
  not a preference.
- **GUI/CLI parity.** Logic lives in `crates/core`. The window and
  the CLI are thin shells; neither may grow its own scanner logic.

## Development

On Windows, install Rust (stable, MSVC toolchain) plus Visual Studio
Build Tools 2022 with the **Desktop development with C++** workload
first — without its `link.exe` linker, `cargo build`/`cargo test`
fail with `error: linker 'link.exe' not found`. VS Code alone does
not provide the linker.

```powershell
cargo test --workspace          # core + CLI tests
cargo clippy --workspace -- -D warnings
cargo fmt --all
cargo run -p unchoke -- doctor  # try the CLI
```

The Tauri window builds separately:

```powershell
cargo build --manifest-path crates/gui/src-tauri/Cargo.toml
```

## Pull requests

- One change per PR, with tests for scanner logic (parsers are pure
  functions — keep them that way).
- Describe what a scanner reports on a real machine before/after.
- Windows-specific code goes behind `#[cfg(windows)]` with a graceful
  fallback elsewhere, so `cargo test` passes on any OS.

## Reporting scanner mistakes

If Unchoke reports something wrong — a folder that is not rebuildable,
a port owner misidentified, a PATH entry judged unfairly — open an
issue with the "Scanner got it wrong" template. Those reports are the
most valuable contribution there is.

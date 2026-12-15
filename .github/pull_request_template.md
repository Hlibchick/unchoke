## What does this change?

<!-- One change per PR. Link the issue if there is one. -->

## Scanner behaviour (if applicable)

<!-- What does the scanner report on a real machine before/after?
     Paste the relevant output. Remember: read-only, unknown means
     untouched, personal files are never candidates. -->

## Checklist

- [ ] Tests added or updated for scanner logic (parsers stay pure)
- [ ] `cargo test --workspace` passes
- [ ] `cargo clippy --workspace -- -D warnings` is clean
- [ ] `cargo fmt --all` applied
- [ ] Windows-specific code is behind `#[cfg(windows)]` with a
      graceful fallback elsewhere
- [ ] No telemetry, no network calls in the core

## What this changes

<!-- One change per PR. What and why. -->

## Safety checklist

- [ ] Scanners remain read-only, or the new action requires explicit
      confirmation and is reversible (Recycle Bin / backup / undo)
- [ ] Personal files can never be reported as reclaimable
- [ ] No network calls or telemetry added to the core
- [ ] Logic lives in `crates/core`; GUI and CLI stay thin shells
- [ ] Tests added or updated (`cargo test --workspace` passes)
- [ ] `cargo clippy --workspace -- -D warnings` is clean

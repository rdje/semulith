# Rust (rust-lang/rust) — issues semulith tracks

semulith builds with one pinned Rust release, and its commit gate runs `cargo doc`, `clippy` and the tests on every
commit. Defects in the toolchain that reach us are tracked here like our own until our own re-run at a pin proves
them fixed. That holds whoever reported them first. When an issue already exists upstream, we confirm it and link it
rather than file a duplicate.

## Issues

| ID | Title | Severity | State | Fix validated by us? |
| --- | --- | --- | --- | --- |
| [`RUST-001`](RUST-001-search-index-growth/REPORT.md) | rustdoc's search index grows on every re-documentation of an unchanged crate | `low` | `fixed-upstream` | not yet — fixed by rust-lang/rust#166420 for 1.102.0; our pin is 1.95.0 |

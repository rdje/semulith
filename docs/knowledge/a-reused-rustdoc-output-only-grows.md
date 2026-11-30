# Why did every rustdoc in the gate need about 7 GiB, even for a crate of a few files?

**Because the output they shared had been growing for weeks, and each of them read all of it.** rustdoc
1.95.0 merges every crate it documents into one search index in the output directory
(`target/doc/search.index/`). When a crate is documented again, the data it replaces stays in the index.
Every later rustdoc reads and merges the whole accumulation, so its time and memory follow the index's
history, not the crate's size. Nothing in the workspace changed: the gate re-documented the workspace
twice per commit, because `make book` passed different `RUSTDOCFLAGS` than API-DOCS and cargo rebuilds
docs when those flags change.

## What happened

From 2026-11-25 a peer project's RAM guard paused its landing beside semulith's commit chains, at 86%
host memory with one `rustdoc` at 5.25 GiB. Sampled `ps` RSS put every crate at 4.9 to 6.6 GiB, the
small std-only `xtask` included, with five running at once on a 24 GB host. That looked impossible, so
the first note guessed that RSS counted shared pages. It was the other way round. Measured with
`/usr/bin/time -l` (2026-11-30, `XTASK.23`), `xtask` documented into a copy of the real output (a
104 MB index in 746 files) took 16.6 s, 2,644 MiB max RSS and **7,158 MiB peak footprint**. Into an
empty output it took 0.85 s and 153 MiB, and the whole workspace took 5 s with no rustdoc above
190 MiB. Over four flag toggles the index grew 1,260 to 1,880 KiB.

## How to catch it, and what to do

- **On macOS, measure a process's memory as its peak footprint, not sampled RSS.** `/usr/bin/time -l`
  prints both. The footprint includes compressed pages, so RSS can *understate* it badly. For a
  process cargo starts, put a wrapper in `RUSTDOC` or `RUSTC`. Make it write each record in one
  append, because parallel processes share the report.
- **When a tiny input costs as much as a big one, suspect shared state, not the input.** Test it the
  same way the brief did: the same crate and flags into an empty output and into a copy of the real
  one.
- **Start each documentation from an empty output** (`cargo clean --doc`, then `cargo doc`). Bringing
  the flags into line only slows the leak, because every Rust change still adds to the index.
- **To test that an output was emptied, plant a file beside the index, not inside it.** rustdoc deletes
  unreferenced files in `search.index/` on every write, so a file planted there disappears even with no
  reset. What grows is data the index still references.

Upstream: rust-lang/rust#166236 (reported 2026-11-20), fixed by #166420 for 1.102.0; tracked here as `RUST-001`
(`docs/upstream/rust-lang/`) until our own re-run at a pin that carries the fix. Before filing a report, search: this
one would have been a duplicate.

Evidence: `docs/tasks/XTASK.md` `XTASK.23`; target/xtask/xt0105 (expA/expB/expC.report, expD.summary,
real-index-before.txt), target/xtask/xt0106 (red.summary, green2.summary, plant.txt).

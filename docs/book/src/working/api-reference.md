# The API reference

SEMULITH's Rust API is documented by rustdoc, from the code itself: the reference is never written by
hand beside the code, and nothing of it is committed. `make book` builds it into the book's output
next to these pages (`decision_rust-native-tooling.md`, tree `RUSTDOC`):

- [`semulith_core`](../api/semulith_core/index.html) — the engine: the canonical definition's generated
  tables, the architectural state, execution, the floating-point and environment layers.
- [`semulith_verify`](../api/semulith_verify/index.html) — evidence: fixtures, the comparison and replay
  paths, reduction, the bench.
- [`semulith_board`](../api/semulith_board/index.html) — the devices and the boards.
- [`semulith_cosim`](../api/semulith_cosim/index.html) — a design in an event-driven simulator, beside a model or in its place.
- [`semulith_dsp56300`](../api/semulith_dsp56300/index.html) — the DSP56300 slice.
- [`semulith_armv6m`](../api/semulith_armv6m/index.html) — the engine of Arm's smallest processors, the Cortex-M0 and M0+.
- [`semulith_armv7m`](../api/semulith_armv7m/index.html) — the engine of Arm's Cortex-M3 and M4, with the floating-point unit of the M4.
- [`semulith_avr`](../api/semulith_avr/index.html) — the engine of the AVR, the processor of eight bits in the Arduino UNO.
- [`semulith_asm`](../api/semulith_asm/index.html) — what the assemblers for Arm, for the AVR and for RISC-V share: labels, values and directives.
- [`semulith_board`](../api/semulith_board/index.html) — the devices, and the boards that hold them with a processor.
- [`semulith`](../api/semulith/index.html) — the command-line front end.

## What holds it

The `API-DOCS` doctrine builds the reference on every commit and refuses a broken intra-doc link, a
public doc linking a private item, or an unclosed HTML tag, naming file, line and lint. A defect is
fixed in the doc comment, or in the generator that writes it, never by allowing the lint; it fired on
20 such defects before it was registered. A build that fails for any other reason, such as a target
directory that cannot be created, is refused with cargo's own last lines instead of being reported as a
link defect it is not (`XTASK.24`). The book's own link check builds the reference fresh with
the books and verifies that every link from these pages into it lands on a real page; the reference's
internal links are rustdoc's, held by `API-DOCS`.

Both `API-DOCS` and `make book` build the reference from an empty output: `cargo clean --doc`, then
`cargo doc`. rustdoc merges every crate into one shared search index and keeps what a re-documentation
replaces, so an output reused commit after commit only grows. By 2026-11-30 this one had reached
104 MB, and documenting even the small `xtask` crate into it took 16.6 s and 7,158 MiB of memory,
against 0.85 s and 153 MiB into an empty output (`XTASK.23`). Rebuilt each time, the whole reference
takes about 5 s, its search index stays at 1.3 MB, and no rustdoc needs more than about 190 MiB:

```sh
cargo xtask check-rustdoc   # the gate's check: empty output, lints denied, the ratchet
make book                   # the book, with the reference built the same way into book/api/
```

## How complete it is

Measured with rustdoc's coverage report (2026-10-23; `semulith_core` re-measured after `RUSTDOC.4`, when
its generators began documenting the generated modules, `semulith_dsp56300` after `RUSTDOC.5` and
`semulith_verify` after `RUSTDOC.7`):

| Crate | Items documented | Coverage |
| --- | --- | --- |
| `semulith_core` | 614 | 100.0% |
| `semulith_verify` | 490 | 100.0% |
| `semulith_dsp56300` | 186 | 100.0% |

The undocumented public items are counted per crate on every commit and may only fall (`RUSTDOC.3`):
the record is `doctrine/undocumented_items.tsv`, and a rise is refused with the crate's items listed.
Runnable examples started with `RUSTDOC.6`: the crate root (decode a word, read its fields), the bit-field
helpers `bits` and `sext`, and RISC-V division — `div` truncating toward zero, `None` on a zero divisor,
overflow wrapping, and `rem` taking the dividend's sign. `cargo test` runs them, so an example that stops
being true fails the build. Since `RUSTDOC.7` every crate's row in the record is 0: no public item is
undocumented, and the ratchet refuses the first one that would be.

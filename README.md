# Semulith

**Semulith builds trustworthy, executable models of computer hardware in Rust: CPUs, DSPs, MCUs,
GPUs, NPUs, and the boards composed from them, up to complete computers that run Linux.** It
starts small. Each model is one canonical executable definition of a precisely stated scope,
with reproducible evidence.

| Kind | Today |
| --- | --- |
| CPU | RISC-V, 64 and 32 bits; Arm Cortex-M0+ and M4; AVR: [the list](docs/book/src/models.md) |
| DSP | `dsp56300-lab-v0`, a subset |
| Device | serial ports, Ethernet, timer, interrupt controller, disk, test device |
| Board | `netboard-`, `virtboard-`, `computer-`, `oddboard-`, `hifive1b-`, `pico-`, `uno-r3-`, `microbit-v2-lab-v0`: `semulith board run` |
| MCU | FE310-G002, RP2040, ATmega328P, nRF52833: the last four boards |
| GPU, NPU | goals; no model yet |

Its first consumer is **archogen**, which generates specific-purpose operating systems from
its eADL source of truth and needs platform contracts to run them against.

> **Claim scope.** No conformance result is claimed. One processor profile, `rv64gc-lab-v0`
> version 2, was accepted by its own gate at `ea249325` within declared limits, on the host with its
> captures; a clone checks their records. Versions 1 (`88a438c7`, qualified) and 0 (`194437d6`)
> came before; 3 is open. The other units are experimental. `schemas/` and `examples/` are data-contract starters whose evidence records
> are deliberately `planned`. *Semulith* is a proposed name.
> See [`LIVE_STATUS.md`](LIVE_STATUS.md) for what is built.

## Start here

| Read | For |
| --- | --- |
| [`ROADMAP.md`](ROADMAP.md) | direction, decisions, milestones P0–P7, dependency graph, acceptance gates |
| [`RULES.md`](RULES.md) | the normative engineering rules, with stable IDs |
| [`docs/`](docs/) | the detailed contracts — architecture, evidence and gates, CPU/environment, archogen |
| [`CLAUDE.md`](CLAUDE.md) · [`AGENTS.md`](AGENTS.md) | how agents track, prove and commit their work |
| [`docs/book/`](docs/book/) | the mdBook |

## Layout

| Path | What lives there |
| --- | --- |
| `crates/` · `xtask/` | the Rust workspace and its `cargo xtask` front door |
| `profiles/` · `systems/` | one directory per model; per Linux system |
| `evidence/` | case declarations and outcome records; captures stay local; [index](evidence/README.md) |
| `schemas/` · `examples/` | starter data contracts and their planned fixtures |
| `docs/tasks/` · [`docs/TASK_TREE.md`](docs/TASK_TREE.md) | the task-trees that own every change |
| [`docs/decisions/`](docs/decisions/) | durable decisions and facts |
| [`docs/models/`](docs/models/) | one book per model: its sources, and the route from them to the model |
| `docs/provenance/` | frozen delivery records |
| `scripts/` · `.githooks/` · `.github/workflows/` | the mechanical enforcement |

## Commands

| Command | Does |
| --- | --- |
| `make vendor` | fill the store that `.cargo/config.toml` names |
| `make gate` | doctrine enforcer + synthetic handoff tests |
| `make check` | `cargo fmt --check` + `clippy -D warnings` + `cargo test --all` |
| `make book` | generated pages, then the mdBook and API reference |
| `make hooks` | activate git hooks once per clone (`core.hooksPath=.githooks`) |
| `cargo xtask <target>` | the same target through the Rust front door |
| `cargo xtask focused` | the checks every unit runs before its commit; never commits |
| `cargo xtask commit-unit <dir>` | land a unit: that set, then the gated commit |
| `cargo xtask build-bench` | build the bench's wasm module (`make bench` runs it) |

## How this repository works

- **Nothing changes without a task-tree leaf first.** The leaf carries the goal, the
  acceptance checklist, the evidence, and the commit — see [`docs/TASK_TREE.md`](docs/TASK_TREE.md).
- **Durable memory is four layers**: [`MEMORY.md`](MEMORY.md) (resume pointer) ·
  `docs/tasks/` (work) · [`docs/decisions/`](docs/decisions/) (facts) · git (history).
  Defined in [`MEMORY_ARCHITECTURE.md`](MEMORY_ARCHITECTURE.md).
- **Diagnose tools-first** ([`TOOLBOX.md`](TOOLBOX.md)), commit per [`COMMIT.md`](COMMIT.md),
  and expect every mechanizable rule to be gated ([`DOCTRINE_ENFORCEMENT.md`](DOCTRINE_ENFORCEMENT.md)).
- **Evidence is a claim with named legs.** A number is checked when it is *re-derived*,
  *falsified*, and *durable* — [`docs/CLAIM_VERIFICATION.md`](docs/CLAIM_VERIFICATION.md).
  Finite testing is tested evidence, never universal proof, and a reference that shares an
  ancestor is not a second opinion — [`docs/EVIDENCE_AND_GATES.md`](docs/EVIDENCE_AND_GATES.md).

[`README_POLICY.md`](README_POLICY.md) caps this page: changing detail goes to its home above.

## License

Project-authored work is dual-licensed under MIT or Apache-2.0.
The [retained DIV statement](materials/RVI_M_RETENTION.md) keeps its CC-BY 4.0 terms.

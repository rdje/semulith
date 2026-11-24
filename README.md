# Semulith

**Semulith builds trustworthy CPU and DSP software models in Rust, then composes validated
processor profiles into boards and complete computers capable of running Linux.** The first
deliverable is the processor: one canonical executable definition, a reference interpreter,
and reproducible evidence for a precisely stated supported profile.

Semulith also has a concrete consumer: **archogen**, which generates specific-purpose
operating systems from its eADL source of truth and needs explicit platform contracts to
execute and validate them against.

> **Claim scope.** No conformance result is claimed. One processor profile, `rv64gc-lab-v0`,
> was accepted by its own gate within declared limits at `88a438c7` (version 1, since
> qualified; version 2 is open) and `194437d6` (version 0). The other units are experimental. `schemas/` and `examples/` are data-contract starters whose evidence records
> are deliberately `planned`. *Semulith* is a proposed name.
> See [`LIVE_STATUS.md`](LIVE_STATUS.md) for what is actually built.

## Start here

| Read | For |
| --- | --- |
| [`ROADMAP.md`](ROADMAP.md) | direction, decisions, milestones P0–P7, dependency graph, acceptance gates |
| [`RULES.md`](RULES.md) | the short normative engineering rules, with stable IDs |
| [`docs/`](docs/) | the detailed contracts — architecture, evidence and gates, CPU/environment, archogen |
| [`CLAUDE.md`](CLAUDE.md) · [`AGENTS.md`](AGENTS.md) | the agent bootstrap: how work is tracked, evidenced, and committed here |
| [`docs/book/`](docs/book/) | the mdBook — the reviewable narrative surface |

## Layout

| Path | What lives there |
| --- | --- |
| `crates/` · `xtask/` | the Rust workspace, and its `cargo xtask` automation front door |
| `profiles/` | one directory per processor profile — its dossier, pinned sources, and decisions |
| `evidence/` | bounded retained inputs and finite capture artifacts; [index](evidence/README.md) |
| `schemas/` · `examples/` | starter data contracts and their synthetic, explicitly planned fixtures |
| `docs/tasks/` · [`docs/TASK_TREE.md`](docs/TASK_TREE.md) | task-trees — every change is owned by a leaf **before** it is made |
| [`docs/decisions/`](docs/decisions/) | durable cross-cutting decisions and facts (memory layer C) |
| [`docs/models/`](docs/models/) | one mdBook per modelled unit — its materials bill and the route from documents to model |
| `docs/provenance/` | frozen delivery records for supplied design inputs |
| `scripts/` · `.githooks/` · `.github/workflows/` | the mechanical doctrine enforcement |

## Commands

| Command | Does |
| --- | --- |
| `make vendor` | populate the on-volume dependency store (`.cargo/config.toml` routes every cargo run there) |
| `make gate` | doctrine enforcer + synthetic handoff tests |
| `make check` | `cargo fmt --check` + `clippy -D warnings` + `cargo test --all` |
| `make book` | generated pages, then the mdBook and API reference |
| `make hooks` | activate the git hooks once per clone (`core.hooksPath=.githooks`) |
| `cargo xtask <target>` | the same Makefile target through the Rust front door (`XTASK`) |
| `cargo xtask focused` | the focused check set every unit runs before its gated commit; never commits |
| `cargo xtask commit-unit <dir>` | land a unit: that set, the gated commit, the message emptied, scratch swept |
| `cargo xtask build-bench` | build the bench's wasm module (`make bench` runs it through its shim) |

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

This landing page is governed by [`README_POLICY.md`](README_POLICY.md) and mechanically
capped on **both** line and byte count. Route changing detail to its canonical home above
rather than growing this file.

## License

Project-authored work is dual-licensed under MIT or Apache-2.0.
The [retained DIV statement](materials/RVI_M_RETENTION.md) keeps its CC-BY 4.0 terms.

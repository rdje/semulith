# LIVE_STATUS.md — authoritative live progress tracker

Rows use ONLY these four states: **Done · Mostly Done · In Progress · Not Started**.
Review and update before every commit whenever actual closure or remaining scope changes;
summarize the snapshot in every commit-workflow completion message.

## Foundation

| Area | Status | Notes |
| --- | --- | --- |
| Discipline spine (`bedrock` 0.6.1) | Done | memory · task-trees · commit workflow · doctrine enforcement · mdBook |
| Planning package v0.2 ingested | Done | [`SEMULITH-PKG`](docs/tasks/SEMULITH-PKG.md) |
| Claim-verification standard adopted | Done | `docs/CLAIM_VERIFICATION.md`; §5A tags and §7 constant sweep not mechanized |
| Project doctrines (45 registered) | Done | `scripts/check_doctrines.project.sh` — 1866 self-test arms, each fired RED before registration |
| Spine defects repaired at source | Done | fixed in `check_task_acceptance.sh`, watched by `SEAM-INTEGRITY` |
| README policy + routing closure | Done | 85 lines / 4,864 B; 44 destinations |
| mdBook is the review surface | Done | 56 chapters; the doctrine chapter is gated against the registry; the API reference is rustdoc, built with it |
| Hand-kept mirrors gated | Done | [`MIRROR-DRIFT`](docs/tasks/MIRROR-DRIFT.md) 4/4 |
| Generated artifacts leave Git | In Progress | [`GEN-UNTRACK`](docs/tasks/GEN-UNTRACK.md) 12/14; `.14` c next |
| Roadmap converted to task-trees | Done | [`SEMULITH-TREES`](docs/tasks/SEMULITH-TREES.md) — all 11 lanes are trees |
| Reference models acquired | Done | Sail 0.14, Spike `1e05ddac`, QEMU 11.1.1 pinned; ACT located. `scripts/fetch_references.sh` |
| Matched-profile evidence path | Done | 4 guests, 2 models; `scripts/run_smoke.py` |
| Requirements catalogue seeded | Done | `P0-PROFILE.3` — 28 records, schema-validated |
| Profile dossier in the one format | Done | `SOT-FORMAT.4` — every dossier document behind the schema layer |
| Environment contract v0 | Done | `P0-PROFILE.4` — `rv64i-lab-env-v0`: 36 obligations; 72 checks **declared not implemented** |
| Reference independence inventoried | Done | Historical 6 rows; ancestry basis withdrawn; current record sweep: `P4-SYSTEM.14` |
| North star: model widely, start small | In Progress | `decision_one-definition-one-book` — 17 units today |
| Dual mandate: production + teaching | In Progress | `decision_dual-mandate-production-and-teaching` — mistakes stay in the record |
| Composition of models | Done | [`MODEL-COMPOSE`](docs/tasks/MODEL-COMPOSE.md) 6 of 6 leaves; closure qualifies no processor/board |
| Canonical definition (engine input) | Done | [`MODEL-METHOD`](docs/tasks/MODEL-METHOD.md) 19/19 — semantics 52/52, cited not verified |
| Modelling method + materials | Done | same tree — `docs/METHOD.md` |
| Per-unit books | Done | [`MODEL-BOOKS`](docs/tasks/MODEL-BOOKS.md) 8/8 — `UNIT-BOOKS` gates it |
| Rust-native tooling: rustdoc, cargo xtask | In Progress | [`RUSTDOC`](docs/tasks/RUSTDOC.md) 7/7 done (100% documented, gated); [`XTASK`](docs/tasks/XTASK.md) — xtask incrementally, nothing breaks |

## Roadmap milestones (`ROADMAP.md` §6)

| Milestone | Gate | Status | Notes |
| --- | --- | --- | --- |
| P0 — profile and evidence access | G0 | Done | [`P0-PROFILE`](docs/tasks/P0-PROFILE.md) 10/10 — **gate `G0` RUN, verdict `incomplete`**: 68 declared checks unimplemented; matched on the ISA, **not the platform** |
| P1 — processor laboratory | G1 | Done | [`P1-LAB`](docs/tasks/P1-LAB.md) 13/13 — **gate `G1` RUN, verdict `passed` (`2026-09-30`)** |
| P2 — validated RV64I profile | CPU-LAB | Done | [`P2-SCALAR`](docs/tasks/P2-SCALAR.md) 9/9 — CPU-LAB report `incomplete` (G-CONTRACT/G-OBLIGATIONS open); EXPERIMENTAL release decision recorded |
| DSP specification and stress review | — | Done | [`DSP-REVIEW`](docs/tasks/DSP-REVIEW.md) 8/8 — six findings routed to `P3-BREADTH.1`; no oracle claim |
| P3 — shared interfaces + real DSP slice | BREADTH | Done | [`P3-BREADTH`](docs/tasks/P3-BREADTH.md) 6 of 7 leaves done; gate `BREADTH` RUN, verdict **`passed`**; TI C6000 / SHARC unclaimed |
| P4 — Linux CPU profile | CPU-SYSTEM | Mostly Done | [`P4-SYSTEM`](docs/tasks/P4-SYSTEM.md) 24/26 — **version 3's window is open** (`.26`): gate `CPU-SYSTEM` reads `incomplete` until its runs are measured again. **Version 2 was accepted on 2026-12-23 at `ea249325`** (`decision_release-rv64gc-lab-v0-version-2.md`), all ten axes green: all 391 applicable arch-test files, the CSR set at its pinned minimum of 38, contract version 5, and hosted run 51368485544 as its native x86-64 leg. Version 1 (`88a438c7`, qualified by `decision_the-applicable-arch-test-suites.md`) and version 0 (`194437d6`) stay verifiable. |
| P5 — board model | BOARD | In Progress | [`P5-BOARD`](docs/tasks/P5-BOARD.md) — 21/22; **`netboard-lab-v0` was accepted on 2026-12-24** (`decision_release-netboard-lab-v0.md`) with version 2 of its processor, and is experimental again until version 3 is decided; `.5` done: it runs programs (`crates/semulith-board`), 204 laboratory guests agree on it step by step, four firmware probes pass, and `semulith board run` runs any program |
| archogen OS integration | ARCHOGEN-OS | In Progress | [`AG-OS`](docs/tasks/AG-OS.md) — 8 leaves; `.1` active |
| P6 — Linux userspace | LINUX | In Progress | [`P6-LINUX`](docs/tasks/P6-LINUX.md) — 6/8; a pinned Linux boots, its shell answers, it reboots and powers off (2026-12-24) |
| P7 — useful headless computer | SYSTEM | In Progress | [`P7-COMPUTER`](docs/tasks/P7-COMPUTER.md) — 4/7; the declared suite is the claim |
| Separate multicore CPU work | multicore gate | Started | [`MC-MULTICORE`](docs/tasks/MC-MULTICORE.md) — 0/7; harts take turns, decided; the contract next |

Every row above is project state, not a conformance claim — G1 `passed`; CPU-SYSTEM `passed` for version 2 at `ea249325`, and before it for version 1 at `88a438c7` (qualified) and version 0 at `194437d6` (the project's own gates); G0 ran `incomplete`.

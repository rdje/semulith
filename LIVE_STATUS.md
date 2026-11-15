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
| Project doctrines (43 registered) | Done | `scripts/check_doctrines.project.sh` — 1777 self-test arms, each fired RED before registration |
| Spine defects repaired at source | Done | fixed in `check_task_acceptance.sh`, watched by `SEAM-INTEGRITY` |
| README policy + routing closure | Done | 85 lines / 4,864 B; 44 destinations |
| mdBook is the review surface | Done | 50 chapters; the doctrine chapter is gated against the registry; the API reference is rustdoc, built with it |
| Hand-kept mirrors gated | Done | [`MIRROR-DRIFT`](docs/tasks/MIRROR-DRIFT.md) 4/4 |
| Roadmap converted to task-trees | Done | [`SEMULITH-TREES`](docs/tasks/SEMULITH-TREES.md) — all 11 lanes are trees |
| Reference models acquired | Done | Sail 0.14, Spike `1e05ddac`, QEMU 11.1.1 pinned; ACT located. `scripts/fetch_references.sh` |
| Matched-profile evidence path | Done | 4 guests, 2 models, 34 spec-derived values, 4 negative observations, 7 differences; `scripts/run_smoke.py` |
| Requirements catalogue seeded | Done | `P0-PROFILE.3` — 28 records, schema-validated |
| Profile dossier in the one format | Done | `SOT-FORMAT.4` — every dossier document behind the schema layer |
| Environment contract v0 | Done | `P0-PROFILE.4` — `rv64i-lab-env-v0`: 36 obligations; 72 checks **declared not implemented** |
| Reference independence inventoried | Done | Historical 6 rows; ancestry basis withdrawn; current record sweep: `P4-SYSTEM.14` |
| North star: model widely, start small | In Progress | `decision_one-definition-one-book` — 6 units today |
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
| P2 — validated RV64I profile | CPU-LAB | Done | [`P2-SCALAR`](docs/tasks/P2-SCALAR.md) 9/9 — CPU-LAB report `incomplete` (G-CONTRACT/G-OBLIGATIONS open; G-REGRESSION/G-PORTABILITY too since `P4-SYSTEM.20` slice c moved the shared engine, until slice g re-measures); EXPERIMENTAL release decision recorded |
| DSP specification and stress review | — | Done | [`DSP-REVIEW`](docs/tasks/DSP-REVIEW.md) 8/8 — six findings routed to `P3-BREADTH.1`; no oracle claim |
| P3 — shared interfaces + real DSP slice | BREADTH | Done | [`P3-BREADTH`](docs/tasks/P3-BREADTH.md) 6 of 7 leaves done; gate `BREADTH` RUN, verdict **`passed`**; TI C6000 / SHARC unclaimed |
| P4 — Linux CPU profile | CPU-SYSTEM | Mostly Done | [`P4-SYSTEM`](docs/tasks/P4-SYSTEM.md) 19/21 — **gate `CPU-SYSTEM` RUN: `rv64gc-lab-v0` version 0 accepted, verified at `194437d6`** (`decision_release-rv64gc-lab-v0.md`; `passed` on `2026-11-10`, 46 credits on 42 cases, 210 guests, native x86-64 from hosted run 42418631491). `.20`, version 1's window, is open: slice a moved the label into `identity.sexp` and retired the 42 case credits it lapsed, and slices c and e moved the engine; slice f captured the 42 cases again under new ids and re-issued their credits, and slice g re-measured both units' recorded runs on the version-1 engine with the same results and recorded the hosted run of 2026-11-15, so the live report reads `incomplete` with one axis open, `G-RELEASE`, until slice h; slice e froze contract version 4, which admits declared device regions, gives the atomic read its own boundary kind and guarantees one data read per explicit read (58 obligations, 116 checks) |
| P5 — board model | BOARD | In Progress | [`P5-BOARD`](docs/tasks/P5-BOARD.md) — 11/14; `.13` blocked: the accepted CPU's contract forbids MMIO, so the netboard re-bases onto its next version; probes and gate report follow |
| archogen OS integration | ARCHOGEN-OS | Not Started | [`AG-OS`](docs/tasks/AG-OS.md) — 8 leaves |
| P6 — Linux userspace | LINUX | Not Started | [`P6-LINUX`](docs/tasks/P6-LINUX.md) — 8 leaves; a banner is not a pass |
| P7 — useful headless computer | SYSTEM | Not Started | [`P7-COMPUTER`](docs/tasks/P7-COMPUTER.md) — 7 leaves; the declared suite is the claim |
| Separate multicore CPU work | multicore gate | Not Started | [`MC-MULTICORE`](docs/tasks/MC-MULTICORE.md) — 7 leaves; host threads are not multicore |

Every row above is project state, not a conformance claim — G1 `passed`; CPU-SYSTEM `passed` for version 0 at `194437d6` and `incomplete` in version 1's window (the project's own gates); G0 ran `incomplete`.

# CHANGELOG shard — SEMULITH-XTASK-0102 … SEMULITH-GU-0017

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-XTASK-0102 (leaf XTASK.21) — a probe whose engine build fails says how it failed

`probe_csr_author_engine.py` printed only the build's stderr when `cargo build` failed, so a build killed by a signal refused PROFILE-CONSISTENCY's self-test with an empty reason (the first chain of `SEMULITH-GU-0023`; both arms passed on rerun). The refusal now names the signal, the exit code, or the absent binary, before any stderr; three controls drive each shape through the real `main()`, and the gate's pins hold. Maintenance: it counts as neither a feature nor an XTASK turn.

## SEMULITH-GU-0023 (leaf GEN-UNTRACK.4 slice c) — the five gate reports leave tracking, and the cross-architecture report attributes the declared reports

The four profile gate reports and BREADTH are untracked (−5; 1024 generated paths remain, 30 ledger rows). Measured first: untracked, BREADTH would have claimed that neither RISC-V unit has a gate report, since its axis 3 read reports from the tracked files only; it now reads the reports the generation step declares too. The runtime-root probe copies the new import. Here and on a scratch clone with the slice applied, all five regenerate byte-identical to the tracked versions.

## SEMULITH-GU-0022 (leaf GEN-UNTRACK.4 slice b) — the book index and the 25 materials pages leave tracking; CI writes them before the gate

The 26 generated pages are untracked (their working copies stay, ignored) and their two ledger rows go: 1029 generated paths remain tracked, owned by 32 rows. The doctrines workflow runs `case_outcome.py --regenerate` and `make generated` before `make gate`, since a fresh checkout holds none of them. On a scratch clone with the slice applied, the two steps restore all 26 pages, `git status` stays empty, every check's generator core agrees, and all seven books build.

## SEMULITH-GU-0021 (leaf GEN-UNTRACK.4 slice a3) — the materials, index and knowledge-map checks name an absent page as absent, and name the generation step

`gen_model_book.py --check` reports absent fragments apart from stale ones, and MATERIALS-BILL files them as `ABSENT`, not `DRIFT`; `gen_book_index.py --check` reports an absent index as `ABSENT`, which BOOK-INDEX reads as a defect naming `make generated` (it would have read an unknown line as unjudgeable); KNOWLEDGE-MAP names the step. Each was exercised here with its page deleted, then restored by `make generated`. The 25 materials fragments re-pin the generator's digest. Slice a closes: on a host without the generated pages, every check now refuses by name.

## SEMULITH-GU-0020 (leaf GEN-UNTRACK.4 slice a2) — GATE-REPORT judges the reports the generation step declares, so an absent one refuses instead of passing as `ok (0 …)`

`xtask/src/check_gate_report.rs` reads the declared reports from `scripts/regenerate_pages.py --reports` (profile, gate, path) instead of the `G?-REPORT.md` files present: a declared report absent here refuses, naming `make generated`, and a present report nothing declares refuses, since a fresh clone would never have it. The self-test generates each declared report from its generator and gains two presence controls. On this host the check reads `ok (5 …)` as before; with one report deleted it now refuses `ABSENT`, where it would have read `ok (4 …)`.

## SEMULITH-GU-0019 (leaf GEN-UNTRACK.4 slice a1) — `make generated` writes every generated page, and the books refuse a missing page instead of rendering it empty

`scripts/regenerate_pages.py` (`make generated`, which `make book` now runs first) runs each generated page's own generator in the order the pages read one another: the book index, the six units' materials pages, the four profile gate reports, then the cross-architecture report that reads one of them, then the knowledge map. On this host it rewrites every tracked page byte for byte. The seven `book.toml` set `create-missing = false`. On a scratch clone with the pages deleted, the main book now refuses to build, and the step restores all 32 pages identical to HEAD. Found on the way: the index generator refused to write its own absent index, so a fresh clone could never generate it; fixed.

## SEMULITH-GU-0018 (leaf GEN-UNTRACK.4 brief) — untracking the generated book and report pages exposes two silent passes; one generation step, absence-aware checks, the shard freeze on Git

Measured on a scratch clone with the 33 generated pages untracked: four checks refuse loudly, the materials check calls absence drift, and two pass silently. GATE-REPORT reads `ok (0 generated report(s) …)`, and `mdbook build` writes an empty `index.md`, since no `book.toml` sets `create-missing`. Design: `make generated` before the book and the gate, `create-missing = false`, checks that judge declared pages and name the step, the hook stops staging the knowledge map, and SHARD-FREEZE re-anchors on each shard's Git blob so the manifest can leave tracking; sub-slices a to e.

## SEMULITH-GU-0017 (leaf GEN-UNTRACK.3 slice d) — the CLI tests write the guest they run from the image the verify crate embeds, so `cargo test` reads no capture

The two `semulith-cli` tests that ran the binary on `evidence/rv64gc-svade-v2/guest.elf` now write that guest themselves, from the `svade-forms` image `semulith_verify::guests_rv64gc` embeds (equal to the ELF's payload, 510 B at `0x80000000`), as an ELF the loader reads, under Cargo's integration-test scratch directory. A fresh clone runs `cargo test` without the regeneration step. Slices a to d of `GEN-UNTRACK.3` are done; e follows `.4`.


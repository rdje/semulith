# XTASK ordinary history — part 12

Ordinary, directly readable task history: the acceptance checklists of the closed leaves `XTASK.19` and `XTASK.21`, retained verbatim
from `docs/tasks/XTASK.md` as staged for `SEMULITH-XTASK-0103` on top of commit `fa34662035ef8514c954688ed656140208d260c4`. The live tree keeps one pointer line for each span. Relative links inside the
retained text are written from `docs/tasks/`, their original base. No seal, reader or inverse map is involved: moving closed records verbatim into an ordinary archive part is the
task family's standing mechanism (decision_containment-reset, 2026-10-21).

| Span | Bytes | SHA256 |
| --- | --- | --- |
| acceptance checklist XTASK.21 | 1062 | `001356397d06163d32c11b62b8a072f9eb518a3aad33afc16f2b71323801cd0d` |
| acceptance checklist XTASK.19 | 4214 | `d44c8d637e6fa6484d958cc1c66346a47d7b262a6bfc5e01a6782a9462a0df89` |

<a id="acceptance-checklist-xtask-21"></a>

## acceptance-checklist-xtask-21

## Acceptance Checklist (leaf XTASK.21)

- [x] **REPRODUCE / ISSUE** — `target/gen-untrack/gu0023/commit-refused.log`: `CSR-AUTHOR-ENGINE: REFUSED — the engine did not
  build: ` with an empty reason, got rc=2 where the RED arm pins rc=1; both arms rc=0 and rc=1 on rerun (`csr-rerun.txt`).
- [x] **ROOT CAUSE (WHY + WHERE)** — `git show 448627ef:scripts/probe_csr_author_engine.py | grep -n 'did not build'` → the
  refusal printed stderr only, and a killed `cargo build` writes none.
- [x] **FIX** — `scripts/probe_csr_author_engine.py`: the status (signal, exit code, or the absent binary) before stderr.
- [x] **ADDRESSED (verified)** — `controls.txt`: `(killed by signal 9)`, `(exit 101)`, `(exit 0 but … is absent)`, each rc=2.
- [x] **NO REGRESSION** — `CSR-AUTHOR-ENGINE: 100 write cases over 23 CSRs and 146 reserved accesses, 0 differ` and, under
  `--mutation tvec-mode-bit0`, `6 differ`, the gate's pins; the focused set and the full gate in the chain.
- [x] **LOCKSTEP** — `docs/TASK_TREE.md` (the leaf count), MEMORY, CHANGELOG.

<a id="acceptance-checklist-xtask-19"></a>

## acceptance-checklist-xtask-19

## Acceptance Checklist (leaf XTASK.19)

- [x] **REPRODUCE / ISSUE** — hosted run `43633628211` (`rust`, `aa93d858`): `Clippy (deny warnings)` exits 101 on four `needless_range_loop` errors (`gh run view 43633628211 --log-failed`); reproduced on HEAD's files with 1.100.0 from `.app-data/rustup-ci` (target/xtask/xt0096/red-head.log: the four errors, `rc=101`).
- [x] **ROOT CAUSE (WHY + WHERE)** — `RUSTUP_TOOLCHAIN=stable` in all three workflows and `channel = "stable"` in `rust-toolchain.toml`: each hosted run takes that day's release (`clippy 0.1.100 (0ef1bc3860 2026-11-09)`), which flags index loops this host's 1.95.0 accepts.
- [x] **FIX (slice a)** — `crates/semulith-dsp56300/src/dump.rs`: the `r`, `n` and `m` loops iterate the arrays; `src/exec.rs`: the REP test zips the addresses with the slice.
- [x] **ADDRESSED (slice a, verified)** — 1.100.0: `cargo clippy --all-targets --all-features -- -D warnings` `rc=0`, all five workspace crates checked (target/xtask/xt0096/clippy-1.100.log).
- [x] **NO REGRESSION (slice a)** — 1.95.0: fmt `rc=0`, clippy `rc=0`, `cargo test -p semulith-dsp56300` 17 passed; the runner's dump on the six guests is byte-identical to HEAD's (`cmp`, dump/cmp.log); the chain's focused set runs `cargo test --all`.
- [x] **REPRODUCE / ISSUE (slice a2)** — hosted run `43633628199`, job `host (ubuntu-latest, rv64i-lab-v0)`: `gc_demo_detects_named_faults_and_refuses_unsupported_json` panicked at `crates/semulith-cli/tests/model_rv64gc.rs:11:46` on `NotFound`, the test executable under `target/debug/build/semulith-cli/<hash>/out/`; on 1.100.0 here, 529 passed, 10 failed (target/xtask/xt0097/test-1.100-before.log).
- [x] **ROOT CAUSE (slice a2)** — `cli()` in five test files joined `semulith` to `current_exe().parent().parent()`. Cargo 1.95.0 runs test executables from `target/debug/deps`, so that is `target/debug`; Cargo 1.100.0 runs them from `target/debug/build/<package>/<hash>/out/` (`grep -o 'Running tests/model_rv64gc.rs ([^)]*)' target/xtask/xt0097/test-1.100-before.log` → `…/target-1.100/debug/build/semulith-cli/da77ad3ad818cdb1/out/model_rv64gc-da77ad3ad818cdb1`), so it is `target/debug/build/semulith-cli`, while the binary stays at `target/debug/semulith`.
- [x] **FIX (slice a2)** — `cli()` runs `env!("CARGO_BIN_EXE_semulith")` in `model_rv64gc.rs`, `option_spellings.rs`, `reduce_rv64gc.rs`, `replay_rv64gc.rs`, `snapshot_rv64gc.rs` (`fix_bin_lookup.py`, which refuses unless each file holds the old helper exactly once).
- [x] **ADDRESSED (slice a2, verified)** — 1.100.0: `cargo test --all --no-fail-fast` `rc=0`, 539 passed, 0 failed (test-1.100-after.log); `cargo clippy --all-targets --all-features -- -D warnings` `rc=0`.
- [x] **NO REGRESSION (slice a2)** — 1.95.0: fmt `rc=0`, clippy `rc=0`, `cargo test -p semulith-cli` 14 passed; the chain's focused set runs `cargo test --all`; the archive move verified by `move.log`.
- [x] **FIX (slice b)** — `rust-toolchain.toml` `channel = "1.95.0"`; `.github/workflows/{rust,doctrines,portability}.yml` `RUSTUP_TOOLCHAIN=1.95.0` and `rustup toolchain install 1.95.0`; `TOOLCHAIN-PIN` (`xtask/src/check_toolchain_pin.rs`, `scripts/check_toolchain_pin.sh`, the registry, `DOCTRINE_ENFORCEMENT.md`, `docs/doctrines/governance.md`, the book).
- [x] **VERIFIED (slice b)** — `bash scripts/check_toolchain_pin.sh --self-test` → `TOOLCHAIN-PIN --self-test: 10 pass / 0 fail`; `bash scripts/check_toolchain_pin.sh` `rc=0`, `6 workflow step(s) in 3 workflow(s) name it, 2 take the Miri nightly`; the same module on HEAD's toolchain file and workflows `rc=1` with 7 floating sites (target/xtask/xt0098/head-tree.out); `cargo test -q -p xtask` 31 passed; `scripts/check_registry_mirror.sh` `REGISTRY-MIRROR: ok`.
- [x] **ADDRESSED (slice b, hosted)** — on `becb13cc`: `rust` 43659032658 `success` (`rustc 1.95.0 (59807616e 2026-04-14)`), `doctrines` 43659032615 `success`, `portability` 43659032609 `success` with all six jobs (target/xtask/xt0099/hosted-runs.txt).
- [x] **LOCKSTEP (slices a to b)** — the tree, docs/TASK_TREE.md, the book's `working/doctrines.md`, MEMORY, CHANGELOG; `decision_the-toolchain-is-pinned.md` and its row in `docs/decisions/index/part-2.md`.


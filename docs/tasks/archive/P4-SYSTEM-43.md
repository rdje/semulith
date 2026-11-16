# P4-SYSTEM ordinary history — part 43

Ordinary, directly readable task history: the complete records of the closed units `.22` c, d and e,
and their acceptance rows, retained verbatim from `docs/tasks/P4-SYSTEM.md` as staged for `SEMULITH-P4-0435`
on top of commit `ffde1cb4f108be3d70920095be43d0a17377bcb9`
(4 contiguous spans, in source order, one anchor each). The live tree keeps one
pointer per record and one per row span; the records of `.22` brief, a and b and their rows are in part 42,
the earlier ones in parts 13–41. Relative links inside the retained text are written from `docs/tasks/`, their
original base. No seal, reader or inverse map is involved: moving closed records verbatim into an ordinary archive
part is the task family's standing mechanism (decision_containment-reset, 2026-10-21); `.22` slice f2, SEMULITH-P4-0435.

| Span | Bytes | SHA256 |
| --- | --- | --- |
| record .22 e | 2613 | `44f90586441c147d498c54b7ce1c4cb679515d7707dc6ddb3c5a0664ba220ec9` |
| record .22 d | 1184 | `8c4c495360eaea2f097898f3be14693dd32fbefd746f804553b1a248ef1d8fff` |
| record .22 c | 2371 | `72c25df59961cb91338ca82b620d9af190321261f1da84cccc2d428c46b123bf` |
| acceptance rows .22 e–.22 c | 3174 | `7028643c13a7a4bd0ea04438823dcd80ea78276dbf84c6e3ae41a6aacf64ecce` |

From the repository root:

```
shasum -a 256 <(sed -n '<first>,<last>p' docs/tasks/archive/P4-SYSTEM-43.md)   # a span, by its line range
```

<a id="22-e"></a>

### .22 e / SEMULITH-P4-0432: Zicntr runs three-way and agrees, under its own reference configuration (completed)

Feature 5 of the next five, after XTASK-0100 (evidence target/p4-system-22/e). **Before.** The runner refused Zicntr by name (`before-file.out`). With the suite added, `Zicntr-csrrc-00` refused: `no HTIF verdict pair in the store trace`, and Sail had run 219 steps. **Root cause, by tool.** Sail's trace ends at `csrrc x14, cycle, x0`, and run directly it reports `FAILURE: possible trap loop detected with MEPC=0x80000040` (`sail-direct.out`). Spike faults on the same read and loops on instruction access faults at `mtvec` 0. The profile composes Zicntr (`D-ZICNTR`), but neither reference implements it as invoked. The profile override gives Sail `Zicntr: supported false` and no CLINT, its one source of time, and spike's ISA string `rv64gc` names no `zicntr`. `decision_reference-config-per-case.md` measured this and kept the override unmoved, since the CLINT makes `mip.MTIP` read set. **The fix: a suite carries its own reference configuration, as a case does.** `SUITE_REFERENCE` gives the Zicntr suite spike `rv64gc_zicntr` and the counters case's Sail overlay: Zicntr, a CLINT at the address the build already passes, one tick per instruction. It is applied through `prepare_div_inputs.apply_overlay`, and the result equals `evidence/rv64gc-counters-v3/reference-config.json`, which that case pins, byte for byte (`config-identity.txt`). Every other suite runs the override and `rv64gc` unchanged. **RED first.** The self-test gains three arms: Zicntr's config implements Zicntr with a CLINT, every other suite runs the override itself, and an overlay that changes nothing is refused (`12 pass / 0 fail`). A mutant runner with no suite reference fails that GREEN arm by name (`11 pass / 1 fail`) and refuses the suite again after 219 steps (`run-mutant-noref.out`). **The run** (`run.out`): both files pass on all three models, and their 4 signature slots agree. The tests check that `cycle`, `time` and `instret` each advance, recording a 0/1 code, not a raw count; the RV32 `cycleh`, `timeh` and `instreth` cases compile out at RV64. **Found while doing it.** `run_workload_campaign.py` reuses this runner's `run_model`, and my first cut derived the suite from every ELF's name, so the workload self-test refused `wl-calls` (`no suite named 'wl'`). The suite is now an argument only the ACT4 path passes, and the workload self-test reads `5 pass / 0 fail` again. **The record** must state which suites ran under which configuration; slice g owns that. Book: the unit's `evidence.md`.

<a id="22-d"></a>

### .22 d / SEMULITH-P4-0431: Zicsr runs three-way and agrees, on fflags (completed)

Feature 4 of the next five, after XTASK-0100 (evidence target/p4-system-22/d). **Before.** `no suite named 'Zicsr' in this campaign` (`before-file.out`). **The change.** `SUITES` gains Zicsr (6). **The run** (`run.out`): all 6 files, one per `csrr*` form, pass on sail, spike and semulith, and every signature agrees: 42 checks, 0 failures. The slots are 225 each for `csrrw`, `csrrs` and `csrrc` and 129 each for the immediate forms. **Which CSR.** Each test defines `RVTEST_USES_TEST_CSR`, and the framework picks the CSR from the DUT's declarations, `fflags` first under `F_SUPPORTED`, which this config declares. The built `Zicsr-csrrw-00.elf` disassembles to 223 `fsflags` and 111 `frflags`, the disassembler's aliases for CSR operations on `fflags`; its other CSR accesses are the framework's setup (`csr-census.txt`). So the suite checks the six forms' read and write semantics, rd=x0 and rs1=x0 included, on a 5-bit WARL field, against `OB-GC-CSR-ACCESS`. It does not check the privilege rules, which need the privileged config. No macro was needed; the brief's reading of `utils.h` held.

<a id="22-c"></a>

### .22 c / SEMULITH-P4-0430: Zcd and Zifencei run three-way and agree, with no macro of their own (completed)

Feature 3 of the next five, after XTASK-0100 (evidence target/p4-system-22/c). **Before.** The runner refused both by name: `--suites wants distinct names among I, M, Zaamo, Zalrsc, Zca, F, D`, and per file `no suite named 'Zifencei' in this campaign` (`before-*.out`). **The change.** `SUITES` gains Zcd (4) and Zifencei (1), the counts `fetch_act4.sh` verifies. Zcd's compressed loads and stores move doubles, so the test is built with `TEST_FLEN` 64, as the D suite is. **The run** (`run-undeclared.out`): all 5 files pass on sail, spike and semulith, and every signature agrees, semulith against the Sail-derived expectations and spike against sail. That is 35 checks and 0 failures; the slots are Zifencei 5, `c.fld` 153, `c.fldsp` 249, `c.fsd` 145, `c.fsdsp` 193. The Zifencei test stores new instructions into its own text, then runs `fence.i`, including the forms with non-zero rs1, rd and funct12, and all three models execute the stored code. That is `OB-GC-FENCEI`, the fields ignored and nothing trapping, under the declared coherent instruction visibility. **No macro.** The brief expected `ZIFENCEI_SUPPORTED`. Measured, neither suite needs one: the Zifencei test runs `fence.i` in its own body, and the framework's `RVTEST_FENCEI` expands only in the trap handler, which the M-mode config compiles out (`grep -n RVTEST_FENCEI tests/env/*.h`: its definition and two trap-handler uses). **Found and handed on.** The DUT header's comment says the bodies "carry no CSR, fence.i or floating-point instruction outside compiled-out guards", which has been false since `.15` c brought F and D. I corrected it, measured identical ELF bytes, and then reverted it. The external row's `covers` pins the digest of the `act4/` directory, so even a comment lapses the recorded run (the report read "the record covers another `profiles/rv64gc-lab-v0/act4`"). Slice f rewrites that header for the privileged config and owns the sentence; the report is byte-identical to HEAD's after the revert. **Containment.** The closed records `.21` brief, a and b and `.20` h, with their acceptance rows, moved verbatim to `archive/P4-SYSTEM-41.md`: five spans, each digest-checked (`move.log`). The live tree went from 129,135 to 117,454 B of its 131,072 B part ceiling.

<a id="acceptance-rows-22-e-to-22-c"></a>

## acceptance-rows-22-e-to-22-c

- [x] `.22` e **ROOT CAUSE** — neither reference implements Zicntr as invoked: `sail_riscv_sim --config-override target/refs/sail-rv64gc-lab-v0.override.json` on `Zicntr-csrrc-00.elf` rc=1 `FAILURE: possible trap loop detected with MEPC=0x80000040` (`target/p4-system-22/e/sail-direct.out`), its trace ending at `csrrc x14, cycle, x0`; the override's `Zicntr` reads `{'supported': False}` and spike's ISA string is `rv64gc` (`grep -n 'spike_isa' scripts/run_act4_campaign.py`).
- [x] `.22` e **ADDRESSED** — `run_act4_campaign --self-test: 12 pass / 0 fail` (`campaign-selftest.out`), the mutant without a suite reference `11 pass / 1 fail` (`selftest-mutant-noref.out`) and its run refused (`grep -c 'no HTIF verdict pair' run-mutant-noref.out` = 1); `--suites Zicntr --all` rc=0 → `run_act4_campaign: ok` (`run.out`); `config-identity.txt`: `campaign config == evidence/rv64gc-counters-v3/reference-config.json (retained, pinned by the case): True`.
- [x] `.22` e **NO REGRESSION** — `run_workload_campaign --self-test: 5 pass / 0 fail`; `Toolchain probe: 20/20 controls passed`; `I-add-00`, `D-fadd.d-00`, `Zicsr-csrrw-00` → `run_act4_campaign: ok` (`smoke-other-suites.out`); `gate_report.py rv64gc-lab-v0 --gate GS` `cmp` identical; `CREDIT-RECORDS: rv64gc-lab-v0: 46 credit(s), 46 current, 0 lapsed`; the focused set before the chain.
- [x] `.22` d **ROOT CAUSE** — `run_act4_campaign.py --profile rv64gc-lab-v0 Zicsr-csrrw-00` rc=2 at `1a626390`: `no suite named 'Zicsr' in this campaign (I, M, Zaamo, Zalrsc, Zca, F, D, Zcd, Zifencei)` (`target/p4-system-22/d/before-file.out`).
- [x] `.22` d **ADDRESSED** — `run_act4_campaign.py --profile rv64gc-lab-v0 --suites Zicsr --all` rc=0 → `run_act4_campaign: ok — every verdict is pass and every signature agrees`, `grep -c PASS run.out` = 42, `grep -c FAIL` = 0; `llvm-objdump -d` of `Zicsr-csrrw-00.elf` → `223 fsflags`, `111 frflags` (`csr-census.txt`).
- [x] `.22` d **NO REGRESSION** — `run_act4_campaign --self-test: 9 pass / 0 fail`; `gate_report.py rv64gc-lab-v0 --gate GS` rc=0, `cmp` identical to HEAD's report; the focused set before the chain.
- [x] `.22` c **ROOT CAUSE** — the runner's suite table lacked both: `grep -n '^SUITES = ' scripts/run_act4_campaign.py` at `5b32b2e3` → `{"I": 51, "M": 13, "Zaamo": 18, "Zalrsc": 4, "Zca": 32, "F": 84, "D": 116}`, and `run_act4_campaign.py --profile rv64gc-lab-v0 Zifencei-fence.i-00` rc=2 `no suite named 'Zifencei' in this campaign` (`target/p4-system-22/c/before-file.out`).
- [x] `.22` c **ADDRESSED** — `run_act4_campaign.py --profile rv64gc-lab-v0 --suites Zifencei,Zcd --all` rc=0 → `run_act4_campaign: ok — every verdict is pass and every signature agrees`, `grep -c PASS run-undeclared.out` = 35, `grep -c FAIL` = 0.
- [x] `.22` c **NO REGRESSION** — `run_act4_campaign --self-test: 9 pass / 0 fail`; `I-add-00` and `D-fadd.d-00` → `run_act4_campaign: ok` (`smoke-existing.out`); `gate_report.py rv64gc-lab-v0 --gate GS` rc=0 with `cmp` identical to HEAD's report; `CREDIT-RECORDS: rv64gc-lab-v0: 46 credit(s), 46 current, 0 lapsed`; the move's five spans digest-checked (`move.log`); the focused set before the chain.


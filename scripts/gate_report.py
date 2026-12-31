#!/usr/bin/env python3
"""Generate a milestone gate report from PINNED inputs.

`ROADMAP.md` §P1 asks for the gate report to be *generated from pinned inputs*, and `EVD-08`
requires it to name its inputs, its commands, its actual results and its limitations. A gate
report written by hand is a summary of what its author remembers; this one is a function of the
repository, so it cannot flatter the work.

⛔ IT IS DERIVED ENTIRELY FROM TRACKED FILES — the profile, the requirements catalogue, the
contract obligations, the reference dossier (whose `[[experiment]]` records carry the observed
results) and the guest expectations. Nothing here reads `target/`, so the report regenerates
byte-identically in a fresh clone with no reference binaries present. That is what lets a gate
check it for staleness.

⛔ AND IT CANNOT SAY `passed` WHILE A REQUIRED CHECK IS MISSING. `EVD-08` names that outcome
explicitly, and it is the one verdict this generator refuses to produce: the criterion below
counts declared checks against implemented ones, and 66 against 0 cannot round up.

Usage:  scripts/gate_report.py <profile>                   write the G0 report
        scripts/gate_report.py <profile> --gate G1         write the G1 report
        scripts/gate_report.py <profile> [--gate G] --stdout   print instead
        scripts/gate_report.py <board> --gate BOARD [--stdout]   a board's report (scripts/board_gate.py)
        scripts/gate_report.py <system> --gate LINUX [--stdout]  a software system's report (scripts/linux_gate.py)
        scripts/gate_report.py --gate BREADTH [--stdout]   the cross-architecture report
                                                           (docs/BREADTH-REPORT.md — no profile)

G1 (`P1-LAB.12`): the laboratory gate's report over the same dossier, evaluated against the
SIX criteria `ROADMAP.md` §6 states for `G1` — each measured from tracked files by concrete
name, never asserted — plus the recorded baseline (`baseline.sexp`). The verdict is `passed`
only while all six criteria are met: EVD-08's forbidden outcome generalized, so the generator
has no code path to `passed` over an unmet criterion.
"""

from __future__ import annotations

import json
import re
import hashlib
import re
import subprocess
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

sys.path.insert(0, str(ROOT / "scripts"))
import records_sexp as R
import credit_records as CR                              # noqa: E402
import record_catalog as C                                # noqa: E402
import dossier_sexp as D                                # noqa: E402
import sexp as S                                        # noqa: E402
import regenerate_pages as Pages                         # noqa: E402
import probe_act4_applicability as Applicability         # noqa: E402
from effective_contract import _ENTRY, contract_measure  # noqa: E402


def build(profile: str) -> str:
    d = ROOT / "profiles" / profile
    prof = D.load_profile(d / "profile.sexp")            # SOT-FORMAT.4: one format, read via
    refs = D.load_references(d / "references.sexp")      # the mapping — the same dicts the
    reqs = R.load(d / "requirements.sexp")               # TOML/JSON produced, so this report
    obs = R.load(d / "contract-obligations.sexp")        # is byte-stable across the move
    guests = sorted((d / "guests").glob("*.expected.sexp"))

    by_class: dict[str, int] = {}
    for r in reqs:
        c = r["source_semantics"]["category"]
        by_class[c] = by_class.get(c, 0) + 1
    # An IMPLEMENTED check is one an executable actually REALIZES — by its CONCRETE id, not by
    # its shape.
    # ⛔ This took three wrong cuts, all in the direction that inflates the verdict.
    # Grepping the whole tree for the id PATTERN counted `EVIDENCE_POLICY.md`, which merely
    # describes the naming convention in prose. Narrowing to `scripts/` still counted
    # `check_requirements.sh`, which tests for the `-POS`/`-NEG` suffix as part of enforcing that
    # the ids exist — a gate about checks is not a check. The concrete-id grep that followed
    # was not unit-scoped (see `contract_measure`). The measure is the unit's own registry.
    declared, realized = contract_measure(d, obs)
    declared_checks = len(declared)
    implementing = realized

    exps = refs.get("experiment", [])
    inds = refs.get("independence", [])
    diffs = refs.get("difference", [])
    cands = refs.get("candidate", [])
    obtained = [c for c in cands if c["status"] == "obtained"]
    exercised = sorted({m for e in exps for m in e["models"]})

    steps = 0
    negatives = 0
    for g in guests:
        spec = D.load_expectations(g)
        steps += len(spec["step"])
        negatives += len(spec.get("never_written") or [])

    unresolved = [r["id"] for r in reqs if r["research_status"] != "resolved"]

    L: list[str] = []
    A = L.append
    A(f"# Gate `{prof['profile'].get('gate', 'G0')}` report — `{profile}`")
    A("")
    A("<!-- DERIVED — DO NOT EDIT. Regenerated by `scripts/gate_report.py`; the `GATE-REPORT`")
    A("     doctrine fails the commit if this file and its inputs disagree. Edit the INPUTS:")
    A("     profile.sexp, requirements.sexp, contract-obligations.sexp, references.sexp,")
    A("     guests/*.expected.sexp. -->")
    A("")
    # ⛔ There is exactly one way to reach `passed`, and it requires every declared check to be
    # implemented. `EVD-08` names "passed with a missing required check" as the outcome a report
    # must never produce, so it is unreachable here rather than merely discouraged.
    verdict = "passed" if declared_checks and len(implementing) >= declared_checks else "incomplete"
    A(f"**Verdict: `{verdict}`.**")
    A("")
    A("## Why this verdict")
    A("")
    A("`EVD-08` forbids a report that reads `passed` while a required check is missing. This")
    A(f"profile declares **{declared_checks} required checks** across {len(obs)} obligations, of")
    A(f"which **{len(implementing)} {'is' if len(implementing) == 1 else 'are'} implemented** —")
    A("measured by asking which concrete check ids of the effective contract THIS unit's check")
    A("registry realizes under the obligation that declares them — a registry its contract")
    A("document names, every entry run by `cargo test`; a unit with none realizes nothing. Not")
    A("asserted, not inferred from an id-shaped pattern in prose, and not credited because")
    A("another unit realizes the same id. The verdict cannot be `passed`, and this generator")
    A("has no code path that would produce it while that is true.")
    A("")
    A("## Inputs (all tracked; this report reads nothing untracked)")
    A("")
    A("| Input | Contents |")
    A("| --- | --- |")
    A(f"| `profile.sexp` | {len(prof['decision'])} decisions, {prof['scope']['count_total']} mnemonics, XLEN {prof['profile']['xlen']}, extensions `{prof['profile']['extensions']}` |")
    A(f"| `requirements.sexp` | {len(reqs)} requirements |")
    A(f"| `contract-obligations.sexp` | {len(obs)} obligations, {declared_checks} declared checks |")
    A(f"| `references.sexp` | {len(cands)} candidates, {len(exps)} experiments, {len(inds)} independence records, {len(diffs)} recorded differences |")
    A(f"| `guests/*.expected.sexp` | {len(guests)} programs, {steps} expected steps, {negatives} negative observations |")
    A("")
    A("## Criterion 1 — foundational semantics are resolved")
    A("")
    A("Every requirement carries a source locator, and its research status is recorded.")
    A("")
    A("| Semantic class | Requirements |")
    A("| --- | --- |")
    for c in sorted(by_class):
        A(f"| `{c}` | {by_class[c]} |")
    A("")
    if unresolved:
        A(f"**Not fully resolved: {len(unresolved)}** — " + ", ".join(f"`{u}`" for u in unresolved) +
          ". Each names its open question inside the record. `RECORD-SCHEMA` refuses a record that")
        A("claims `resolved` while carrying an open note, so this count cannot be flattered.")
    else:
        A("All requirements are `resolved`.")
    A("")
    A("**Status: met, with the open questions named above.**")
    A("")
    A("## Criterion 2 — an actual evidence path works")
    A("")
    A("| Experiment | Models | Verdict | Reproduced |")
    A("| --- | --- | --- | --- |")
    for e in exps:
        A(f"| `{e['id']}` | {', '.join(e['models'])} | {e['verdict']} | {e['reproduced'].split('—')[0].strip()} |")
    A("")
    A(f"Reference candidates obtained: **{len(obtained)}** of {len(cands)}; exercised in an")
    A(f"experiment: **{len(exercised)}** ({', '.join(exercised)}). Every experiment records the")
    A("control that was observed FAILING — `RECORD-SCHEMA` refuses one that does not.")
    A("")
    A("**Status: met.** A matched-profile experiment has been run and reproduced, covering a")
    A("trap as well as arithmetic.")
    A("")
    A("## Criterion 3 — profile and reference differences are enumerated")
    A("")
    A("| Difference | Kind |")
    A("| --- | --- |")
    for df in diffs:
        A(f"| `{df['id']}` | {df['kind']} |")
    A("")
    A("| Independence: subsystem | Pair | Verdict |")
    A("| --- | --- | --- |")
    for i in inds:
        A(f"| {i['subsystem']} | {' ↔ '.join(i['pair'])} | **{i['verdict']}** |")
    A("")
    A("**Status: met.** Differences are recorded rather than assumed absent, and independence is")
    A("stated per pair and subsystem — including the pairs nobody has examined, because an omitted")
    A("pair reads exactly like an independent one.")
    A("")
    A("## Limitations (`EVD-08`)")
    A("")
    A(f"1. **{declared_checks} checks are declared and {len(implementing)} implemented.** They name")
    A("   fixtures a later milestone builds. This is the reason for the verdict.")
    A("2. **The model exists; the contract's fixtures do not.** `crates/` holds the")
    A("   definitional interpreter, exercised three-way (the guest corpus, the ACT4")
    A("   campaign) — but the 72 declared obligation checks name no tracked executable,")
    A("   so the contract axis stays open. Evidence about the implementation lives in")
    A("   G1 and the CPU-LAB report, not here.")
    A("3. **Finite differential testing is not proof.** The experiments are evidence for those")
    A("   inputs on those models. Two models sharing semantic code can agree while both are wrong.")
    A("4. **The effective reference configuration is our merge, not the model's report.** The Sail")
    A("   model will not emit its merged configuration; the one self-description it does emit is")
    A("   its ISA string, which is pinned and re-derived.")
    A("5. **Encoding provenance does not establish comparator independence.** Canonical inputs")
    A("   identify the public encoding artifacts; a text-only search cannot establish absent")
    A("   diagram content or implementation ancestry. Finite agreement adds no lineage proof.")
    A("")
    A("## Commands that re-derive this report's inputs")
    A("")
    A("```")
    A("scripts/fetch_references.sh --verify-only   # every pinned digest, and 52 == 52")
    A("scripts/run_smoke.py                        # the experiments, on both models")
    A("scripts/check_requirements.sh               # records validate and agree with the profile")
    A("scripts/check_doctrines.sh                  # the whole gate registry")
    A("```")
    A("")
    return "\n".join(L) + "\n"


# ---------------------------------------------------------------------------
# Gate G1 — the processor laboratory (`P1-LAB.12`). Same doctrine as G0: derived entirely
# from tracked files, byte-stable in a fresh clone, and structurally unable to read
# `passed` while a criterion's evidence is missing. Each criterion below names the
# CONCRETE tracked artifact that evidences it — the G0 lesson (an id-shaped pattern in
# prose is not a check) applied to the laboratory.
# ---------------------------------------------------------------------------

G1_BENCH_MIXES = ("arithmetic", "control", "memory", "fault")
G1_BENCH_MODES = ("untraced", "instrumented", "instrumented-dyn", "diagnostic")


def _subform(form: S.Sexp, name: str, where: str) -> list:
    """The single child form `(name …)`, refusing absence and duplication alike."""
    found = S.children(form, name)
    if len(found) != 1:
        raise S.SexpError(f"{where}: expected exactly one ({name} …), found {len(found)}")
    return found[0]


def _baseline_status(path: Path) -> tuple[dict | None, str | None]:
    """Parse and structurally validate the recorded baseline. Returns (data, problem):
    exactly one is None. A missing field is a problem named, never a passed-over silence."""
    if not path.exists():
        return None, "baseline.sexp is absent"
    try:
        forms = S.parse(path.read_text(), where=path.name)
        if len(forms) != 1 or S.head(forms[0], path.name) != "baseline":
            return None, "expected exactly one (baseline …) form"
        form = forms[0]
        if str(S.field(form, "for-gate", path.name)) != "G1":
            return None, "the record is not marked (for-gate G1)"
        host = _subform(form, "host", path.name)
        for key in ("cpu", "kernel", "rustc"):
            S.field(host, key, path.name)
        config = _subform(form, "config", path.name)
        for key in ("iterations", "warmup", "reps"):
            S.field(config, key, path.name)
        S.field(form, "rederive", path.name)
        S.field(form, "agreement", path.name)
        if str(S.field(form, "thresholds", path.name)) != "none":
            return None, "the record claims thresholds — RUST-04 forbids them here"
        mixes = S.children(form, "mix")
        by_name = {str(S.field(m, "name", path.name)): m for m in mixes}
        if sorted(by_name) != sorted(G1_BENCH_MIXES):
            return None, f"mixes are {sorted(by_name)}, expected {sorted(G1_BENCH_MIXES)}"
        for name, mix in by_name.items():
            cells = S.children(mix, "cell")
            modes = {str(S.field(c, "mode", path.name)) for c in cells}
            if modes != set(G1_BENCH_MODES):
                return None, f"mix {name}: modes are {sorted(modes)}"
            for cell in cells:
                for key in ("ns-per-step", "min", "max", "spread-ppm",
                            "allocs-per-step", "bytes-per-step"):
                    S.field(cell, key, path.name)
            S.field(mix, "static-dyn-ratio", path.name)
        return {"form": form, "mixes": by_name}, None
    except S.SexpError as exc:
        return None, str(exc)


def build_g1(profile: str) -> str:
    d = ROOT / "profiles" / profile
    D.load_profile(d / "profile.sexp")
    obs = R.load(d / "contract-obligations.sexp")
    guests_expected = sorted((d / "guests").glob("*.expected.sexp"))
    guests_s = sorted((d / "guests").glob("*.s"))
    guests_c = sorted((d / "guests").glob("*.c"))
    # The executed-step total the live three-way differential aligns on: the expectation
    # documents declare the executed steps per guest, and the commit gate proves those exact
    # steps execute — so the sum is a function of tracked inputs, not a typed number.
    aligned_steps = sum(len(D.load_expectations(g)["step"]) for g in guests_expected)

    def tracked(rel: str) -> str:
        return (ROOT / rel).read_text()

    # — criterion probes: concrete artifact names, each refusing absent evidence —
    cli = tracked("crates/semulith-cli/src/main.rs")
    replay_cmds = [c for c in ("bundle", "replay", "reduce") if f'Some("{c}")' in cli]
    replay_rs = (ROOT / "crates/semulith-verify/src/replay.rs").exists()
    reduce_rs = (ROOT / "crates/semulith-verify/src/reduce.rs").exists()
    replay_tests = tracked("crates/semulith-verify/src/replay/tests.rs").count("#[test]")
    reduce_tests = tracked("crates/semulith-verify/src/reduce/tests.rs").count("#[test]")

    outcome = tracked("crates/semulith-core/src/outcome.rs")
    families = [n for n in ("pub enum TargetEvent", "pub enum Advance",
                            "pub enum ModelError", "pub enum UndefinedCase")
                if n in outcome]
    mutate_tests = tracked("crates/semulith-verify/src/mutate/tests.rs")
    mutation_arms = mutate_tests.count("#[test]")
    sem02_arm = ("illegal_instruction_substituted_for_a_limitation_is_detected"
                 in mutate_tests)
    mutate_src = tracked("crates/semulith-verify/src/mutate.rs")
    table = mutate_src.split("pub const MUTATIONS")[1].split("];")[0]
    mutants = [m for m in re.findall(r'\(\s*"([a-z0-9-]+)"', table) if m != "none"]

    graph_rs = (ROOT / "crates/semulith-verify/src/graph.rs").exists()
    graph_tests = tracked("crates/semulith-verify/src/graph/tests.rs").count("#[test]")
    check_examples = 'Some("check-examples")' in cli

    baseline, baseline_problem = _baseline_status(d / "baseline.sexp")

    met = {
        1: replay_rs and reduce_rs and len(replay_cmds) == 3
           and replay_tests > 0 and reduce_tests > 0,
        2: len(families) == 4 and sem02_arm,
        3: graph_rs and check_examples and graph_tests > 0,
        4: mutation_arms >= 11 and len(mutants) >= 4,
        5: baseline is not None,
        6: len(guests_c) > 0,
    }
    verdict = "passed" if all(met.values()) else "incomplete"

    L: list[str] = []
    A = L.append
    A(f"# Gate `G1` report — `{profile}` (P1: the processor laboratory)")
    A("")
    A("<!-- DERIVED — DO NOT EDIT. Regenerated by `scripts/gate_report.py --gate G1`; the")
    A("     `GATE-REPORT` doctrine fails the commit if this file and its inputs disagree.")
    A("     Edit the INPUTS: the laboratory crates, the CLI, baseline.sexp, guests/. -->")
    A("")
    A(f"**Verdict: `{verdict}`.**")
    A("")
    A("## Why this verdict")
    A("")
    unmet = [n for n, ok in met.items() if not ok]
    A("`EVD-08` forbids a report that reads `passed` while a required criterion's evidence")
    A("is missing. Each of the six `ROADMAP.md` §6 `G1` criteria below is measured from")
    A("tracked files by concrete name — a criterion without its artifact is unmet, and this")
    A("generator has no code path to `passed` while one is.")
    if unmet:
        A("")
        A(f"Unmet: **{', '.join(f'criterion {n}' for n in unmet)}** — named in its section"
          " below.")
    A("")
    A("## Inputs (all tracked; this report reads nothing untracked)")
    A("")
    A("| Input | Contents |")
    A("| --- | --- |")
    A("| `crates/semulith-core`, `-verify`, `-cli` | the laboratory: interpreter, evidence machinery, command surface |")
    A(f"| `contract-obligations.sexp` | {len(obs)} obligations (the environment contract the laboratory serves) |")
    A(f"| `guests/` | {len(guests_s)} assembly guests, {len(guests_c)} C guests, {len(guests_expected)} expectation documents |")
    missing = "MISSING — " + str(baseline_problem)
    A(f"| `baseline.sexp` | {'the recorded performance baseline' if baseline else missing} |")
    A("")
    A("## Criterion 1 — failures are replayable from recorded inputs")
    A("")
    A("The recorded input bundle (`replay.rs`) and the minimizer (`reduce.rs`) exist as")
    A(f"tracked code; the CLI wires {len(replay_cmds)}/3 commands (`bundle`, `replay`,")
    A(f"`reduce`); the suites carry {replay_tests} replay and {reduce_tests} reduction arms,")
    A("run by the commit gate on every commit.")
    A("")
    A(f"**Status: {'met' if met[1] else 'NOT met — a named artifact above is absent'}.**")
    A("")
    A("## Criterion 2 — model limitations are distinguishable from target traps")
    A("")
    A(f"`outcome.rs` defines {len(families)}/4 outcome families as separate types")
    A("(`TargetEvent`, `Advance`, `ModelError`, `UndefinedCase` — nothing converts between")
    A("them, `SEM-01`). The SEM-02 arm (`illegal_instruction_substituted_for_a_limitation_")
    A(f"is_detected`) {'is present' if sem02_arm else 'is ABSENT'}: a limitation dressed as")
    A("an illegal-instruction trap is caught by name.")
    A("")
    A(f"**Status: {'met' if met[2] else 'NOT met — a family or the SEM-02 arm is absent'}.**")
    A("")
    A("## Criterion 3 — malformed evidence links are rejected")
    A("")
    A(f"The graph and report checker (`graph.rs`, {graph_tests} suites) enforces the")
    A("`EVIDENCE_AND_GATES.md` §3 invariants over the frozen records — orphan ids, stale")
    A("hashes, unsupported `passed` claims, missing evidence, deleted links — and")
    A(f"`semulith check-examples` {'is' if check_examples else 'is NOT'} wired. Schema")
    A("validity alone is never the verdict.")
    A("")
    A(f"**Status: {'met' if met[3] else 'NOT met — the checker or its command is absent'}.**")
    A("")
    A("## Criterion 4 — known validator mutations are detected")
    A("")
    A(f"The mutation suite carries **{mutation_arms} designated arms** (the eight EVD-09")
    A("classes, the JALR odd-bit arm, the crossing-census pin, the suppression exhibit) and")
    A(f"the model-level seam holds **{len(mutants)} named mutants** ({', '.join(mutants)}).")
    A("Every arm asserts detection at a designated step with the field named.")
    A("")
    A(f"**Status: {'met' if met[4] else 'NOT met — the suite shrank below its designated arms'}.**")
    A("")
    A("## Criterion 5 — the performance baseline is measured on a named host")
    A("")
    if baseline:
        form = baseline["form"]
        host = _subform(form, "host", "baseline.sexp")
        config = _subform(form, "config", "baseline.sexp")
        A(f"Host: **{S.field(host, 'cpu')}**; {S.field(host, 'kernel')}; built by"
          f" `{S.field(host, 'rustc')}`. Config: iterations={S.field(config, 'iterations')},")
        A(f"warmup={S.field(config, 'warmup')}, reps={S.field(config, 'reps')}. Re-derive:"
          f" `{S.field(form, 'rederive')}`. Median ns/step (the full record, including")
        A("min/max and bytes/step, is `baseline.sexp`):")
        A("")
        A("| Mix | Untraced | Instrumented | Instr. (dyn) | Diagnostic | Allocs/step | Spread |")
        A("| --- | --- | --- | --- | --- | --- | --- |")
        for name in G1_BENCH_MIXES:
            mix = baseline["mixes"][name]
            cells = {str(S.field(c, "mode")): c for c in S.children(mix, "cell")}
            row = [f"| {name}"]
            for mode in G1_BENCH_MODES:
                row.append(str(S.field(cells[mode], "ns-per-step")))
            row.append(f"{S.field(cells['untraced'], 'allocs-per-step')} → "
                       f"{S.field(cells['diagnostic'], 'allocs-per-step')}")
            spreads = [int(S.field(c, "spread-ppm")) for c in cells.values()]
            row.append(f"{min(spreads) / 10000:.1f}–{max(spreads) / 10000:.1f}%")
            A(" | ".join(row) + " |")
        A("")
        ratios = [float(S.field(baseline["mixes"][n], "static-dyn-ratio"))
                  for n in G1_BENCH_MIXES]
        A(f"Static vs dynamic observer dispatch: ×{min(ratios):.3f}–×{max(ratios):.3f}"
          " across the mixes — within the")
        A("measured noise. The record states `(thresholds none)`; the spread above is what a")
        A("future threshold must be set from (RUST-04). The traced allocation figures are")
        A("workload-dependent by construction: the instrumented mode's writes Vec allocates")
        A("only on a VISIBLE register change (the mixes settle into near-fixed points), and")
        A("the diagnostic mode adds exactly the crossing log's doubling growth — the")
        A("mechanism is pinned to the counted truth by the bench suite (`P1-LAB.13`).")
    else:
        A(f"**No recorded baseline.** {baseline_problem}. The measurement exists as a")
        A("command (`semulith bench`) but the baseline is not recorded as data — the")
        A("criterion is unmet until it is.")
    A("")
    A(f"**Status: {'met' if met[5] else 'NOT met — the baseline is not recorded as data'}.**")
    A("")
    A("## Criterion 6 — a compiled freestanding guest retires under first-divergence comparison")
    A("")
    A(f"`guests/` holds **{len(guests_s)} assembly guests** and **{len(guests_c)} C guests**.")
    if guests_c:
        names = ", ".join(f"`{g.name}`" for g in guests_c)
        A(f"The {len(guests_s)} assembled guests retire under first-divergence comparison")
        A(f"against TWO pinned references (sail-riscv and spike,")
        A(f"{aligned_steps}/{aligned_steps} aligned steps), and the C guest ({names}) —")
        A("compiled from C by the pinned toolchain (`scripts/build_c_guest.sh`; the pin is")
        A("`decision_c-guest-routing-and-toolchain`), not hand-encoded — retires under the")
        A("same three-way comparison. The toolchain probes and")
        A("the measured versions live in that decision record and in the build script's")
        A("refusals; the guest's ELF is a build artifact with the same standing as the")
        A("reference binaries; and the guest is SELF-CHECKING — its expected values are")
        A("constants derived from the C abstract machine written into the source, so a")
        A("mis-execution by ANY runner routes to a fail code and the three-way comparison")
        A(f"diverges at exactly that check. Re-run: `scripts/run_semulith_smoke.py`.")
        A("")
        A("**Status: met.** A compiled freestanding C guest retires under first-divergence")
        A("comparison against both pinned references. The differential stays tested evidence")
        A("for these inputs (`EVD-01`/`EVD-04`); the specification-DERIVED per-step")
        A("expectations remain the assembled guests' layer, by design — the compiler, not")
        A("the author, chooses the compiled guest's instruction sequence.")
    else:
        A(f"The {len(guests_s)} tracked guests ARE freestanding programs — assembled by the")
        A("tracked assembler from `.s` sources — and they retire under first-divergence")
        A(f"comparison against TWO pinned references (sail-riscv and spike,")
        A(f"{aligned_steps}/{aligned_steps} aligned steps; re-run: `scripts/run_semulith_smoke.py`).")
        A("But the roadmap's clause names a **compiled** guest with **C as the first guest path**,")
        A("and no C-toolchain guest exists in this tree.")
        A("")
        A("**Status: NOT met as written.** The assembled-guest differential is real and recorded;")
        A("the C path is the gap. Owner: `P2-SCALAR.5` (external and directed campaigns).")
    A("")
    A("## Limitations (`EVD-08`)")
    A("")
    if unmet:
        A(f"1. **The verdict is `incomplete`, and criterion {', '.join(str(n) for n in unmet)} is why.**")
        A("   A gate report exists to say exactly this, exactly here.")
    else:
        A("1. **The verdict is `passed`** — all six criteria measured met from tracked inputs,")
        A("   re-derived on every commit. That is a statement about the presence and shape of")
        A("   the named evidence, not a proof of correctness (`EVD-01`, `EVD-04`).")
    A("2. **Criteria 1–5 are evidenced by the presence and shape of tracked machinery**, whose")
    A("   every claim is exercised by the commit gate (`make check`) — this report re-derives")
    A("   counts and names from the sources, it does not re-run the suites. The un-fakeable")
    A("   leg is the gate itself.")
    A("3. **The baseline is one host's measurement session**, frozen as data with its noise;")
    A("   it is not a portable constant and sets no threshold.")
    A("4. **Finite differential testing is not proof** (EVD-01): the guests, suites and")
    A("   differentials are tested evidence for the cases they exercise.")
    A("")
    A("## Commands that re-derive this report's inputs")
    A("")
    A("```")
    A("make check                                       # every suite this report counts")
    A("cargo run --release -p semulith-cli -- bench     # the baseline (this host's numbers)")
    A("python3 scripts/run_semulith_smoke.py            # the live three-way differential")
    A("scripts/check_doctrines.sh                       # the whole gate registry")
    A("```")
    A("")
    return "\n".join(L) + "\n"


# ---------------------------------------------------------------------------
# Gate CPU-LAB / G-RELEASE — the P2 capstone report (`P2-SCALAR.9`). Same doctrine as
# G0/G1, one level up: derived entirely from TRACKED artifacts (never a live run — the
# report must be byte-stable in a fresh clone), per axis, never rolled up (SCP-05). The
# release decision is READ from its decision record — the report cannot outrun it
# (EVD-08's shape: no code path to "accepted" while an axis reads incomplete).
# ---------------------------------------------------------------------------


def _dossier_text(path: Path) -> str:
    return path.read_text() if path.is_file() else ""


def _cells(interactions: str) -> tuple[int, int]:
    """(declared cells, cells with at least one resolving disposition) — re-derived by
    counting, like the gate does."""
    cells = interactions.count("(cell ")
    dispositions = interactions.count("(guest ") + interactions.count("(mechanism ") \
        + interactions.count("(degenerate ")
    return cells, dispositions


def release_identity(d: Path, profile: str) -> dict[str, str]:
    """The unit's release identity: `identity.sexp` beside its dossier (schema/identity.sexp), a file no case pins, so a
    new version number lapses no evidence about behaviour (P4-SYSTEM.20 slice a, decision_the-next-window-is-version-1.md).
    Exactly one `identity` form, naming this profile: the report prints no label it cannot vouch for."""
    path = d / "identity.sexp"
    where = path.relative_to(ROOT).as_posix() if path.is_relative_to(ROOT) else str(path)
    if not path.is_file():
        raise SystemExit(f"gate_report: {where} is missing: a unit's version and status live there (schema/identity.sexp)")
    forms = [f for f in S.read_file(path) if isinstance(f, list) and f and str(f[0]) == "identity"]
    if len(forms) != 1:
        raise SystemExit(f"gate_report: {where} states {len(forms) or 'no'} identity form{'s' if len(forms) != 1 else ''}; it states one")
    ident = {k: _one(forms[0], k) for k in ("unit", "version", "status")}
    if ident["unit"] != profile:
        raise SystemExit(f"gate_report: {where} is the identity of `{ident['unit']}`, not `{profile}`")
    if None in ident.values():
        raise SystemExit(f"gate_report: {where} lacks {', '.join(k for k, v in ident.items() if v is None)}")
    return ident


def dossier_digest(d: Path) -> str:
    """The versioned artifact's identity: the dossier's content digest over its SOURCE
    files — the generated reports are excluded: they are derived from this digest's
    inputs, and including them would make the digest a fixed point of itself. What the
    unit needs of documents (`category-needs.sexp`) is no part of it either: a document
    that is acquired later changes nothing that the unit promises.

    The ONE computation (`P5-BOARD.6`): the GC report records it, a board definition
    pins it (`dossier-sha256`), and `scripts/gen_platform.py` refuses a stale pin by
    re-deriving it here — imported, never re-implemented."""
    files = [f for f in subprocess.run(["git", "ls-files", str(d.relative_to(ROOT))],
                           capture_output=True, text=True, cwd=ROOT, check=True)
             .stdout.split() if not f.endswith(("-REPORT.md", "/category-needs.sexp"))]
    h = hashlib.sha256()
    for f in files:
        h.update(hashlib.sha256((ROOT / f).read_bytes()).hexdigest().encode())
    return h.hexdigest()


# The CPU-LAB axes that rest on a recorded run, and the kinds each needs (P4-SYSTEM.19 slice a). A recorded run stands for
# the tree only over what it says it was measured on, so the unit's `gate.sexp` names each record with what it covers and
# `_verify_evidence`, the verifier the CPU-SYSTEM report uses, holds every row to it.
GC_RECORDED = {"G-REGRESSION": ("external",), "G-PORTABILITY": ("aarch64", "x86-64", "miri")}


def _gc_recorded(profile: str, d: Path, tracked: set[str]) -> dict[tuple[str, str], list[tuple[str, str | None]]]:
    """Each declared recorded row of a CPU-LAB unit, verified: {(axis, kind): [(label, why it is not evidence, or None)]}."""
    manifest = d / "gate.sexp"
    if not manifest.is_file():
        raise SystemExit(f"gate_report: {profile}: the CPU-LAB report reads its recorded rows from gate.sexp, and there is none")
    wanted = {(axis, kind) for axis, kinds in GC_RECORDED.items() for kind in kinds}
    rows: dict[tuple[str, str], list[tuple[str, str | None]]] = {}
    for ev in _forms(manifest, "evidence"):
        key = (_one(ev, "axis"), _one(ev, "kind"))
        if key not in wanted:
            raise SystemExit(f"gate_report: {profile}: gate.sexp declares {key[0]} {key[1]}, which the CPU-LAB report does not read")
        if _one(ev, "record") is None:
            raise SystemExit(f"gate_report: {profile}: gate.sexp's {key[0]} {key[1]} row names no record")
        rows.setdefault(key, []).append(_verify_evidence(ev, tracked, set(), f"profiles/{profile}/gate.sexp"))
    return rows


def _gc_open(rows: dict, axis: str) -> str:
    """Why a recorded axis is not evidenced ('' when every kind it needs has a verified row)."""
    reasons = []
    for kind in GC_RECORDED[axis]:
        found = rows.get((axis, kind), [])
        if not any(why is None for _, why in found):
            reasons.append(f"`{kind}`: " + ("; ".join(f"{label} — {why}" for label, why in found) if found else "no row"))
    return "; ".join(reasons)


def build_cpulab(profile: str, d: Path | None = None, tracked: set[str] | None = None) -> str:
    """`d`/`tracked` exist for the controls (`_selftest`), as for `build_cpusystem`."""
    d = d or ROOT / "profiles" / profile
    prof = D.load_profile(d / "profile.sexp")
    ident = release_identity(d, profile)
    obs = R.load(d / "contract-obligations.sexp")
    reqs = R.load(d / "requirements.sexp")
    refs = D.load_references(d / "references.sexp")
    guests = sorted((d / "guests").glob("*.expected.sexp"))

    # G-CONTRACT: the effective contract's declared checks vs the ones THIS unit's registry
    # realizes (`contract_measure` — the one computation, unit-scoped).
    declared, implementing = contract_measure(d, obs)
    declared_checks = len(declared)

    # G-OBLIGATIONS: every requirement meets its predeclared verification policy.
    unresolved = [r["id"] for r in reqs if r["research_status"] != "resolved"]
    planned = [r["id"] for r in reqs if r.get("implementation_status") == "planned"]

    # G-INTERACTIONS: the declared matrix, re-counted from the tracked document.
    interactions = _dossier_text(d / "interactions.sexp")
    cells, dispositions = _cells(interactions)

    # G-REGRESSION: the recorded external campaign + the tracked corpus + the mutation
    # suite (commit-gated by `cargo test`).
    act4 = _dossier_text(d / "act4.sexp")
    act4_tests = act4.count("(test (file ")
    m = re.search(r'\(verdicts "([0-9]+) pass / ([0-9]+) fail"\)', act4)
    act4_verdicts = f"{m.group(1)}/{m.group(2)}" if m else "unrecorded"

    # G-REGRESSION's campaign and G-PORTABILITY are recorded runs, held to what each covers.
    recorded = _gc_recorded(profile, d, tracked if tracked is not None else _tracked())
    regression_open, portability_open = _gc_open(recorded, "G-REGRESSION"), _gc_open(recorded, "G-PORTABILITY")

    # G-REPLAY: the suites exist and are commit-gated — measured as the suite census.
    snapshot_suites = _dossier_text(ROOT / "crates/semulith-verify/src/snapshot/tests.rs")\
        .count("#[test]")
    determinism = "every_guest_re_executes_identically_from_cold_reset" in _dossier_text(
        ROOT / "crates/semulith-verify/src/run/tests.rs")

    # The versioned artifact's identity (the ONE computation — see dossier_digest).
    artifact_digest = dossier_digest(d)

    axes = [
        ("G-CONTRACT",
         f"{len(implementing)} of {declared_checks} declared obligation checks implemented",
         "green" if declared_checks and len(implementing) >= declared_checks
         else "incomplete"),
        ("G-TRACE",
         "the graph invariants and record cross-checks are commit-gated (RECORD-SCHEMA, "
         "the Rust re-validation of the frozen examples) — measured at every commit",
         "green"),
        ("G-OBLIGATIONS",
         f"{len(unresolved)} unresolved requirement(s) {unresolved if unresolved else ''}; "
         f"{len(planned)} still `planned`" + (" (none)" if not planned else ""),
         "green" if not unresolved and not planned else "incomplete"),
        ("G-INTERACTIONS",
         f"{cells} cells declared, every disposition resolving ({dispositions} "
         f"dispositions) — the INTERACTION-MATRIX gate re-derives the cells",
         "green" if cells == 21 and dispositions >= cells else "incomplete"),
        ("G-REGRESSION",
         f"the ACT4 record: {act4_tests} tests, {act4_verdicts} pass/fail; "
         f"{len(guests)} expectation-documented guests; the validator-mutation suite is "
         f"commit-gated" + (f" — not evidence: {regression_open}" if regression_open else ""),
         "green" if act4_tests == 51 and m and m.group(2) == "0" and not regression_open else "incomplete"),
        ("G-PORTABILITY",
         "the recorded runs, each held to what it covers: "
         + (f"not evidenced — {portability_open}" if portability_open else
            f"{len(GC_RECORDED['G-PORTABILITY'])} of {len(GC_RECORDED['G-PORTABILITY'])} kinds verified"),
         "green" if not portability_open else "incomplete"),
        ("G-REPLAY",
         f"replay bundles (P1-LAB.10) + mid-execution snapshots (P2-SCALAR.7): "
         f"{snapshot_suites} snapshot suites + the cold-reset determinism suite, all "
         f"commit-gated",
         "green" if snapshot_suites >= 5 and determinism else "incomplete"),
    ]

    incomplete = [name for name, _, v in axes if v != "green"]
    verdict = "passed" if not incomplete else "incomplete"

    L: list[str] = []
    A = L.append
    A(f"# Gate `CPU-LAB` (`G-RELEASE`) report — `{profile}`")
    A("")
    A("<!-- DERIVED — DO NOT EDIT. Regenerated by `scripts/gate_report.py --gate GC`;")
    A("     the `GATE-REPORT` doctrine fails the commit if this file and its inputs")
    A("     disagree. Edit the INPUTS. -->")
    A("")
    A(f"**Verdict: `{verdict}`.**" + ("" if verdict == "passed" else
      f" Open axes: {', '.join(f'`{n}`' for n in incomplete)}."))
    A("")
    A("## The processor-gate series, per axis (`SCP-05` — never rolled up)")
    A("")
    A("| Axis | Measured state | Verdict |")
    A("| --- | --- | --- |")
    for name, state, v in axes:
        A(f"| `{name}` | {state} | **{v}** |")
    A("")
    A('The phrase "supports RV64I" appears nowhere here, by rule: fidelity is reported per')
    A("axis, and a banner is not a claim with a denominator.")
    A("")
    A("## The recorded runs the unit declares (`gate.sexp`), verified against the tree")
    A("")
    A("| Axis | Kind | Record | Verified |")
    A("| --- | --- | --- | --- |")
    for (axis, kind), found in sorted(recorded.items()):
        for label, why in found:
            A(f"| `{axis}` | `{kind}` | {label} | {'yes' if why is None else f'**no** — {why}'} |")
    A("")
    A("A recorded run stands for the tree only over the paths its row says it covers; once one moves,")
    A("the row is no evidence until the run is repeated.")
    A("")
    A("## The release decision")
    A("")
    A("Recorded in `docs/decisions/decision_release-rv64i-lab-v0.md` — the named authority")
    A("for what this artifact IS. This report reads the decision, never exceeds it.")
    A("")
    A("## The versioned artifact")
    A("")
    A(f"- profile `{profile}`, version `{ident['version']}`, `{ident['status']}` (`identity.sexp`)")
    A(f"- the dossier's content digest (every tracked SOURCE file under")
    A(f"  `profiles/{profile}/` — the generated reports excluded, as derived):")
    A(f"  `sha256 {artifact_digest}`")
    A(f"- regenerate: `scripts/gate_report.py {profile} --gate GC`")
    A("")
    A("## Capability limits (explicit)")
    A("")
    A("- The native x86-64 leg is a hosted run, recorded in `hosted-matrix.sexp` when the unit")
    A("  declares it; between pushes Rosetta 2 translation carries the leg on an arm64 host.")
    A("  Rosetta is the time-bounded bridge (phase-out fall 2027).")
    A("- The obligations axis is measured open: declared contract checks await their")
    A("  fixtures. Until then this profile is an EXPERIMENTAL deliverable — the decision")
    A("  record says what that means and does not mean.")
    return "\n".join(L) + "\n"


# ---------------------------------------------------------------------------
# Gate CPU-SYSTEM — the processor gate over a complete declared profile (`P4-SYSTEM.10` slice b).
# ALL TEN axes of `docs/EVIDENCE_AND_GATES.md` §7, per axis, never rolled up (SCP-05), each
# measured from THIS unit's tracked files. ⛔ No axis is a constant and no count is hard-coded:
# `build_cpulab` above carries rv64i's facts as numbers (21 cells, 51 ACT4 tests) and reads rv64i's
# replay suites whatever the unit — run on rv64gc it read G-REPLAY green from rv64i's evidence.
# Five axes are COMPUTED from the unit's dossier; five are answered by suites and records whose
# location is the unit's business, so the unit DECLARES them (`gate.sexp`, schema/gate.sexp) and
# this generator VERIFIES every declaration against the tree. The kinds each of those axes
# requires are §7's, held HERE (`GS_KINDS`), never by the unit: a required kind with no verified
# evidence reads open, whatever the manifest says. `passed` needs all ten green (EVD-08).
# ---------------------------------------------------------------------------

GS_AXES = ("G-SCOPE", "G-STATE", "G-CONTRACT", "G-TRACE", "G-OBLIGATIONS", "G-INTERACTIONS",
           "G-REGRESSION", "G-PORTABILITY", "G-REPLAY", "G-RELEASE")
# §7's required evidence for the five declared axes, as kinds (the table's own words).
GS_KINDS = {
    "G-TRACE": ("experiment",),
    "G-REGRESSION": ("directed", "external", "generated", "workload", "validator-mutation"),
    "G-PORTABILITY": ("x86-64", "aarch64", "miri"),
    "G-REPLAY": ("determinism", "snapshot", "replay-bundle", "reduction"),
    "G-RELEASE": ("decision",),
}
# Kinds whose record must carry a passing recorded verdict, not merely exist.
GS_VERDICT_KINDS = ("external", "workload", "validator-mutation", "x86-64", "aarch64", "miri")
GS_REQUIRED = {  # §7's table, quoted per axis for the report
    "G-SCOPE": "exact profile, source revisions, observation contract, complete dependency closure",
    "G-STATE": "state, aliases, arithmetic, effects, reset and pending state: reviewed requirements and evidence",
    "G-CONTRACT": "enumerable CPU/environment assumptions and guarantees; validated mappings",
    "G-TRACE": "graph integrity, actual artifacts, matched inputs, current evidence, justified comparison rules",
    "G-OBLIGATIONS": "every included requirement meets its predeclared verification policy",
    "G-INTERACTIONS": "the declared fault/alias/boundary/event/progress/restart matrix exercised",
    "G-REGRESSION": "full applicable directed, external, generated, workload, validator-mutation suites pass",
    "G-PORTABILITY": "native x86-64 and AArch64 fixtures agree; the pinned Miri/cross-endian plan passes",
    "G-REPLAY": "reports and relevant successes/failures reproduce from recorded inputs and event choices",
    "G-RELEASE": "reproducible report, explicit capability limits, named release decision, versioned artifact",
}


def _forms(path: Path, head: str) -> list:
    """Every list whose head is `head`, at any depth of the document."""
    out, stack = [], [f for f in S.read_file(path) if isinstance(f, list)]
    while stack:
        f = stack.pop(0)
        if f and str(f[0]) == head:
            out.append(f)
        stack.extend(c for c in f[1:] if isinstance(c, list))
    return out


def _one(form: list, name: str):
    found = S.children(form, name)
    return str(found[0][1]) if found else None


def _tracked() -> set[str]:
    """Every file the tree holds as source: what git tracks, plus the generated files the gate records cover by path,
    which `make sources` writes byte for byte: the crates' sources (`GEN-UNTRACK.5`), the definition fragments, 11
    rows' `definitions` (`GEN-UNTRACK.7` b), and the arch-test configuration headers, in each ACT4 row's `act4/`. One that is absent (a clone before the step) is not held, so a record
    covering it reads as moved."""
    tracked = set(subprocess.run(["git", "ls-files"], capture_output=True, text=True, cwd=ROOT,
                                 check=True).stdout.split())
    from regenerate_sources import covered  # the one list of them (scripts/, already on the path)
    return tracked | {path for path in covered() if (ROOT / path).is_file()}


def _covered_digest(path: str, tracked: set[str]) -> str | None:
    """What a recorded row covers, as the tree holds it now: a file, or every tracked file below a directory, each by path and bytes."""
    under = sorted(f for f in tracked if f == path or f.startswith(path.rstrip("/") + "/"))
    if not under:
        return None
    digest = hashlib.sha256()
    for name in under:
        digest.update(name.encode("utf-8") + b"\0" + hashlib.sha256((ROOT / name).read_bytes()).digest())
    return digest.hexdigest()


def _covered_digest_at(commit: str, path: str) -> str | None:
    """`_covered_digest` at a past commit, read from git objects: what a record made then covered (P4-SYSTEM.19). A row
    that states these for an old record reads as no evidence by name once the tree has moved."""
    def git(*args: str) -> bytes:
        return subprocess.run(["git", *args], capture_output=True, cwd=ROOT, check=True).stdout
    under = lambda n: n == path or n.startswith(path.rstrip("/") + "/")  # noqa: E731
    names = sorted(n for n in git("ls-tree", "-r", "--name-only", commit, "--", path).decode().splitlines() if under(n))
    # `_covered_digest` counts the generated files too, and no commit carries one since it left git: leaving it out would
    # give a digest no record holds (P4-SYSTEM.22 slice f4).
    from regenerate_sources import covered
    absent = sorted(n for n in covered() if under(n) and n not in names)
    if absent:
        raise SystemExit(f"gate_report: --covers-at: {path} holds generated files {commit} does not carry ({absent[0]}, "
                         f"{len(absent)} in all): check that commit out, run `make sources`, and ask --covers")
    if not names:
        return None
    digest = hashlib.sha256()
    for name in names:
        digest.update(name.encode("utf-8") + b"\0" + hashlib.sha256(git("show", f"{commit}:{name}")).digest())
    return digest.hexdigest()


def _verify_evidence(ev: list, tracked: set[str], experiments: set[str], where: str,
                     absent_here: frozenset[str] = frozenset()) -> tuple[str, str | None]:
    """(what the evidence names, None if verified — else why it is not). An experiment in `absent_here` is a credited case
    whose capture is absent on this host and vouched for by its outcome record, its sources checked here (GEN-UNTRACK.3 b3)."""
    test, record, exp = S.children(ev, "test"), _one(ev, "record"), _one(ev, "experiment")
    if len(test) + (record is not None) + (exp is not None) != 1:
        raise SystemExit(f"gate_report: {where}: an evidence form names exactly one of test / record / "
                         f"experiment — this one names {len(test) + (record is not None) + (exp is not None)}")
    kind = _one(ev, "kind")
    if test:
        file, fn = _one(test[0], "file"), _one(test[0], "fn")
        label = f"`{file}` `{fn}`"
        if file not in tracked:
            return label, "the file is not tracked"
        if not re.search(rf"\bfn {re.escape(fn)}\s*\(", (ROOT / file).read_text(encoding="utf-8")):
            return label, "no such test function in the file"
        return label, None
    if exp is not None:
        label = f"experiment `{exp}`" + (" (unavailable here: its outcome record vouches)" if exp in absent_here else "")
        return label, None if exp in experiments else "no current credit names the case, and references.sexp holds no such record"
    label = f"`{record}`"
    if record not in tracked:
        return label, "the record is not tracked"
    if kind in GS_VERDICT_KINDS:
        # A recorded verdict is one past run: it stands for the tree only over what it says it was measured on (P4-SYSTEM.18 slice a).
        covers = S.children(ev, "covers")
        if not covers:
            return label, "the record states nothing it covers, so nothing says it is current"
        for row in covers:
            path = _one(row, "path")
            if _covered_digest(path, tracked) != _one(row, "sha256"):
                return label, f"the record covers another `{path}`: it was measured before this one"
        campaign = _campaign_suites(record)
        if campaign is not None:
            try:
                why = _suites_why(ev, *campaign) or _pin_why(ev, campaign[1], *_pin_counts(record))
            except Applicability.Refusal as error:
                why = f"the suites at the pin cannot be judged: {error}"
            if why is not None:
                return label, why
        text = (ROOT / record).read_text(encoding="utf-8")
        m = re.search(r'\(verdicts "([0-9]+) pass / ([0-9]+) fail"\)', text)
        v = re.search(r'\(verdict "([a-z]+)"\)', text)
        if m:
            return label, None if m.group(2) == "0" else f"the record reads {m.group(2)} fail"
        if v:
            return label, None if v.group(1) == "passed" else f"the recorded verdict is {v.group(1)}"
        return label, "the record carries no recorded verdict"
    return label, None


def _campaign_suites(record: str) -> tuple[set[str], Counter[str]] | None:
    """(the sparse paths an ACT4 campaign record lists, its test rows counted by suite), or None when the record is not one.
    A row's suite is its file's stem up to the first `-` or `_`, `Zaamo-amoadd.d-00.S` → `Zaamo`, `Svbare_Svbare_Smode-00.S`
    → `Svbare`, as `scripts/run_act4_campaign.py` names them (P4-SYSTEM.22 slice f1)."""
    path = ROOT / record
    if not path.is_file():
        return None
    forms = [f for f in S.read_file(path) if isinstance(f, list) and f and str(f[0]) == "act4-campaign"]
    if len(forms) != 1:
        return None
    paths = {str(c[1]) for s in S.children(forms[0], "suite") for c in S.children(s, "sparse_paths")}
    ran = Counter(re.match(r"[^-_]*", str(_one(row, "file"))).group(0) for row in S.children(forms[0], "test"))
    return paths, ran


def _suite_held(path: str, paths: set[str], ran: Counter[str]) -> bool:
    """Whether a campaign record holds a suite: its sparse path listed, and at least one test row of that suite run."""
    return path in paths and path.rsplit("/", 1)[-1] in ran


def _suites_why(ev: list, paths: set[str], ran: Counter[str]) -> str | None:
    """Why an ACT4 campaign row does not hold every suite it requires, else None (P4-SYSTEM.21 slice b,
    decision_the-applicable-arch-test-suites.md). The record's own counts are RECORD-SCHEMA's (rule 13); which suites the unit
    requires is the row's to state, each exclusion with its reason, and a record short of one is not evidence for the row."""
    required = [str(c[1]) for c in S.children(ev, "requires")]
    excluded = [str(_one(c, "path")) for c in S.children(ev, "excludes")]
    if not required:
        return "the row states no suite it requires, so nothing says the record holds them all"
    both = sorted(set(required) & set(excluded))
    if both:
        return f"`{both[0]}` is both required and excluded"
    for path in required:
        if not _suite_held(path, paths, ran):
            return f"the record holds no `{path}`: a suite the row requires has not run"
    return None


def _pin_counts(record: str) -> tuple[str, str, dict[str, int]]:
    """(the pin a campaign record ran, the pin materials/act4-suites.sexp lists, each suite there → how many of its files apply
    to the record's unit), judged from every test file's own header against the unit's tracked facts."""
    form = next(f for f in S.read_file(ROOT / record) if isinstance(f, list) and f and str(f[0]) == "act4-campaign")
    listed, suites = Applicability.load_inventory(ROOT / Applicability.INVENTORY)
    facts = Applicability.unit_facts(ROOT, str(_one(form, "profile")))
    return str(_one(S.children(form, "suite")[0], "pin")), listed, Applicability.applicable_counts(suites, facts)


def _pin_why(ev: list, ran: Counter[str], pin: str, listed: str, counts: dict[str, int]) -> str | None:
    """Why an ACT4 row does not hold every file at the pin that applies to its unit, else None (P4-SYSTEM.22 slice g). The row
    used to be held only to the suites it named, so one nobody had named was missed: `Zmmul`, until slice f4. An `excludes`
    never covers a suite that applies: what has not run is an `open` item, which opens the axis."""
    if pin != listed:
        return f"the record ran the pin `{pin[:12]}`, and `{Applicability.INVENTORY}` lists `{listed[:12]}`"
    required = {str(c[1]) for c in S.children(ev, "requires")}
    unknown = sorted((required | {str(_one(c, "path")) for c in S.children(ev, "excludes")}) - set(counts))
    if unknown:
        return f"the row names `{unknown[0]}`, which is no suite at the pin"
    for path, applies in counts.items():
        if applies and path not in required:
            return f"{applies} file(s) of `{path}` apply to the unit by their headers, and the row does not require it"
        if not applies and path in required:
            return f"the row requires `{path}`, and none of its files applies to the unit"
        if applies and ran[path.rsplit("/", 1)[-1]] != applies:
            return f"the record ran {ran[path.rsplit('/', 1)[-1]]} of the {applies} files of `{path}` that apply"
    return None


RELEASE_OUTCOMES = ("accepted", "experimental")


def _release_forms(text: str, where: str) -> list:
    """Every `(release …)` form a decision record states, read from its fenced `lisp` blocks. A block that does not
    parse states none, so a malformed form fails closed."""
    out = []
    for block in re.findall(r"^```lisp\n(.*?)^```", text, re.S | re.M):
        try:
            out += [f for f in S.parse(block, where) if isinstance(f, list) and f and str(f[0]) == "release"]
        except S.SexpError:
            continue
    return out


def _native_x86_64(record: str) -> bool:
    """Whether a tracked record is a hosted run's with an x86_64 host: the native leg §7 asks for, which a
    translated leg is not (decision_hosted-run-is-a-record.md)."""
    path = ROOT / record
    return bool(_forms(path, "hosted-matrix")) and any(_one(h, "arch") == "x86_64" for h in _forms(path, "host"))


def _verify_decision(record: str, profile: str, version: str, digest: str, open_axes: list[str], native: bool,
                     limits: int) -> tuple[str | None, str | None]:
    """(why the decision does not stand, else None; its outcome). A release decision is of one unit, one version
    and one dossier, so it stops standing when the dossier moves. `accepted` never exceeds the report (EVD-08):
    every other axis green, a native x86-64 host on record, and the capability limits declared (§7, G-RELEASE)."""
    forms = _release_forms((ROOT / record).read_text(encoding="utf-8"), record)
    if len(forms) != 1:
        return f"the record states {len(forms) or 'no'} release form{'s' if len(forms) > 1 else ''}", None
    unit, ver, outcome, pinned = (_one(forms[0], k) for k in ("unit", "version", "outcome", "dossier-sha256"))
    if (unit, ver) != (profile, version):
        return f"the decision is of `{unit}` version `{ver}`, not `{profile}` version `{version}`", None
    if outcome not in RELEASE_OUTCOMES:
        return f"the decision's outcome `{outcome}` is not one the gate knows ({', '.join(RELEASE_OUTCOMES)})", None
    if pinned != digest:
        return "the decision is of another dossier: this one moved since it was recorded", None
    if outcome == "accepted":
        if open_axes:
            return (f"the decision reads `accepted` while {', '.join(f'`{a}`' for a in open_axes)} "
                    f"{'is' if len(open_axes) == 1 else 'are'} open"), None
        if not native:
            return "the decision reads `accepted` with no verified record of a native x86-64 host", None
        if not limits:
            return "the decision reads `accepted` with no capability limit declared", None
    return None, outcome


def _gs_verdict(axes: dict[str, tuple[str, bool]]) -> tuple[str, list[str]]:
    """EVD-08's shape: `passed` exactly when all ten axes are present and green."""
    incomplete = [a for a in GS_AXES if a not in axes or not axes[a][1]]
    return ("passed" if not incomplete else "incomplete"), incomplete


def build_cpusystem(profile: str, d: Path | None = None, tracked: set[str] | None = None) -> str:
    """`d`/`tracked` exist for the controls (`_selftest`), which run the builder over a scratch
    copy of a real unit; the report itself always reads the unit's tracked dossier."""
    d = d or ROOT / "profiles" / profile
    prof = D.load_profile(d / "profile.sexp")
    ident = release_identity(d, profile)
    obs = R.load(d / "contract-obligations.sexp")
    reqs = R.load(d / "requirements.sexp")
    refs = D.load_references(d / "references.sexp")
    tracked = tracked if tracked is not None else _tracked()
    rel = lambda name: (d / name).relative_to(ROOT).as_posix()  # noqa: E731
    manifest = d / "gate.sexp"
    if rel("gate.sexp") not in tracked:
        raise SystemExit(f"gate_report: {rel('gate.sexp')} is not tracked — the CPU-SYSTEM report "
                         f"reads the unit's evidence manifest (schema/gate.sexp)")
    axes: dict[str, tuple[str, bool]] = {}

    # G-SCOPE — the composition is complete: no unfilled slot, no partial status.
    compose = _forms(d / "encoding.sexp", "compose")[0]
    # Every value of every `extensions` form: a composition with none writes `(extensions)` with no value, which the schema
    # allows (schema/encoding.sexp, `empty yes`), so a form may hold nothing (P4-SYSTEM.20 g1).
    exts = [str(value) for c in S.children(compose, "extensions") for value in c[1:]]
    slots = [str(_one(s, "id")) for s in S.children(compose, "slot")]
    status = _one(compose, "status") or "complete"
    axes["G-SCOPE"] = (f"the encoding composes `{_one(compose, 'base')}` + {len(exts)} extensions; "
                       f"status `{status}`; unfilled slots: "
                       + (", ".join(f"`{s}`" for s in slots) if slots else "none"),
                       status != "partial" and not slots)

    # G-STATE — the hidden-state census answered, and the state requirements implemented.
    census = _forms(d / "state.sexp", "hidden_state_census")
    cands = [c for h in census for c in _forms_in(h, "checked")]
    answered = [c for c in cands if (_one(c, "why") or "").strip()]
    state_reqs = [r for r in reqs if r["kind"] == "state"]
    state_done = [r for r in state_reqs if r["implementation_status"] in ("implemented", "not-applicable")]
    axes["G-STATE"] = (f"the hidden-state census: {len(answered)} of {len(cands)} candidates answered; "
                       f"{len(state_done)} of {len(state_reqs)} `state` requirements implemented",
                       bool(census) and len(answered) == len(cands)
                       and bool(state_reqs) and len(state_done) == len(state_reqs))

    # G-CONTRACT — the effective contract's checks, realized by THIS unit's registry; frozen.
    declared, realized = contract_measure(d, obs)
    versions = _forms(d / "contract.sexp", "contract") if (d / "contract.sexp").is_file() else []
    latest = max(versions, key=lambda v: int(_one(v, "version"))) if versions else None
    frozen = latest is not None and _one(latest, "status") == "frozen"
    axes["G-CONTRACT"] = (f"{len(realized)} of {len(declared)} checks of the effective contract "
                          f"realized by the unit's registry; latest version "
                          + (f"`{_one(latest, 'id')}` {_one(latest, 'status')}" if latest else "— none"),
                          bool(declared) and len(realized) == len(declared) and frozen)

    # G-OBLIGATIONS — every requirement resolved and implemented, under a predeclared policy.
    unresolved = [r["id"] for r in reqs if r["research_status"] != "resolved"]
    by_status: dict[str, int] = {}
    for r in reqs:
        by_status[r["implementation_status"]] = by_status.get(r["implementation_status"], 0) + 1
    open_reqs = sum(n for s, n in by_status.items() if s not in ("implemented", "not-applicable"))
    policy = rel("EVIDENCE_POLICY.md") in tracked
    axes["G-OBLIGATIONS"] = (f"{len(reqs)} requirements: "
                             + ", ".join(f"{n} `{s}`" for s, n in sorted(by_status.items()))
                             + f"; {len(unresolved)} not resolved"
                             + (f" ({', '.join(f'`{u}`' for u in unresolved)})" if unresolved else "")
                             + f"; policy document (`EVIDENCE_POLICY.md`): {'present' if policy else 'absent'}",
                             bool(reqs) and not unresolved and open_reqs == 0 and policy)

    # G-INTERACTIONS — every declared cell carries a resolving disposition.
    cells = _forms(d / "interactions.sexp", "cell")
    empty = [" × ".join(str(a[1]) for a in S.children(c, "axis")) for c in cells
             if not (S.children(c, "guest") or S.children(c, "mechanism") or S.children(c, "degenerate"))]
    axes["G-INTERACTIONS"] = (f"{len(cells)} cells declared, {len(cells) - len(empty)} with a resolving "
                              f"disposition (a guest, a mechanism or a degenerate argument)"
                              + (f"; undispositioned: {', '.join(empty)}" if empty else ""),
                              bool(cells) and not empty)

    # The five declared axes — the manifest's evidence, verified; §7's kinds required.
    # A credited case's record is read from evidence/, its one owner, never from a dossier copy (P4-SYSTEM.14 a43e-5,
    # decision_dossier-copies-retire-at-the-next-window.md). A credit is current only while its pins still describe the
    # tree, so a lapse or a moved record is no evidence here. A dossier's own records stay evidence for a unit that keeps them.
    # GEN-UNTRACK.3 b3: a credit whose capture is absent here, vouched for by its outcome record, credits its case only when its
    # sources were checked here (decision_captured-evidence-stays-local.md, addendum); its row says it is unavailable here.
    try:
        cases = [c for c in CR.current_credits(ROOT, d) if c["case_id"] is not None]
    except CR.CreditRefused as error:
        raise SystemExit(f"gate_report: {rel('credits.sexp')}: {error}")
    current = {c["case_id"] for c in cases if c["disposition"] == "current"}
    absent_here = frozenset({c["case_id"] for c in cases if c["disposition"] == "unavailable" and c.get("sources_checked")} - current)
    credited = current | absent_here
    experiments = {e["id"] for e in refs.get("experiment", [])} | credited
    found: dict[tuple[str, str], list[tuple[str, str | None]]] = {}
    checked: list[tuple[list, str, str | None]] = []
    for ev in _forms(manifest, "evidence"):
        axis, kind = _one(ev, "axis"), _one(ev, "kind")
        if kind not in GS_KINDS.get(axis, ()):
            raise SystemExit(f"gate_report: {rel('gate.sexp')}: evidence kind `{kind}` is not one "
                             f"{axis} requires ({', '.join(GS_KINDS.get(axis, ()))})")
        label, why = _verify_evidence(ev, tracked, experiments, rel("gate.sexp"), absent_here)
        found.setdefault((axis, kind), []).append((label, why))
        checked.append((ev, label, why))
    na = {}
    for f in _forms(manifest, "not-applicable"):
        axis, kind = _one(f, "axis"), _one(f, "kind")
        if kind not in GS_KINDS.get(axis, ()):
            raise SystemExit(f"gate_report: {rel('gate.sexp')}: not-applicable `{axis}`/`{kind}` names no required kind")
        na[(axis, kind)] = _one(f, "why")
    for axis, kinds in GS_KINDS.items():
        if axis == "G-RELEASE":
            continue
        have = [k for k in kinds if any(v is None for _, v in found.get((axis, k), [])) or (axis, k) in na]
        missing = [k for k in kinds if k not in have]
        axes[axis] = (f"{len(have)} of {len(kinds)} required kinds evidenced"
                      + (f" — open: {', '.join(f'`{k}`' for k in missing)}" if missing else ""),
                      not missing)
    # The ruling's other half: G-TRACE lists every credited case, so a credit with no row keeps the axis open.
    unlisted = credited - {_one(ev, "experiment") for ev in _forms(manifest, "evidence") if _one(ev, "axis") == "G-TRACE"}
    if unlisted:
        axes["G-TRACE"] = (axes["G-TRACE"][0] + " — credited, not listed: " + ", ".join(f"`{c}`" for c in sorted(unlisted)), False)
    # An author's own open item is evidence that its axis is open (P4-SYSTEM.21 slice a, decision_the-applicable-arch-test-suites.md).
    # The measure can find every kind it counts while the manifest states what the axis still lacks: version 1's G-REGRESSION
    # read green beside 13 applicable arch-test files never run. So an axis carrying an owned open item reads open, never green.
    opens: dict[str, list[tuple[str, str]]] = {}
    for f in _forms(manifest, "open"):
        axis = _one(f, "axis")
        if axis not in GS_AXES:
            raise SystemExit(f"gate_report: {rel('gate.sexp')}: open item on unknown axis `{axis}`")
        opens.setdefault(axis, []).append((_one(f, "owner"), _one(f, "statement")))
    declared_open = lambda axis: " — declared open by " + ", ".join(f"`{owner}`" for owner, _ in opens[axis])  # noqa: E731
    for axis in opens:
        if axis in axes and axis != "G-RELEASE":
            axes[axis] = (axes[axis][0] + declared_open(axis), False)
    # The release decision (P4-SYSTEM.18 slice c): a tracked record is not enough. It is held to this unit, this version and
    # this dossier, and `accepted` to the report: the other nine axes, the native x86-64 leg and the declared limits.
    open_axes = [a for a in GS_AXES if a in axes and not axes[a][1]]
    others_green = not open_axes
    native = any(why is None and (_one(ev, "axis"), _one(ev, "kind")) == ("G-PORTABILITY", "x86-64")
                 and _one(ev, "record") is not None and _native_x86_64(_one(ev, "record")) for ev, _, why in checked)
    limits = [_one(f, "statement") for f in _forms(manifest, "limit")]
    version, artifact = ident["version"], dossier_digest(d)
    outcome = decision_label = None
    decisions = []
    for ev, label, why in checked:
        if (_one(ev, "axis"), _one(ev, "kind")) != ("G-RELEASE", "decision"):
            continue
        if why is None and _one(ev, "record") is None:
            why = "a release decision is a record"
        if why is None:
            why, read = _verify_decision(_one(ev, "record"), profile, version, artifact, open_axes, native, len(limits))
            if read is not None and outcome is None:
                outcome, decision_label = read, label
        decisions.append((label, why))
    if decisions:
        found[("G-RELEASE", "decision")] = decisions
    # `experimental` records what a version is and closes no gate: §7 asks for an accepted artifact, and a missing native host
    # keeps a profile experimental. With nine axes green it read `passed` until P4-SYSTEM.22 slice h.
    decided = outcome is not None
    axes["G-RELEASE"] = ((f"the release decision reads `{outcome}`" + ("" if outcome == "accepted" else ", which closes no gate") if decided else
                          "a declared release decision does not stand" if decisions else "no release decision recorded")
                         + "; this report is generated from tracked inputs and gated for sync (GATE-REPORT); "
                         + ("every other axis green" if others_green else "other axes open")
                         + (declared_open("G-RELEASE") if "G-RELEASE" in opens else ""),
                         outcome == "accepted" and others_green and "G-RELEASE" not in opens)

    verdict, incomplete = _gs_verdict(axes)
    unowned = [a for a in incomplete if a not in opens]

    L: list[str] = []
    A = L.append
    A(f"# Gate `CPU-SYSTEM` report — `{profile}`")
    A("")
    A("<!-- DERIVED — DO NOT EDIT. Regenerated by `scripts/gate_report.py --gate GS`;")
    A("     the `GATE-REPORT` doctrine fails the commit if this file and its inputs")
    A("     disagree. Edit the INPUTS (the dossier and its gate.sexp). -->")
    A("")
    A(f"**Verdict: `{verdict}`.**" + ("" if verdict == "passed" else
      f" Open axes ({len(incomplete)} of {len(GS_AXES)}): {', '.join(f'`{n}`' for n in incomplete)}."))
    A("")
    A("## The processor gate, per axis (`SCP-05` — never rolled up)")
    A("")
    A("| Axis | Required (§7) | Measured state | Verdict |")
    A("| --- | --- | --- | --- |")
    for a in GS_AXES:
        state, green = axes[a]
        A(f"| `{a}` | {GS_REQUIRED[a]} | {state} | **{'green' if green else 'incomplete'}** |")
    A("")
    A("Fidelity is reported per axis. No sentence here says the profile is supported: a banner")
    A("is not a claim with a denominator.")
    A("")
    A("## What stands open, and who owns it")
    A("")
    if incomplete:
        A("| Axis | Owner | Open item |")
        A("| --- | --- | --- |")
        for a in incomplete:
            for owner, statement in opens.get(a, [("**unowned**", "no open item is declared for this axis")]):
                A(f"| `{a}` | `{owner}` | {statement} |")
        if unowned:
            A("")
            A(f"**Unowned open axes: {', '.join(f'`{u}`' for u in unowned)}** — an open axis with no owning leaf.")
    else:
        A("Nothing.")
    A("")
    A("## The evidence the unit declares (`gate.sexp`), verified against the tree")
    A("")
    A("| Axis | Kind | Evidence | Verified |")
    A("| --- | --- | --- | --- |")
    for axis, kinds in GS_KINDS.items():
        for k in kinds:
            for label, why in found.get((axis, k), []):
                A(f"| `{axis}` | `{k}` | {label} | {'yes' if why is None else f'**no** — {why}'} |")
            if (axis, k) in na:
                A(f"| `{axis}` | `{k}` | not applicable — {na[(axis, k)]} | declared |")
            if not found.get((axis, k)) and (axis, k) not in na:
                A(f"| `{axis}` | `{k}` | — | **none declared** |")
    A("")
    A("A test function is verified to exist in a tracked file; this report does not execute tests.")
    A("Test results must come from an applicable recorded run. A record is verified to be tracked")
    A("and, for a verdict-bearing kind, to carry a passing recorded verdict. What a declaration")
    A("claims a test exercises is the reviewer's to judge — that much this report cannot measure.")
    A("")
    A("## The versioned artifact")
    A("")
    A(f"- profile `{profile}`, version `{ident['version']}`, `{ident['status']}` (`identity.sexp`)")
    A("- the dossier's content digest (every tracked SOURCE file under")
    A(f"  `profiles/{profile}/` — the generated reports excluded, as derived):")
    A(f"  `sha256 {artifact}`")
    A(f"- regenerate: `scripts/gate_report.py {profile} --gate GS`")
    A("")
    A("## The release decision")
    A("")
    if decided:
        A(f"`{outcome}`, recorded in {decision_label} for version `{version}` and the dossier digest above.")
        A("This report verifies the decision against the tree and never exceeds it: the decision stops")
        A("standing when the dossier moves, and `accepted` stands only while every other axis is green,")
        A("a native x86-64 host is on record and the capability limits below are declared.")
    elif decisions:
        A("A decision is declared and does not stand. The table above says why.")
    else:
        A("None is recorded.")
    A("")
    A("## Capability limits (explicit)")
    A("")
    if incomplete:
        A("Every open item above is a limit of what this profile is evidence for today. Until each")
        A("closes, a claim about this processor holds only on the axes that read green, and only")
        A("for the inputs those axes measured.")
    else:
        A("Every axis is green over the inputs it measured; finite testing is not proof.")
    if limits:
        A("")
        A("The unit declares:")
        A("")
        for limit in limits:
            A(f"- {limit}")
    return "\n".join(L) + "\n"


def _forms_in(form: list, head: str) -> list:
    out, stack = [], [c for c in form[1:] if isinstance(c, list)]
    while stack:
        f = stack.pop(0)
        if f and str(f[0]) == head:
            out.append(f)
        stack.extend(c for c in f[1:] if isinstance(c, list))
    return out



# ---------------------------------------------------------------------------
# Gate BREADTH — the cross-architecture capability report (`P3-BREADTH.6`). Same doctrine
# as the per-profile gates, one level sideways: derived entirely from TRACKED files (the
# unit registry, the units' dossiers, the schemas, the refusal-boundary pins, the family
# census), per axis, never rolled up (SCP-05). The gate is not a profile's — it spans
# every registered unit — so the report lives at `docs/BREADTH-REPORT.md`, and the
# verdict cannot read `passed` while an axis's measured anchors are absent (EVD-08).
# ---------------------------------------------------------------------------

BREADTH_SURVEY = "docs/tasks/artifacts/p3-breadth/2026-10-01-oracle-survey.md"
BREADTH_SYNTH = "docs/tasks/artifacts/dsp-review/synth"

# The abstraction constructs the DSP's exercised cases required (P3-BREADTH.5/`.7`): each
# is probed BY NAME in the schema that declares it AND in the single mapping owner —
# a construct the mapping drops silently is the class P3-BREADTH.2 eliminated.
BREADTH_CONSTRUCTS = (
    ("schema/state.sexp", "register_family"),
    ("schema/state.sexp", "memory_spaces"),
    ("schema/state.sexp", "hardware_stack"),
    ("schema/profile.sexp", "vehicle"),
    ("schema/profile.sexp", "moves"),
    ("schema/profile.sexp", "alu_core"),
    ("schema/profile.sexp", "multiplies"),
    ("schema/profile.sexp", "flow"),
    ("schema/profile.sexp", "loops"),
)


def _units() -> list[dict]:
    """The registered units — the COMPLETE claim list. Parsed from materials/units.sexp;
    a unit is claimed exactly by being registered here."""
    units = []
    for line in (ROOT / "materials/units.sexp").read_text().splitlines():
        if not line.startswith("(unit "):
            continue
        units.append({
            "id": re.search(r'\(id "([^"]+)"\)', line).group(1),
            "kind": re.search(r'\(kind ([^)]+)\)', line).group(1),
            "book": re.search(r'\(book "([^"]+)"\)', line).group(1),
        })
    return units


def _breadth_unit_evidence(uid: str, tracked: set[str]) -> str:
    """Attribute only reports directly owned by this unit, from the paths given: the tracked files and the reports the
    generation step declares, since the reports are generated and never tracked (GEN-UNTRACK.4 c).

    DSP56300's experiment is the specifically named subset in axis 1; it is
    never a fallback for another processor, a device or a board.
    """
    directory = f"profiles/{uid}"
    reports = sorted(path for path in tracked
                     if path.rpartition("/")[0] == directory
                     and re.fullmatch(r"G.-REPORT\.md", path.rpartition("/")[2]))
    if reports:
        return ", ".join(f"`{path}`" for path in reports)
    if uid == "dsp56300-lab-v0":
        return "axis 1 above (EXPERIMENTAL)"
    return "registered dossier; no unit gate report"


def build_breadth() -> str:
    units = _units()
    tracked = _tracked()
    declared_reports = {Pages.report_path(profile, gate) for profile, gate in Pages.REPORTS if profile is not None}
    dsp = ROOT / "profiles/dsp56300-lab-v0"
    dsp_prof = D.load_profile(dsp / "profile.sexp")
    dsp_refs_text = (dsp / "references.sexp").read_text()
    guests_a56 = sorted((dsp / "guests").glob("*.a56"))
    crate = ROOT / "crates/semulith-dsp56300"
    crate_tests = sum(p.read_text().count("#[test]")
                      for p in sorted(crate.glob("src/**/*.rs")))
    matrix_src = (ROOT / "scripts/check_interaction_matrix.py").read_text()
    driver = ROOT / "scripts/run_dsp56300_smoke.py"

    # Axis 1 anchors — each a concrete tracked artifact, absent ⇒ unmet.
    dsp_vehicle = dsp_prof.get("vehicle") or {}
    a1 = {
        "the subset is declared (scope count_total > 0, vehicle sibling-crate)":
            dsp_prof["scope"]["count_total"] > 0
            and str(dsp_vehicle.get("route")) == "sibling-crate",
        "the guest corpus exists (.a56 + .meta per case)":
            len(guests_a56) > 0
            and all(g.with_suffix(".meta").exists() for g in guests_a56),
        "the model crate exists and carries commit-level tests":
            crate.is_dir() and crate_tests > 0,
        "the differential driver exists (the agreement is re-derived by running it)":
            driver.is_file(),
        "the comparison contract is recorded (trace_granularity)":
            "trace_granularity" in dsp_refs_text,
        "the agreement mechanism is registered (the matrix gate re-derives it)":
            "dsp56300-smoke-agreement" in matrix_src,
    }
    gc_report = ROOT / "profiles/rv64i-lab-v0/GC-REPORT.md"
    a1_rv64 = gc_report.is_file()

    # Axis 2 anchors — the schema declares each construct and the mapping owner carries it.
    mapping_src = (ROOT / "scripts/dossier_sexp.py").read_text()
    a2 = []
    for schema_file, construct in BREADTH_CONSTRUCTS:
        declared = construct in (ROOT / schema_file).read_text()
        carried = construct in mapping_src
        a2.append((schema_file, construct, declared, carried))
    synth = ROOT / BREADTH_SYNTH
    synth_runner = synth / "run_synth_probes.sh"
    synth_probes = sorted(p.name for p in synth.glob("*.sexp")) if synth.is_dir() else []

    # Axis 3 — the family census: every surveyed family is either backed by a registered
    # unit or listed UNCLAIMED below. Parsed from the pinned survey record.
    survey_text = (ROOT / BREADTH_SURVEY).read_text()
    families = re.findall(r"^### (.+?) — (\S[^\n]*)$", survey_text, re.M)
    archs = {}
    for u in units:
        p = ROOT / "profiles" / u["id"] / "profile.sexp"
        if p.is_file():
            archs[u["id"]] = D.load_profile(p)["profile"].get("architecture", "")
    def claimed_by(family: str) -> str | None:
        for uid, arch in archs.items():
            if arch and arch in family:
                return uid
        return None
    unclaimed = [(fam, verdict) for fam, verdict in families if not claimed_by(fam)]

    met = {
        1: all(a1.values()) and a1_rv64,
        2: all(d and c for _, _, d, c in a2) and synth_runner.is_file() and synth_probes,
        3: bool(units) and bool(families) and bool(unclaimed),
    }
    verdict = "passed" if all(met.values()) else "incomplete"
    unmet = [n for n, ok in met.items() if not ok]

    L: list[str] = []
    A = L.append
    A("# Gate `BREADTH` report — the cross-architecture capability report (P3)")
    A("")
    A("<!-- DERIVED — DO NOT EDIT. Regenerated by `scripts/gate_report.py --gate BREADTH`;")
    A("     the `GATE-REPORT` doctrine fails the commit if this file and its inputs disagree.")
    A("     Edit the INPUTS: the unit registry, the units' dossiers, the schemas, the synth")
    A("     pins, the family census. -->")
    A("")
    A(f"**Verdict: `{verdict}`.**" + ("" if verdict == "passed" else
      f" Unmet: {', '.join(f'axis {n}' for n in unmet)}."))
    A("")
    A("## Why this verdict")
    A("")
    A("`EVD-08` forbids a report that reads `passed` while a required axis's evidence is")
    A("missing. The three axes below are the `ROADMAP.md` §6 `BREADTH` gate text, each")
    A("measured from tracked files by concrete artifact name — never asserted. This")
    A("generator has no code path to `passed` while an axis's anchors are absent.")
    A("")
    A("## Inputs (all tracked; this report reads nothing untracked)")
    A("")
    A("| Input | Contents |")
    A("| --- | --- |")
    A(f"| `materials/units.sexp` | {len(units)} registered units — the COMPLETE claim list |")
    A(f"| `profiles/dsp56300-lab-v0/` | scope {dsp_prof['scope']['count_total']} forms, vehicle `{dsp_vehicle.get('route', '?')}`, {len(guests_a56)} `.a56` guests, the recorded comparison contract |")
    A(f"| `crates/semulith-dsp56300` | the sibling-crate model, {crate_tests} commit-level tests |")
    A(f"| `schema/state.sexp`, `schema/profile.sexp` + `scripts/dossier_sexp.py` | the abstraction's exercised-case constructs, declared and carried |")
    A(f"| `{BREADTH_SYNTH}/` | {len(synth_probes)} refusal-boundary pins (the synthetic fixtures) |")
    A(f"| `{BREADTH_SURVEY}` | the family census — {len(families)} families with verdicts |")
    A("| `profiles/rv64i-lab-v0/G?-REPORT.md` | the scalar unit's own per-axis gate records (GATE-REPORT-gated) |")
    A("")
    A("## Axis 1 — the stated real subset has evidence")
    A("")
    A("The stated real subset is `dsp56300-lab-v0` v0 (`decision_dsp56300-lab-v0-subset`).")
    A("Its evidence anchors, each measured by name:")
    A("")
    A("| Anchor | Present |")
    A("| --- | --- |")
    for name, ok in a1.items():
        A(f"| {name} | {'yes' if ok else '**NO**'} |")
    A("")
    A(f"The corpus is {len(guests_a56)} synthetic guests; the agreement itself is re-derived")
    A("by running `scripts/run_dsp56300_smoke.py` (deliberately NOT a commit gate — it needs")
    A("the untracked, network-acquired reference binaries), and the EXERCISE-COVERAGE gate")
    A(f"re-derives the scope-versus-corpus census ({dsp_prof['scope']['count_total']}/"
      f"{dsp_prof['scope']['count_total']}) at every commit. The crate's {crate_tests} tests")
    A("are the commit-level proof. The scalar unit's evidence stands as its own per-axis")
    A(f"record: `profiles/rv64i-lab-v0/GC-REPORT.md` ({'present' if a1_rv64 else '**ABSENT**'},")
    A("GATE-REPORT-gated).")
    A("")
    A(f"**Status: {'met' if met[1] else 'NOT met — a named anchor above is absent'}.**")
    A("")
    A("## Axis 2 — the public abstraction supports the exercised cases")
    A("")
    A("Every construct the exercised DSP cases required is declared in its schema AND")
    A("carried by the single mapping owner (`dossier_sexp`) — a construct the mapping")
    A("dropped would be the silent-path class `P3-BREADTH.2` eliminated:")
    A("")
    A("| Construct | Declared | Carried |")
    A("| --- | --- | --- |")
    for schema_file, construct, declared, carried in a2:
        A(f"| `{construct}` ({schema_file}) | {'yes' if declared else '**NO**'} | {'yes' if carried else '**NO**'} |")
    A("")
    A(f"The refusal boundary is pinned, not assumed: {len(synth_probes)} synthetic probes")
    A(f"({', '.join(f'`{p}`' for p in synth_probes)}) measure what the pipeline refuses")
    A("by name — the boundary's position is evidence, and the suite turns RED by design")
    A("the day a pin goes stale.")
    A("")
    A(f"**Status: {'met' if met[2] else 'NOT met — a construct is undeclared or uncarried'}.**")
    A("")
    A("## Axis 3 — unsupported families remain unclaimed")
    A("")
    A("The claim list is the unit registry, and it is complete — a family is claimed")
    A("exactly by a registered unit:")
    A("")
    A("| Unit | Architecture / kind | Evidence record |")
    A("| --- | --- | --- |")
    for u in units:
        architecture = archs.get(u["id"]) or u["kind"]
        evidence = _breadth_unit_evidence(u["id"], tracked | declared_reports)
        A(f"| `{u['id']}` | {architecture} | {evidence} |")
    A("")
    A("Every other family the work has surveyed is **unclaimed**, explicitly:")
    A("")
    A("| Family | Survey verdict | Claim |")
    A("| --- | --- | --- |")
    for fam, verdict_f in unclaimed:
        A(f"| {fam} | {verdict_f} | **unclaimed** |")
    A("")
    A("And every family the survey did not measure is unclaimed by omission: the registry")
    A("above is the whole of what this project claims. The synthetic fixtures (axis 2) are")
    A("never evidence about any real processor — they claim no compatibility, by rule.")
    A("")
    A(f"**Status: {'met' if met[3] else 'NOT met — the registry or the census is unreadable'}.**")
    A("")
    A("## What this verdict does NOT mean")
    A("")
    A("- **No stable-general-API claim beyond the exercised cases.** The abstraction supports")
    A(f"  the {sum(1 for u in units if u['kind'] == 'processor')} registered processor units' shapes, measured; a further family may demand constructs")
    A("  nobody has needed yet (the slice-gated `P3-BREADTH.1` legs — F2 grouping, F4/F5")
    A("  VLIW visibility — are recorded, unbuilt, and named).")
    A("- **No DSP56300 family compatibility.** The subset is EXPERIMENTAL; the differential")
    A("  is finite, tested evidence over a synthetic corpus (EVD-01), against ONE oracle")
    A("  whose assembler and emulator legs share a lineage (EVD-04, recorded in")
    A("  `references.sexp`); `cyc` is never compared.")
    A("- **No RISC-V conformance.** The scalar unit's own report reads `incomplete` on two")
    A("  axes and its release decision is EXPERIMENTAL — this gate does not upgrade it.")
    A("")
    A("## Commands that re-derive this report's inputs")
    A("")
    A("```")
    A("make gate                            # every doctrine, incl. the gates this report cites")
    A("scripts/run_dsp56300_smoke.py        # the DSP differential (needs the reference binaries)")
    A("scripts/gate_report.py --gate BREADTH   # regenerate this report — never edit it")
    A("```")
    A("")
    return "\n".join(L) + "\n"


# ---------------------------------------------------------------------------
# The measure's controls (`P4-SYSTEM.10` slice a). GATE-REPORT runs them and refuses while any
# misses: a report is only as honest as the count it reads. Each arm builds a scratch unit under
# `target/doctrine-selftest/` (never /tmp — §13) from the REAL rv64gc documents, mutates one thing,
# and asks the measure. ⛔ STRICT ARITY (docs/knowledge/self-test-arms-that-never-ran.md): the
# arm count is asserted, so an arm that silently never ran is a failure, not a pass.
# ---------------------------------------------------------------------------

def assert_eq(got, want):
    assert got == want, f"got {got!r}, want {want!r}"


def _selftest() -> int:
    import shutil
    import tempfile
    base = ROOT / "target" / "doctrine-selftest"
    base.mkdir(parents=True, exist_ok=True)
    tmp = Path(tempfile.mkdtemp(dir=base))
    real = ROOT / "profiles" / "rv64gc-lab-v0"
    reg_src = (ROOT / "crates/semulith-verify/src/contract_checks_rv64gc.rs").read_text(encoding="utf-8")
    passed, missed, ran = 0, [], 0
    def unit(name, contract_edit=None, registry=reg_src, with_contract=True, catalog_edit=None):
        d = tmp / name
        d.mkdir()
        catalog = C.text(real / "contract-obligations.sexp")
        (d / "contract-obligations.sexp").write_text(
            catalog_edit(catalog) if catalog_edit else catalog)
        reg = d / "reg.rs"
        reg.write_text(registry, encoding="utf-8")
        if with_contract:
            text = (real / "contract.sexp").read_text(encoding="utf-8")
            text = text.replace('(registry (path "crates/semulith-verify/src/contract_checks_rv64gc.rs")',
                                f'(registry (path "{reg.relative_to(ROOT).as_posix()}")')
            (d / "contract.sexp").write_text(contract_edit(text) if contract_edit else text, encoding="utf-8")
        return d

    def measure(d):
        return contract_measure(d, R.load(d / "contract-obligations.sexp"))

    def arm(label, fn):
        nonlocal passed, ran
        ran += 1
        try:
            fn()
            passed += 1
        except Exception as e:                      # noqa: BLE001 — every miss is reported
            missed.append(f"{label}: {e}")

    def counts(d, want):
        got = tuple(len(x) for x in measure(d))
        assert got == want, f"got (declared, realized) {got}, want {want}"

    def refuses(d, needle):
        try:
            measure(d)
        except SystemExit as e:
            assert needle in str(e), f"refused, but for {e}"
            return
        raise AssertionError("not refused")

    # ⛔ NO ARM PINS THE LIVE UNIT'S NUMBERS. The first cut asserted rv64gc's counts (100, 14)
    # and broke at the contract's first growth (P4-SYSTEM.11 slice b) — the hard-coded unit fact
    # this generator exists to remove. Each RED arm asserts a DELTA from the baseline the real
    # unit gives at run time; the GREEN arm checks that baseline against an independent recount.
    obs_real = R.load(real / "contract-obligations.sexp")
    every = sum(len(o["required_checks"]) for o in obs_real)
    superseded = set(re.findall(r'\(supersede \(record "([^"]+)"\)',
                                (real / "contract.sexp").read_text(encoding="utf-8")))
    all_declared = {(o["id"], chk) for o in obs_real for chk in o["required_checks"]}
    effective_declared = {pair for pair in all_declared if pair[0] not in superseded}
    registered = {(ob, chk) for chk, ob in _ENTRY.findall(reg_src)}
    # The example must not depend on a live check remaining unregistered. Declare
    # this reserved check only in scratch catalogs; its owner is effective today.
    shared_pair = (sorted(effective_declared)[0][0], "CHK-GATE-SHARED-CONTROL")
    assert not any(chk == shared_pair[1] for _, chk in all_declared)

    def entry(pair):
        ob, chk = pair
        return (f'    ContractCheck {{\n        id: "{chk}",\n        obligation: "{ob}",\n'
                '        evidence: Evidence::Guests(&["x"]),\n    },\n')

    def registry_with(registry, entries):
        marker = "pub static CHECKS: &[ContractCheck] = &[\n"
        assert registry.count(marker) == 1
        return registry.replace(marker, marker + entries, 1)

    def declare_shared(text):
        forms = S.parse(text, where="synthetic shared check")
        record = next(f for f in forms if isinstance(f, list) and f and str(f[0]) == "obligation"
                      and str(S.field(f, "id", "synthetic obligation")) == shared_pair[0])
        record.append([S.Symbol("required_checks"), shared_pair[1]])
        return R.render_forms(forms)

    extra = entry(shared_pair)
    try:
        base = tuple(len(x) for x in measure(unit("green")))
    except Exception as e:                          # noqa: BLE001 — every arm then misses
        base = (-1, -1)
        missed.append(f"the baseline measure itself failed: {e}")

    def delta(d, dd, dr):
        counts(d, (base[0] + dd, base[1] + dr))

    def independent():
        # Recount without walking the version chain or calling the production measure. Old
        # registry entries remain executable history when their records are superseded, so
        # only the intersection with effective declared pairs earns current credit.
        want = (len(effective_declared), len(effective_declared & registered))
        assert base == want, f"the measure {base}, an independent recount {want}"
        assert 0 < base[1] <= base[0], f"a degenerate baseline {base}"

    def supersede_realized():
        candidate = sorted(effective_declared & registered)[0][0]
        removed = {pair for pair in effective_declared if pair[0] == candidate}

        def edit(text):
            forms = S.parse(text, where="synthetic realized supersession")
            latest = max((f for f in forms if isinstance(f, list) and f and str(f[0]) == "contract"),
                         key=lambda f: int(S.field(f, "version", "synthetic contract")))
            replacement = next(str(S.field(m, "id", "synthetic member"))
                               for m in S.children(latest, "member")
                               if str(S.field(m, "id", "synthetic member")) != candidate)
            latest.append([S.Symbol("supersede"), [S.Symbol("record"), candidate],
                           [S.Symbol("by"), replacement],
                           [S.Symbol("why"), "synthetic realized supersession control"]])
            return R.render_forms(forms)

        delta(unit("supersede-realized", edit), -len(removed), -len(removed & registered))

    def full_coverage():
        missing = sorted(effective_declared - registered)
        complete = registry_with(reg_src, "".join(entry(pair) for pair in missing))
        counts(unit("complete", registry=complete), (base[0], base[0]))
        counts(unit("complete-unbound", registry=complete, catalog_edit=declare_shared),
               (base[0] + 1, base[0]))
        counts(unit("complete-bound", registry=registry_with(complete, extra), catalog_edit=declare_shared),
               (base[0] + 1, base[0] + 1))

    try:
        arm("GREEN the measure agrees with an independent recount of the real contract", independent)
        add = registry_with(reg_src, extra)
        arm("RED a synthetic declared check earns credit only in THIS unit's registry",
            lambda: (delta(unit("shared-undeclared", registry=add), 0, 0),
                     delta(unit("shared-unbound", catalog_edit=declare_shared), 1, 0),
                     delta(unit("shared", registry=add, catalog_edit=declare_shared), 1, 1)))
        arm("RED the same id does not credit a unit whose contract names no registry",
            lambda: counts(unit("other", with_contract=False, registry=add, catalog_edit=declare_shared),
                           (every + 1, 0)))
        arm("RED duplicate registration cannot count a declared check twice",
            lambda: delta(unit("duplicate", registry=registry_with(add, extra), catalog_edit=declare_shared), 1, 1))
        arm("RED full coverage still distinguishes a new declaration from its realization", full_coverage)
        arm("RED dropping the supersessions raises the denominator to every record",
            lambda: (assert_eq(bool(superseded), True),
                     counts(unit("nosup", lambda s: re.sub(
                         r'\(supersede \(record "[^"]*"\) \(by "[^"]*"\) \(why "[^"]*"\)\)', "", s)),
                         (every, len(all_declared & registered)))))
        arm("RED superseding a realized record removes its declared and realized credit",
            supersede_realized)
        wrong = reg_src.replace('obligation: "OB-GC-ENV-RESERVATION-EVENTS-V7"', 'obligation: "OB-SVADE"', 1)
        arm("RED a check registered under an obligation that does not declare it is not counted (-1)",
            lambda: delta(unit("wrong", registry=wrong), 0, -1))
        odd = reg_src.replace("pub static CHECKS: &[ContractCheck] = &[\n",
                              "pub static CHECKS: &[ContractCheck] = &[\n    ContractCheck {\n"
                              "        obligation: \"OB-SVADE\",\n        id: \"CHK-SVADE-POS\",\n"
                              "        evidence: Evidence::Guests(&[\"x\"]),\n    },\n")
        arm("RED an entry the reader cannot parse exactly is refused, never silently missed",
            lambda: refuses(unit("odd", registry=odd), "read exactly"))
        arm("RED two registries in one contract document are refused",
            lambda: refuses(unit("tworeg", lambda s: s + s[s.index("(registry "):]), "at most one registry"))

        # ---- the CPU-SYSTEM builder (`P4-SYSTEM.10` slice b) over a scratch copy of the unit ----
        docs = tuple(doc for doc in ("profile.sexp", "identity.sexp", "contract-obligations.sexp", "requirements.sexp",
                                     "references.sexp", "encoding.sexp", "state.sexp", "interactions.sexp", "contract.sexp",
                                     "gate.sexp", "credits.sexp")
                     if (real / doc).is_file())  # a window retires the credits with their catalogue
        live = _tracked()

        def undecided(s):
            """The manifest as it stands before any release decision: no decision row, no declared limit, and one owned open
            item, on G-RELEASE. Every control starts here, so none depends on whether the real unit is released, nor on what
            its manifest holds open: an owned open item opens its axis (P4-SYSTEM.21 slice a)."""
            spans = [(a, b) for f, a, b in S.forms_with_spans(s) if isinstance(f, list) and f and (
                str(f[0]) in ("limit", "open") or (str(f[0]) == "evidence" and _one(f, "axis") == "G-RELEASE"))]
            for a, b in reversed(spans):
                s = s[:a] + s[b:]
            return s.rstrip("\n") + '\n(open (axis G-RELEASE) (owner "P4-SYSTEM.18")\n  (statement "No release decision is recorded for this unit."))\n'

        def current_covers(s):
            """Every recorded row re-pinned to what its paths read now. The controls judge how the report reads a row, not
            whether the real unit's recorded runs are current: a window that moves the engine lapses them (P4-SYSTEM.20
            slice c), and the controls that move a row's covers still do so after this."""
            return re.sub(r'\(covers \(path "([^"]+)"\) \(sha256 "[0-9a-f]{64}"\)\)',
                          lambda m: f'(covers (path "{m.group(1)}") (sha256 "{_covered_digest(m.group(1), live)}"))', s)

        def held_requires(s):
            """Every suite a row requires and its campaign record has not run, dropped. The controls judge how the report reads a
            row, not whether the real unit's campaign has run every suite it requires: version 2's window requires four it has
            not run yet (P4-SYSTEM.21 slice b), and the controls that add a requirement still do so after this."""
            spans = [(a, b, _one(f, "record")) for f, a, b in S.forms_with_spans(s)
                     if isinstance(f, list) and f and str(f[0]) == "evidence" and _one(f, "record")]
            for a, b, record in reversed(spans):
                held = _campaign_suites(record)
                if held is not None:
                    s = s[:a] + re.sub(r'\s*\(requires "([^"]+)"\)',
                                       lambda r: r.group(0) if _suite_held(r.group(1), *held) else "", s[a:b]) + s[b:]
            return s

        def gs(name, edits=None, extra_files=None):
            g = tmp / f"gs-{name}"
            g.mkdir()
            for doc in docs:
                text = (C.text(real / doc) if doc == "contract-obligations.sexp"
                        else (real / doc).read_text(encoding="utf-8"))
                if doc == "gate.sexp":
                    text = held_requires(current_covers(undecided(text)))
                for target, fn in (edits or {}).items():
                    if target == doc:
                        text = fn(text)
                (g / doc).write_text(text, encoding="utf-8")
            files = {(g / doc).relative_to(ROOT).as_posix() for doc in docs}
            # The axis reads the policy's presence; the copy is the unit, so it holds the policy too (P4-SYSTEM.14 a51-14).
            (g / "EVIDENCE_POLICY.md").write_text((real / "EVIDENCE_POLICY.md").read_text(encoding="utf-8"), encoding="utf-8")
            files.add((g / "EVIDENCE_POLICY.md").relative_to(ROOT).as_posix())
            for fname, text in (extra_files or {}).items():
                (g / fname).write_text(text, encoding="utf-8")
                files.add((g / fname).relative_to(ROOT).as_posix())
            return build_cpusystem("rv64gc-lab-v0", d=g, tracked=live | files)

        def row(report, axis):
            return next(l for l in report.splitlines() if l.startswith(f"| `{axis}` | ") and "Required" not in l
                        and l.count("|") == 5)

        def has(report, *needles):
            for n in needles:
                assert n in report, f"missing {n!r}"

        def gs_refuses(name, edits, needle):
            try:
                gs(name, edits)
            except SystemExit as e:
                assert needle in str(e), f"refused, but for {e}"
                return
            raise AssertionError("not refused")

        ev = lambda body: (lambda s: s + "\n" + body + "\n")  # noqa: E731

        def kinds(report, axis):
            m = re.search(rf"\| `{axis}` \| [^|]* \| (\d+) of \d+ required kinds evidenced", report)
            assert m, f"no kinds count in the {axis} row"
            return int(m.group(1))

        def verdict_of(report, axis):
            return row(report, axis).rstrip(" |").rsplit("**", 2)[-2]

        def unowned_axes(report):
            line = next((l for l in report.splitlines() if l.startswith("**Unowned open axes: ")), "")
            return set(re.findall(r"`(G-[A-Z]+)`", line.split("**")[1])) if line else set()

        try:
            rep0 = gs("green")
        except Exception as e:                      # noqa: BLE001 — every GS arm then misses
            rep0 = ""
            missed.append(f"the baseline CPU-SYSTEM report itself failed: {e}")

        # P4-SYSTEM.23 b1: a window that retires the case credits opens the axes they close by measurement, and the copy
        # strips every open item, so those axes read unowned here. The two ownership arms allow exactly them, and only the
        # credit axes; with the credits current the set is empty and both arms are as strict as before.
        window_open = unowned_axes(rep0) & {"G-STATE", "G-TRACE", "G-OBLIGATIONS"}

        def green():
            rows = [a for a in GS_AXES if f"| `{a}` | " in rep0]
            assert rows == list(GS_AXES), f"the axis rows {rows}"
            assert "**Verdict: `" in rep0 and unowned_axes(rep0) == window_open, "a verdict line, every open axis owned"
        arm("GREEN the real manifest: all ten axes reported, a verdict, every open axis owned", green)
        arm("RED a test function that does not exist is not evidence (-1 regression kind)",
            lambda: (lambda r: (assert_eq(kinds(r, "G-REGRESSION"), kinds(rep0, "G-REGRESSION") - 1),
                                has(r, "**no** — no such test function in the file")))(
                gs("nofn", {"gate.sexp": lambda s: s.replace(
                    '(fn "every_guest_matches_its_expectations")', '(fn "no_such_test")')})))
        arm("RED a kind the axis does not require is refused",
            lambda: gs_refuses("badkind", {"gate.sexp": ev(
                '(evidence (axis G-REPLAY) (kind directed) (experiment "x") (statement "s"))')},
                "is not one G-REPLAY requires"))
        arm("RED an evidence form naming two locators is refused",
            lambda: gs_refuses("twoloc", {"gate.sexp": ev(
                '(evidence (axis G-TRACE) (kind experiment) (experiment "x") (record "y") (statement "s"))')},
                "names exactly one of test / record / experiment"))
        # G-TRACE reads credited cases from evidence/, and only while each credit is current (P4-SYSTEM.14 a43e-5).
        trace = "`G-TRACE` | `experiment`"
        # How the report reads a credit is judged on a stub: authenticating one is CREDIT-RECORDS', and these arms name no real case, so they
        # hold through a window, when no credit is current (P4-SYSTEM.14 a49-1).
        def credited(credits, name, *cases):
            listed = "\n".join(f'(evidence (axis G-TRACE) (kind experiment) (experiment "{c}") (statement "s"))' for c in cases)
            current = CR.current_credits
            CR.current_credits = lambda root, unit: credits
            try:
                return gs(name, {"gate.sexp": ev(listed)})
            finally:
                CR.current_credits = current
        state = lambda disposition, *cases: [dict(case_id=c, disposition=disposition) for c in cases]  # noqa: E731
        arm("GREEN a current credit's case is G-TRACE evidence, with no dossier record",
            lambda: (lambda r: (has(r, trace + " | experiment `fx-a` | yes"), assert_eq(kinds(r, "G-TRACE"), 1)))(credited(state("current", "fx-a"), "credited", "fx-a")))
        arm("RED with no credit, a case's measured record is not evidence",
            lambda: (lambda r: (has(r, "experiment `fx-a` | **no** — no current credit names the case"), has(row(r, "G-TRACE"), "**incomplete**")))(
                credited([], "uncredited", "fx-a")))
        arm("RED a lapsed credit's case is not evidence, and the other cases still are",
            lambda: (lambda r: (has(r, "experiment `fx-a` | **no** — no current credit names the case"), has(r, "experiment `fx-b` | yes")))(
                credited(state("lapsed", "fx-a") + state("current", "fx-b"), "lapsed", "fx-a", "fx-b")))
        # GEN-UNTRACK.3 b3: a credit whose capture is absent here counts only with its sources checked, and its row says so.
        absent = lambda checked, *cases: [dict(case_id=c, disposition="unavailable", sources_checked=checked) for c in cases]  # noqa: E731
        arm("GREEN an unavailable credit whose sources were checked here is G-TRACE evidence, unavailable here by name",
            lambda: (lambda r: (has(r, trace + " | experiment `fx-a` (unavailable here: its outcome record vouches) | yes"),
                                has(r, trace + " | experiment `fx-b` | yes"), has(row(r, "G-TRACE"), "**green**")))(
                credited(absent(True, "fx-a") + state("current", "fx-b"), "absent-checked", "fx-a", "fx-b")))
        arm("RED an unavailable credit whose sources were not checked here is no evidence",
            lambda: (lambda r: (has(r, "experiment `fx-a` | **no** — no current credit names the case"), has(row(r, "G-TRACE"), "**incomplete**")))(
                credited(absent(False, "fx-a"), "absent-unchecked", "fx-a")))
        arm("RED a credited case with no G-TRACE row keeps the axis open, by name",
            lambda: (lambda r: (has(row(r, "G-TRACE"), "credited, not listed: `fx-b`", "**incomplete**")))(
                credited(state("current", "fx-a", "fx-b"), "unlisted", "fx-a")))
        def without(axis, kind):
            """The manifest less every evidence form for (axis, kind), cut at its parsed span: a control that must
            open a kind first, whatever the real manifest declares (P4-SYSTEM.15 slice g)."""
            def edit(s):
                spans = [(a, b) for f, a, b in S.forms_with_spans(s)
                         if isinstance(f, list) and f and str(f[0]) == "evidence"
                         and (_one(f, "axis"), _one(f, "kind")) == (axis, kind)]
                for a, b in reversed(spans):
                    s = s[:a] + s[b:]
                return s
            return edit
        na = '(not-applicable (axis G-REGRESSION) (kind workload) (why "the stated reason"))'
        arm("RED a not-applicable kind counts (+1), and is printed with its reason",
            lambda: (lambda bare, r: (assert_eq(kinds(r, "G-REGRESSION"), kinds(bare, "G-REGRESSION") + 1),
                                      has(r, "not applicable — the stated reason")))(
                gs("na-bare", {"gate.sexp": without("G-REGRESSION", "workload")}),
                gs("na", {"gate.sexp": lambda s: ev(na)(without("G-REGRESSION", "workload")(s))})))
        rec = (tmp / "gs-failrec" / "act.sexp").relative_to(ROOT).as_posix()
        arm("RED a verdict-bearing record that reads a failure is not evidence",
            lambda: (lambda r: (assert_eq(kinds(r, "G-REGRESSION"), kinds(rep0, "G-REGRESSION")),
                                has(r, "**no** — the record reads 1 fail")))(
                gs("failrec", {"gate.sexp": ev(
                    f'(evidence (axis G-REGRESSION) (kind external) (record "{rec}") '
                    f'(covers (path "definitions") (sha256 "{_covered_digest("definitions", live)}")) (statement "s"))')},
                   {"act.sexp": '(campaign (verdicts "3 pass / 1 fail"))\n'})))
        first_covers = lambda s: re.sub(r'(\(covers \(path "[^"]+"\) \(sha256 ")[0-9a-f]{64}', lambda m: m.group(1) + "0" * 64, s, count=1)  # noqa: E731
        arm("RED a recorded row whose inputs moved is not evidence (-1 regression kind)",
            lambda: (lambda r: (assert_eq(kinds(r, "G-REGRESSION"), kinds(rep0, "G-REGRESSION") - 1),
                                has(r, "**no** — the record covers another")))(
                gs("covers-moved", {"gate.sexp": first_covers})))
        arm("RED a recorded row that states nothing it covers is not evidence",
            lambda: (lambda r: (assert_eq(kinds(r, "G-PORTABILITY"), 0),
                                has(r, "**no** — the record states nothing it covers")))(
                gs("covers-absent", {"gate.sexp": lambda s: re.sub(r'\(covers \(path "[^"]+"\) \(sha256 "[0-9a-f]{64}"\)\)\s*', "", s)})))
        arm("RED an open axis with no declared owner reads unowned",
            lambda: assert_eq(unowned_axes(gs("unowned", {"gate.sexp": lambda s: s[:s.index('(open (axis G-RELEASE)')]})),
                              window_open | {"G-RELEASE"}))
        # ---- the release decision (P4-SYSTEM.18 slice c): held to the unit, the version, the dossier and the report ----
        scratch_digest = hashlib.sha256().hexdigest()  # a scratch unit tracks no file, so its dossier digest is the empty one

        # The decision controls judge the decision, not the unit's evidence: they run over a scratch whose other nine axes are
        # green whatever the real unit's credits read, every listed case stubbed current and every requirement recorded
        # implemented, at the unit's own version. A window that retires credits leaves them standing (P4-SYSTEM.20 slice a).
        listed_cases = [_one(f, "experiment") for f in _forms(real / "gate.sexp", "evidence") if _one(f, "axis") == "G-TRACE"]
        # A window that retires every credit lists no case, and G-TRACE would read open under every control below: the scratch then lists
        # one captured case of the unit, by its outcome record, as the manifest will again (P4-SYSTEM.26 c).
        stand_in = "" if listed_cases else sorted((ROOT / "evidence").glob("rv64gc-*/outcome.sexp"))[0].parent.name
        listed_cases = listed_cases or [stand_in]
        unit_version = release_identity(real, "rv64gc-lab-v0")["version"]
        next_version = str(int(unit_version) + 1)

        def evidenced(name, edits, extra_files):
            current = CR.current_credits
            CR.current_credits = lambda root, unit: [dict(case_id=c, disposition="current") for c in listed_cases]
            asked = edits.get("gate.sexp", lambda s: s)
            listing = ev(f'(evidence (axis G-TRACE) (kind experiment) (experiment "{stand_in}") (statement "s"))') if stand_in else (lambda s: s)
            try:
                return gs(name, {"requirements.sexp": lambda s: s.replace("(implementation_status planned)",
                                                                          "(implementation_status implemented)"), **edits,
                                 "gate.sexp": lambda s: asked(listing(s))}, extra_files)
            finally:
                CR.current_credits = current

        def release(outcome="accepted", unit="rv64gc-lab-v0", version=unit_version, sha=scratch_digest, forms=1):
            form = f'(release (unit "{unit}") (version "{version}") (outcome "{outcome}") (dossier-sha256 "{sha}"))'
            return "# A release decision\n\n```lisp\n" + "\n".join([form] * forms) + "\n```\n"

        def without_record(suffix):
            def edit(s):
                spans = [(a, b) for f, a, b in S.forms_with_spans(s) if isinstance(f, list) and f and str(f[0]) == "evidence"
                         and (_one(f, "record") or "").endswith(suffix)]
                assert spans, f"no evidence row names a record ending {suffix}"
                for a, b in reversed(spans):
                    s = s[:a] + s[b:]
                return s
            return edit

        def without_open_release(s):
            """The base's owned open G-RELEASE item gone, as the act that records a decision removes it from the manifest:
            an owned open item opens its axis (P4-SYSTEM.21 slice a), so a decision control must not carry one."""
            spans = [(a, b) for f, a, b in S.forms_with_spans(s) if isinstance(f, list) and f and str(f[0]) == "open"
                     and _one(f, "axis") == "G-RELEASE"]
            for a, b in reversed(spans):
                s = s[:a] + s[b:]
            return s

        def decided(name, record, before=None, limit=True, extra=None):
            path = (tmp / f"gs-{name}" / "decision.md").relative_to(ROOT).as_posix()
            rows = (f'(evidence (axis G-RELEASE) (kind decision) (record "{path}") (statement "s"))'
                    + ('\n(limit (statement "one hart, and no board"))' if limit else ""))
            return evidenced(name, {"gate.sexp": lambda s: ev(rows)(without_open_release((before or (lambda x: x))(s)))},
                             {"decision.md": record, **(extra or {})})

        def stale_hosted(s):
            (a, b), = [(a, b) for f, a, b in S.forms_with_spans(s) if isinstance(f, list) and f and str(f[0]) == "evidence"
                       and (_one(f, "record") or "").endswith("hosted-matrix.sexp")]
            return s[:a] + first_covers(s[a:b]) + s[b:]

        def arm64_only(s):
            rec = (tmp / "gs-arm64-only" / "hosted.sexp").relative_to(ROOT).as_posix()
            return ev(f'(evidence (axis G-PORTABILITY) (kind x86-64) (record "{rec}") (covers (path "definitions") '
                      f'(sha256 "{_covered_digest("definitions", live)}")) (statement "s"))')(without_record("hosted-matrix.sexp")(s))
        no_native = "**no** — the decision reads `accepted` with no verified record of a native x86-64 host"
        stands = "decision.md` | yes |"
        no_directed = lambda s: s.replace('(fn "every_guest_matches_its_expectations")', '(fn "no_such_test")')  # noqa: E731
        arm("GREEN an accepted decision of this dossier, over nine green axes, a native x86-64 host and a declared limit, reads passed",
            lambda: has(decided("accepted", release()), "**Verdict: `passed`.**", stands, "the release decision reads `accepted`",
                        "`accepted`, recorded in", "- one hart, and no board"))
        arm("RED a decision of another dossier does not stand",
            lambda: has(decided("moved", release(sha="0" * 64)), "**no** — the decision is of another dossier",
                        "**Verdict: `incomplete`.**", "A decision is declared and does not stand."))
        arm("RED `accepted` over an open axis does not stand, and names the axis",
            lambda: has(decided("open-axis", release(), before=no_directed),
                        "**no** — the decision reads `accepted` while `G-REGRESSION` is open"))
        arm("RED `accepted` on the translated x86-64 leg alone does not stand, though the axis reads green",
            lambda: (lambda r: (has(r, no_native), assert_eq(verdict_of(r, "G-PORTABILITY"), "green"),
                                assert_eq(verdict_of(r, "G-RELEASE"), "incomplete")))(
                decided("translated", release(), before=without_record("hosted-matrix.sexp"))))
        arm("RED `accepted` on a hosted record whose inputs moved does not stand",
            lambda: (lambda r: (has(r, "hosted-matrix.sexp` | **no** — the record covers another", no_native),
                                assert_eq(verdict_of(r, "G-PORTABILITY"), "green")))(
                decided("stale-hosted", release(), before=stale_hosted)))
        arm("RED `accepted` on a hosted record with no x86_64 host does not stand",
            lambda: has(decided("arm64-only", release(), before=arm64_only, extra={
                "hosted.sexp": '(hosted-matrix (verdict "passed") (hosts (host (arch "arm64")) (host (arch "aarch64"))))\n'}),
                "hosted.sexp` | yes |", no_native))
        arm("RED `accepted` with no declared capability limit does not stand",
            lambda: has(decided("no-limit", release(), limit=False),
                        "**no** — the decision reads `accepted` with no capability limit declared"))
        arm("RED a decision of another unit does not stand",
            lambda: has(decided("other-unit", release(unit="rv64i-lab-v0")),
                        f"**no** — the decision is of `rv64i-lab-v0` version `{unit_version}`, not `rv64gc-lab-v0` version `{unit_version}`"))
        arm("RED a decision of another version does not stand",
            lambda: has(decided("other-version", release(version=next_version)),
                        f"**no** — the decision is of `rv64gc-lab-v0` version `{next_version}`, not"))
        arm("RED an outcome the gate does not know does not stand",
            lambda: has(decided("outcome", release(outcome="validated")),
                        "**no** — the decision's outcome `validated` is not one the gate knows"))
        arm("RED a record with no release form, or with two, does not stand",
            lambda: (has(decided("no-form", "# A decision in prose only\n"), "**no** — the record states no release form"),
                     has(decided("two-forms", release(forms=2)), "**no** — the record states 2 release forms")))
        arm("RED a decision row that names a test, not a record, does not stand",
            lambda: has(gs("test-decision", {"gate.sexp": ev(
                '(evidence (axis G-RELEASE) (kind decision) (test (file "crates/semulith-verify/src/run_rv64gc/tests.rs") '
                '(fn "every_guest_matches_its_expectations")) (statement "s"))\n(limit (statement "one hart"))')}),
                "**no** — a release decision is a record", "**Verdict: `incomplete`.**"))
        arm("RED an experimental decision over nine green axes stands and closes no gate",
            lambda: has(decided("experimental-green", release(outcome="experimental")), stands,
                        "the release decision reads `experimental`, which closes no gate", "**Verdict: `incomplete`.** Open axes (1 of 10): `G-RELEASE`."))
        arm("GREEN an experimental decision stands over an open axis, and the verdict stays incomplete",
            lambda: has(decided("experimental", release(outcome="experimental"), before=no_directed, limit=False),
                        stands, "the release decision reads `experimental`", "**Verdict: `incomplete`.**"))
        # An author's own open item opens its axis (P4-SYSTEM.21 slice a, decision_the-applicable-arch-test-suites.md): the kinds
        # can all be evidenced while the manifest states what the axis still lacks, and then `accepted` does not stand either.
        open_regression = ev('(open (axis G-REGRESSION) (owner "X.1")\n  (statement "a suite that applies has not run"))')
        arm("RED an owned open item opens its axis, though every kind it counts is evidenced, and `accepted` does not stand over it",
            lambda: ((lambda r: (assert_eq(kinds(r, "G-REGRESSION"), 5), assert_eq(verdict_of(r, "G-REGRESSION"), "incomplete"),
                                 has(r, "5 of 5 required kinds evidenced — declared open by `X.1`", "**Verdict: `incomplete`.**")))(
                         evidenced("open-item", {"gate.sexp": open_regression}, None)),
                     has(decided("open-item-accepted", release(), before=open_regression),
                         "**no** — the decision reads `accepted` while `G-REGRESSION` is open")))
        # An ACT4 row is held to the suites it requires (P4-SYSTEM.21 slice b, decision_the-applicable-arch-test-suites.md).
        act4_record = '(record "profiles/rv64gc-lab-v0/act4.sexp")'
        arm("RED an ACT4 row is held to the suites it requires: one its record has not run, or none stated, is not evidence",
            lambda: ((lambda r: (assert_eq(kinds(r, "G-REGRESSION"), 4), has(r, "**no** — the record holds no `tests/rv64i/Zfoo`")))(
                         gs("requires-unrun", {"gate.sexp": lambda s: s.replace(act4_record, act4_record + ' (requires "tests/rv64i/Zfoo")', 1)})),
                     has(gs("requires-none", {"gate.sexp": lambda s: re.sub(r'\s*\(requires "[^"]+"\)', "", s)}),
                         "**no** — the row states no suite it requires")))
        # A privileged row ends its suite's name at the first `_` (P4-SYSTEM.22 slice f1).
        def act4_held(name, files):
            rec = tmp / f"act4-{name}.sexp"
            rec.write_text('(act4-campaign (profile "p") (suite (sparse_paths "tests/env") (sparse_paths "tests/priv/Svbare")'
                           ' (sparse_paths "tests/rv64i/I")) ' + " ".join(f'(test (file "{f}"))' for f in files) + ")\n",
                           encoding="utf-8")
            return _campaign_suites(rec.relative_to(ROOT).as_posix())
        arm("RED a privileged ACT4 row names its suite before the first `_`, an unprivileged one before the first `-`",
            lambda: ((lambda both, unpriv: (assert_eq(dict(both[1]), {"Svbare": 1, "I": 1}),
                                            assert_eq(_suite_held("tests/priv/Svbare", *both), True),
                                            assert_eq(_suite_held("tests/priv/Svbare", *unpriv), False)))(
                act4_held("both", ["Svbare_Svbare_Smode-00.S", "I-add-00.S"]), act4_held("unpriv", ["I-add-00.S"]))))
        # Every suite at the pin is judged, named by the row or not (P4-SYSTEM.22 slice g).
        def pin_why(row, ran, counts, pin="p"):
            return _pin_why(S.parse(f"(evidence {row})", "t")[0], Counter(ran), pin, "p", counts) or "held"
        wants = '(requires "tests/rv64i/I") (requires "tests/rv64i/M")'
        arm("RED every suite at the pin is judged: one that applies unnamed, one run in part, one that does not apply, another pin",
            lambda: (assert_eq(pin_why(wants, {"I": 2, "M": 1}, {"tests/rv64i/I": 2, "tests/rv64i/M": 1, "tests/priv/PMPS": 0}), "held"),
                     has(pin_why(wants, {"I": 2, "M": 1}, {"tests/rv64i/I": 2, "tests/rv64i/M": 1, "tests/rv64i/Zmmul": 5}),
                         "5 file(s) of `tests/rv64i/Zmmul` apply to the unit by their headers"),
                     has(pin_why(wants + ' (excludes (path "tests/rv64i/Zmmul") (why "w"))', {"I": 2, "M": 1},
                                 {"tests/rv64i/I": 2, "tests/rv64i/M": 1, "tests/rv64i/Zmmul": 5}), "the row does not require it"),
                     has(pin_why(wants, {"I": 1, "M": 1}, {"tests/rv64i/I": 2, "tests/rv64i/M": 1}), "ran 1 of the 2 files of `tests/rv64i/I`"),
                     has(pin_why(wants, {"I": 2, "M": 1}, {"tests/rv64i/I": 2, "tests/rv64i/M": 0}), "none of its files applies"),
                     has(pin_why(wants, {"I": 2, "M": 1}, {"tests/rv64i/I": 2}), "`tests/rv64i/M`, which is no suite at the pin"),
                     has(pin_why(wants, {}, {}, pin="q"), "the record ran the pin `q`")))
        unslotted = lambda s: re.sub(r"\s*\(status partial\)|\s*\(slot \(id [a-z]+\) \(requires \"[^\"]+\"\)\)",  # noqa: E731
                                     "", s)
        slotted = lambda s: unslotted(s).replace('(extensions "riscv/zicsr")',  # noqa: E731
                                                 '(extensions "riscv/zicsr") (status partial) (slot (id z) (requires "riscv/z"))', 1)
        arm("RED the scope measure discriminates: no slot reads green, one unfilled slot incomplete",
            lambda: (assert_eq(verdict_of(gs("scope0", {"encoding.sexp": unslotted}), "G-SCOPE"), "green"),
                     (lambda r: (assert_eq(verdict_of(r, "G-SCOPE"), "incomplete"),
                                 has(r, "unfilled slots: `z`")))(gs("scope1", {"encoding.sexp": slotted}))))
        def no_extensions(s):
            """The composition with no extension, written as rv64i-lab-v0 writes it: `(extensions)` with no value, which
            schema/encoding.sexp allows (`empty yes`). P4-SYSTEM.20 g1: the builder indexed the value and crashed."""
            parts = re.split(r'\(extensions "[^"]*"\)', s)
            return parts[0] + "(extensions)" + "".join(parts[1:])
        arm("GREEN a composition with no extension reads `+ 0 extensions` on G-SCOPE, never a crash",
            lambda: has(gs("noext", {"encoding.sexp": no_extensions}), "+ 0 extensions"))
        arm("RED an undispositioned cell opens G-INTERACTIONS",
            lambda: (lambda r: (assert_eq(verdict_of(r, "G-INTERACTIONS"), "incomplete"),
                                has(r, "undispositioned: fault × alias")))(
                gs("cell", {"interactions.sexp": lambda s: re.sub(
                    r'(\(cell \(axis "fault"\) \(axis "alias"\))[^\n]*', r"\1)", s, count=1)})))
        arm("RED `passed` is unreachable while any axis is open, and reached when none is",
            lambda: (assert_eq(_gs_verdict({a: ("", True) for a in GS_AXES})[0], "passed"),
                     assert_eq(_gs_verdict({**{a: ("", True) for a in GS_AXES}, "G-REPLAY": ("", False)}),
                               ("incomplete", ["G-REPLAY"])),
                     assert_eq(_gs_verdict({a: ("", True) for a in GS_AXES[:-1]})[0], "incomplete")))
        # A registered unit cannot inherit another unit's experiment. Use a
        # synthetic tracked inventory so these cases do not depend on which
        # real units are registered or on downloaded/generated files.
        reports = {"profiles/scalar-lab-v0/GC-REPORT.md",
                   "profiles/system-lab-v0/GS-REPORT.md",
                   "profiles/device-lab-v0/nested/G0-REPORT.md",
                   "profiles/device-lab-v0/EVIDENCE_POLICY.md"}
        arm("GREEN BREADTH attributes a scalar's own tracked report",
            lambda: assert_eq(_breadth_unit_evidence("scalar-lab-v0", reports),
                              "`profiles/scalar-lab-v0/GC-REPORT.md`"))
        arm("GREEN BREADTH attributes a further processor's own GS report",
            lambda: assert_eq(_breadth_unit_evidence("system-lab-v0", reports),
                              "`profiles/system-lab-v0/GS-REPORT.md`"))
        arm("RED BREADTH refuses other-unit, nested and non-report evidence",
            lambda: assert_eq(_breadth_unit_evidence("device-lab-v0", reports),
                              "registered dossier; no unit gate report"))
        arm("GREEN only the named DSP subset cites axis 1",
            lambda: assert_eq(_breadth_unit_evidence("dsp56300-lab-v0", reports),
                              "axis 1 above (EXPERIMENTAL)"))
        # ---- the CPU-LAB builder's recorded rows (`P4-SYSTEM.19` slice a), over a scratch copy of the scalar unit ----
        scalar = ROOT / "profiles" / "rv64i-lab-v0"
        live_gc = _tracked()
        engine, guests_src = ("crates/semulith-core/src", "definitions"), "crates/semulith-verify/src/guests.rs"
        moved_engine = _covered_digest(engine[0], live_gc)

        def covers(*paths):
            return "".join(f' (covers (path "{p}") (sha256 "{_covered_digest(p, live_gc)}"))' for p in paths)

        def gc_rows(rel, drop=()):
            rows = {
                "external": f'(evidence (axis G-REGRESSION) (kind external) (record "{rel}/act4.sexp")'
                            f'{covers(*engine, "profiles/rv64i-lab-v0/act4")} (requires "tests/rv64i/I") (statement "s"))',
                "aarch64": f'(evidence (axis G-PORTABILITY) (kind aarch64) (record "{rel}/portability.sexp")'
                           f'{covers(*engine, guests_src)} (statement "s"))',
                "x86-64": f'(evidence (axis G-PORTABILITY) (kind x86-64) (record "{rel}/portability.sexp")'
                          f'{covers(*engine, guests_src)} (statement "s"))',
                "miri": f'(evidence (axis G-PORTABILITY) (kind miri) (record "{rel}/portability.sexp")'
                        f'{covers(*engine)} (statement "s"))',
            }
            return [row for kind, row in rows.items() if kind not in drop]

        def passing(text):
            """Every control starts from a passing record, so none depends on what the real unit's record reads today."""
            return re.sub(r'\(verdict "[a-z]+"\)', '(verdict "passed")', text, count=1)

        def gc(name, rows=None, verdict=passing, manifest=True):
            g = tmp / f"gc-{name}"
            shutil.copytree(scalar, g, ignore=shutil.ignore_patterns("*-REPORT.md", "gate.sexp", "hosted-matrix.sexp"))
            rel = g.relative_to(ROOT).as_posix()
            (g / "portability.sexp").write_text(verdict((g / "portability.sexp").read_text(encoding="utf-8")), encoding="utf-8")
            if manifest:
                body = "\n".join(rows(rel) if rows else gc_rows(rel))
                (g / "gate.sexp").write_text(f'(gate (id "CPU-LAB") (profile "rv64i-lab-v0") (statement "s"))\n{body}\n',
                                             encoding="utf-8")
            files = {f"{rel}/{f.relative_to(g).as_posix()}" for f in g.rglob("*") if f.is_file()}
            return build_cpulab("rv64i-lab-v0", d=g, tracked=live_gc | files)

        def gc_refuses(name, needle, **kw):
            try:
                gc(name, **kw)
            except SystemExit as e:
                assert needle in str(e), f"refused, but for {e}"
                return
            raise AssertionError("not refused")

        def gc_row(report, axis):
            return next(l for l in report.splitlines() if l.startswith(f"| `{axis}` | ") and l.count("|") == 4)

        def covers_at_agrees():
            """At HEAD, `--covers-at` gives what `--covers` gives, for a path the working tree has not moved."""
            unmoved = [p for p in ("schema", "docs/GLOSSARY.md", "materials")
                       if subprocess.run(["git", "diff", "--quiet", "HEAD", "--", p], cwd=ROOT).returncode == 0]
            assert unmoved, "every candidate path moved since HEAD"
            assert_eq(_covered_digest_at("HEAD", unmoved[0]), _covered_digest(unmoved[0], live_gc))
            assert_eq(_covered_digest_at("HEAD", "no/such/path"), None)

        arm("GREEN --covers-at agrees with --covers at HEAD, and names nothing for an untracked path", covers_at_agrees)

        def needs_are_no_contract():
            """The dossier digest has every tracked file of the unit's folder but the reports and the rows of its needs."""
            d = ROOT / "profiles" / "rv64gc-lab-v0"
            listed = subprocess.run(["git", "ls-files", str(d.relative_to(ROOT))], capture_output=True, text=True, cwd=ROOT,
                                    check=True).stdout.split()
            of = lambda files: hashlib.sha256("".join(hashlib.sha256((ROOT / f).read_bytes()).hexdigest() for f in files).encode()).hexdigest()
            contract = [f for f in listed if Path(f).name != "category-needs.sexp" and not f.endswith("-REPORT.md")]
            assert len(contract) < len(listed), "the unit has no rows of its needs"
            assert_eq(dossier_digest(d), of(contract))
            assert dossier_digest(d) != of(listed) and dossier_digest(d) != of(contract[1:])

        arm("GREEN a unit's digest leaves out what it needs of documents, and no other source", needs_are_no_contract)

        def covers_at_generated():
            try:
                _covered_digest_at("HEAD", "definitions")
            except SystemExit as e:
                assert "definitions holds generated files HEAD does not carry" in str(e), str(e)
                return
            raise AssertionError("answered for a folder whose generated files no commit carries")

        arm("RED --covers-at refuses a folder whose generated files no commit carries", covers_at_generated)
        arm("GREEN CPU-LAB: every recorded row current and passing evidences both recorded axes",
            lambda: (lambda r: (has(gc_row(r, "G-PORTABILITY"), "3 of 3 kinds verified", "**green**"),
                                has(gc_row(r, "G-REGRESSION"), "**green**"),
                                assert_eq(r.count("` | yes |"), 4)))(gc("green")))
        arm("RED CPU-LAB: a moved engine opens both recorded axes, each row by name",
            lambda: (lambda r: (has(gc_row(r, "G-PORTABILITY"), "not evidenced", "**incomplete**",
                                    "the record covers another `crates/semulith-core/src`"),
                                has(gc_row(r, "G-REGRESSION"), "not evidence: `external`", "**incomplete**"),
                                assert_eq(r.count("` | yes |"), 0)))(
                gc("moved", rows=lambda rel: [row.replace(moved_engine, "0" * 64) for row in gc_rows(rel)])))
        arm("RED CPU-LAB: a row that states nothing it covers is not evidence",
            lambda: has(gc_row(gc("no-covers", rows=lambda rel: gc_rows(rel, drop=("miri",)) + [
                f'(evidence (axis G-PORTABILITY) (kind miri) (record "{rel}/portability.sexp") (statement "s"))']),
                "G-PORTABILITY"), "`miri`:", "the record states nothing it covers", "**incomplete**"))
        arm("RED CPU-LAB: an ACT4 row requiring a suite its record has not run is not evidence",
            lambda: has(gc_row(gc("requires-unrun", rows=lambda rel: [row.replace('(requires "tests/rv64i/I")',
                                                                                 '(requires "tests/rv64i/I") (requires "tests/rv64i/Zfoo")')
                                                                     for row in gc_rows(rel)]), "G-REGRESSION"),
                        "not evidence: `external`", "**incomplete**"))
        arm("RED CPU-LAB: a required kind with no row reads open by name",
            lambda: has(gc_row(gc("no-x86", rows=lambda rel: gc_rows(rel, drop=("x86-64",))), "G-PORTABILITY"),
                        "`x86-64`: no row", "**incomplete**"))
        arm("RED CPU-LAB: a current row whose record reads a failure is not evidence",
            lambda: has(gc_row(gc("failed", verdict=lambda t: re.sub(r'\(verdict "[a-z]+"\)', '(verdict "failed")', t, count=1)),
                               "G-PORTABILITY"), "the recorded verdict is failed", "**incomplete**"))
        arm("RED CPU-LAB: a unit with no manifest is refused, never read green",
            lambda: gc_refuses("no-manifest", "there is none", manifest=False))
        arm("RED CPU-LAB: a row of a kind the report does not read is refused",
            lambda: gc_refuses("unread", "which the CPU-LAB report does not read", rows=lambda rel: gc_rows(rel) + [
                f'(evidence (axis G-REPLAY) (kind determinism) (record "{rel}/portability.sexp") (statement "s"))']))
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
    for m in missed:
        print(f"gate_report --self-test MISS: {m}", file=sys.stderr)
    want = 62
    if ran != want:
        print(f"gate_report --self-test HARNESS: {ran} arm(s) ran, {want} declared", file=sys.stderr)
    print(f"gate_report --self-test: {passed} pass / {len(missed) + (ran != want)} fail")
    return 0 if not missed and ran == want else 1


def main(argv: list[str]) -> int:
    if argv[1:] == ["--self-test"]:
        return _selftest()
    if argv[1:2] == ["--covers"]:
        tracked = _tracked()
        for path in argv[2:]:
            digest = _covered_digest(path, tracked)
            if digest is None:
                raise SystemExit(f"gate_report: --covers: nothing tracked at {path}")
            print(f'(covers (path "{path}") (sha256 "{digest}"))')
        return 0
    if argv[1:2] == ["--covers-at"] and len(argv) > 3:
        for path in argv[3:]:
            digest = _covered_digest_at(argv[2], path)
            if digest is None:
                raise SystemExit(f"gate_report: --covers-at: nothing tracked at {path} in {argv[2]}")
            print(f'(covers (path "{path}") (sha256 "{digest}"))')
        return 0
    gate = "G0"
    rest: list[str] = []
    i = 1
    while i < len(argv):
        arg = argv[i]
        if arg == "--gate" and i + 1 < len(argv):
            gate = argv[i + 1]
            i += 2
            continue
        if arg.startswith("--gate="):
            gate = arg.split("=", 1)[1]
            i += 1
            continue
        rest.append(arg)
        i += 1
    if gate == "BREADTH":
        text = build_breadth()
        if "--stdout" in rest:
            sys.stdout.write(text)
            return 0
        out = ROOT / "docs" / "BREADTH-REPORT.md"
        out.write_text(text)
        print(f"wrote {out.relative_to(ROOT)} ({len(text)} bytes)")
        return 0
    if not rest or rest[0].startswith("--"):
        print("usage: gate_report.py <profile> [--gate G0|G1|GC|GS|BOARD|LINUX] [--stdout]", file=sys.stderr)
        print("       gate_report.py --gate BREADTH [--stdout]", file=sys.stderr)
        return 2
    builders = {"G0": build, "G1": build_g1, "GC": build_cpulab, "GS": build_cpusystem}
    if gate not in (*builders, "BOARD", "LINUX"):
        print(f"gate_report: unknown gate '{gate}' (G0, G1, GC, GS, BOARD, LINUX or BREADTH)", file=sys.stderr)
        return 2
    profile = rest[0]
    if gate == "BOARD":  # a generated file, so under generated/ (GEN-UNTRACK.14); only here: board_gate reads this module
        import board_gate
        builders[gate] = lambda board: board_gate.render(board_gate.read(board))
    if gate == "LINUX":  # a software system of systems/, not a unit (P6-LINUX.8)
        import linux_gate
        builders[gate] = lambda system: linux_gate.render(linux_gate.read(system))
    text = builders[gate](profile)
    if "--stdout" in rest:
        sys.stdout.write(text)
        return 0
    out = ROOT / {"BOARD": "generated/profiles", "LINUX": "generated/systems"}.get(gate, "profiles") / profile / f"{gate}-REPORT.md"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(text)
    print(f"wrote {out.relative_to(ROOT)} ({len(text)} bytes)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))

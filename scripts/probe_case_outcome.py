#!/usr/bin/env python3
"""Controls for the case outcome record (`case_outcome.py`, GEN-UNTRACK.3 slice a), and its real-tree check.

Each control builds a stand-in case in scratch from tracked sources alone: no evidence byte is copied
(decision_captured-evidence-stays-local.md, point 4). The stand-in's baseline expectation is the tracked canonical one
beside its guest source, its configuration-effect trace is synthesized from that expectation with one value changed,
and its page-table traces are the walk controls' synthetic pair; every other produced file is stand-in bytes, with a
receipt in the shape `retain_div_capture.py` writes. Replay is a stand-in too, since the measured one runs this
checkout's tools on this checkout only.

`--mutation <seam>` replaces one load-bearing predicate of the tool for the synthetic controls; at least one must then
fail. The real-tree test runs the live, unmutated tool over every case of this checkout, so it judges the same on a
host that holds the captured bytes and on one that does not: there, every recorded file reads `unavailable`, never a
finding. It prints the real tree's summary line before the tally.
"""
from __future__ import annotations

import argparse
import json
from pathlib import Path
import shutil
import sys
import tempfile
import types
import unittest

import capture_div as A
import case_outcome as Live
import dossier_sexp as D
import probe_walk_trace as WalkControls
import retain_div_capture as T

ROOT = Path(__file__).resolve().parent.parent
TOOL = ROOT / "scripts/case_outcome.py"
CASE = "rv64gc-stand-in-v1"
PROFILE = "rv64gc-lab-v0"
EXPECTATION = ROOT / "profiles/rv64gc-lab-v0/guests/alu-imm-forms.expected.sexp"  # tracked; prepared inputs copy it
EFFECT_STEP = 1  # the synthesized effect trace differs from the expectation here
COMMIT = "4af5a68bbec9f1bf0922ec3787f829e029c15f29"
M = Live
MUTATIONS = {
    "write-once": ('    _require(not recorded(root, case_id), f"{case_id}: already holds an outcome record; it is written once")\n', ""),
    "exclusive": ('with target.open("x", encoding="utf-8") as stream:', 'with target.open("w", encoding="utf-8") as stream:'),
    "write-unowned": ("    _require(not unowned, ", "    _require(True, "),
    "complete": ('            _require(all(present), f"{item.case_id}: its {name} files', '            _require(True, f"{item.case_id}: its {name} files'),
    "partial-reference": ("_require(all(present) or not any(present), ", "_require(True, "),
    "symlink": ('    _require(not target.is_symlink(), f"{path}: a symlink', '    _require(True, f"{path}: a symlink'),
    "absent-unavailable": ("        if not _present(root, path):\n            report.unavailable += 1\n            continue\n", ""),
    "digest": ('        if (digest, size) != (entry["sha256"], entry["byte_size"]):\n', "        if False:\n"),
    "unrecorded-capture": ("        if captured:\n", "        if False:\n"),
    "unlisted": ('                        for path in _beside(root, item) if path not in listed]\n', "                        for path in ()]\n"),
    "structure": ("    report.findings += _structure(record, item)\n", ""),
    "receipt-rederive": ("                if derived[name] != record[name]:\n", "                if False:\n"),
    "effect-rederive": ('            if derive_effect(root, item) != record["config_effect"]:\n', "            if False:\n"),
    "walk-rederive": ('            if derive_walk(root, item) != record["walk_comparison"]:\n', "            if False:\n"),
    # GEN-UNTRACK.3 b1: the regeneration step.
    "regenerate-digest": ('            if (hashlib.sha256(payload).hexdigest(), len(payload)) != (entry["sha256"], entry["byte_size"]):\n',
                          "            if False:\n"),
    "regenerate-offline": ('if entry["cls"] == cls and entry["replay"] == "offline" and not _present(root, entry["path"])]',
                           'if entry["cls"] == cls and not _present(root, entry["path"])]'),
    "regenerate-present": ('if entry["cls"] == cls and entry["replay"] == "offline" and not _present(root, entry["path"])]',
                           'if entry["cls"] == cls and entry["replay"] == "offline"]'),
    # P4-SYSTEM.23 d: a declared case's inputs from its pins.
    "regenerate-declared": ('else (pinned(root, case_id), "its declaration\'s pin")', 'else ([], "its declaration\'s pin")'),
    "regenerate-pin": ('entries.append(dict(cls="prepared", path=base + str(name), sha256=digest,',
                       'entries.append(dict(cls="prepared", path=base + str(name), sha256=None,'),
    "regenerate-unpinned": ('            if entry["sha256"] is None:\n                continue', '            if False:\n                continue'),
    # P4-SYSTEM.23 d: a recorded case no credit names whose rebuilt class differs is named stale, and the rest goes on.
    "stale-credited": (" and not credited(root, case_id), reason)", ", reason)"),
    "stale-declared": ("stale is not None and record is not None and", "stale is not None and"),
    "stale-stops": ("            break  # the classes after it", "            continue  # the classes after it"),
    "credit-read": ("return any(str(named[1]) == case_id", "return any(False and str(named[1]) == case_id"),
    "pins-read": ('            raise OutcomeRefused(f"{case_id}: its declaration pins no name, size and digest', '            return []\n            raise OutcomeRefused(f"{case_id}: its declaration pins no name, size and digest'),
}


def stand_in_replay(calls=None, during=None):
    """Prepared and declared files offline, the rest needing the reference binary; records each call, may act during it."""
    def replay(root, item, classes):
        if calls is not None:
            calls.append(item.case_id)
        if during is not None:
            during()
        needs = dict(observed="reference-binary", result="reference-binary", effect="reference-binary", walk="reference-binary")
        return {path: needs.get(name, "offline") for name in classes for path in item.paths[name]}
    return replay


def effect_trace(*, change_step=EFFECT_STEP) -> str:
    """A Sail-format trace of the tracked expectation, one value at `change_step` changed: a configuration with an effect."""
    expected = D.load_expectations(EXPECTATION)
    lines = []
    for step in expected["step"]:
        lines.append(f"[{step['n']}] [M]: 0x{0x80000000 + 4 * step['n']:016x} (0x00000013) {step['insn']}")
        for register, value in step["writes"].items():
            number = int(value, 16) ^ (1 if step["n"] == change_step else 0)
            lines.append(f"{register} <- 0x{number:016x}")
    return "\n".join(lines) + "\n"


def receipt(case: str, *, legacy: bool = False, verdicts=("AGREE", "AGREE", "DIVERGE")) -> dict:
    """A receipt in the shape retain_div_capture.receipt writes; `legacy` is the first capture's hand-written shape."""
    return dict(format_version=Live.RECEIPT_FORMAT, case_id=case, profile_id=PROFILE, source_declaration_commit=COMMIT,
                disposition="pending", complete_canonical_capture=True, qualification=False,
                comparison=dict(disposition="satisfied", runs=[dict(run_kind=kind, comparison=dict(verdict=verdict))
                                                               for kind, verdict in zip(Live.RUN_KINDS, verdicts)]),
                runs=[dict(kind="recorded" if legacy else kind, process="recorded", pid=100 + index, exit=0)
                      for index, kind in enumerate(Live.RUN_KINDS)])


class OutcomeTests(unittest.TestCase):
    def setUp(self):
        scratch = ROOT / "target" / "tmp"
        scratch.mkdir(parents=True, exist_ok=True)
        self.td = tempfile.TemporaryDirectory(dir=scratch)
        self.root = Path(self.td.name).resolve()
        (self.root / "schema").mkdir()
        shutil.copy(ROOT / Live.SCHEMA, self.root / Live.SCHEMA)
        self.case = self.root / "evidence" / CASE
        self.reference = self.root / "profiles" / PROFILE / "reference"
        self.reference.mkdir(parents=True)

    def tearDown(self):
        self.td.cleanup()

    def build(self, *, effect=False, walk=False, captured=True, legacy=False, pins=False):
        """A stand-in case: its declaration, the four prepared inputs, the three declarations and, when captured, the rest.
        With `pins`, the declaration pins each prepared input's size and digest, as a reviewed declaration does."""
        self.case.mkdir(parents=True)
        (self.case / "guest.elf").write_bytes(b"\x7fELF stand-in guest")
        (self.case / "reference-config.json").write_text("{}\n")
        shutil.copy(EXPECTATION, self.case / "baseline.expected.sexp")
        (self.case / "control.expected.sexp").write_text(";; stand-in control expectation\n")
        def pin(name):
            data = (self.case / name).read_bytes()
            return f' (byte_size {len(data)}) (sha256 "{Live.hashlib.sha256(data).hexdigest()}")' if pins else ""
        prepared = ("guest.elf", "reference-config.json", "baseline.expected.sexp", "control.expected.sexp")
        (self.case / "case.sexp").write_text(f'(case (id "{CASE}") (profile_id "{PROFILE}")'
                                             + "".join(f' (prepared (name "{name}"){pin(name)})' for name in prepared) + ")\n")
        for name in Live.DECLARED:
            (self.case / name).write_text(f";; stand-in {name}\n")
        if not captured:
            return
        for name in Live.OBSERVED:
            (self.case / name).write_text(f"stand-in {name}\n")
        (self.case / "measured-experiment.sexp").write_text(";; stand-in measured record\n")
        (self.case / "verification.json").write_text(json.dumps(receipt(CASE, legacy=legacy), indent=2) + "\n")
        if effect:
            (self.reference / f"{CASE}.effect.sexp").write_text(";; stand-in effect record\n")
            (self.reference / f"{CASE}.effect.trace").write_text(effect_trace())
        if walk:
            (self.reference / f"{CASE}.walk.sexp").write_text(";; stand-in walk record\n")
            (self.reference / f"{CASE}.walk.trace").write_text(WalkControls.TWO)
            (self.reference / f"{CASE}.walk.lab").write_text(WalkControls.OURS)

    def write(self, **kwargs):
        kwargs.setdefault("replay", stand_in_replay())
        return M.write(self.root, CASE, "2026-11-23", **kwargs)

    def check(self):
        return M.check_case(self.root, CASE)

    def record(self) -> Path:
        return self.case / Live.RECORD

    def edit_record(self, before: str, after: str):
        text = self.record().read_text()
        self.assertEqual(text.count(before), 1, before)
        self.record().write_text(text.replace(before, after))

    def produced(self):
        """Every produced file and reference capture of the stand-in: what a clone without the bytes lacks."""
        return [path for path in sorted(self.case.iterdir()) if path.name not in ("case.sexp", Live.RECORD)] + sorted(self.reference.iterdir())

    def test_a_complete_capture_writes_a_record_that_checks_current(self):
        self.build()
        text = self.write()
        self.assertIn('(run (kind control) (exit 0) (verdict "DIVERGE"))', text)
        self.assertIn(f'(declaration_commit "{COMMIT}")', text)
        report = self.check()
        self.assertEqual((report.state, report.findings, report.current, report.unavailable), ("recorded", [], 21, 0))

    def test_effect_and_walk_captures_are_recorded_with_their_outcomes(self):
        self.build(effect=True, walk=True)
        text = self.write()
        self.assertIn(f'(config_effect (verdict "DIVERGE") (first_step {EFFECT_STEP})', text)
        self.assertIn("(walk_comparison (held yes)", text)
        self.assertIn(f'(path "profiles/{PROFILE}/reference/{CASE}.walk.lab")', text)
        report = self.check()
        self.assertEqual((report.findings, report.current), ([], 26))

    def test_the_first_captures_receipt_shape_reads(self):
        self.build(legacy=True)
        self.assertIn('(run (kind baseline) (exit 0) (verdict "AGREE"))', self.write())
        self.assertEqual(self.check().findings, [])

    def test_a_second_write_refuses_before_measuring_anything(self):
        self.build()
        first = self.write()
        calls = []
        with self.assertRaises(M.OutcomeRefused):
            self.write(replay=stand_in_replay(calls))
        self.assertEqual(calls, [], "a recorded case is refused before its replay is measured")
        self.assertEqual(self.record().read_text(), first)

    def test_a_record_appearing_during_the_write_is_kept(self):
        self.build()
        def appear():
            self.record().write_text(";; another writer's record\n")
        with self.assertRaises(M.OutcomeRefused):
            self.write(replay=stand_in_replay(during=appear))
        self.assertEqual(self.record().read_text(), ";; another writer's record\n")

    def test_an_incomplete_capture_is_refused(self):
        self.build()
        (self.case / "repeat.trace").unlink()
        with self.assertRaisesRegex(M.OutcomeRefused, "observed files are not all present: the capture is incomplete"):
            self.write()
        self.assertFalse(self.record().exists())

    def test_a_partial_reference_capture_is_refused(self):
        self.build(effect=True)
        (self.reference / f"{CASE}.effect.sexp").unlink()
        with self.assertRaisesRegex(M.OutcomeRefused, "its effect capture is partial"):
            self.write()
        self.assertFalse(self.record().exists())

    def test_a_file_no_class_owns_refuses_the_write(self):
        self.build()
        (self.case / "notes.txt").write_text("unowned\n")
        with self.assertRaises(M.OutcomeRefused):
            self.write()
        self.assertFalse(self.record().exists())

    def test_absent_bytes_read_unavailable_never_a_finding(self):
        self.build(effect=True, walk=True)
        self.write()
        for path in self.produced():
            path.unlink()
        report = self.check()
        self.assertEqual((report.state, report.findings, report.current, report.unavailable), ("recorded", [], 0, 26))

    def test_a_differing_byte_is_a_finding(self):
        self.build()
        self.write()
        with (self.case / "baseline.stdout").open("a") as stream:
            stream.write("x")
        self.assertIn("baseline.stdout: SHA256 or size differs", " ".join(self.check().findings))

    def test_a_symlink_is_a_finding(self):
        self.build()
        self.write()
        target = self.case / "baseline.stderr"
        copy = self.root / "elsewhere.stderr"
        shutil.copy(target, copy)
        target.unlink()
        target.symlink_to(copy)
        self.assertIn("a symlink", " ".join(self.check().findings))

    def test_a_capture_without_a_record_is_a_finding(self):
        self.build()
        report = self.check()
        self.assertEqual(report.state, "empty")
        self.assertIn("captured with no outcome record", " ".join(report.findings))

    def test_a_declared_case_without_a_capture_is_no_finding(self):
        self.build(captured=False)
        report = self.check()
        self.assertEqual((report.state, report.findings), ("declared", []))

    def test_a_file_beside_a_record_that_it_does_not_list_is_a_finding(self):
        self.build()
        self.write()
        (self.reference / f"{CASE}.effect.trace").write_text(effect_trace())
        self.assertIn("the record does not list it", " ".join(self.check().findings))

    def test_a_record_missing_a_file_line_is_a_finding(self):
        self.build(effect=True)  # 23 files: one line fewer still meets the schema's 21
        text = self.write()
        line = next(line for line in text.splitlines() if f"{CASE}.effect.sexp" in line)
        self.record().write_text(text.replace(line + "\n", ""))
        self.assertIn(f"missing profiles/{PROFILE}/reference/{CASE}.effect.sexp", " ".join(self.check().findings))

    def test_a_replay_its_inputs_do_not_allow_is_a_finding(self):
        self.build()
        self.write()
        text = self.record().read_text()
        line = next(line for line in text.splitlines() if "control.trace" in line)
        self.record().write_text(text.replace(line, line.replace("(replay reference-binary)", "(replay offline)")))
        self.assertIn("control.trace replays offline", " ".join(self.check().findings))

    def test_a_changed_verdict_does_not_re_derive_while_its_receipt_is_present(self):
        self.build()
        self.write()
        self.edit_record('(kind control) (exit 0) (verdict "DIVERGE")', '(kind control) (exit 0) (verdict "AGREE")')
        self.assertIn("runs field does not re-derive", " ".join(self.check().findings))
        (self.case / "verification.json").unlink()
        self.assertEqual(self.check().findings, [], "without its receipt the verdict is unavailable, not a finding")

    def test_a_changed_effect_outcome_does_not_re_derive(self):
        self.build(effect=True)
        self.write()
        self.edit_record(f"(first_step {EFFECT_STEP})", f"(first_step {EFFECT_STEP + 1})")
        self.assertIn("config_effect does not re-derive", " ".join(self.check().findings))

    def test_a_changed_walk_outcome_does_not_re_derive(self):
        self.build(walk=True)
        self.write()
        self.edit_record("(walk_comparison (held yes)", "(walk_comparison (held no)")
        self.assertIn("walk_comparison does not re-derive", " ".join(self.check().findings))

    def stash(self) -> dict:
        """The stand-in case's prepared and declared bytes, by class: what a stand-in deriver gives back."""
        return {cls: {Path(path).name: (self.root / path).read_bytes() for path in M.inventory(self.root, CASE).paths[cls]}
                for cls in M.REGENERATED}

    def test_regenerate_rebuilds_each_absent_offline_file_and_nothing_else(self):
        self.build()
        self.write()
        stash, derived = self.stash(), []
        for path in self.produced():
            path.unlink()
        def derive(root, case_id, cls):
            derived.append(cls)
            return stash[cls]
        written = M.regenerate(self.root, CASE, derive=derive)
        self.assertEqual((len(written), derived), (7, ["prepared", "declared"]))
        report = self.check()
        self.assertEqual((report.findings, report.current, report.unavailable), ([], 7, 14))

    def test_regenerated_bytes_that_differ_write_nothing_of_their_class(self):
        self.build()
        self.write()
        stash = self.stash()
        for name in stash["prepared"]:
            (self.case / name).unlink()
        stash["prepared"]["control.expected.sexp"] = b";; another expectation\n"
        with self.assertRaisesRegex(M.OutcomeRefused, "control.expected.sexp: the regenerated bytes differ"):
            M.regenerate(self.root, CASE, derive=lambda root, case_id, cls: stash[cls])
        self.assertEqual([name for name in stash["prepared"] if (self.case / name).exists()], [])

    def test_regenerate_never_touches_a_present_file(self):
        self.build()
        self.write()
        stash = self.stash()
        (self.case / "dependencies.sexp").unlink()
        (self.case / "guest.elf").write_bytes(b"a present file, whatever it holds")
        written = M.regenerate(self.root, CASE, derive=lambda root, case_id, cls: stash[cls])
        self.assertEqual(written, [f"evidence/{CASE}/dependencies.sexp"])
        self.assertEqual((self.case / "guest.elf").read_bytes(), b"a present file, whatever it holds")

    def test_a_file_its_record_calls_unavailable_is_never_rebuilt(self):
        """The legacy shape: an input today's tools no longer reproduce, and the declarations and capture that rest on it."""
        self.build()
        def legacy(root, item, classes):
            replay = stand_in_replay()(root, item, classes)
            unavailable = [f"evidence/{CASE}/reference-config.json", *item.paths["declared"], *item.paths["observed"], *item.paths["result"]]
            return {**replay, **{path: "unavailable" for path in unavailable}}
        self.write(replay=legacy)
        stash, derived = self.stash(), []
        (self.case / "reference-config.json").unlink()
        (self.case / "authorities.sexp").unlink()
        def derive(root, case_id, cls):
            derived.append(cls)
            return stash[cls]
        self.assertEqual((M.regenerate(self.root, CASE, derive=derive), derived), ([], []))
        self.assertFalse((self.case / "reference-config.json").exists())

    # P4-SYSTEM.23 d: a case declared and not yet captured holds no record, and a fresh clone rebuilds its inputs from its
    # declaration's pins, then its declarations, which nothing pins before their capture.
    def test_a_declared_case_is_rebuilt_from_its_pins(self):
        self.build(captured=False, pins=True)
        stash, derived = self.stash(), []
        for path in self.produced():
            path.unlink()
        def derive(root, case_id, cls):
            derived.append(cls)
            return stash[cls]
        written = M.regenerate(self.root, CASE, derive=derive)
        self.assertEqual((len(written), derived), (7, ["prepared", "declared"]))
        self.assertEqual(self.stash(), stash)
        self.assertFalse(self.record().exists())

    def test_a_declared_input_that_differs_from_its_pin_writes_nothing_of_its_class(self):
        self.build(captured=False, pins=True)
        stash = self.stash()
        for path in self.produced():
            path.unlink()
        stash["prepared"]["guest.elf"] = b"\x7fELF another guest"
        with self.assertRaisesRegex(M.OutcomeRefused, "guest.elf: the regenerated bytes differ from its declaration's pin"):
            M.regenerate(self.root, CASE, derive=lambda root, case_id, cls: stash[cls], stale=[])  # never stale: no record
        self.assertEqual(self.produced(), [])

    def stale_setup(self, cls, name):
        """A recorded stand-in with nothing produced on disk, whose deriver gives other bytes for one file: a moved pin."""
        self.build()
        self.write()
        stash, derived = self.stash(), []
        for path in self.produced():
            path.unlink()
        stash[cls][name] = b";; other bytes: a pinned input moved since the capture\n"
        def derive(root, case_id, which):
            derived.append(which)
            return stash[which]
        return derive, derived

    def test_an_uncredited_case_whose_class_differs_is_named_stale_and_the_rest_goes_on(self):
        derive, derived = self.stale_setup("declared", "dependencies.sexp")
        stale = []
        written = M.regenerate(self.root, CASE, derive=derive, stale=stale)
        self.assertEqual((len(written), derived), (4, ["prepared", "declared"]))
        self.assertEqual(len(stale), 1)
        self.assertIn(f"{CASE}: evidence/{CASE}/dependencies.sexp: the regenerated bytes differ from the record", stale[0])
        self.assertFalse(any((self.case / name).exists() for name in Live.DECLARED))

    def test_a_stale_class_stops_the_classes_derived_from_it(self):
        derive, derived = self.stale_setup("prepared", "guest.elf")
        stale = []
        self.assertEqual((M.regenerate(self.root, CASE, derive=derive, stale=stale), derived), ([], ["prepared"]))
        self.assertEqual(len(stale), 1)
        self.assertEqual(self.produced(), [])

    def test_a_credited_case_whose_class_differs_is_refused(self):
        derive, _ = self.stale_setup("declared", "dependencies.sexp")
        (self.root / "profiles" / PROFILE / "credits.sexp").write_text(f'(credit (id "CR-STAND-IN-1") (case_id "{CASE}"))\n')
        with self.assertRaisesRegex(M.OutcomeRefused, "dependencies.sexp: the regenerated bytes differ from the record"):
            M.regenerate(self.root, CASE, derive=derive, stale=[])
        self.assertFalse(any((self.case / name).exists() for name in Live.DECLARED))

    def test_a_declaration_without_pins_rebuilds_nothing(self):
        self.build(captured=False)
        for path in self.produced():
            path.unlink()
        with self.assertRaisesRegex(M.OutcomeRefused, "pins no name, size and digest"):
            M.regenerate(self.root, CASE, derive=lambda root, case_id, cls: {})
        self.assertEqual(self.produced(), [])

    def test_the_real_tools_derive_what_the_records_and_pins_name(self):
        """Host-independent: the prepared inputs the live tool derives from tracked sources equal what the case's record
        names, and what its declaration pins (what a fresh clone holds them to before the case is captured)."""
        case = "rv64gc-m-forms-v10"  # the default case, declared at P4-SYSTEM.26 c; it has no record until the next slice captures it
        record = Live.read(ROOT, case) or {"files": []}
        derived = Live.offline_bytes(ROOT, case, "prepared")
        pins = [e for e in Live.pinned(ROOT, case) if e["cls"] == "prepared"]
        self.assertEqual(len(pins), 4)
        for entry in (e for e in record["files"] if e["cls"] == "prepared"):
            payload = derived[Path(entry["path"]).name]
            self.assertEqual((Live.hashlib.sha256(payload).hexdigest(), len(payload)), (entry["sha256"], entry["byte_size"]))
        for entry in pins:
            payload = derived[Path(entry["path"]).name]
            self.assertEqual((Live.hashlib.sha256(payload).hexdigest(), len(payload)), (entry["sha256"], entry["byte_size"]))

    def test_its_names_are_the_capture_tools_names(self):
        self.assertEqual(Live.OBSERVED, T.observation_names())
        self.assertEqual(Live.RESULT, T.RESULT_NAMES)
        declaration = types.SimpleNamespace(planned_experiment=b"", dependencies=b"", authority_record=b"")
        self.assertEqual(Live.DECLARED, tuple(name for name, _ in A.declaration_files(declaration)))

    def test_the_real_tree(self):
        """The live tool over this checkout: every record re-derives where its bytes are present; absence is no finding."""
        reports, summary = Live.check(ROOT)
        print(summary.replace("CASE-OUTCOME:", "CASE-OUTCOME real tree:"), file=sys.stderr)
        self.assertEqual([finding for report in reports for finding in report.findings], [])


def main():
    global M
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--mutation", choices=sorted(MUTATIONS))
    args = parser.parse_args()
    if args.mutation:
        source = TOOL.read_text()
        before, after = MUTATIONS[args.mutation]
        if source.count(before) != 1:
            raise RuntimeError("mutation no longer selects exactly one guard: " + args.mutation)
        module = types.ModuleType("mutated_case_outcome")
        module.__file__ = str(TOOL)
        sys.modules[module.__name__] = module
        exec(compile(source.replace(before, after), str(TOOL), "exec"), module.__dict__)
        M = module
    result = unittest.TextTestRunner(verbosity=1).run(unittest.defaultTestLoader.loadTestsFromTestCase(OutcomeTests))
    print(f"CASE-OUTCOME-CONTROLS: {result.testsRun} tests / {len(result.failures)} failures / {len(result.errors)} errors; "
          "stand-in cases built from tracked sources, no capture credit")
    return 0 if result.wasSuccessful() else 1


if __name__ == "__main__":
    sys.exit(main())

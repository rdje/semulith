#!/usr/bin/env python3
"""Controls for the configuration-effect tool (`measure_config_effect.py`, P4-SYSTEM.14 a43b-3f).

A stand-in binary writes a chosen trace, so no reference process runs here. The trace is rendered from the case's prepared
baseline expectation, never read from a capture (GEN-UNTRACK.3 c1), so these controls run wherever the prepared inputs are, a
fresh clone included once `case_outcome.py --regenerate` has run: against its baseline expectation it agrees, and against its
control expectation it differs at the control's step. The last test judges each retained effect whose bytes are present, and
skips one whose bytes are absent here and vouched for by its case's outcome record, naming the files. A skip is never a pass:
the summary line counts the skips, and an absent effect no record vouches for fails.
"""

from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import shutil
import stat
import sys
import tempfile
import types
import unittest

import case_outcome as Outcome
import check_sexp_schema as K
import measure_config_effect as M
from reused_folder import reused_folder

ROOT = Path(__file__).resolve().parent.parent
CASE = "rv64gc-csr-set-v6"
CASE_DIR = ROOT / "evidence" / CASE
REGENERATE = "python3 -B scripts/case_outcome.py --regenerate"
STEP, REGISTER, OBSERVED, EXPECTED = 34, "x20", [], 34
# Every retained effect and the first difference it must show: case, step, register, observed, expected. Version 1's window
# (P4-SYSTEM.20) measured all twelve again under the successors' names at f2, each trace byte-identical to its predecessor's.
# The CSR set's window (P4-SYSTEM.23) measured them again at d, when it captured the successors: eleven traces byte-identical
# to their predecessors', and CASE's, whose guest b1 grew to the 38 CSRs, with the same first difference.
# P4-SYSTEM.26 measured them again at d, each trace byte-identical to its predecessor's but CASE's, whose program reads one register more.
RETAINED = ((CASE, STEP, REGISTER, OBSERVED, EXPECTED),
            ("rv64gc-zicntr-v6", 6, "x5", [], 6),
            ("rv64gc-sstc-v5", 8, "x5", [], 8),
            ("rv64gc-svade-v4", 93, "x22", [], 13),
            ("rv64gc-atomic-misalign-v4", 24, "x30", [("x30", 4)], 5),
            ("rv64gc-fault-priority-v4", 159, "x22", [("x22", 13)], 4),
            ("rv64gc-priv-modes-v4", 5, "x5", [("x5", 9223372036855828781)], 9223372036856090925),
            ("rv64gc-sv39-v4", 17, "x5", [("x5", 10376293541462147075)], 0),
            ("rv64gc-reservation-v4", 23, "x15", [("x15", 0)], 1),
            ("rv64gc-sc-deterministic-v4", 21, "x15", [("x15", 0)], 1),
            ("rv64gc-no-h-v4", 5, "x5", [("x5", 9223372036856091053)], 9223372036856090925),
            ("rv64gc-no-pmp-v4", 22, "x7", [], 66))
MUTATIONS = {
    "reuse": ("if record_path.exists() or trace_path.exists():", "if False:"),
    "recorded": ("    if Outcome.recorded(root, case_id):\n", "    if False:\n"),  # GEN-UNTRACK.3 a: the never-rerun guard
    "record-reuse": ("if record_path.exists() or trace_path.exists():", "if trace_path.exists():"),
    "own-config": ("if sha(alternative) == sha(case_config.read_bytes()):", "if False:"),
    "process-failed": ('if process.returncode != 0 or not trace.is_file():', "if not trace.is_file():"),
    "trace-missing": ('if process.returncode != 0 or not trace.is_file():', "if process.returncode != 0:"),
    "trace-bound": ("if len(data) > TRACE_BYTES:", "if False:"),
    "no-effect": ('if result.verdict != "DIVERGE":', "if False:"),
    "profile-config": ('config.write_bytes(alternative)', 'config.write_bytes(case_config.read_bytes())'),
    "binary-pin": ("binary=sha(binary.read_bytes())", 'binary=sha(guest.read_bytes())'),
    "declared-ignored": ("    declared = Prep.alternative_config(root, case_id)\n", "    declared = None\n"),
    "declared-refusal": ("    except REFUSALS as refused:\n        return 2, f\"REFUSED: {case_id}'s declared alternative: {refused}\"\n", "    except ZeroDivisionError as refused:\n        return 2, str(refused)\n"),
}


def sha(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def prepared(name: str) -> Path:
    """One of the case's prepared inputs. They regenerate offline, so an absent one is an error naming the step, never a skip."""
    path = CASE_DIR / name
    if not path.is_file():
        raise FileNotFoundError(f"{path.relative_to(ROOT)} is absent: `{REGENERATE}` rebuilds the prepared inputs")
    return path


def rendered_trace(expectations: Path) -> bytes:
    """A trace the comparison reads as exactly these expectations: one instruction row per step, then the step's declared writes.

    It is spelled as the reference spells a trace (`run_rv64gc_sail.parse_trace`), and its privilege, address and word fields are
    placeholders the comparison never reads. A step declared as a delivery, a fetch fault or a wait has no instruction row in a
    real trace, and this stand-in renders no delivery event, so an expectation declaring one is refused, not rendered wrong.
    """
    lines = []
    for step in M.D.load_expectations(expectations)["step"]:
        if (step["insn"].startswith("<") or M.Sail.LEGACY_FETCH.fullmatch(step["insn"])
                or M.Sail.DECLARED_INTERRUPT.match(step["derivation"])):
            raise ValueError(f"{expectations.name}: step {step['n']} declares a delivery or a wait, which this stand-in cannot render")
        lines.append(f"[{step['n']}] [M]: 0x{0:016X} (0x{0:08X}) {step['insn']}")
        lines.extend(f"{register} <- 0x{int(value, 16):016X}" for register, value in step["writes"].items())
    return ("\n".join(lines) + "\n").encode("utf-8")


def recorded_effects() -> dict[str, dict[str, str]]:
    """Every effect file an outcome record lists, by case: its repository path and its recorded replay."""
    effects: dict[str, dict[str, str]] = {}
    for case in Outcome.case_ids(ROOT):
        record = Outcome.read(ROOT, case) or {"files": []}
        for entry in record["files"]:
            if entry["cls"] == "effect":
                effects.setdefault(case, {})[entry["path"]] = entry["replay"]
    return effects


class EffectTests(unittest.TestCase):
    @reused_folder
    def setUp(self):
        scratch = ROOT / "target" / "tmp"
        scratch.mkdir(parents=True, exist_ok=True)
        self.td = tempfile.TemporaryDirectory(dir=scratch)
        self.addCleanup(self.td.cleanup)
        self.root = Path(self.td.name)
        case = self.root / "evidence" / CASE
        case.mkdir(parents=True)
        for name in ("guest.elf", "reference-config.json", "baseline.expected.sexp"):
            shutil.copy(prepared(name), case / name)
        self.trace = self.root / "baseline.rendered.trace"
        self.trace.write_bytes(rendered_trace(prepared("baseline.expected.sexp")))
        (self.root / "schema").mkdir()
        shutil.copy(ROOT / "schema" / "override.sexp", self.root / "schema" / "override.sexp")
        shutil.copy(ROOT / "schema" / "alternative.sexp", self.root / "schema" / "alternative.sexp")
        override = self.root / M.Prep.OVERRIDE
        override.parent.mkdir(parents=True)
        shutil.copy(ROOT / M.Prep.OVERRIDE, override)
        self.case = case
        self.seen = self.root / "seen-config"
        self.ran = self.root / "ran"

    def binary(self, *, writes_trace=True, exit_code=0, oversized=False) -> Path:
        """A stand-in reference: it records its configuration, then writes the rendered trace, or none.

        Oversized, it repeats the trace just past the collector's bound: enough to be refused, and no more bytes than that.
        """
        path = self.root / "stand-in"
        repeat = M.TRACE_BYTES // self.trace.stat().st_size + 1 if oversized else 1
        write = f"open(out, 'wb').write(open({str(self.trace)!r}, 'rb').read() * {repeat})" if writes_trace else ""
        path.write_text(f"#!{sys.executable}\nimport sys\nargs = sys.argv[1:]\nout = args[args.index('--trace-output') + 1]\n"
                        f"open({str(self.ran)!r}, 'w').write(' '.join(args))\n"
                        f"open({str(self.seen)!r}, 'wb').write(open(args[args.index('--config-override') + 1], 'rb').read())\n"
                        f"{write}\nsys.exit({exit_code})\n")
        path.chmod(path.stat().st_mode | stat.S_IXUSR)
        return path

    def differ(self):
        """The control's expectation in the baseline's place: the stand-in's trace then differs at the control's step."""
        shutil.copy(prepared("control.expected.sexp"), self.case / "baseline.expected.sexp")

    def retained(self):
        return [path.exists() for path in M.effect_paths(self.root, CASE)]

    def test_a_differing_run_retains_the_raw_trace_and_what_ran(self):
        self.differ()
        binary = self.binary()
        code, detail = M.measure(self.root, CASE, binary)
        self.assertEqual(code, 0, detail)
        self.assertIn("step 188", detail)  # the control's step in the program of P4-SYSTEM.26 c, mcountinhibit read
        record, trace = M.effect_paths(self.root, CASE)
        self.assertEqual(trace.read_bytes(), self.trace.read_bytes())
        constructs, operators = K.load_schema(ROOT / "schema" / "config-effect.sexp")
        self.assertEqual(K.validate_text(record.read_text(), constructs, operators, "config-effect"), [])
        text = record.read_text()
        for name, digest in (("binary_sha256", sha(binary.read_bytes())), ("guest_sha256", sha((CASE_DIR / "guest.elf").read_bytes())),
                             ("case_config_sha256", sha((CASE_DIR / "reference-config.json").read_bytes())),
                             ("alternative_config_sha256", sha(self.seen.read_bytes())), ("trace_sha256", sha(trace.read_bytes()))):
            self.assertIn(f'({name} "{digest}")', text)
        self.assertIn(f"(trace_bytes {trace.stat().st_size})", text)

    def test_the_record_carries_no_verdict(self):
        self.differ()
        M.measure(self.root, CASE, self.binary())
        record, _ = M.effect_paths(self.root, CASE)
        for word in ("DIVERGE", "AGREE", "verdict (", "(verdict"):
            self.assertNotIn(word, record.read_text())

    def test_the_run_is_under_the_profile_override_not_the_cases(self):
        self.differ()
        M.measure(self.root, CASE, self.binary())
        self.assertEqual(self.seen.read_bytes(), M.profile_config(self.root))
        self.assertNotEqual(self.seen.read_bytes(), (CASE_DIR / "reference-config.json").read_bytes())
        self.assertIn("--inst-limit 215", self.ran.read_text())

    def declare(self, switches):
        (self.root / M.Prep.alternative_path(CASE)).write_text(f'(alternative (case_id "{CASE}") (reason "Selects otherwise."){switches})\n')

    def test_a_declared_alternative_is_what_runs_and_what_the_record_names(self):
        self.differ()
        self.declare(' (extension_off "Svade")')
        binary = self.binary()
        code, detail = M.measure(self.root, CASE, binary)
        self.assertEqual(code, 0, detail)
        config = json.loads(self.seen.read_text())
        self.assertIs(config["extensions"]["Svade"]["supported"], False)
        self.assertEqual(self.seen.read_bytes(), M.alternative_config(self.root, CASE)[0])
        self.assertNotEqual(self.seen.read_bytes(), M.profile_config(self.root))
        self.assertIn(f'(alternative_config_sha256 "{sha(self.seen.read_bytes())}")', M.effect_paths(self.root, CASE)[0].read_text())

    def test_a_refused_alternative_runs_nothing_and_retains_nothing(self):
        self.differ()
        self.declare(' (extension_off "NotAnExtension")')
        code, detail = M.measure(self.root, CASE, self.binary())
        self.assertEqual(code, 2, detail)
        self.assertIn("declared alternative", detail)
        self.assertFalse(self.ran.exists())
        self.assertEqual(self.retained(), [False, False])

    def test_an_agreeing_run_under_a_declared_alternative_names_it_and_retains_nothing(self):
        self.declare(' (extension_off "Svade")')
        code, detail = M.measure(self.root, CASE, self.binary())
        self.assertEqual(code, 1, detail)
        self.assertIn("under its declared alternative", detail)
        self.assertEqual(self.retained(), [False, False])

    def test_an_agreeing_run_retains_nothing(self):
        code, detail = M.measure(self.root, CASE, self.binary())
        self.assertEqual(code, 1, detail)
        self.assertIn("no observed effect", detail)
        self.assertEqual(self.retained(), [False, False])

    def test_either_existing_name_refuses_reuse_and_keeps_its_bytes(self):
        for index in range(2):
            with self.subTest(path=index):
                path = M.effect_paths(self.root, CASE)[index]
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(b"retained")
                self.differ()
                code, detail = M.measure(self.root, CASE, self.binary())
                self.assertEqual(code, 2, detail)
                self.assertEqual(path.read_bytes(), b"retained")
                self.assertFalse(self.ran.exists(), "nothing ran")
                path.unlink()

    def test_an_outcome_record_refuses_with_its_bytes_absent(self):
        """A recorded case was captured: on a clone without its retained bytes, it is still never measured again."""
        (self.case / "outcome.sexp").write_text("(outcome)\n")
        self.differ()
        code, detail = M.measure(self.root, CASE, self.binary())
        self.assertEqual(code, 2, detail)
        self.assertIn("outcome record", detail)
        self.assertFalse(self.ran.exists(), "nothing ran")
        self.assertEqual(self.retained(), [False, False])

    def test_a_case_without_its_own_configuration_refuses(self):
        (self.case / "reference-config.json").write_bytes(M.profile_config(self.root))
        self.differ()
        code, detail = M.measure(self.root, CASE, self.binary())
        self.assertEqual(code, 2, detail)
        self.assertIn("no configuration of its own", detail)
        self.assertFalse(self.ran.exists(), "nothing ran")

    def test_a_failed_process_retains_nothing(self):
        self.differ()
        code, detail = M.measure(self.root, CASE, self.binary(exit_code=3))
        self.assertEqual(code, 2, detail)
        self.assertIn("rc=3", detail)
        self.assertEqual(self.retained(), [False, False])

    def test_a_missing_trace_retains_nothing(self):
        self.differ()
        code, detail = M.measure(self.root, CASE, self.binary(writes_trace=False))
        self.assertEqual(code, 2, detail)
        self.assertEqual(self.retained(), [False, False])

    def test_an_oversized_trace_retains_nothing(self):
        self.differ()
        code, detail = M.measure(self.root, CASE, self.binary(oversized=True))
        self.assertEqual(code, 2, detail)
        self.assertIn("above", detail)
        self.assertEqual(self.retained(), [False, False])

    def test_each_retained_effect_pins_its_case_and_differs_where_recorded(self):
        recorded = recorded_effects()
        present = {path.name.removesuffix(".effect.sexp") for path in (ROOT / "profiles/rv64gc-lab-v0/reference").glob("*.effect.sexp")}
        self.assertEqual(sorted(present | set(recorded)), sorted(row[0] for row in RETAINED), "a retained effect this table does not judge")
        for case, step, register, observed, value in RETAINED:
            with self.subTest(case=case):
                case_dir = ROOT / "evidence" / case
                record, trace = M.effect_paths(ROOT, case)
                absent = [str(path.relative_to(ROOT)) for path in (record, trace) if not path.exists()]
                unvouched = [path for path in absent if path not in recorded.get(case, {})]
                self.assertEqual(unvouched, [], "an absent effect no outcome record lists")
                if absent:
                    self.skipTest("; ".join(f"{path} absent here (recorded replay: {recorded[case][path]})" for path in absent))
                forms = M.S.parse(record.read_text(), record.name)
                fields = {child[0]: child[1] for form in forms for child in form[1:]}
                data = trace.read_bytes()
                self.assertEqual((fields["case_id"], fields["trace_sha256"], fields["trace_bytes"]), (case, sha(data), len(data)))
                self.assertEqual(fields["guest_sha256"], sha((case_dir / "guest.elf").read_bytes()))
                self.assertEqual(fields["case_config_sha256"], sha((case_dir / "reference-config.json").read_bytes()))
                live = sha(M.alternative_config(ROOT, case)[0])
                self.assertEqual(fields["alternative_config_sha256"], live)
                self.assertNotEqual(fields["alternative_config_sha256"], fields["case_config_sha256"])
                expected = M.D.load_expectations(case_dir / "baseline.expected.sexp")
                result = M.Sail.compare_observations(expected, data.decode("utf-8"))
                self.assertEqual((result.verdict, result.gpr_difference.step_n), ("DIVERGE", step))
                self.assertEqual((result.gpr_difference.observed, result.gpr_difference.expected), (tuple(observed), ((register, value),)))


def main():
    global M
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--mutation", choices=sorted(MUTATIONS))
    args = parser.parse_args()
    if args.mutation:
        path = ROOT / "scripts/measure_config_effect.py"
        source = path.read_text()
        before, after = MUTATIONS[args.mutation]
        if source.count(before) != 1:
            raise RuntimeError("mutation no longer selects exactly one guard")
        module = types.ModuleType("mutated_measure_config_effect")
        module.__file__ = str(path)
        sys.modules[module.__name__] = module
        exec(compile(source.replace(before, after), str(path), "exec"), module.__dict__)
        M = module
    result = unittest.TextTestRunner(verbosity=1).run(unittest.defaultTestLoader.loadTestsFromTestCase(EffectTests))
    skipped = f"; {len(result.skipped)} skipped (absent here)" if result.skipped else ""
    print(f"CONFIG-EFFECT: {result.testsRun} tests / {len(result.failures)} failures / {len(result.errors)} errors; "
          f"synthetic configuration-effect controls, no capture credit{skipped}")
    return 0 if result.wasSuccessful() else 1


if __name__ == "__main__":
    sys.exit(main())

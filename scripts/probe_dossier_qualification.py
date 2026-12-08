#!/usr/bin/env python3
"""Dossier-qualification controls (P4-SYSTEM.14 a42bc): a verification-bearing experiment record in a
dossier is qualified only through a CURRENT credit record naming its case and form-equality with the case's
measured record. The credit decides, never the record. The real-tree arm predicts the live catalogue's verdict
on the m-forms case, each case whose measured record is here, and names a skip for each one absent here that its
outcome record lists. The synthetic arms judge a mirror root whose credit is a FROZEN copy of the retired record
CR-GC-M-1 (scripts/fixtures/dossier-qualification/credits.sexp, ruling 5), with its pins following the mirror's own
bytes, and whose capture the mirror builds from tracked sources (GEN-UNTRACK.3 c3): a current synthetic capture that
reads no captured byte, so the arms run on a fresh clone. They break one thing at a time (P4-SYSTEM.14 a44-2b)."""
from __future__ import annotations

import argparse
import copy
import re
import hashlib
import importlib.util
import json
from pathlib import Path
import shutil
import sys
from tempfile import TemporaryDirectory
import unittest

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
ROOT = next(p for p in HERE.parents if (p / "scripts" / "sexp.py").is_file())
sys.path.insert(0, str(ROOT / "scripts"))
import case_outcome as Outcome  # noqa: E402
import sexp as S  # noqa: E402

MUTATION = None
# Each seam replaces one load-bearing predicate in a copied module; its test must then fail.
SEAMS = {
    "credit-any": ('    current = [c for c in naming if c["disposition"] == "current"]\n',
                   '    current = list(naming)\n'),
    "mirror-any": ('    elif measured[0] != form:\n', '    elif False:\n'),
    "id-any": ('    naming = [c for c in current_credits(root, profile_dir) if c["case_id"] == xid]\n',
               '    naming = list(current_credits(root, profile_dir))\n'),
}
MUTATION_TESTS = {
    "credit-any": "test_a_lapsed_credit_does_not_qualify",
    "mirror-any": "test_a_record_differing_from_the_measured_one_does_not_qualify",
    "id-any": "test_an_uncredited_case_does_not_qualify",
}
UNIT = "rv64gc-lab-v0"
CASE = "rv64gc-m-forms-v3"  # the mirror's case: the frozen credit CR-GC-M-1 names it (it left the tree at P4-SYSTEM.23 c)
# The declaration the mirror's capture takes its program and step count from: CASE's successor runs the same m-forms.s for the
# same 33 steps, and CASE's own declaration left the tree with it (decision_legacy-cases-retire-with-the-next-recapture.md).
DECLARED = "rv64gc-m-forms-v9"
LIVE_CASE = "rv64gc-m-forms-v8"  # the M case the live catalogue credits (CR-GC-M-6, P4-SYSTEM.20 f3)
FROZEN_CREDITS = HERE / "fixtures" / "dossier-qualification" / "credits.sexp"


def load_module(source: Path, name: str):
    text = source.read_text()
    if MUTATION:
        old, new = SEAMS[MUTATION]
        if text.count(old) != 1:
            raise RuntimeError("singular seam required: " + MUTATION)
        text = text.replace(old, new, 1)
    spec = importlib.util.spec_from_file_location(name, str(source), loader=None)
    module = importlib.util.module_from_spec(spec)
    module.__file__ = str(source)
    exec(compile(text, str(source), "exec"), module.__dict__)  # noqa: S102 — a copied project module under test
    return module


PIN = re.compile(r'\(pin \(path "([^"]+)"\) \(sha256 "[0-9a-f]{64}"\) \(byte_size \d+\)\)')


def pin(root: Path, rel: str) -> str:
    data = (root / rel).read_bytes()
    return f'(pin (path "{rel}") (sha256 "{hashlib.sha256(data).hexdigest()}") (byte_size {len(data)}))'


def frozen_binding() -> tuple[str, list[str]]:
    """The requirement and obligations the frozen record credits."""
    record = next(f for f in S.read_file(FROZEN_CREDITS) if isinstance(f, list) and f and str(f[0]) == "credit")
    return S.field(record, "requirement_id"), [str(c[1]) for c in S.children(record, "obligation_ids")]


def build_capture(case: Path) -> None:
    """A complete synthetic capture of CASE: one property binding the frozen record's requirement and obligations, a measured
    record that restates the planned one, a receipt that is complete and grants nothing, and a manifest pinning the planned record.
    The program and step count are the case's tracked declaration's."""
    declaration = next(f for f in S.read_file(ROOT / "evidence" / DECLARED / "case.sexp") if isinstance(f, list) and f and str(f[0]) == "case")
    assert (S.field(declaration, "program"), S.field(declaration, "instructions")) == ("m-forms.s", 33), DECLARED
    requirement, obligations = frozen_binding()
    bound = " ".join(f'(obligation_ids "{o}")' for o in obligations)
    record = (f'(experiment (id "{CASE}") (program "{S.field(declaration, "program")}") (instructions {S.field(declaration, "instructions")})\n'
              f'  (verification (format_version "matched-gpr-v1") (property (id "p0") (requirement_id "{requirement}") {bound})))\n')
    case.mkdir()
    (case / "planned-experiment.sexp").write_text(record)
    (case / "measured-experiment.sexp").write_text(record)
    (case / "verification.json").write_text(json.dumps(dict(case_id=CASE, profile_id=UNIT, complete_canonical_capture=True,
                                                            qualification=False), indent=2) + "\n")
    planned = f"evidence/{CASE}/planned-experiment.sexp"
    (case / "dependencies.sexp").write_text(
        f'(dependencies (format_version "matched-gpr-dependencies-v1") (input (id "planned") (role "dependency") (path "{planned}") '
        f'(sha256 "{hashlib.sha256((case / "planned-experiment.sexp").read_bytes()).hexdigest()}")))\n')


class DossierQualificationTests(unittest.TestCase):
    """A scratch root mirrors the real unit's credits and the case's records; the real tree is read, never written."""

    def setUp(self):
        base = ROOT / "target" / "doctrine-selftest"
        base.mkdir(parents=True, exist_ok=True)
        self.temporary = TemporaryDirectory(dir=base)
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        # The mirror builds its case's capture from tracked sources (GEN-UNTRACK.3 c3): the case's declaration names its program and
        # step count, the frozen record its requirement and obligations. No captured byte is read, so the arms run on a fresh clone,
        # where every capture is absent. The credit module refuses a linked pin target ("not a regular file"), so the unit, the case
        # and the schemas are copies; the other profiles, cases and top-level entries are links the credit never reads.
        for entry in ROOT.iterdir():
            if entry.name not in ("profiles", "evidence", "schema", "target", ".git"):
                (self.root / entry.name).symlink_to(entry)
        shutil.copytree(ROOT / "schema", self.root / "schema")
        (self.root / "profiles").mkdir()
        for unit_dir in (ROOT / "profiles").iterdir():
            if unit_dir.name != UNIT:
                (self.root / "profiles" / unit_dir.name).symlink_to(unit_dir)
        self.profile = self.root / "profiles" / UNIT
        shutil.copytree(ROOT / "profiles" / UNIT, self.profile)
        (self.root / "evidence").mkdir()
        for case_dir in (ROOT / "evidence").iterdir():
            if case_dir.name != CASE:
                (self.root / "evidence" / case_dir.name).symlink_to(case_dir)
        self.case = self.root / "evidence" / CASE
        build_capture(self.case)
        # The frozen record's pins follow the mirror's own bytes of their paths, as its policy pin has since a49-1: its capture pins
        # name the capture the mirror built, so a capture absent here is no reason for it to lapse. Its other fields are judged frozen.
        (self.profile / "credits.sexp").write_text(PIN.sub(lambda m: pin(self.root, m[1]), FROZEN_CREDITS.read_text()))
        self.cr = load_module(ROOT / "scripts" / "credit_records.py", "credit_records_under_test")
        self.measured = [f for f in S.read_file(self.case / "measured-experiment.sexp")
                         if isinstance(f, list) and f and str(f[0]) == "experiment"][0]

    def qualification(self, form, root=None):
        return self.cr.dossier_qualification(root or self.root, (root or self.root) / "profiles" / UNIT, form)

    def test_the_real_tree_predicts_the_live_catalogue(self):
        """P4-SYSTEM.23 b1 grew the CSR set to 38 and retired the 42 case-backed credits by removal, as P4-SYSTEM.20 slice a did:
        every case pins the state table. So on the real tree no captured case's measured record qualifies: no live record names
        any of them, nor the tools' default. Slice c declared the successors and slice d captured them, each with a measured
        record no live record names. Slice e re-issues the credits, and this prediction flips back; the catalogue that credited them stands at b11ec8d0. The dossier holds no copy of any of them, by the ruling
        (decision_dossier-copies-retire-at-the-next-window.md): G-TRACE reads each from evidence/."""
        def measured(case):
            return [f for f in S.read_file(ROOT / "evidence" / case / "measured-experiment.sexp")
                    if isinstance(f, list) and f and str(f[0]) == "experiment"][0]
        references = next(f for f in S.read_file(ROOT / "profiles" / UNIT / "references.sexp")
                          if isinstance(f, list) and f and str(f[0]) == "references")
        self.assertEqual([e for e in S.children(references, "experiment") if S.children(e, "verification")], [])
        # P4-SYSTEM.23 c declared the 41 successors, their predecessors and the two legacy cases leaving the tree; slice d captured
        # them and the CSR-SET successor b1 declared. Each holds a measured record and no credit until slice e re-issues them; LIVE_CASE,
        # the review tools' captured default, stays until then.
        for case in (LIVE_CASE, "rv64gc-m-forms-v9", "rv64gc-xlen-forms-v6", "rv64gc-csr-set-v5", "rv64gc-zicntr-v5", "rv64gc-sstc-v4", "rv64gc-alu-imm-v4", "rv64gc-alu-reg-v4", "rv64gc-lui-auipc-v4", "rv64gc-jalr-lsb-v4", "rv64gc-no-delay-slots-v4", "rv64gc-shamt-v4", "rv64gc-wsuffix-v4", "rv64gc-load-ext-v4", "rv64gc-load-x0-v4", "rv64gc-ecall-ebreak-v4", "rv64gc-csr-access-v4", "rv64gc-counters-v4", "rv64gc-fencei-v4", "rv64gc-ialign-16-v4", "rv64gc-atomics-v3", "rv64gc-c-forms-v3", "rv64gc-f-forms-v3", "rv64gc-d-forms-v3", "rv64gc-svade-v3", "rv64gc-atomic-misalign-v3", "rv64gc-fault-priority-v3", "rv64gc-priv-modes-v3", "rv64gc-sv39-v3", "rv64gc-reservation-v3", "rv64gc-sc-deterministic-v3", "rv64gc-composition-v3", "rv64gc-ext-closure-v3", "rv64gc-priv-revision-v3", "rv64gc-rvwmo-v3", "rv64gc-priv-insns-v3", "rv64gc-priv-forms-v3", "rv64gc-no-h-v3", "rv64gc-no-pmp-v3", "rv64gc-endian-v3", "rv64gc-fence-v3", "rv64gc-walk-implicit-v3", "rv64gc-partial-progress-v3"):
            with self.subTest(case=case):
                self.skip_if_absent(case)
                self.assertEqual(self.qualification(measured(case), ROOT), ["no credit record names the case " + case], case)

    def skip_if_absent(self, case):
        """A measured record is a capture: absent here and listed by the case's outcome record, it is skipped by name; absent and
        listed by none, it fails (GEN-UNTRACK.3 c3)."""
        path = f"evidence/{case}/measured-experiment.sexp"
        if (ROOT / path).is_file():
            return
        record = Outcome.read(ROOT, case) or {"files": []}
        replay = next((entry["replay"] for entry in record["files"] if entry["path"] == path), None)
        self.assertIsNotNone(replay, f"{path} is absent here and no outcome record lists it")
        self.skipTest(f"{path} absent here (recorded replay: {replay})")

    def test_the_credited_case_qualifies_in_the_mirror_root(self):
        self.assertEqual(self.qualification(self.measured), [])

    def test_an_uncredited_case_does_not_qualify(self):
        other = copy.deepcopy(self.measured)
        other[1] = [S.Symbol("id"), "rv64gc-nobody-credited-this"]
        why = self.qualification(other)
        self.assertEqual(len(why), 2, why)
        self.assertIn("no credit record names the case rv64gc-nobody-credited-this", why[0])
        self.assertIn("no measured record", why[1])

    def test_a_record_differing_from_the_measured_one_does_not_qualify(self):
        changed = copy.deepcopy(self.measured)
        idx = next(i for i, c in enumerate(changed) if isinstance(c, list) and c and c[0] == "instructions")
        changed[idx] = [S.Symbol("instructions"), 34]
        self.assertEqual(self.qualification(changed), ["the dossier record differs from the case's measured record"])

    def test_a_lapsed_credit_does_not_qualify(self):
        policy = self.profile / "EVIDENCE_POLICY.md"
        policy.write_bytes(policy.read_bytes() + b"\n")  # the copy moves; the real file is untouched
        why = self.qualification(self.measured)
        self.assertEqual(len(why), 1, why)
        self.assertTrue(why[0].startswith("no current credit record names the case " + CASE), why[0])
        self.assertIn("SHA256 or size differs", why[0])

    def test_a_non_experiment_form_is_refused(self):
        self.assertEqual(self.qualification([S.Symbol("candidate"), [S.Symbol("id"), "x"]]), ["not an experiment form"])
        self.assertEqual(self.qualification([S.Symbol("experiment")]), ["the record has no id"])


def main():
    global MUTATION
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--mutation", choices=sorted(SEAMS))
    MUTATION = parser.parse_args().mutation
    suite = (unittest.TestSuite([DossierQualificationTests(MUTATION_TESTS[MUTATION])]) if MUTATION else
             unittest.defaultTestLoader.loadTestsFromTestCase(DossierQualificationTests))
    result = unittest.TextTestRunner(verbosity=2).run(suite)
    skipped = f"; {len(result.skipped)} skipped (absent here)" if result.skipped else ""
    print(f"DOSSIER-QUALIFICATION-PROBE: {result.testsRun} tests / {len(result.failures)} failures / "
          f"{len(result.errors)} errors; the credit decides, never the record{skipped}")
    return 0 if result.wasSuccessful() else 1


if __name__ == "__main__":
    sys.exit(main())

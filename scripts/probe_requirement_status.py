#!/usr/bin/env python3
"""Requirement-status derivation controls on synthetic graphs; derivation only, no credit."""
from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import shutil
import sys
from tempfile import TemporaryDirectory
import unittest

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
ROOT = next(p for p in HERE.parents if (p / "scripts" / "sexp.py").is_file())
MUTATION = None
# Each seam replaces one load-bearing predicate in a copied module; its test must then fail.
SEAMS = {
    "credit-pending": ('    return any(crediting(c) and c["case_id"] == case_id and c["requirement_id"] == requirement_id\n',
                       '    return any(c["case_id"] == case_id and c["requirement_id"] == requirement_id\n'),
    # GEN-UNTRACK.3 b1: what an unavailable credit may still credit.
    "unavailable-credits": ('    return credit["disposition"] == "current" or (credit["disposition"] == "unavailable" and credit.get("sources_checked") is True)\n',
                            '    return credit["disposition"] == "current"\n'),
    "unchecked-credits": ('(credit["disposition"] == "unavailable" and credit.get("sources_checked") is True)',
                          '(credit["disposition"] == "unavailable")'),
    "unavailable-finding": ('        elif not crediting(credit):\n', '        elif False:\n'),
    "qualification-word": ('        if case.get("qualification_word") is True:\n', '        if False:\n'),
    "ignore-drift": ('    drift = [row for row in rows if row["recorded"] != row["derived"]]\n',
                     '    drift = []\n'),
    "skip-supersession": ('            for ob in obligation_ids:\n                if ob not in effective:\n', '            for ob in obligation_ids:\n                if False:\n'),
    "unresolved-closes": ('        elif r["research_status"] == "resolved" and r["obligation_ids"] and set(r["obligation_ids"]) <= credited_set:\n',
                          '        elif r["obligation_ids"] and set(r["obligation_ids"]) <= credited_set:\n'),
    "argument-optional": ('        if excluded and argued:\n', '        if excluded:\n'),
    "unknown-case-credit": ('        if credit["case_id"] is not None and credit["case_id"] not in case_ids:\n', '        if False:\n'),
    "declared-any-profile": ('profile=_declared_profile(case), evaluation="declared"', 'profile=None, evaluation="declared"'),
    # GEN-UNTRACK.3 c2b: a captured case whose receipt is absent here, and one whose planned record is absent too.
    "receipt-absent-declared": ("        record = None if receipt_path.exists() else _captured(root, case)\n", "        record = None\n"),
    "declaration-binding": ("        bindings = _declared_bindings(case)\n", "        bindings = []\n"),
    "planned-agreement": ("    _require(not named or named == bound,", "    _require(True,"),
}
# Seams in the copied credit_records.py, which this probe's graphs authenticate through (GEN-UNTRACK.3 b1).
CREDIT_SEAMS = {
    "vouched-digest": ('    return entry is not None and (pin is None or (entry["sha256"], entry["byte_size"]) == (pin["sha256"], pin["byte_size"]))\n',
                       '    return entry is not None\n'),
    "record-complete": ('        if outcome["capture"]["complete"] != "yes":\n', '        if False:\n'),
}
MUTATION_TESTS = {
    "unavailable-credits": "test_an_unavailable_credit_with_its_sources_checked_credits",
    "unchecked-credits": "test_an_unavailable_credit_without_its_declarations_credits_nothing_and_says_so",
    "unavailable-finding": "test_an_unavailable_credit_without_its_declarations_credits_nothing_and_says_so",
    "vouched-digest": "test_an_absent_receipt_its_record_does_not_vouch_for_lapses",
    "record-complete": "test_an_incomplete_capture_in_its_record_lapses",
    "credit-pending": "test_lapsed_credit_credits_nothing",
    "qualification-word": "test_receipt_claiming_qualification_is_a_finding",
    "ignore-drift": "test_recorded_status_drift_is_reported",
    "skip-supersession": "test_case_naming_superseded_obligation_is_a_finding",
    "unresolved-closes": "test_unresolved_source_caps_closure_at_partial",
    "argument-optional": "test_exclusion_without_argument_is_a_finding",
    "unknown-case-credit": "test_credit_naming_unknown_case_or_incomplete_capture_credits_nothing",
    "declared-any-profile": "test_a_declared_case_belongs_to_the_profile_it_names",
    "receipt-absent-declared": "test_a_captured_case_without_its_receipt_reads_unavailable_not_declared",
    "declaration-binding": "test_a_captured_case_without_its_planned_record_binds_by_its_declaration",
    "planned-agreement": "test_a_planned_record_older_than_its_declaration_refuses",
}


def load_module(workdir: Path):
    """Import the module under test from a copy, with the chosen seam applied."""
    src = (HERE / "requirement_status.py").read_text()
    if MUTATION in SEAMS:
        old, new = SEAMS[MUTATION]
        if src.count(old) != 1:  # An assert would pass silently under -O, and the arm would read a mutation that never applied.
            raise SystemExit(f"REQUIREMENT-STATUS-PROBE: mutation {MUTATION} no longer applies")
        src = src.replace(old, new, 1)
    target = workdir / "scripts"; target.mkdir(exist_ok=True)
    for name in ("records_sexp.py", "sexp.py", "record_catalog.py", "check_sexp_schema.py", "credit_records.py", "case_outcome.py"):
        source = (HERE / name) if (HERE / name).exists() else (ROOT / "scripts" / name)
        shutil.copy(source, target / name)
    if MUTATION in CREDIT_SEAMS:
        old, new = CREDIT_SEAMS[MUTATION]
        credits = (target / "credit_records.py").read_text()
        if credits.count(old) != 1:
            raise SystemExit(f"REQUIREMENT-STATUS-PROBE: mutation {MUTATION} no longer applies")
        (target / "credit_records.py").write_text(credits.replace(old, new, 1))
    (workdir / "schema").mkdir(exist_ok=True)
    for name in ("credits.sexp", "case-outcome.sexp"):
        shutil.copy(ROOT / "schema" / name, workdir / "schema" / name)
    (target / "requirement_status.py").write_text(src)
    spec = importlib.util.spec_from_file_location("requirement_status_under_test", target / "requirement_status.py")
    module = importlib.util.module_from_spec(spec); spec.loader.exec_module(module)
    return module


def req(rid, obligations, *, status="planned", research="resolved", applicability="included",
        category="defined", impl=None):
    impl_text = f' (implementation_refs (artifact_id "{impl}") (locator "1"))' if impl else ""
    obs = " ".join(f'(obligation_ids "{o}")' for o in obligations)
    return (f'(requirement (id "{rid}") (profile_ids "fx-v0") (kind instruction) (statement "s") '
            f'(source_refs (source_id "SRC") (locator "1")) (applicability {applicability}) '
            f'(research_status {research}) (implementation_status {status}) '
            f'(source_semantics (category {category}) (detail "d")) (risk low) {obs}{impl_text})\n')


def obligation(oid):
    return (f'(obligation (id "{oid}") (contract_id "fx-env") (contract_version "1") (profile_ids "fx-v0") '
            f'(direction cpu-guarantee) (statement "s") (authority architecture) '
            f'(source_refs (source_id "SRC") (locator "1")) (parameters) (required_checks "c1"))\n')


def _sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def pin(root, rel):
    return f'(pin (path "{rel}") (sha256 "{_sha(root / rel)}") (byte_size {(root / rel).stat().st_size}))'


def credit(root, cid, bindings, *, profile="fx-v0", measured_sha=None, cred_id=None):
    """A credit record for a case: every pin taken from the fixture's own files (a42ay)."""
    req_id, obligations = bindings[0]
    measured = pin(root, f"evidence/{cid}/measured-experiment.sexp")
    if measured_sha is not None:
        measured = measured.replace(_sha(root / f"evidence/{cid}/measured-experiment.sexp"), measured_sha)
    obs = " ".join(f'(obligation_ids "{o}")' for o in obligations)
    record = (f'(credit (id "{cred_id or "CR-" + cid}") (profile_ids "{profile}") (requirement_id "{req_id}") {obs} (case_id "{cid}")\n'
              f'  (measured {measured}) (receipt {pin(root, f"evidence/{cid}/verification.json")})\n'
              f'  (policy {pin(root, f"profiles/{profile}/EVIDENCE_POLICY.md")}) (retained_sources "SRC")\n'
              f'  (authority director) (date "2026-10-23") (decision "decision_fixture.md") (legs 10) (limitations "fixture"))\n')
    path = root / "profiles" / profile / "credits.sexp"
    path.write_text((path.read_text() if path.exists() else "") + record)


def case(root, cid, bindings, *, credited=False, evaluation="pending", profile="fx-v0", receipt=None, nested=True,
         qualification=False, complete=True):
    """A case directory in the real record shape: properties nested under (verification …); `credited`
    writes a current credit record for it (a42ay) — the receipt never carries the credit."""
    d = root / "evidence" / cid; d.mkdir(parents=True)
    props = " ".join(f'(property (id "p{i}") (requirement_id "{r}") ' + " ".join(f'(obligation_ids "{o}")' for o in obs) + ")"
                     for i, (r, obs) in enumerate(bindings))
    graph = f'(verification (format_version "matched-gpr-v1") {props})' if nested else props
    (d / "planned-experiment.sexp").write_text(f'(experiment (id "{cid}") (program "p.s") {graph})\n')
    (d / "measured-experiment.sexp").write_text(f'(experiment (id "{cid}") (program "p.s") (measured yes))\n')
    (d / "dependencies.sexp").write_text(
        f'(dependencies (format_version "matched-gpr-dependencies-v1") (input (id "dependency-1") (role "dependency") '
        f'(path "evidence/{cid}/planned-experiment.sexp") (sha256 "{_sha(d / "planned-experiment.sexp")}")))\n')
    body = receipt if receipt is not None else json.dumps(dict(case_id=cid, profile_id=profile, evaluation=evaluation,
                                                              disposition="pending", qualification=qualification,
                                                              complete_canonical_capture=complete))
    (d / "verification.json").write_text(body)
    if credited and bindings:
        credit(root, cid, bindings, profile=profile)


def outcome(root, cid, *, complete="yes"):
    """The case's outcome record, through the live renderer: every file it lists by its real digest where present (GEN-UNTRACK.3 b1)."""
    import case_outcome as O
    base = f"evidence/{cid}/"
    paths = dict(prepared=tuple(base + n for n in ("guest.elf", "reference-config.json", "baseline.expected.sexp", "control.expected.sexp")),
                 declared=tuple(base + n for n in O.DECLARED), observed=tuple(base + n for n in O.OBSERVED),
                 result=tuple(base + n for n in O.RESULT))
    files = {path: (_sha(root / path), (root / path).stat().st_size) if (root / path).is_file() else ("0" * 64, 1)
             for group in paths.values() for path in group}
    derived = dict(declaration_commit="4af5a68bbec9f1bf0922ec3787f829e029c15f29",
                   capture=dict(disposition="pending", complete=complete, comparison="satisfied", qualification="no"),
                   runs=[dict(kind=k, exit=0, verdict=v) for k, v in zip(O.RUN_KINDS, ("AGREE", "AGREE", "DIVERGE"))],
                   classes=list(paths), files=files, config_effect=None, walk_comparison=None)
    replay = {path: "offline" if cls in ("prepared", "declared") else "reference-binary" for cls, group in paths.items() for path in group}
    (root / base / "outcome.sexp").write_text(O.render(O.Inventory(cid, "fx-v0", paths), "2026-11-23", derived, replay))


def drop(root, cid, *names):
    for name in names:
        (root / "evidence" / cid / name).unlink()


def graph(root, requirements, obligations=("OB-A", "OB-B"), *, policy=True, profile="fx-v0"):
    p = root / "profiles" / profile; p.mkdir(parents=True)
    (p / "requirements.sexp").write_text("".join(requirements))
    (p / "contract-obligations.sexp").write_text("".join(obligation(o) for o in obligations))
    if policy:
        (p / "EVIDENCE_POLICY.md").write_text("# policy\n")
    return p


class StatusTests(unittest.TestCase):
    def setUp(self):
        base = ROOT / "target" / "tmp"; base.mkdir(parents=True, exist_ok=True)
        self._tmp = TemporaryDirectory(dir=str(base)); self.root = Path(self._tmp.name)
        self.M = load_module(self.root)

    def tearDown(self):
        self._tmp.cleanup()

    def run_root(self, root=None):
        return self.M.derive(root or self.root)

    def test_no_evidence_derives_planned(self):
        graph(self.root, [req("R1", ["OB-A"])])
        t = self.run_root()[0]
        self.assertEqual((t["derived"]["planned"], t["drift"], t["findings"]), (1, [], []))

    def test_credited_every_obligation_derives_implemented(self):
        graph(self.root, [req("R1", ["OB-A", "OB-B"], status="implemented")])
        case(self.root, "c1", [("R1", ["OB-A", "OB-B"])], credited=True, evaluation="satisfied")
        t = self.run_root()[0]
        self.assertEqual((t["rows"][0]["derived"], t["drift"], t["credited_cases"]), ("implemented", [], 1))

    def test_partially_credited_derives_partial(self):
        graph(self.root, [req("R1", ["OB-A", "OB-B"], status="partial")])
        case(self.root, "c1", [("R1", ["OB-A"])], credited=True, evaluation="satisfied")
        self.assertEqual(self.run_root()[0]["rows"][0]["derived"], "partial")

    def test_implementation_refs_without_evidence_derives_partial(self):
        graph(self.root, [req("R1", ["OB-A"], status="partial", impl="crate")])
        self.assertEqual(self.run_root()[0]["rows"][0]["derived"], "partial")

    def test_pending_case_stays_uncredited_and_planned(self):
        graph(self.root, [req("R1", ["OB-A"])])
        case(self.root, "c1", [("R1", ["OB-A"])], credited=False, evaluation="pending")
        row = self.run_root()[0]["rows"][0]
        self.assertEqual((row["derived"], row["uncredited"]), ("planned", ["c1:pending"]))

    def test_lapsed_credit_credits_nothing(self):
        """A credit whose measured pin no longer describes the tree is lapsed: a finding, no credit (a42ay)."""
        graph(self.root, [req("R1", ["OB-A"])])
        case(self.root, "c1", [("R1", ["OB-A"])], evaluation="satisfied")
        credit(self.root, "c1", [("R1", ["OB-A"])], measured_sha="0" * 64)
        t = self.run_root()[0]
        self.assertEqual((t["rows"][0]["derived"], t["credited_cases"], t["credits"], t["current_credits"]), ("planned", 0, 1, 0))
        self.assertTrue(any("lapsed" in f and "measured pin" in f for f in t["findings"]), t["findings"])

    def test_an_unavailable_credit_with_its_sources_checked_credits(self):
        """Its results absent and vouched for by the case's outcome record, its declarations present and current."""
        graph(self.root, [req("R1", ["OB-A"], status="implemented")])
        case(self.root, "cx-v1", [("R1", ["OB-A"])], evaluation="satisfied", credited=True)
        outcome(self.root, "cx-v1")
        drop(self.root, "cx-v1", "measured-experiment.sexp", "verification.json")
        t = self.run_root()[0]
        self.assertEqual((t["rows"][0]["derived"], t["current_credits"], t["unavailable_credits"], t["findings"], t["drift"]),
                         ("implemented", 0, 1, [], []))
        self.assertIn("1 unavailable here", self.M.report([t])[1])

    def test_an_unavailable_credit_without_its_declarations_credits_nothing_and_says_so(self):
        graph(self.root, [req("R1", ["OB-A"])])
        case(self.root, "cx-v1", [("R1", ["OB-A"])], evaluation="satisfied", credited=True)
        outcome(self.root, "cx-v1")
        drop(self.root, "cx-v1", "measured-experiment.sexp", "verification.json", "planned-experiment.sexp", "dependencies.sexp")
        t = self.run_root()[0]
        self.assertEqual((t["rows"][0]["derived"], t["unavailable_credits"]), ("planned", 1))
        self.assertTrue(any("unavailable here and credits nothing" in f and "--regenerate" in f for f in t["findings"]), t["findings"])

    def test_an_absent_receipt_its_record_does_not_vouch_for_lapses(self):
        graph(self.root, [req("R1", ["OB-A"])])
        case(self.root, "cx-v1", [("R1", ["OB-A"])], evaluation="satisfied", credited=True)
        (self.root / "evidence/cx-v1/verification.json").write_text('{"another": "receipt"}\n')
        outcome(self.root, "cx-v1")
        drop(self.root, "cx-v1", "measured-experiment.sexp", "verification.json")
        t = self.run_root()[0]
        self.assertEqual((t["rows"][0]["derived"], t["unavailable_credits"]), ("planned", 0))
        self.assertTrue(any("lapsed" in f and "receipt pin" in f for f in t["findings"]), t["findings"])

    def test_an_incomplete_capture_in_its_record_lapses(self):
        graph(self.root, [req("R1", ["OB-A"])])
        case(self.root, "cx-v1", [("R1", ["OB-A"])], evaluation="satisfied", credited=True)
        outcome(self.root, "cx-v1", complete="no")
        drop(self.root, "cx-v1", "measured-experiment.sexp", "verification.json")
        t = self.run_root()[0]
        self.assertEqual(t["rows"][0]["derived"], "planned")
        self.assertTrue(any("not a complete canonical capture" in f for f in t["findings"]), t["findings"])

    def test_a_captured_case_without_its_receipt_reads_unavailable_not_declared(self):
        """Its outcome record vouches that it was captured; the receipt's word is absent here, never `declared` (GEN-UNTRACK.3 c2b)."""
        graph(self.root, [req("R1", ["OB-A"])])
        case(self.root, "cx-v1", [("R1", ["OB-A"])], evaluation="satisfied")
        outcome(self.root, "cx-v1")
        drop(self.root, "cx-v1", "measured-experiment.sexp", "verification.json")
        t = self.run_root()[0]
        self.assertEqual((t["cases"], t["declared_cases"], t["unavailable_cases"], t["rows"][0]["uncredited"], t["findings"], t["drift"]),
                         (1, 0, 1, ["cx-v1:unavailable"], [], []))
        self.assertIn("1 case(s), 0 credited, 0 declared, 1 captured with no receipt here, ", self.M.report([t])[1])

    def test_a_captured_case_without_its_planned_record_binds_by_its_declaration(self):
        """A legacy case's planned record cannot be rebuilt: the case stays bound, through what it declares, and named."""
        graph(self.root, [req("R1", ["OB-A"]), req("R2", ["OB-B"])])
        case(self.root, "cx-v1", [("R1", ["OB-A"])], evaluation="satisfied")
        (self.root / "evidence/cx-v1/case.sexp").write_text('(case (id "cx-v1") (profile_id "fx-v0") (requirement_id "R1") (obligation_ids "OB-A"))\n')
        outcome(self.root, "cx-v1")
        drop(self.root, "cx-v1", "measured-experiment.sexp", "verification.json", "planned-experiment.sexp", "dependencies.sexp")
        t = self.run_root()[0]
        self.assertEqual((t["cases"], t["unavailable_cases"], [row["uncredited"] for row in t["rows"]], t["findings"]),
                         (1, 1, [["cx-v1:unavailable"], []], []))

    def test_receipt_claiming_qualification_is_a_finding(self):
        """A receipt's own `qualification` true is a typed success word: a finding, never a credit (a42ay)."""
        graph(self.root, [req("R1", ["OB-A"])])
        case(self.root, "c1", [("R1", ["OB-A"])], evaluation="satisfied", qualification=True)
        t = self.run_root()[0]
        self.assertEqual((t["rows"][0]["derived"], t["credited_cases"]), ("planned", 0))
        self.assertTrue(any("typed success word" in f for f in t["findings"]), t["findings"])

    def test_credit_naming_unknown_case_or_incomplete_capture_credits_nothing(self):
        graph(self.root, [req("R1", ["OB-A"])])
        case(self.root, "c1", [("R1", ["OB-A"])], evaluation="satisfied", complete=False)
        credit(self.root, "c1", [("R1", ["OB-A"])])
        credit(self.root, "c1", [("R1", ["OB-A"])], cred_id="CR-ghost")
        (self.root / "profiles/fx-v0/credits.sexp").write_text(
            (self.root / "profiles/fx-v0/credits.sexp").read_text().replace('(case_id "c1")', '(case_id "ghost")', 1))
        t = self.run_root()[0]
        self.assertEqual(t["credited_cases"], 0)
        self.assertTrue(any("unknown case ghost" in f for f in t["findings"]), t["findings"])
        self.assertTrue(any("not a complete canonical capture" in f for f in t["findings"]), t["findings"])

    def test_unresolved_source_caps_closure_at_partial(self):
        graph(self.root, [req("R1", ["OB-A"], status="partial", research="partial")])
        case(self.root, "c1", [("R1", ["OB-A"])], credited=True, evaluation="satisfied")
        row = self.run_root()[0]["rows"][0]
        self.assertEqual(row["derived"], "partial"); self.assertIn("caps closure", row["why"])

    def test_excluded_with_argument_derives_not_applicable(self):
        graph(self.root, [req("R1", ["OB-A"], status="not-applicable", applicability="excluded", category="not-applicable")])
        t = self.run_root()[0]
        self.assertEqual((t["rows"][0]["derived"], t["findings"]), ("not-applicable", []))

    def test_exclusion_without_argument_is_a_finding(self):
        graph(self.root, [req("R1", ["OB-A"], status="not-applicable", applicability="excluded")])
        t = self.run_root()[0]
        self.assertEqual(t["rows"][0]["derived"], "planned"); self.assertEqual(len(t["findings"]), 1)
        self.assertEqual(self.M.report([t])[0], 1)

    def test_recorded_status_drift_is_reported(self):
        graph(self.root, [req("R1", ["OB-A"], status="implemented")])
        t = self.run_root()[0]
        code, line, details = self.M.report([t])
        self.assertEqual((code, len(t["drift"])), (1, 1)); self.assertIn("drift or finding", line)
        self.assertTrue(any("R1" in d and "`implemented`" in d and "`planned`" in d for d in details))

    def test_case_naming_superseded_obligation_is_a_finding(self):
        graph(self.root, [req("R1", ["OB-A"])])
        case(self.root, "c1", [("R1", ["OB-OLD"])], credited=True, evaluation="satisfied")
        t = self.run_root()[0]
        self.assertEqual(t["rows"][0]["derived"], "planned")
        self.assertTrue(any("OB-OLD" in f and "effective contract" in f for f in t["findings"]))

    def test_case_naming_unknown_requirement_is_a_finding(self):
        graph(self.root, [req("R1", ["OB-A"])])
        case(self.root, "c1", [("R9", ["OB-A"])], credited=True)
        self.assertTrue(any("unknown requirement R9" in f for f in self.run_root()[0]["findings"]))

    def test_case_of_another_profile_is_not_counted(self):
        graph(self.root, [req("R1", ["OB-A"])])
        case(self.root, "c1", [("R1", ["OB-A"])], profile="other-v0")  # its receipt names another profile
        t = self.run_root()[0]
        self.assertEqual((t["rows"][0]["derived"], t["cases"]), ("planned", 0))

    def test_profile_without_policy_is_not_judged(self):
        graph(self.root, [req("R1", ["OB-A"], status="implemented")], policy=False)
        self.assertEqual(self.run_root(), [])
        self.assertEqual(self.M.report([])[0], 0)

    def test_oversized_or_malformed_receipt_refuses(self):
        graph(self.root, [req("R1", ["OB-A"])])
        case(self.root, "c1", [("R1", ["OB-A"])], receipt="x" * (self.M.MAX_DOCUMENT_BYTES + 1))
        with self.assertRaises(self.M.Refused): self.run_root()
        shutil.rmtree(self.root / "evidence")
        case(self.root, "c2", [("R1", ["OB-A"])], receipt="{not json")
        with self.assertRaises(self.M.Refused): self.run_root()

    def test_a_declared_case_belongs_to_the_profile_it_names(self):
        """A requirement's id does not decide it: a shared id with other obligations would raise a false finding (a47-1)."""
        graph(self.root, [req("R1", ["OB-A"])])
        graph(self.root, [req("R1", ["OB-Z"])], obligations=("OB-Z",), profile="fy-v0")
        case(self.root, "c1", [("R1", ["OB-A"])])
        (self.root / "evidence" / "c1" / "verification.json").unlink()
        (self.root / "evidence" / "c1" / "case.sexp").write_text('(case (id "c1") (profile_id "fx-v0"))\n')
        tables = {t["profile"]: t for t in self.run_root()}
        self.assertEqual((tables["fx-v0"]["cases"], tables["fy-v0"]["cases"]), (1, 0))
        self.assertEqual(tables["fy-v0"]["findings"], [])

    def test_declared_case_without_receipt_credits_nothing(self):
        """A planned record with no receipt is a declared case: counted, bound, never credited."""
        graph(self.root, [req("R1", ["OB-A"]), req("R2", ["OB-B"])])
        case(self.root, "c1", [("R1", ["OB-A"])])
        (self.root / "evidence" / "c1" / "verification.json").unlink()
        t = self.run_root()[0]
        self.assertEqual((t["cases"], t["credited_cases"], t["declared_cases"]), (1, 0, 1))
        self.assertEqual([r["derived"] for r in t["rows"]], ["planned", "planned"])
        self.assertEqual(t["rows"][0]["uncredited"], ["c1:declared"])
        self.assertEqual((t["drift"], t["findings"]), ([], []))
        self.assertIn("1 case(s), 0 credited, 1 declared", self.M.report([t])[1])
        # A declared case naming another profile's requirement belongs to neither profile.
        graph(self.root, [req("R9", ["OB-A"])], profile="fy-v0")
        tables = self.run_root()
        self.assertEqual([(x["profile"], x["cases"]) for x in tables], [("fx-v0", 1), ("fy-v0", 0)])
        # The directory must still carry the experiment it declares.
        (self.root / "evidence" / "c1" / "planned-experiment.sexp").write_text('(experiment (id "other"))\n')
        with self.assertRaises(self.M.Refused): self.run_root()

    def test_a_planned_record_older_than_its_declaration_refuses(self):
        """The planned record is untracked and rendered from case.sexp, so it can be older than the declaration beside it (P4-SYSTEM.26 c)."""
        graph(self.root, [req("R1", ["OB-A"])])
        case(self.root, "c1", [("R1", ["OB-A"])])
        (self.root / "evidence" / "c1" / "verification.json").unlink()
        declares = '(case (id "c1") (profile_id "fx-v0") (requirement_id "R1") (obligation_ids "{}"))\n'
        (self.root / "evidence" / "c1" / "case.sexp").write_text(declares.format("OB-A"))
        self.assertEqual(self.run_root()[0]["rows"][0]["uncredited"], ["c1:declared"])
        (self.root / "evidence" / "c1" / "case.sexp").write_text(declares.format("OB-B"))
        with self.assertRaisesRegex(self.M.Refused, "its planned record binds .*OB-A.* and its declaration .*OB-B"): self.run_root()

    def test_properties_are_read_under_verification_and_at_the_root(self):
        """The real records nest properties in the verification graph; a flat record still binds."""
        graph(self.root, [req("R1", ["OB-A"]), req("R2", ["OB-B"])])
        case(self.root, "c1", [("R1", ["OB-A"])], credited=True)
        case(self.root, "c2", [("R2", ["OB-B"])], credited=True, nested=False)
        t = self.run_root()[0]
        self.assertEqual([r["derived"] for r in t["rows"]], ["implemented", "implemented"])
        shutil.rmtree(self.root / "evidence")
        case(self.root, "c3", [], credited=True)
        with self.assertRaises(self.M.Refused): self.run_root()

    def test_case_without_declaration_refuses(self):
        graph(self.root, [req("R1", ["OB-A"])])
        case(self.root, "c1", [("R1", ["OB-A"])])
        (self.root / "evidence" / "c1" / "planned-experiment.sexp").unlink()
        with self.assertRaises(self.M.Refused): self.run_root()

    def test_cli_json_and_exit_codes(self):
        graph(self.root, [req("R1", ["OB-A"], status="implemented")])
        from contextlib import redirect_stdout, redirect_stderr
        from io import StringIO
        out, err = StringIO(), StringIO()
        with redirect_stdout(out), redirect_stderr(err):
            code = self.M.main(["--root", str(self.root), "--json"])
        table = json.loads(out.getvalue())
        self.assertEqual((code, table[0]["drift"][0]["id"]), (1, "R1")); self.assertIn("REQUIREMENT-STATUS:", err.getvalue())
        with redirect_stdout(out), redirect_stderr(err):
            self.assertEqual(self.M.main(["--root", str(self.root), "--profile", "missing"]), 2)

    def test_real_tree_has_no_drift(self):
        tables = self.run_root(ROOT)
        self.assertTrue(tables)
        for t in tables:
            self.assertEqual((t["drift"], t["findings"]), ([], []), t["profile"])
        self.assertEqual(self.M.report(tables)[0], 0)
        gc = next(t for t in tables if t["profile"] == "rv64gc-lab-v0")
        # Version 1's window (P4-SYSTEM.20) and the CSR set's (P4-SYSTEM.23) each retired the 42 case-backed credits when what
        # every case pins moved (the version label at .20 a, the state table at .23 b1), declared and captured every case again
        # under a new id, each renewed trace byte-identical, and re-issued every credit (.20 f3, .23 e). Since .23 c no case
        # outside a credit stays (the two legacy cases the tools once named left), so every requirement reads implemented with
        # nothing uncredited. This arm is the manifest's prediction of the real tree, as it was at a49-3 and at the release (194437d6).
        # GEN-UNTRACK.3 c2b: where a case's receipt is absent here, its outcome record vouching, it reads `unavailable`, and a credit
        # naming it is unavailable here. Predicted from presence and the tracked catalogue; a host with every receipt reads as before.
        absent = {path.parent.name for path in (ROOT / "evidence").glob("*/outcome.sexp") if not (path.parent / "verification.json").is_file()}
        catalogue = self.M.S.parse((ROOT / "profiles" / "rv64gc-lab-v0" / "credits.sexp").read_text())
        naming_absent = sum(1 for form in catalogue if isinstance(form, list) and form and str(form[0]) == "credit"
                            and self.M._one(form, "case_id") in absent)
        # GEN-UNTRACK.8 b: a selection's credit is unavailable here where a generated file its record pins is absent (the three
        # ABI objects, which `selections.py --regenerate` rebuilds); a host holding them reads it current.
        import selections as SEL
        vouched = {s.id for s in SEL.SELECTIONS.values() if any(not (ROOT / path).is_file() for path in s.generated)}
        naming_absent += sum(1 for form in catalogue if isinstance(form, list) and form and str(form[0]) == "credit"
                             and self.M._one(form, "selection") in vouched)
        done = ("implemented", "implemented", "every obligation credited (1)")
        for rid in ("REQ-D-ABI", "REQ-D-FP-DEFER", "REQ-D-ROUTE-FLIP", "REQ-D-SCOPE-CENSUS"):
            row = next(r for r in gc["rows"] if r["id"] == rid)
            self.assertEqual((row["recorded"], row["derived"], row["why"], sorted(row["uncredited"])), (*done, []), rid)
        # P4-SYSTEM.26 c: mcountinhibit joined the state table, which every case pins, so the 42 case-backed credits were retired by removal and each
        # of their requirements reads planned. All 42 cases are declared again one id on (c) and captured (d), their predecessors gone but for
        # rv64gc-m-forms-v9, the review tools' default. Every case reads pending (unavailable where its receipt is absent here) until its credit is written. The catalogue that credited them stands at 95a60f99.
        waiting = ("planned", "planned", "no credited implementation or evidence")
        for rid, cases in (("REQ-GC-M", ["rv64gc-m-forms-v9", "rv64gc-m-forms-v10"]), ("REQ-D-XLEN", ["rv64gc-xlen-forms-v7"]), ("REQ-D-ENDIAN", ["rv64gc-endian-v4"]), ("REQ-D-FENCE", ["rv64gc-fence-v4"]), ("REQ-D-WALK-IMPLICIT", ["rv64gc-walk-implicit-v4"]), ("REQ-GC-PARTIAL-PROGRESS", ["rv64gc-partial-progress-v4"]), ("REQ-D-NO-H", ["rv64gc-no-h-v4"]), ("REQ-D-NO-PMP", ["rv64gc-no-pmp-v4"]), ("REQ-D-EXT-CLOSURE", ["rv64gc-ext-closure-v4"]), ("REQ-D-GC-COMPOSITION", ["rv64gc-composition-v4"]), ("REQ-D-PRIV-INSNS", ["rv64gc-priv-insns-v4"]), ("REQ-D-PRIV-REVISION", ["rv64gc-priv-revision-v4"]), ("REQ-D-RVWMO", ["rv64gc-rvwmo-v4"]), ("REQ-GC-PRIV-INSNS", ["rv64gc-priv-forms-v4"]), ("REQ-D-ATOMIC-MISALIGN", ["rv64gc-atomic-misalign-v4"]), ("REQ-D-FAULT-PRIORITY", ["rv64gc-fault-priority-v4"]), ("REQ-D-PRIV-MODES", ["rv64gc-priv-modes-v4"]), ("REQ-D-RESERVATION", ["rv64gc-reservation-v4"]), ("REQ-D-SC-DETERMINISTIC", ["rv64gc-sc-deterministic-v4"]), ("REQ-D-SV39", ["rv64gc-sv39-v4"]), ("REQ-D-SVADE", ["rv64gc-svade-v4"]), ("REQ-D-CSR-SET", ["rv64gc-csr-set-v6"]), ("REQ-D-ZICNTR", ["rv64gc-zicntr-v6"]), ("REQ-D-SSTC", ["rv64gc-sstc-v5"]), ("REQ-D-ALU-IMM", ["rv64gc-alu-imm-v5"]), ("REQ-D-ALU-REG", ["rv64gc-alu-reg-v5"]), ("REQ-D-LUI-AUIPC", ["rv64gc-lui-auipc-v5"]), ("REQ-D-JALR-LSB", ["rv64gc-jalr-lsb-v5"]), ("REQ-D-NO-DELAY-SLOTS", ["rv64gc-no-delay-slots-v5"]), ("REQ-D-SHAMT", ["rv64gc-shamt-v5"]), ("REQ-D-WSUFFIX", ["rv64gc-wsuffix-v5"]), ("REQ-D-LOAD-EXT", ["rv64gc-load-ext-v5"]), ("REQ-D-LOAD-X0", ["rv64gc-load-x0-v5"]), ("REQ-D-ECALL-EBREAK", ["rv64gc-ecall-ebreak-v5"]), ("REQ-GC-COUNTERS", ["rv64gc-counters-v5"]), ("REQ-D-IALIGN-16", ["rv64gc-ialign-16-v5"]), ("REQ-GC-CSR-ACCESS", ["rv64gc-csr-access-v5"]), ("REQ-GC-FENCEI", ["rv64gc-fencei-v5"]), ("REQ-GC-ATOMICS", ["rv64gc-atomics-v4"]), ("REQ-GC-C", ["rv64gc-c-forms-v4"]), ("REQ-GC-F", ["rv64gc-f-forms-v4"]), ("REQ-GC-D", ["rv64gc-d-forms-v4"])):
            row = next(r for r in gc["rows"] if r["id"] == rid)
            state = {case: ":unavailable" if case in absent else ":pending" for case in cases}
            self.assertEqual((row["recorded"], row["derived"], row["why"], sorted(row["uncredited"])), (*waiting, sorted(case + state[case] for case in cases)), rid)
        self.assertEqual(gc["derived"], {"planned": 42, "partial": 0, "implemented": 4, "not-applicable": 2})  # REQ-D-RESOLUTION-ROUTE, a stage that ended (a45-1)
        self.assertEqual((gc["cases"], gc["credited_cases"], gc["declared_cases"], gc["unavailable_cases"], gc["credits"],
                          gc["current_credits"], gc["unavailable_credits"]), (43, 0, 0, len(absent), 4, 4 - naming_absent, naming_absent))


def main():
    global MUTATION
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--mutation", choices=sorted({*SEAMS, *CREDIT_SEAMS}))
    MUTATION = parser.parse_args().mutation
    if MUTATION:
        suite = unittest.defaultTestLoader.loadTestsFromName(MUTATION_TESTS[MUTATION], StatusTests)
    else:
        suite = unittest.defaultTestLoader.loadTestsFromTestCase(StatusTests)
    result = unittest.TextTestRunner(stream=sys.stderr, verbosity=1).run(suite)
    print(f"REQUIREMENT-STATUS-PROBE: {result.testsRun} tests / {len(result.failures)} failures / {len(result.errors)} errors; derivation only, no qualification credit")
    return 0 if result.wasSuccessful() else 1


if __name__ == "__main__":
    sys.exit(main())

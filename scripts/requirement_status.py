#!/usr/bin/env python3
"""Derive each requirement's implementation_status from the evidence graph and drift-check it.

Scope: every profile whose dossier carries EVIDENCE_POLICY.md, the declaration that
requirement status is derived rather than carried ("Status and supersession"). A profile
without that declaration keeps its recorded statuses and is not judged here.

Graph inputs, tracked and bounded: the profile's requirements.sexp and effective
contract-obligations.sexp, and every evidence case evidence/<case>/ that carries
planned-experiment.sexp — with verification.json once captured, or without it while merely
declared (a declared case binds requirements and credits nothing) — (the retained declaration binding the case to
requirement/obligation ids, and the derived receipt carrying the qualification verdict). A captured case whose receipt is
absent here, its outcome record vouching, is neither: it reads `unavailable`, bound by its planned record or, where that is
absent too, by its declaration (`case.sexp`), and the summary counts it as captured with no receipt here (GEN-UNTRACK.3 c2b).

Rules, in this order per requirement:
  not-applicable  applicability `excluded` AND source_semantics category `not-applicable` —
                  the explicit, checked inapplicability argument. One without the other is a
                  finding, never a status.
  implemented     research_status `resolved`, included, and every effective obligation the
                  requirement names has at least one CREDITED case: a case named by a CURRENT
                  credit record in the profile's credits.sexp (scripts/credit_records.py: every
                  pin — measured record, receipt, policy document, the case's dependency
                  manifest — still describes the tree, the receipt is a complete capture and
                  carries no verdict of its own), or by an UNAVAILABLE one whose sources were checked here:
                  its captured bytes are absent, its case's outcome record vouches for them, and its
                  declarations are present and current (GEN-UNTRACK.3 b1). An unavailable credit whose
                  declarations are absent credits nothing and is a finding that names the regeneration
                  step. A receipt whose `qualification` is true is a
                  finding, never a credit: no typed success word substitutes for the record.
  partial         not implemented, but a credited case or an implementation_refs entry exists
                  (incomplete implementation or verification). An unresolved source question
                  caps a requirement here: it cannot close an included requirement.
  planned         otherwise — no credited implementation or evidence. Pending, failed, stale
                  or refused cases are reported as uncredited and never counted.
Supersession: a case naming an obligation outside the effective contract, or a requirement
outside the catalogue, is a finding; the old record and graph edge are preserved, never
credited to a successor by name alone.

Exit: 0 every derived status equals the recorded one and no finding; 1 drift or finding;
2 refused — unreadable, oversized, malformed or unbounded inputs. Read-only; no Git; no
network. `--json` prints the complete derivation table on stdout.
"""
from __future__ import annotations

import argparse
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import case_outcome as Outcome  # noqa: E402
import credit_records as CR  # noqa: E402
import records_sexp as R  # noqa: E402
import sexp as S  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
POLICY = "EVIDENCE_POLICY.md"
MAX_PROFILES = 1024  # every dossier counts, also the many that derive no status here: a folder is listed and passed over (XTASK.35)
MAX_REQUIREMENTS = 4096
MAX_CASES = 64
MAX_DOCUMENT_BYTES = 65536
STATUSES = ("planned", "partial", "implemented", "not-applicable")
CREDITED_FIELD = "qualification"


class Refused(ValueError):
    """The inputs cannot support a status verdict."""


def _require(condition, reason: str) -> None:
    if not condition:
        raise Refused(reason)


def _bounded_bytes(path: Path) -> bytes:
    _require(path.is_file(), f"missing input {path}")
    size = path.stat().st_size
    _require(0 < size <= MAX_DOCUMENT_BYTES, f"input outside 1..{MAX_DOCUMENT_BYTES} bytes: {path}")
    return path.read_bytes()


def _one(form, name: str):
    found = S.children(form, name)
    return str(found[0][1]) if found else None


def _strings(form, name: str) -> list[str]:
    return [str(c[1]) for c in S.children(form, name) if len(c) == 2]


def crediting(credit: dict) -> bool:
    """Whether a credit record credits: `current`, or `unavailable` with its sources checked here: a case's absent captures
    vouched by its outcome record (GEN-UNTRACK.3 b1), or a selection's absent generated files vouched by its record's pins
    (GEN-UNTRACK.8 b)."""
    return credit["disposition"] == "current" or (credit["disposition"] == "unavailable" and credit.get("sources_checked") is True)


def credited(case_id: str, requirement_id: str, obligation_id: str, credits: list[dict]) -> bool:
    """A binding is credited only by a crediting record naming its case, requirement and obligation."""
    return any(crediting(c) and c["case_id"] == case_id and c["requirement_id"] == requirement_id
               and obligation_id in c["obligation_ids"] for c in credits)


def load_cases(root: Path) -> list[dict]:
    """Every retained evidence case: its declared bindings and its verification receipt."""
    evidence = root / "evidence"
    if not evidence.is_dir():
        return []
    dirs = sorted(p for p in evidence.iterdir() if p.is_dir() and not p.name.startswith("."))
    _require(len(dirs) <= MAX_CASES, f"more than {MAX_CASES} evidence cases")
    cases = []
    for case in dirs:
        planned, receipt_path = case / "planned-experiment.sexp", case / "verification.json"
        record = None if receipt_path.exists() else _captured(root, case)
        if record is not None:
            cases.append(_unavailable_case(case, record, planned))
            continue
        if not planned.exists() and not receipt_path.exists():
            continue  # not an experiment case; never descended into further
        exp, bindings = _planned(planned)
        _agrees(case, bindings)
        if not receipt_path.exists():
            # A declared case awaiting its capture (P4-SYSTEM.14 a42au): the declaration binds
            # requirements but carries no receipt, so it credits nothing. Its profile is the one its
            # case.sexp names (a47-1); it is never read as a verdict.
            _require(case.name == _one(exp, "id"), f"case directory and experiment id disagree: {case.name}")
            cases.append(dict(id=case.name, profile=_declared_profile(case), evaluation="declared",
                              disposition="declared", bindings=bindings))
            continue
        try:
            receipt = json.loads(_bounded_bytes(receipt_path).decode("utf-8"))
        except (ValueError, UnicodeError) as error:
            raise Refused(f"unreadable verification receipt {receipt_path}: {error}") from error
        _require(isinstance(receipt, dict), f"verification receipt is not an object: {receipt_path}")
        for key in ("case_id", "profile_id", "evaluation", "disposition"):
            _require(isinstance(receipt.get(key), str), f"receipt lacks string {key}: {receipt_path}")
        _require(isinstance(receipt.get(CREDITED_FIELD), bool), f"receipt lacks boolean {CREDITED_FIELD}: {receipt_path}")
        _require(receipt["case_id"] == case.name == _one(exp, "id"),
                 f"case id, directory and experiment id disagree: {case.name}")
        cases.append(dict(id=case.name, profile=receipt["profile_id"], qualification_word=receipt[CREDITED_FIELD],
                          evaluation=receipt["evaluation"], disposition=receipt["disposition"],
                          bindings=bindings))
    return cases


def _planned(planned: Path) -> tuple[list, list[tuple[str, tuple[str, ...]]]]:
    """The planned record's experiment form and the requirement and obligations each of its properties binds."""
    try:
        forms = S.parse(_bounded_bytes(planned).decode("utf-8"), str(planned))
    except (S.SexpError, UnicodeError) as error:
        raise Refused(f"unreadable planned experiment {planned}: {error}") from error
    experiments = [f for f in forms if isinstance(f, list) and f and str(f[0]) == "experiment"]
    _require(len(experiments) == 1, f"exactly one experiment form expected in {planned}")
    exp = experiments[0]
    # A matched-gpr record nests its properties in the (verification …) graph; a record
    # without that envelope declares them at the root. Reading only the root bound nothing
    # for either retained case until a42au measured it (0 bindings loaded for both).
    verification = S.children(exp, "verification")
    _require(len(verification) <= 1, f"more than one verification form in {planned}")
    holder = verification[0] if verification else exp
    properties = S.children(holder, "property")
    _require(properties, f"planned experiment declares no property: {planned}")
    bindings = []
    for prop in properties:
        req = _one(prop, "requirement_id")
        _require(req is not None, f"property without requirement_id in {planned}")
        bindings.append((req, tuple(_strings(prop, "obligation_ids"))))
    return exp, bindings


def _agrees(case: Path, bindings: list[tuple[str, tuple[str, ...]]]) -> None:
    """A planned record is rendered from its case's declaration and is not tracked, so an older one can stand beside a declaration that has
    moved since, and hide it here while a fresh clone reads it (P4-SYSTEM.26 c). What the two bind must be one set."""
    named = {(req, ob) for req, obs in _declared_bindings(case) for ob in obs}
    bound = {(req, ob) for req, obs in bindings for ob in obs}
    _require(not named or named == bound, f"{case.name}: its planned record binds {sorted(bound - named)} and its declaration {sorted(named - bound)}; "
             "remove the planned record and render it again (scripts/case_outcome.py --regenerate)")


def _captured(root: Path, case: Path) -> dict | None:
    """The case's outcome record when it vouches that the case was captured, by listing its receipt; else None."""
    if not Outcome.recorded(root, case.name):
        return None
    try:
        record = Outcome.read(root, case.name)
    except Outcome.OutcomeRefused as refused:
        raise Refused(f"{case.name}: its outcome record refuses: {refused}") from refused
    receipt = f"evidence/{case.name}/verification.json"
    return record if any(entry["cls"] == "result" and entry["path"] == receipt for entry in record["files"]) else None


def _unavailable_case(case: Path, record: dict, planned: Path) -> dict:
    """A captured case whose receipt is absent here (GEN-UNTRACK.3 c2b): never read as declared, since it was captured.

    It binds through its planned record where that is here, else through its declaration (`case.sexp`), whose requirement and
    obligations every planned record is rendered from (the two agree for all 44 cases at c2b): a legacy case whose planned record
    cannot be rebuilt stays bound and named. Its evaluation is the absent receipt's word, so it reads `unavailable`; its profile and
    qualification word are what the record quotes of the receipt. A credited case's absent declarations are the credit path's
    finding, which names the regeneration step (GEN-UNTRACK.3 b1)."""
    if planned.exists():
        exp, bindings = _planned(planned)
        _require(case.name == _one(exp, "id"), f"case directory and experiment id disagree: {case.name}")
    else:
        bindings = _declared_bindings(case)
    return dict(id=case.name, profile=record["profile_id"], qualification_word=record["capture"]["qualification"] == "yes",
                evaluation="unavailable", disposition="unavailable", bindings=bindings)


def _declared_bindings(case: Path) -> list[tuple[str, tuple[str, ...]]]:
    """The requirement and obligations the case's declaration binds; none for a directory with no declaration."""
    path = case / "case.sexp"
    if not path.is_file():
        return []
    try:
        forms = S.parse(_bounded_bytes(path).decode("utf-8"), str(path))
    except (S.SexpError, UnicodeError) as error:
        raise Refused(f"unreadable case declaration {path}: {error}") from error
    tops = [f for f in forms if isinstance(f, list) and f and str(f[0]) == "case"]
    _require(len(tops) == 1, f"exactly one case form expected in {path}")
    requirement = _one(tops[0], "requirement_id")
    return [] if requirement is None else [(requirement, tuple(_strings(tops[0], "obligation_ids")))]


def _declared_profile(case: Path) -> str | None:
    """The profile a declared case's own `case.sexp` names; None for a directory with no declaration."""
    path = case / "case.sexp"
    if not path.is_file():
        return None
    try:
        forms = S.parse(_bounded_bytes(path).decode("utf-8"), str(path))
    except (S.SexpError, UnicodeError) as error:
        raise Refused(f"unreadable case declaration {path}: {error}") from error
    tops = [f for f in forms if isinstance(f, list) and f and str(f[0]) == "case"]
    _require(len(tops) == 1, f"exactly one case form expected in {path}")
    return _one(tops[0], "profile_id")


def derive_profile(root: Path, profile_dir: Path, cases: list[dict]) -> dict:
    """The derivation table for one policy-declaring profile."""
    profile = profile_dir.name
    try:
        reqs = R.load(profile_dir / "requirements.sexp", root=root)
        obligations = R.load(profile_dir / "contract-obligations.sexp", root=root)
    except (R.RecordRefused, S.SexpError, OSError) as error:
        raise Refused(f"{profile}: unreadable catalogue: {error}") from error
    _require(0 < len(reqs) <= MAX_REQUIREMENTS, f"{profile}: requirement count outside 1..{MAX_REQUIREMENTS}")
    effective = {o["id"] for o in obligations}
    by_id = {r["id"]: r for r in reqs}
    _require(len(by_id) == len(reqs), f"{profile}: duplicate requirement id")
    findings: list[str] = []
    credited_obligations: dict[str, set[str]] = {}
    uncredited: dict[str, list[str]] = {}
    try:
        credits = CR.current_credits(root, profile_dir)
    except CR.CreditRefused as error:
        raise Refused(f"{profile}: {error}") from error
    # A case whose declarations are absent here is still known by its outcome record (GEN-UNTRACK.3 b1).
    case_ids = {c["id"] for c in cases} | {path.parent.name for path in (root / "evidence").glob("*/outcome.sexp")}
    for credit in credits:
        if credit["case_id"] is not None and credit["case_id"] not in case_ids:
            findings.append(f"credit {credit['id']} names unknown case {credit['case_id']}")
        elif credit["disposition"] == "lapsed":
            findings.append(f"credit {credit['id']} lapsed: {credit['reasons'][0]}")
        elif not crediting(credit):
            findings.append(f"credit {credit['id']} is unavailable here and credits nothing: {credit['unavailable'][-1]}")
        if credit["requirement_id"] not in by_id:
            findings.append(f"credit {credit['id']} names unknown requirement {credit['requirement_id']}")
        elif credit.get("selection") is not None and crediting(credit):
            # A credit with no case credits its obligations itself, under the rules a case's binding meets below.
            for ob in credit["obligation_ids"]:
                if ob not in effective:
                    findings.append(f"credit {credit['id']} names obligation {ob} outside the effective contract (superseded or unknown)")
                elif ob not in by_id[credit["requirement_id"]]["obligation_ids"]:
                    findings.append(f"credit {credit['id']} binds {ob} to {credit['requirement_id']}, which does not name it")
                else:
                    credited_obligations.setdefault(credit["requirement_id"], set()).add(ob)
    credited_cases: set[str] = set()
    def belongs(case):
        # A receipt or a case declaration names its profile. A requirement's id alone cannot decide it: rv64i and rv64gc share
        # REQ-D-ECALL-EBREAK with different obligations (a47-1). A declared case naming none belongs to the profile whose
        # catalogue names every requirement it binds, and to no other.
        if case["profile"] is not None:
            return case["profile"] == profile
        return bool(case["bindings"]) and all(req_id in by_id for req_id, _ in case["bindings"])

    for case in cases:
        if not belongs(case):
            continue
        if case.get("qualification_word") is True:
            findings.append(f"case {case['id']}: its receipt claims qualification — a typed success word, not a credit record")
        for req_id, obligation_ids in case["bindings"]:
            if req_id not in by_id:
                findings.append(f"case {case['id']} names unknown requirement {req_id}")
                continue
            for ob in obligation_ids:
                if ob not in effective:
                    findings.append(f"case {case['id']} names obligation {ob} outside the effective contract (superseded or unknown)")
                elif ob not in by_id[req_id]["obligation_ids"]:
                    findings.append(f"case {case['id']} binds {ob} to {req_id}, which does not name it")
                elif credited(case["id"], req_id, ob, credits):
                    credited_obligations.setdefault(req_id, set()).add(ob)
                    credited_cases.add(case["id"])
                else:
                    # One entry per case and requirement, however many properties bind it.
                    entry = f"{case['id']}:{case['evaluation']}"
                    if entry not in uncredited.setdefault(req_id, []):
                        uncredited[req_id].append(entry)
    rows = []
    for r in reqs:
        excluded, argued = r["applicability"] == "excluded", r["source_semantics"]["category"] == "not-applicable"
        credited_set = credited_obligations.get(r["id"], set())
        if excluded and argued:
            derived, why = "not-applicable", "excluded with an explicit not-applicable argument"
        elif excluded != argued:
            findings.append(f"{r['id']}: applicability {r['applicability']} with source category "
                            f"{r['source_semantics']['category']} — inapplicability needs both")
            derived, why = "planned", "inapplicability argument incomplete"
        elif r["research_status"] == "resolved" and r["obligation_ids"] and set(r["obligation_ids"]) <= credited_set:
            derived, why = "implemented", f"every obligation credited ({len(credited_set)})"
        elif credited_set or r["implementation_refs"]:
            derived, why = "partial", (f"credited {sorted(credited_set)} of {r['obligation_ids']}"
                                       if credited_set else "implementation_refs without credited evidence")
            if r["research_status"] != "resolved":
                why += f"; research {r['research_status']} caps closure"
        else:
            derived, why = "planned", "no credited implementation or evidence"
        rows.append(dict(id=r["id"], recorded=r["implementation_status"], derived=derived, why=why,
                         uncredited=uncredited.get(r["id"], [])))
    drift = [row for row in rows if row["recorded"] != row["derived"]]
    counts = {s: sum(1 for row in rows if row["derived"] == s) for s in STATUSES}
    profile_cases = [c for c in cases if belongs(c)]
    return dict(profile=profile, requirements=len(rows), derived=counts, rows=rows, drift=drift,
                findings=findings, cases=len(profile_cases),
                credited_cases=len(credited_cases), credits=len(credits),
                current_credits=sum(1 for c in credits if c["disposition"] == "current"),
                unavailable_credits=sum(1 for c in credits if c["disposition"] == "unavailable"),
                declared_cases=sum(1 for c in profile_cases if c["disposition"] == "declared"),
                unavailable_cases=sum(1 for c in profile_cases if c["disposition"] == "unavailable"))


def derives_statuses(profile_dir: Path) -> bool:
    """Whether this derivation owns the profile's recorded statuses: its dossier carries EVIDENCE_POLICY.md.

    RECORD-SCHEMA's mirror rule asks this function, never a copy of the condition: a mirrored requirement's
    status is the mirror profile's own exactly where this derivation governs it (P4-SYSTEM.14 a43a-3)."""
    return (Path(profile_dir) / POLICY).is_file()


def derive(root: Path, profiles: list[str] | None = None) -> list[dict]:
    base = root / "profiles"
    dirs = sorted(p for p in base.iterdir() if p.is_dir()) if base.is_dir() else []
    _require(len(dirs) <= MAX_PROFILES, f"more than {MAX_PROFILES} profiles")
    selected = [p for p in dirs if derives_statuses(p) and (profiles is None or p.name in profiles)]
    if profiles is not None:
        missing = set(profiles) - {p.name for p in selected}
        _require(not missing, f"no policy-declaring profile named {sorted(missing)}")
    cases = load_cases(root)
    return [derive_profile(root, p, cases) for p in selected]


def report(tables: list[dict]) -> tuple[int, str, list[str]]:
    """(exit code, one summary line, detail lines)."""
    if not tables:
        return 0, "REQUIREMENT-STATUS: ok (no policy-declaring profile; recorded statuses stand)", []
    details, bad = [], False
    parts = []
    for t in tables:
        for row in t["drift"]:
            details.append(f"  drift {t['profile']} {row['id']}: recorded `{row['recorded']}` derived `{row['derived']}` — {row['why']}")
        for f in t["findings"]:
            details.append(f"  finding {t['profile']}: {f}")
        bad = bad or bool(t["drift"]) or bool(t["findings"])
        summary = ", ".join(f"{n} {s}" for s, n in t["derived"].items() if n)
        parts.append(f"{t['profile']}: {t['requirements']} requirements derived {summary}; "
                     f"{t['cases']} case(s), {t['credited_cases']} credited, {t.get('declared_cases', 0)} declared, "
                     + (f"{t['unavailable_cases']} captured with no receipt here, " if t.get("unavailable_cases") else "") +
                     f"{t.get('current_credits', 0)} of {t.get('credits', 0)} credit record(s) current"
                     + (f", {t['unavailable_credits']} unavailable here" if t.get("unavailable_credits") else "") + "; "
                     f"{len(t['drift'])} drift, {len(t['findings'])} finding(s)")
    verdict = "drift or finding" if bad else "ok"
    return (1 if bad else 0), f"REQUIREMENT-STATUS: {verdict} ({'; '.join(parts)})", details


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="derive and drift-check requirement statuses")
    parser.add_argument("--root", type=Path, default=ROOT)
    parser.add_argument("--profile", action="append", help="limit to a policy-declaring profile id")
    parser.add_argument("--json", action="store_true", help="print the derivation table")
    args = parser.parse_args(argv)
    try:
        tables = derive(args.root.resolve(), args.profile)
    except Refused as error:
        print(f"REQUIREMENT-STATUS: REFUSED — {error}", file=sys.stderr)
        return 2
    code, line, details = report(tables)
    if args.json:
        print(json.dumps(tables, indent=2))
        print(line, file=sys.stderr)
    else:
        print(line)
    for d in details:
        print(d, file=sys.stderr)
    return code


if __name__ == "__main__":
    sys.exit(main())

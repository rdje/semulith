#!/usr/bin/env python3
"""Credited dispositions: the catalogue `profiles/<profile>/credits.sexp`, read and authenticated.

EVIDENCE_POLICY.md ("Records, controls and currentness") makes a credited disposition a structured
record linking the requirement, the effective obligation, the owner, the tracked runner and the
evidence record. This module reads those records and says, for each, whether it is `current` — every
pin it carries (the measured record, the receipt, the policy document, every input of the case's
dependency manifest) still describes the tree and the receipt is a complete, uncredited capture — or
`lapsed`, naming the first reason, or, where the captured bytes are absent and the case's outcome record vouches for them,
`unavailable` (GEN-UNTRACK.3 b1, decision_captured-evidence-stays-local.md); a selection's credit is `unavailable` where a
generated file its record pins is absent (GEN-UNTRACK.8 b). It grants nothing: `scripts/requirement_status.py` credits a case
only through a current record here, and `scripts/review_div_policy.py` reports `credited` from it.

P4-SYSTEM.14 a42ay. Read-only; no Git; no process.
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import case_outcome as Outcome  # noqa: E402
import check_sexp_schema as K  # noqa: E402  (pinned by the finite cases; read, never changed)
import record_catalog as C  # noqa: E402
import sexp as S  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
CATALOGUE = "credits.sexp"
SCHEMA = "schema/credits.sexp"
MAX_CREDITS = 64
DOCUMENT_BYTES = 65536
PIN_BYTES = 16 * 1024 * 1024
PINS = ("measured", "receipt", "policy")
SELECTION_PINS = ("measured", "policy")  # A selection has no case, so no receipt (decision_a-credit-with-no-case.md).


class CreditRefused(Exception):
    """Unreadable, oversized or malformed credit input — a refusal, never a disposition."""


def _require(condition, reason: str) -> None:
    if not condition:
        raise CreditRefused(reason)


def _one(form, name):
    found = S.children(form, name)
    _require(len(found) <= 1, f"duplicate field {name}")
    return found[0][1] if found and len(found[0]) == 2 else None


def _strings(form, name) -> list[str]:
    return [str(c[1]) for c in S.children(form, name) if len(c) == 2]


def _pin(form, name) -> dict:
    pins = S.children(form, name)
    _require(len(pins) == 1 and len(pins[0]) == 2, f"credit needs exactly one {name} pin")
    pin = pins[0][1]
    return dict(path=str(_one(pin, "path")), sha256=str(_one(pin, "sha256")), byte_size=int(_one(pin, "byte_size")))


def credit_to_dict(form) -> dict:
    ident, case_id, selection = str(_one(form, "id")), _one(form, "case_id"), _one(form, "selection")
    _require((case_id is None) != (selection is None), f"credit {ident} names exactly one of a case_id and a selection")
    _require(bool(S.children(form, "receipt")) == (case_id is not None), f"credit {ident}: a receipt belongs to a case, and a case has one")
    return dict(id=ident, profile_ids=_strings(form, "profile_ids"),
                requirement_id=str(_one(form, "requirement_id")), obligation_ids=_strings(form, "obligation_ids"),
                case_id=None if case_id is None else str(case_id), selection=None if selection is None else str(selection),
                **{name: _pin(form, name) for name in (PINS if case_id is not None else SELECTION_PINS)},
                retained_sources=_strings(form, "retained_sources"), authority=str(_one(form, "authority")),
                date=str(_one(form, "date")), decision=str(_one(form, "decision")), legs=int(_one(form, "legs")),
                limitations=_strings(form, "limitations"))


def load_credits(root: Path, profile_dir: Path) -> list[dict]:
    """The profile's credit records, schema-validated; an absent catalogue is no credits."""
    path = Path(profile_dir) / CATALOGUE
    if not path.exists():
        return []
    _require(path.is_file() and path.stat().st_size <= DOCUMENT_BYTES, f"{path}: not a bounded regular file")
    schema = Path(root) / SCHEMA
    _require(schema.is_file(), f"{SCHEMA} is missing")
    try:
        constructs, operators = K.load_schema(schema)
        text = path.read_text("utf-8")
        errors = K.validate_text(text, constructs, operators, path.as_posix(), parse_where=str(path))
    except (K.SchemaError, S.SexpError, UnicodeError, OSError) as error:
        raise CreditRefused(f"{path}: {error}") from error
    _require(not errors, f"{path}: " + "; ".join(str(e) for e in errors[:3]))
    forms = [f for f in S.parse(text, str(path)) if isinstance(f, list) and f and str(f[0]) == "credit"]
    _require(len(forms) <= MAX_CREDITS, f"{path}: more than {MAX_CREDITS} credits")
    credits = [credit_to_dict(f) for f in forms]
    _require(len({c["id"] for c in credits}) == len(credits), f"{path}: duplicate credit id")
    return credits


def _digest_file(path: Path) -> tuple[str, int]:
    _require(path.is_file() and not path.is_symlink(), f"{path}: not a regular file")
    size = path.stat().st_size
    _require(size <= PIN_BYTES, f"{path}: exceeds the {PIN_BYTES}-byte pin read limit")
    return hashlib.sha256(path.read_bytes()).hexdigest(), size


def _vouched(outcome: dict | None, path: str, pin: dict | None = None) -> bool:
    """Whether the case's outcome record lists the path, with the pin's exact digest and size when a pin is given."""
    entry = next((e for e in (outcome or {}).get("files", []) if e["path"] == path), None)
    return entry is not None and (pin is None or (entry["sha256"], entry["byte_size"]) == (pin["sha256"], pin["byte_size"]))


def authenticate(root: Path, credit: dict) -> dict:
    """`current` when every pin still describes the tree and the receipt is a complete, uncredited
    capture whose declaration binds the credited requirement; otherwise `lapsed`, every reason named.

    A case credit is `unavailable` instead when every reason it would have is a captured file that is absent here and
    that its case's outcome record lists, the measured record and the receipt with the credit's own digests and sizes,
    and the record says the capture was complete and granted no qualification (GEN-UNTRACK.3 b1). A present file that
    differs still lapses it. `sources_checked` says whether its declarations were present, so that its sources, the
    manifest's inputs, were checked here; `unavailable` holds what the record says and what a replay needs."""
    root = Path(root)
    reasons: list[str] = []
    absent: list[str] = []
    selection = credit.get("selection")
    outcome = None
    if selection is None:
        try:
            outcome = Outcome.read(root, credit["case_id"])
        except Outcome.OutcomeRefused as refused:
            reasons.append(f"outcome record refuses: {refused}")
    for name in (PINS if selection is None else SELECTION_PINS):
        pin = credit[name]
        target = root / pin["path"]
        if not target.is_file():
            if name in ("measured", "receipt") and not target.is_symlink() and _vouched(outcome, pin["path"], pin):
                absent.append(pin["path"]); continue
            reasons.append(f"{name} pin {pin['path']}: missing"); continue
        digest, size = _digest_file(target)
        if (digest, size) != (pin["sha256"], pin["byte_size"]):
            reasons.append(f"{name} pin {pin['path']}: SHA256 or size differs")
    if selection is not None:
        return _authenticate_selection(root, credit, reasons)
    case_dir = root / "evidence" / credit["case_id"]
    receipt_path, planned_path, manifest_path = (case_dir / "verification.json", case_dir / "planned-experiment.sexp",
                                                 case_dir / "dependencies.sexp")
    if credit["receipt"]["path"] != receipt_path.relative_to(root).as_posix():
        reasons.append("receipt pin does not name the case's verification.json")
    if credit["measured"]["path"] != (case_dir / "measured-experiment.sexp").relative_to(root).as_posix():
        reasons.append("measured pin does not name the case's measured-experiment.sexp")
    if receipt_path.is_file():
        try:
            receipt = json.loads(receipt_path.read_bytes()[:DOCUMENT_BYTES].decode("utf-8"))
        except (ValueError, UnicodeError):
            receipt = None
        if not isinstance(receipt, dict):
            reasons.append("receipt is unreadable")
        else:
            if receipt.get("case_id") != credit["case_id"]:
                reasons.append("receipt names another case")
            if receipt.get("complete_canonical_capture") is not True:
                reasons.append("receipt is not a complete canonical capture")
            if receipt.get("qualification") is not False:
                reasons.append("receipt carries a qualification verdict of its own (a typed success word)")
            if receipt.get("profile_id") not in credit["profile_ids"]:
                reasons.append("receipt's profile is not one the credit names")
    elif receipt_path.relative_to(root).as_posix() in absent:
        # The receipt's words, as its outcome record keeps them.
        if outcome["case_id"] != credit["case_id"]:
            reasons.append("outcome record names another case")
        if outcome["capture"]["complete"] != "yes":
            reasons.append("outcome record: not a complete canonical capture")
        if outcome["capture"]["qualification"] != "no":
            reasons.append("outcome record: the capture carries a qualification verdict of its own")
        if outcome["profile_id"] not in credit["profile_ids"]:
            reasons.append("outcome record's profile is not one the credit names")
    else:
        reasons.append("receipt missing")
    if planned_path.is_file():
        forms = S.parse(planned_path.read_bytes()[:DOCUMENT_BYTES].decode("utf-8"), str(planned_path))
        experiments = [f for f in forms if isinstance(f, list) and f and str(f[0]) == "experiment"]
        if len(experiments) != 1:
            reasons.append("planned experiment is not one record")
        else:
            verification = S.children(experiments[0], "verification")
            holder = verification[0] if len(verification) == 1 else experiments[0]
            properties = S.children(holder, "property")
            bound = {str(_one(p, "requirement_id")) for p in properties}
            obligations = {o for p in properties for o in _strings(p, "obligation_ids")}
            if bound != {credit["requirement_id"]}:
                reasons.append(f"declaration binds {sorted(bound)}, not the credited requirement alone")
            if not set(credit["obligation_ids"]) <= obligations:
                reasons.append("declaration does not bind every credited obligation")
    elif _vouched(outcome, planned_path.relative_to(root).as_posix()):
        absent.append(planned_path.relative_to(root).as_posix())
    else:
        reasons.append("planned experiment missing")
    if manifest_path.is_file():
        forms = S.parse(manifest_path.read_bytes()[:DOCUMENT_BYTES].decode("utf-8"), str(manifest_path))
        rows = [i for f in forms if isinstance(f, list) and f and str(f[0]) == "dependencies" for i in S.children(f, "input")]
        if not rows:
            reasons.append("dependency manifest pins no input")
        for row in rows:
            path, sha = str(_one(row, "path")), str(_one(row, "sha256"))
            target = root / path
            if not target.is_file():
                reasons.append(f"manifest input {path}: missing"); break
            if _digest_file(target)[0] != sha:
                reasons.append(f"manifest input {path}: SHA256 differs"); break
    elif _vouched(outcome, manifest_path.relative_to(root).as_posix()):
        absent.append(manifest_path.relative_to(root).as_posix())
    else:
        reasons.append("dependency manifest missing")
    declarations = {path.relative_to(root).as_posix() for path in (planned_path, manifest_path)}
    unavailable = []
    if absent and not reasons:
        runs = ", ".join(f"{run['kind']} {run['verdict']}" for run in outcome["runs"])
        needs = sorted({entry["needs"] for entry in outcome["classes"] if entry["needs"]})
        unavailable = [f"absent here: {', '.join(absent)}",
                       f"its outcome record (written {outcome['written']}) reads {runs}; a replay of the capture needs "
                       + (", ".join(needs) or "nothing recorded")]
        if declarations & set(absent):
            unavailable.append("its declarations are absent, so its sources were not checked here: "
                               "python3 -B scripts/case_outcome.py --regenerate rebuilds them")
    return dict(id=credit["id"], case_id=credit["case_id"], requirement_id=credit["requirement_id"],
                obligation_ids=list(credit["obligation_ids"]),
                disposition="lapsed" if reasons else ("unavailable" if absent else "current"),
                reasons=reasons, unavailable=unavailable, sources_checked=not (declarations & set(absent)))


def _authenticate_selection(root: Path, credit: dict, reasons: list[str]) -> dict:
    """A credit with no case: its pins, and everything `scripts/selections.py` holds its record to on this read."""
    import selections as SEL  # Here, not above: a case's credit never needs it.

    profile_dir = root / "profiles" / credit["profile_ids"][0]
    path = SEL.record_path(profile_dir, credit["selection"])
    if credit["measured"]["path"] != path.relative_to(root).as_posix():
        reasons.append("measured pin does not name the selection's record")
    absent: list[str] = []
    reasons.extend(SEL.review(root, profile_dir, credit["selection"], credit["requirement_id"], credit["obligation_ids"],
                              absent=absent))
    # A generated file a fact reads, absent here and pinned by the record, is vouched for by the record, as a case's outcome
    # record vouches for its absent captures (GEN-UNTRACK.8 b): every other fact was read again, so its sources are checked.
    unavailable = [] if reasons or not absent else [
        f"absent here: {', '.join(absent)}",
        f"the record pins each one's bytes; python3 -B scripts/selections.py --profile {credit['profile_ids'][0]} "
        f"--requirement {credit['requirement_id']} --regenerate rebuilds them where the pinned toolchain is present"]
    return dict(id=credit["id"], case_id=None, selection=credit["selection"], requirement_id=credit["requirement_id"],
                obligation_ids=list(credit["obligation_ids"]),
                disposition="lapsed" if reasons else ("unavailable" if absent else "current"), reasons=reasons,
                unavailable=unavailable, sources_checked=True)


def current_credits(root: Path, profile_dir: Path) -> list[dict]:
    return [dict(credit, **authenticate(root, credit)) for credit in load_credits(root, profile_dir)]


def dossier_qualification(root: Path, profile_dir: Path, form) -> list[str]:
    """Why a dossier experiment form is NOT qualified; empty when it is (P4-SYSTEM.14 a42bc).

    A verification-bearing experiment record in references.sexp is qualified exactly when (1) a credit
    record of the profile that authenticates `current` names the record's id as its case, and (2) the
    record is the case's measured record, form for form — the dossier restates the evidence, it never
    owns a second version of it. Qualification is computed here from the tree at check time; no stored
    flag and no verdict string in the record itself can assert it.
    """
    root, profile_dir = Path(root), Path(profile_dir)
    reasons: list[str] = []
    if not (isinstance(form, list) and form and str(form[0]) == "experiment"):
        return ["not an experiment form"]
    xid = _one(form, "id")
    if not xid:
        return ["the record has no id"]
    naming = [c for c in current_credits(root, profile_dir) if c["case_id"] == xid]
    current = [c for c in naming if c["disposition"] == "current"]
    if not naming:
        reasons.append(f"no credit record names the case {xid}")
    elif not current:
        reasons.append(f"no current credit record names the case {xid}: "
                       + "; ".join(r for c in naming for r in c["reasons"][:2]))
    measured_path = root / "evidence" / xid / "measured-experiment.sexp"
    if not measured_path.is_file():
        reasons.append(f"the case has no measured record at {measured_path.relative_to(root).as_posix()}")
        return reasons
    measured = [f for f in S.parse(measured_path.read_bytes()[:DOCUMENT_BYTES].decode("utf-8"), str(measured_path))
                if isinstance(f, list) and f and str(f[0]) == "experiment"]
    if len(measured) != 1:
        reasons.append(f"the case's measured record holds {len(measured)} experiment form(s), not one")
    elif measured[0] != form:
        reasons.append("the dossier record differs from the case's measured record")
    return reasons


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--root", type=Path, default=ROOT)
    parser.add_argument("--profile", required=True)
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args(argv)
    try:
        table = current_credits(args.root, args.root / "profiles" / args.profile)
    except CreditRefused as error:
        print(f"CREDIT-RECORDS: refused — {error}", file=sys.stderr); return 2
    count = {state: sum(1 for c in table if c["disposition"] == state) for state in ("current", "unavailable", "lapsed")}
    if args.json:
        json.dump(table, sys.stdout, indent=1); print()
    print(f"CREDIT-RECORDS: {args.profile}: {len(table)} credit(s), {count['current']} current, "
          f"{count['unavailable']} unavailable here, {count['lapsed']} lapsed; records read and authenticated, nothing granted")
    return 1 if count["lapsed"] else 0


if __name__ == "__main__":
    sys.exit(main())

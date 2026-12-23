"""A unit's records as its contract IN FORCE states them, for composition (`P5-BOARD.13` slice c1).

A processor with a versioned contract (`contract.sexp`) keeps every record it ever declared: a frozen version is
superseded, never rewritten. What composes is the contract in force: the latest version's members and what it inherits,
less every record a version in that chain supersedes. `effective_contract.contract_measure` owns that computation.

  in force   a superseded obligation does not compose.
  successor  a link (`dependencies`, `obligation_ids`) to a superseded record is carried to the record in force that
             succeeds it. The frozen record keeps its text; the composed copy names what holds now.
  base       a link that no record of the unit answers is read from the one unit its mirrors name (`mirrored_from`),
             with every record that one rests on. Only guarantees may be read so: a base's environment
             assumptions are not this unit's.

A unit with no `contract.sexp` is all of its records. Every refusal is an `InForceRefused` naming the record.
"""
from __future__ import annotations

from pathlib import Path

import dossier_sexp as D
import records_sexp as R
import sexp as S
from effective_contract import contract_measure


class InForceRefused(Exception):
    """The unit's contract in force cannot be read."""


def _successors(contract: Path) -> dict[str, str]:
    """record -> the record that supersedes it, over every version."""
    succ: dict[str, str] = {}
    for form in S.read_file(contract):
        if isinstance(form, list) and form and str(form[0]) == "contract":
            for child in S.children(form, "supersede"):
                succ[str(S.field(child, "record", contract.name))] = str(S.field(child, "by", contract.name))
    return succ


def apply(unit_dir: Path, requirements: dict, obligations: dict, sources: dict) -> None:
    """Reduce the three id -> record tables of one unit, in place, to its contract in force."""
    contract = unit_dir / "contract.sexp"
    if not contract.is_file():
        return
    unchecked = [oid for oid, o in obligations.items() if not o.get("required_checks")]
    if unchecked:                       # contract_measure names a record through its checks: one without any would vanish
        raise InForceRefused(f"NO CHECK: '{unchecked[0]}' declares none, so the contract in force cannot be read")
    try:
        in_force = {oid for oid, _check in contract_measure(unit_dir.resolve(), list(obligations.values()))[0]}
    except (SystemExit, KeyError, S.SexpError) as exc:
        raise InForceRefused(f"the contract does not read: {exc}")
    succ = _successors(contract)

    def current(oid: str) -> str:
        """The record in force that `oid` names now; `oid` itself when nothing succeeds it."""
        seen = [oid]
        while seen[-1] not in in_force and seen[-1] in succ:
            if succ[seen[-1]] in seen:
                raise InForceRefused(f"SUPERSESSION CYCLE: {' -> '.join(seen)}")
            seen.append(succ[seen[-1]])
        if len(seen) > 1 and seen[-1] not in in_force:
            raise InForceRefused(f"NO SUCCESSOR IN FORCE for '{oid}': {' -> '.join(seen)}")
        return seen[-1]

    for oid in [o for o in obligations if o not in in_force]:
        del obligations[oid]
    for table, link in ((obligations, "dependencies"), (requirements, "obligation_ids")):
        for rec in table.values():
            if rec.get(link):
                rec[link] = list(dict.fromkeys(current(i) for i in rec[link]))
    _read_from_base(unit_dir, requirements, obligations, sources)


def _read_from_base(unit_dir: Path, requirements: dict, obligations: dict, sources: dict) -> None:
    missing = sorted({d for o in obligations.values() for d in o.get("dependencies", [])
                      if d not in obligations and d not in requirements})
    bases = sorted({(o.get("parameters") or {}).get("mirrored_from") for o in obligations.values()} - {None})
    if not missing or len(bases) != 1:
        return                          # the union's own closure names what dangles
    base = unit_dir.parent / bases[0]
    if not base.is_dir():
        raise InForceRefused(f"the base unit '{bases[0]}' has no directory beside '{unit_dir}'")
    base_obs = {o["id"]: o for o in R.load(base / "contract-obligations.sexp")}
    base_reqs = {r["id"]: r for r in R.load(base / "requirements.sexp")}
    base_srcs = {s["id"]: s for s in D.load_sources(base / "sources.sexp").get("source", [])}
    while missing:
        rid = missing.pop()
        if rid in obligations or rid in requirements:
            continue
        table, record = (obligations, base_obs[rid]) if rid in base_obs else (requirements, base_reqs.get(rid))
        if record is None:
            continue                    # nor has the base: the union's own closure names it
        if record.get("direction") == "environment-assumption":
            raise InForceRefused(f"'{rid}' is an environment assumption of the base '{bases[0]}': it is not this unit's")
        table[rid] = record
        missing += record.get("dependencies", []) + record.get("obligation_ids", [])
        for ref in record.get("source_refs", []):
            if ref["source_id"] in base_srcs:
                sources.setdefault(ref["source_id"], base_srcs[ref["source_id"]])

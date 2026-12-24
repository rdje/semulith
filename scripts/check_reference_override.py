#!/usr/bin/env python3
"""Hold rv64gc-lab-v0's Sail override to the unit's own files (P4-SYSTEM.24).

The override turns each of the reference's extensions on or off. What is on must be what the unit selects: its profile's
extensions, the privilege modes its state table can hold in mstatus.MPP, and the translation modes satp.MODE accepts. An
extension Sail does not list by the profile's name is mapped here, and one it cannot offer under this configuration is
named here with its reason. Until P4-SYSTEM.26 the override denied Svbare, which satp.MODE declares, and nothing said so.

  python3 -B scripts/check_reference_override.py                  # exit 0, or 1 with each difference named
  python3 -B scripts/check_reference_override.py --mutation NAME  # a control: one input changed, exit 1
"""
from __future__ import annotations

import argparse
import sys
from pathlib import Path

import dossier_sexp as D

ROOT = Path(__file__).resolve().parent.parent
UNIT = ROOT / "profiles/rv64gc-lab-v0"
PARTS = {"C": ("Zca", "Zcd")}                             # Sail's Zca and Zcd are C on RV64 with D
MODES = {0: "U", 1: "S", 3: None}                         # M is no extension
TRANSLATION = {0: "Svbare", 8: "Sv39", 9: "Sv48", 10: "Sv57"}
NOT_OFFERED = {"Zicntr": "the pinned binary has no time without its CLINT, which this unit does not have; a case that needs "
                         "the counters carries an overlay (decision_reference-config-per-case.md)"}
MUTATIONS = ("svbare-off", "sv48-on", "zicntr-on", "mode-lost")


def legal(state: dict, csr: str, field: str) -> list[int]:
    row = next(c for c in state["csr"] if c["id"] == csr)
    return [int(v) for v in next(f for f in row["fields"] if f["id"] == field)["legalize"]["values"]]


def selected(state: dict) -> set[str]:
    names = {part for name in D.load_profile(UNIT / "profile.sexp")["profile"]["extensions"] for part in PARTS.get(name, (name,))}
    names |= {MODES[m] for m in legal(state, "mstatus", "MPP")} | {TRANSLATION[m] for m in legal(state, "satp", "MODE")}
    return names - {None}


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--mutation", choices=MUTATIONS)
    mutation = ap.parse_args().mutation
    listed = {name: e.get("supported") for name, e in D.load_override(
        UNIT / "reference/sail-rv64gc-lab-v0.override.sexp")["extensions"].items()}
    state = D.load_state(UNIT / "state.sexp")
    if mutation == "svbare-off":
        listed["Svbare"] = False
    elif mutation == "sv48-on":
        listed["Sv48"] = True
    elif mutation == "zicntr-on":
        listed["Zicntr"] = True
    on = {name for name, supported in listed.items() if supported is True}
    want = selected(state) - ({"S"} if mutation == "mode-lost" else set())
    found = [f"the unit selects {name}, and the override does not turn it on" for name in sorted(want - on - set(NOT_OFFERED))]
    found += [f"the override turns {name} on, and the unit does not select it" for name in sorted(on - want)]
    found += [f"{name} is named as not offered, and the override turns it on" for name in sorted(set(NOT_OFFERED) & on)]
    found += [f"{name} is named as not offered, and the unit does not select it" for name in sorted(set(NOT_OFFERED) - want)]
    for line in found:
        print(f"  {line}")
    print(f"REFERENCE-OVERRIDE: {len(on)} of {len(listed)} extensions on, {len(want)} selected, {len(NOT_OFFERED)} not "
          f"offered, {len(found)} differ")
    return bool(found)


if __name__ == "__main__":
    sys.exit(main())

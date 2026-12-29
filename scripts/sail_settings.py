#!/usr/bin/env python3
"""The Sail reference model's configuration for a unit, from the unit's own document (MCU-FE310.1).

A unit says in `profiles/<unit>/reference/sail-settings.sexp` where Sail must differ from its defaults and why
(schema/override.sexp). This reads the document, asks Sail for its defaults, refuses a setting that Sail does not
have, that does not change anything or that has another type, switches off every extension the unit does not name, and
writes what `sail_riscv_sim --config-override` takes to target/refs/sail-<unit>.json. Sail then validates the whole.

usage: sail_settings.py UNIT        write the file and print its path and Sail's name for the set of extensions
       sail_settings.py --self-test
exit:  0 written, 1 refused, 2 Sail is not here (scripts/fetch_references.sh)
"""
from __future__ import annotations

import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))
import check_sexp_schema as K                                # noqa: E402
import sexp as S                                             # noqa: E402

SAIL = ROOT / "target/refs/sail-riscv-Mac-arm64/bin/sail_riscv_sim"
SCHEMA = ROOT / "schema/override.sexp"


class Refused(Exception):
    """The document asks for something that Sail cannot be told, or that says nothing."""


def without_comments(text: str) -> str:
    """Sail prints its defaults as JSON with // comments; a string may hold two slashes as well."""
    return re.sub(r'("(?:[^"\\]|\\.)*")|//[^\n]*', lambda m: m[1] or "", text)


def read(path: Path) -> tuple[str, list[str], list[tuple[str, object, str]]]:
    """The unit, its extensions, and each (path, value, reason)."""
    if errors := K.validate_file(path, *K.load_schema(SCHEMA)):
        raise Refused("; ".join(errors))
    form = S.read_file(path)[0]
    values = {"int": lambda v: v[1], "str": lambda v: str(v[1]), "true": lambda _: True, "false": lambda _: False}
    rows = [(str(S.field(r, "path", str(path))), values[str(S.children(r, "to")[0][1][0])](S.children(r, "to")[0][1]),
             str(S.field(r, "why", str(path)))) for r in S.children(form, "set")]
    return str(S.field(form, "profile_id", str(path))), [str(e[1]) for e in S.children(form, "on")], rows


def override(defaults: dict, extensions: list[str], rows: list[tuple[str, object, str]]) -> dict:
    """What differs from `defaults`, in Sail's own shape."""
    out: dict = {}
    if len({p for p, _, _ in rows}) != len(rows) or len(set(extensions)) != len(extensions):
        raise Refused("a setting or an extension is there twice")
    for path, value, _ in rows:
        *parents, last = path.split("/")
        old, new = defaults, out
        for name in parents:
            if not isinstance(old.get(name), dict):
                raise Refused(f"{path}: Sail has no such setting")
            old, new = old[name], new.setdefault(name, {})
        # an optional value is {"Some": v} or {"None": null}: naming one replaces the other
        if last not in old and not (last == "Some" and set(old) == {"None"}):
            raise Refused(f"{path}: Sail has no such setting")
        if last in old and (type(old[last]) is not type(value)):
            raise Refused(f"{path}: Sail's value is {old[last]!r}, of another type than {value!r}")
        if old.get(last) == value:
            raise Refused(f"{path}: {value!r} is Sail's default, so the row says nothing")
        new[last] = value
    out["extensions"], unknown = switches(defaults["extensions"], set(extensions))
    if unknown:
        raise Refused(f"Sail has no extension {', '.join(sorted(unknown))}")
    return out


def switches(known: dict, wanted: set[str]) -> tuple[dict, set[str]]:
    """Each extension on or off, and the wanted names that nothing took. A group is a dictionary of extensions; the vector
    extension has levels, and here it is off, because no unit names it."""
    out, left = {}, set(wanted)
    for name, has in known.items():
        if not isinstance(has, dict):
            continue
        if "supported" in has:
            out[name] = {"supported": name in wanted}
            left.discard(name)
        elif "support_level" in has:
            out[name] = {"support_level": "Disabled"}
        else:
            out[name], left = switches(has, left) if any(isinstance(v, dict) for v in has.values()) else ({}, left)
            if not out[name]:
                raise Refused(f"extension {name}: neither a switch, nor a level, nor a group, so it cannot be put off")
    return out, left


def materialize(unit: str) -> tuple[Path, str]:
    """Write the unit's configuration; the path, and Sail's own string for its extensions."""
    named, extensions, rows = read(ROOT / "profiles" / unit / "reference/sail-settings.sexp")
    if named != unit:
        raise Refused(f"the document of {unit} says it is {named}'s")
    width = next((v for p, v, _ in rows if p == "base/xlen"), 64)
    sail = [str(SAIL), *(["--rv32"] if width == 32 else [])]
    text = subprocess.run([*sail, "--print-default-config"], capture_output=True, text=True, check=True).stdout
    defaults = json.loads(without_comments(text))
    defaults["base"]["xlen"] = 64                            # --rv32 already changed it, and the document has to say it
    out = ROOT / "target/refs" / f"sail-{unit}.json"
    out.write_text(json.dumps(override(defaults, extensions, rows), indent=1) + "\n", encoding="utf-8")
    check = subprocess.run([*sail, "--config-override", str(out), "--validate-config"], capture_output=True, text=True)
    if check.returncode:
        raise Refused(f"Sail refuses the configuration: {(check.stdout + check.stderr).strip()}")
    isa = subprocess.run([*sail, "--config-override", str(out), "--print-isa-string"], capture_output=True, text=True, check=True)
    return out, isa.stdout.strip()


def self_test() -> int:
    """The rules above on small documents, without Sail."""
    defaults = {"base": {"xlen": 64, "w": {"value": "1"}, "o": {"None": None}}, "extensions": {"A": {"supported": True}, "V": {"support_level": "Full"}, "G": {"Ga": {"supported": True}, "limit": 1}}}
    good = [("base/xlen", 32, "x"), ("base/o/Some", "Trap", "x")]
    passed = failed = 0

    def arm(label: str, ok: bool) -> None:
        nonlocal passed, failed
        passed, failed = passed + ok, failed + (not ok)
        print(f"  {'pass' if ok else 'FAIL'}  {label}")

    def refuses(needle: str, extensions: list[str], rows: list[tuple[str, object, str]], known: dict | None = None) -> bool:
        try:
            override(known or defaults, extensions, rows)
        except Refused as why:
            return needle in str(why)
        return False

    arm("two settings; every extension that is not named goes off, in a group or with levels too",
        override(defaults, ["A"], good) == {"base": {"xlen": 32, "o": {"Some": "Trap"}}, "extensions": {"A": {"supported": True}, "V": {"support_level": "Disabled"}, "G": {"Ga": {"supported": False}}}})
    arm("RED a setting that Sail does not have", refuses("no such setting", ["A"], [("base/ylen", 32, "x")]))
    arm("RED a path through a value", refuses("no such setting", ["A"], [("base/xlen/bits", 32, "x")]))
    arm("RED a value of another type", refuses("another type", ["A"], [("base/xlen", "32", "x")]))
    arm("RED a truth value for a number", refuses("another type", ["A"], [("base/xlen", True, "x")]))
    arm("RED a setting that is the default", refuses("says nothing", ["A"], [("base/xlen", 64, "x")]))
    arm("RED an extension that Sail does not have", refuses("no extension Q", ["A", "Q"], good))
    arm("RED the extension with levels by name, which only the levels could switch on", refuses("no extension V", ["A", "V"], good))
    arm("RED an extension that has no switch at all", refuses("cannot be put off", ["A"], good, {**defaults, "extensions": {"A": {"supported": True}, "N": {"limit": 1}}}))
    arm("RED a setting twice", refuses("twice", ["A"], good + good[:1]))
    arm("comments go, and slashes in a string stay", json.loads(without_comments('{"a": "x//y", // no\n "b": 1}')) == {"a": "x//y", "b": 1})
    print(f"sail_settings self-test: {passed} pass / {failed} fail")
    return 1 if failed else 0


def main(argv: list[str]) -> int:
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1 or argv[0].startswith("-"):
        print(__doc__, file=sys.stderr)
        return 2
    if not SAIL.is_file():
        print(f"sail_settings: {SAIL.relative_to(ROOT)} is missing: scripts/fetch_references.sh makes it", file=sys.stderr)
        return 2
    try:
        path, isa = materialize(argv[0])
    except (Refused, S.SexpError, OSError) as why:
        print(f"sail_settings: REFUSED: {why}", file=sys.stderr)
        return 1
    print(f"sail_settings: {path.relative_to(ROOT)}: {isa}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

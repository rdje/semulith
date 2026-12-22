#!/usr/bin/env python3
"""probe_act4_applicability.py — which arch-test files at the ACT4 pin apply to a unit, judged from each file's
test-config header against the unit's tracked facts (P4-SYSTEM.22 slice b).

Every generated file of the pinned suite opens with a test-config header, its per-test contract:

    ##### START_TEST_CONFIG #####
    # REQUIRED_EXTENSIONS: ['I', 'Sv39']
    # # # no param constraints        (or "# params:" and one "#   KEY: value" line per param)
    # MARCH: rv${XLEN}i_zicsr_zifencei
    ##### END_TEST_CONFIG #####

and, between its "Extra defines" comment and the framework include, the defines that select framework pieces
(`BOOT_TO_SMODE`, `TRAP_SIGUPD_COUNT`, `RVTEST_USES_TEST_CSR`). A file applies when every extension it requires
is one the unit has and every param holds the unit's value. The unit's facts are all tracked:

  profiles/<unit>/profile.sexp                          base, xlen, extensions, privilege_modes
  profiles/<unit>/state.sexp                            satp's MODE legal values (no satp: no translation)
  profiles/<unit>/reference/sail-<unit>.override.sexp   whether a misaligned load or store traps, in the
                                                        profile-matched reference configuration

NAMES maps each extension name the headers use to those facts, with its source. An unknown name, param or header
line refuses, so a header the probe cannot judge is never judged to apply.

For each file it also names the pieces the DUT side must supply: the mode the framework boots it in, the trap
handler when the test records trap signatures, the test CSR, and the feature macros the file's own body reads.

It reads every test file at the pin from the clone's objects, not from its sparse paths: read from the paths, it judged only the
suites someone had already chosen, and Zmmul was in no list until slice f4. `--inventory` writes what every header asks for
to materials/act4-suites.sexp, one row per suite and distinct header; `--check-inventory` compares it with the clone. The gate
report judges a unit against that record offline (P4-SYSTEM.22 slice g).

NOT A COMMIT GATE: it reads the untracked clone (scripts/fetch_act4.sh). --self-test runs offline, on synthetic headers,
the tracked unit facts and the tracked inventory.

usage: probe_act4_applicability.py [--profile UNIT] [--out DIR]   (defaults rv64gc-lab-v0, target/act4-applicability)
       probe_act4_applicability.py --inventory | --check-inventory
       probe_act4_applicability.py --self-test
"""

from __future__ import annotations

import ast
import os
import re
import subprocess
import sys
import tempfile
from collections import Counter
from dataclasses import dataclass
from pathlib import Path
from typing import Callable, Iterable, Iterator

sys.path.insert(0, str(Path(__file__).parent))
import dossier_sexp as D  # noqa: E402
import sexp as S  # noqa: E402

ROOT = Path(__file__).resolve().parents[1]  # the gate report imports this file, and its import starts no process
ACT4 = ROOT / "target/refs/riscv-arch-test"
ACT4_PIN = "e2216915d9a17acc142610831d88de8b65683866"
SUITE_ROOTS = ("tests/rv64i", "tests/priv")
INVENTORY = "materials/act4-suites.sexp"

START = "##### START_TEST_CONFIG #####"
END = "##### END_TEST_CONFIG #####"
NO_PARAMS = "# # # no param constraints"
EXTRA = "// Extra defines"
INCLUDE = '#include "riscv_arch_test.h"'

# satp.MODE encodings at SXLEN=64 (RVP-SUPERVISOR §11.1.1.11): the translation scheme each one selects.
SATP_MODES_64 = {0: "Bare", 8: "Sv39", 9: "Sv48", 10: "Sv57"}


class Refusal(Exception):
    """An input the probe cannot judge: never an `applies`."""


@dataclass(frozen=True)
class Facts:
    unit: str
    base: str
    xlen: int
    extensions: frozenset[str]
    modes: frozenset[str]
    satp_modes: frozenset[int]
    misaligned_ldst_traps: bool
    pmp_entries: int = 0


@dataclass(frozen=True)
class Header:
    required: tuple[str, ...]
    params: tuple[tuple[str, object], ...]
    march: str
    defines: tuple[tuple[str, str], ...]
    body_macros: tuple[str, ...]


@dataclass(frozen=True)
class Verdict:
    file: str
    suite: str
    applies: bool
    reasons: tuple[str, ...]
    required: tuple[str, ...]
    pieces: tuple[str, ...]


def _schemes(f: Facts) -> str:
    named = [SATP_MODES_64.get(m, f"MODE {m}") for m in sorted(f.satp_modes)]
    return "{" + ", ".join(named) + "}" if named else "none: the unit has no satp"


def _has_extension(name: str) -> Callable[[Facts], tuple[bool, str]]:
    return lambda f: (name in f.extensions, f"{name} is not among the unit's extensions (profile.sexp)")


def _satp_scheme(name: str, mode: int) -> Callable[[Facts], tuple[bool, str]]:
    return lambda f: (f.xlen == 64 and mode in f.satp_modes,
                      f"{name} is satp.MODE {mode}, and the unit's MODE set is {_schemes(f)} (state.sexp)")


# Each header name, judged against the unit's facts; the second element says why a name is absent.
NAMES: dict[str, Callable[[Facts], tuple[bool, str]]] = {
    "I": lambda f: (f.base == f"RV{f.xlen}I", f"the base is {f.base} (profile.sexp)"),
    "M": _has_extension("M"),
    "F": _has_extension("F"),
    "D": _has_extension("D"),
    "Zicsr": _has_extension("Zicsr"),
    "Zicntr": _has_extension("Zicntr"),
    "Zifencei": _has_extension("Zifencei"),
    "Sstc": _has_extension("Sstc"),
    "Svade": _has_extension("Svade"),
    # "M implies Zmmul" (RVI-M 11.1.3).
    "Zmmul": lambda f: ("M" in f.extensions, "Zmmul is the multiplication subset of M, which the unit lacks (RVI-M)"),
    # A is Zaamo plus Zalrsc (RVI-A).
    "Zaamo": lambda f: ("A" in f.extensions, "Zaamo is part of A, which the unit lacks (RVI-A)"),
    "Zalrsc": lambda f: ("A" in f.extensions, "Zalrsc is part of A, which the unit lacks (RVI-A)"),
    # C is Zca, plus Zcd when D is present; Zcf exists only at RV32 (D-EXT-CLOSURE, RVI-ZC 28.1.2).
    "Zca": lambda f: ("C" in f.extensions, "Zca is part of C, which the unit lacks (D-EXT-CLOSURE)"),
    "Zcd": lambda f: ("C" in f.extensions and "D" in f.extensions,
                      "Zcd is C with D, and the unit lacks one of them (D-EXT-CLOSURE)"),
    # The privileged ISA names its modes' architecture Sm (machine) and S (supervisor).
    "Sm": lambda f: ("M" in f.modes, "the unit has no M-mode (profile.sexp privilege_modes)"),
    "S": lambda f: ("S" in f.modes, "the unit has no S-mode (profile.sexp privilege_modes)"),
    "U": lambda f: ("U" in f.modes, "the unit has no U-mode (profile.sexp privilege_modes)"),
    "Svbare": lambda f: ("S" in f.modes and 0 in f.satp_modes,
                         f"Svbare is satp.MODE 0, and the unit's MODE set is {_schemes(f)} (state.sexp)"),
    "Sv32": lambda f: (f.xlen == 32, f"Sv32 is defined only for SXLEN=32, and the unit's XLEN is {f.xlen}"),
    "Sv39": _satp_scheme("Sv39", 8),
    "Sv48": _satp_scheme("Sv48", 9),
    "Sv57": _satp_scheme("Sv57", 10),
    "Zcf": lambda f: (f.xlen == 32 and {"C", "F"} <= f.extensions,
                      f"Zcf exists only at RV32, and the unit's XLEN is {f.xlen} (RVI-ZC 28.1.2)"),
    # Names nothing in REVIEWED implies: a unit has one only by composing it.
    **{name: _has_extension(name) for name in (
        "Svadu Svinval Svnapot Svpbmt Zabha Zacas Zba Zbb Zbc Zbkb Zbkc Zbkx Zbs Zcb Zcmop Zfa Zfbfmin Zfh Zfhmin Zicbom "
        "Zicbop Zicboz Zicond Zihintntl Zihintpause Zihpm Zimop Zknd Zkne Zknh Zksed Zksh Zvfh").split()},
}
# The extensions whose implied names the rules above account for (M gives Zmmul, A gives Zaamo and Zalrsc, C gives Zca and Zcd).
# A unit composing any other refuses, so an umbrella such as B or Zk can never leave out a suite it implies.
REVIEWED = frozenset("M A F D C Zicsr Zifencei Zicntr Sstc Svade".split())
NORUN = "NORUN"  # the suite's own marker: generated, and not to be run

# Each param, judged against the unit's facts: its expected value type, the test, and why it fails.
def _pmp_mode(f: Facts, value: object) -> tuple[bool, str]:
    if f.pmp_entries:
        raise Refusal(f"{f.unit} has PMP entries, and no rule says which PMP address modes it supports")
    return value is False, "the unit has no PMP entry (state.sexp)"


PARAMS: dict[str, tuple[type, Callable[[Facts, object], tuple[bool, str]]]] = {
    "NUM_PMP_ENTRIES": (str, lambda f, v: (f.pmp_entries > int(str(v)[1:]), f"wants PMP entries {v}, and the unit has {f.pmp_entries}")),
    "PMP_TOR_SUPPORTED": (bool, _pmp_mode),
    "PMP_NAPOT_SUPPORTED": (bool, _pmp_mode),
    "PMP_NA4_SUPPORTED": (bool, _pmp_mode),
    "MXLEN": (int, lambda f, v: (v == f.xlen, f"MXLEN {v}, and the unit's XLEN is {f.xlen} (profile.sexp)")),
    "MISALIGNED_LDST": (bool, lambda f, v: (
        v == (not f.misaligned_ldst_traps),
        f"MISALIGNED_LDST {str(v).lower()}, and the unit "
        f"{'traps' if f.misaligned_ldst_traps else 'performs'} a misaligned load or store (reference override)")),
}


def _value(text: str, where: str) -> object:
    if re.fullmatch(r"[0-9]+", text):
        return int(text)
    if text in ("true", "false"):
        return text == "true"
    if m := re.fullmatch(r"'(>[0-9]+)'", text):
        return m.group(1)
    raise Refusal(f"{where}: a param value the probe cannot read: {text!r}")


def parse_header(text: str, where: str) -> Header:
    lines = text.splitlines()
    starts = [i for i, line in enumerate(lines) if line.strip() == START]
    ends = [i for i, line in enumerate(lines) if line.strip() == END]
    if len(starts) != 1 or len(ends) != 1 or ends[0] < starts[0]:
        raise Refusal(f"{where}: not exactly one test-config header ({len(starts)} start, {len(ends)} end markers)")
    required: tuple[str, ...] | None = None
    params: dict[str, object] = {}
    march = None
    said_params = said_none = False
    for line in lines[starts[0] + 1:ends[0]]:
        if m := re.fullmatch(r"# REQUIRED_EXTENSIONS: (.*)", line):
            try:
                names = ast.literal_eval(m.group(1))
            except (ValueError, SyntaxError) as error:
                raise Refusal(f"{where}: REQUIRED_EXTENSIONS is not a list literal") from error
            if (not isinstance(names, list) or not names or not all(isinstance(n, str) for n in names)
                    or len(set(names)) != len(names) or required is not None):
                raise Refusal(f"{where}: REQUIRED_EXTENSIONS must appear once, as a list of distinct names")
            required = tuple(names)
        elif line == "# params:":
            said_params = True
        elif line == NO_PARAMS:
            said_none = True
        elif said_params and (m := re.fullmatch(r"#   ([A-Z][A-Z0-9_]*): (\S+)", line)):
            if m.group(1) in params:
                raise Refusal(f"{where}: param {m.group(1)} given twice")
            params[m.group(1)] = _value(m.group(2), where)
        elif m := re.fullmatch(r"# MARCH: (\S+)", line):
            if march is not None:
                raise Refusal(f"{where}: MARCH given twice")
            march = m.group(1)
        else:
            raise Refusal(f"{where}: an unreadable test-config line: {line!r}")
    if required is None or march is None:
        raise Refusal(f"{where}: the header names no REQUIRED_EXTENSIONS or no MARCH")
    if said_params == said_none or (said_params and not params):
        raise Refusal(f"{where}: the header must say either '# params:' with params, or that there are none")

    after = lines[ends[0] + 1:]
    extra = [i for i, line in enumerate(after) if line.startswith(EXTRA)]
    include = [i for i, line in enumerate(after) if line.strip() == INCLUDE]
    if len(extra) != 1 or not include or include[0] < extra[0]:
        raise Refusal(f"{where}: no '{EXTRA}' comment before the framework include")
    defines = []
    for line in after[extra[0] + 1:include[0]]:
        if not line.strip() or line.startswith("// "):
            continue
        m = re.fullmatch(r"#define ([A-Za-z_][A-Za-z0-9_]*)(?: +(\S+))?", line.strip())
        if not m:
            raise Refusal(f"{where}: a line among the extra defines that is not a define: {line!r}")
        defines.append((m.group(1), m.group(2) or ""))
    body = "\n".join(after[include[0] + 1:])
    macros = tuple(sorted(set(re.findall(r"\b([A-Z][A-Z0-9_]*_SUPPORTED)\b", body))))
    return Header(required, tuple(sorted(params.items())), march, tuple(defines), macros)


def judge(header: Header, facts: Facts, where: str) -> tuple[bool, tuple[str, ...]]:
    if unreviewed := sorted(facts.extensions - REVIEWED):
        raise Refusal(f"{facts.unit} composes {unreviewed[0]}, and no rule says which names it implies")
    reasons = []
    for name in header.required:
        if name == NORUN:
            reasons.append("the suite marks it NORUN")
            continue
        if name not in NAMES:
            raise Refusal(f"{where}: an extension name the probe cannot judge: {name!r}")
        present, why = NAMES[name](facts)
        if not present:
            reasons.append(f"requires {name}: {why}")
    for key, value in header.params:
        if key not in PARAMS:
            raise Refusal(f"{where}: a param the probe cannot judge: {key!r}")
        kind, test = PARAMS[key]
        if type(value) is not kind:
            raise Refusal(f"{where}: param {key} wants a {kind.__name__}, got {value!r}")
        holds, why = test(facts, value)
        if not holds:
            reasons.append(why)
    return not reasons, tuple(reasons)


def pieces(header: Header) -> tuple[str, ...]:
    out = []
    defined = dict(header.defines)
    if "BOOT_TO_MMODE" in defined:
        out.append("boots M")
    elif "BOOT_TO_SMODE" in defined:
        out.append("boots S")
    else:
        out.append("boots the lowest declared mode")
    if "TRAP_SIGUPD_COUNT" in defined:
        out.append(f"trap handler, {defined['TRAP_SIGUPD_COUNT']} trap signature slots")
    if "RVTEST_USES_TEST_CSR" in defined:
        out.append("test CSR")
    known = {"BOOT_TO_MMODE", "BOOT_TO_SMODE", "TRAP_SIGUPD_COUNT", "RVTEST_USES_TEST_CSR"}
    out += [f"defines {name}" for name, _ in header.defines if name not in known]
    out += [f"reads {macro}" for macro in header.body_macros]
    return tuple(out)


def unit_facts(root: Path, unit: str) -> Facts:
    profile = D.load(root / f"profiles/{unit}/profile.sexp")["profile"]
    state = D.load(root / f"profiles/{unit}/state.sexp")
    satp_modes: frozenset[int] = frozenset()
    satp = [c for c in state.get("csr", []) if c.get("id") == "satp"]
    if satp:
        mode = [f for f in satp[0].get("fields", []) if f.get("id") == "MODE"]
        legal = mode[0].get("legalize", {}) if len(mode) == 1 else {}
        if legal.get("kind") != "one-of" or not all(isinstance(v, int) for v in legal.get("values", [None])):
            raise Refusal(f"{unit}: satp.MODE does not legalize to a one-of set (state.sexp)")
        satp_modes = frozenset(legal["values"])
    override = D.load(root / f"profiles/{unit}/reference/sail-{unit}.override.sexp")
    try:
        load_store = override["memory"]["misaligned"]["exceptions"]["load_store"]
    except (KeyError, TypeError) as error:
        raise Refusal(f"{unit}: the reference override states no misaligned load/store behaviour") from error
    if load_store == {"Some": "AlignmentException"}:
        traps = True
    elif load_store == {"None": None}:
        traps = False
    else:
        raise Refusal(f"{unit}: a misaligned load/store setting the probe cannot read: {load_store!r}")
    xlen = profile.get("xlen")
    if not isinstance(xlen, int) or not isinstance(profile.get("base"), str):
        raise Refusal(f"{unit}: profile.sexp states no integer xlen or no base")
    return Facts(unit, profile["base"], xlen, frozenset(profile.get("extensions", [])),
                 frozenset(profile.get("privilege_modes", [])), satp_modes, traps,
                 sum(1 for c in state.get("csr", []) if re.fullmatch(r"pmpaddr[0-9]+", str(c.get("id")))))


def pinned_tests(clone: Path) -> Iterator[tuple[str, str]]:
    """(path, text) of every test file at the pin, in path order, from the clone's objects and one at a time (315 MB in
    all). Nothing is fetched: an object the clone does not hold refuses."""
    env = {**os.environ, "GIT_NO_LAZY_FETCH": "1"}
    git = ["git", "--no-optional-locks", "-C", str(clone)]
    listed = subprocess.run([*git, "ls-tree", "-r", ACT4_PIN, "--", *SUITE_ROOTS], capture_output=True, text=True, check=False, env=env)
    rows = [line.split(None, 3) for line in listed.stdout.splitlines()]
    tests = sorted((path, blob) for _, _, blob, path in rows if path.endswith(".S"))
    if listed.returncode or not tests:
        raise Refusal(f"no test file at the pin in {clone}: run scripts/fetch_act4.sh")
    with subprocess.Popen([*git, "cat-file", "--batch"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=env) as reader:
        assert reader.stdin and reader.stdout
        for path, blob in tests:
            reader.stdin.write(blob.encode() + b"\n")
            reader.stdin.flush()
            head = reader.stdout.readline().split()
            if len(head) != 3 or head[1] != b"blob":
                reader.kill()
                raise Refusal(f"the clone does not hold {path}: run scripts/fetch_act4.sh")
            yield path, reader.stdout.read(int(head[2]) + 1)[:-1].decode()


def survey(clone: Path, facts: Facts) -> list[Verdict]:
    head = subprocess.run(["git", "-C", str(clone), "rev-parse", "HEAD"],
                          capture_output=True, text=True, check=False).stdout.strip()
    if head != ACT4_PIN:
        raise Refusal(f"the ACT4 clone is at {head or '?'}, not the pinned {ACT4_PIN}: run scripts/fetch_act4.sh")
    verdicts = []
    for where, text in pinned_tests(clone):
        header = parse_header(text, where)
        applies, reasons = judge(header, facts, where)
        verdicts.append(Verdict(where, where.split("/")[2], applies, reasons, header.required, pieces(header)))
    return verdicts


def _param_text(value: object) -> str:
    return str(value).lower() if isinstance(value, bool) else f"'{value}'" if isinstance(value, str) else str(value)


def inventory_text(tests: Iterable[tuple[str, str]]) -> str:
    """materials/act4-suites.sexp for these test files: per suite, each distinct header and how many files carry it."""
    suites: dict[str, Counter[tuple[str, str]]] = {}
    for where, text in tests:
        header = parse_header(text, where)
        key = (" ".join(header.required), " ".join(f"{k}={_param_text(v)}" for k, v in header.params))
        suites.setdefault("/".join(where.split("/")[:3]), Counter())[key] += 1
    out = [";; act4-suites.sexp — every RV64 test suite at the ACT4 pin, and what each file's own header requires of a unit.",
           ";; Measured from the pinned clone by `probe_act4_applicability.py --inventory`; `--check-inventory` compares.",
           ";; `scripts/gate_report.py` holds each unit's external campaign to it (P4-SYSTEM.22 slice g).", "",
           "(act4-suites", f'  (pin "{ACT4_PIN}")', f"  (files {sum(sum(c.values()) for c in suites.values())})"]
    for path, headers in sorted(suites.items()):
        out.append(f'  (suite (path "{path}") (files {sum(headers.values())})')
        out += [f'    (header (extensions "{names}"){f""" (params "{params}")""" if params else ""} (files {n}))'
                for (names, params), n in sorted(headers.items())]
        out[-1] += ")"
    return "\n".join(out) + ")\n"


def load_inventory(path: Path) -> tuple[str, dict[str, list[tuple[Header, int]]]]:
    """(the pin, suite path → its distinct headers and their file counts), refusing a count that does not add up."""
    forms = [f for f in S.read_file(path) if isinstance(f, list) and f and str(f[0]) == "act4-suites"]
    if len(forms) != 1:
        raise Refusal(f"{path.name}: not exactly one act4-suites form")

    def field(form: list, name: str) -> str | None:
        found = S.children(form, name)
        return str(found[0][1]) if len(found) == 1 else None

    suites: dict[str, list[tuple[Header, int]]] = {}
    for suite in S.children(forms[0], "suite"):
        where = field(suite, "path") or "?"
        headers = []
        for row in S.children(suite, "header"):
            pairs = [p.partition("=") for p in (field(row, "params") or "").split()]
            headers.append((Header(tuple((field(row, "extensions") or "").split()),
                                   tuple((k, _value(v, where)) for k, _, v in pairs), "", (), ()), int(field(row, "files") or 0)))
        if where in suites or not headers or sum(n for _, n in headers) != int(field(suite, "files") or -1):
            raise Refusal(f"{path.name}: {where} is listed twice, or its headers do not add up to its files")
        suites[where] = headers
    if not suites or sum(n for h in suites.values() for _, n in h) != int(field(forms[0], "files") or -1):
        raise Refusal(f"{path.name}: the suites do not add up to the files stated")
    return field(forms[0], "pin") or "", suites


def applicable_counts(suites: dict[str, list[tuple[Header, int]]], facts: Facts) -> dict[str, int]:
    """Each suite at the pin → how many of its files apply to the unit, judged from their headers."""
    return {path: sum(n for header, n in headers if judge(header, facts, path)[0]) for path, headers in suites.items()}


def summary(verdicts: list[Verdict], facts: Facts) -> list[str]:
    lines = [f"# ACT4 applicability for {facts.unit} at {ACT4_PIN[:12]}: base {facts.base}, extensions "
             f"{' '.join(sorted(facts.extensions)) or '(none)'}, modes {' '.join(sorted(facts.modes))}, "
             f"satp {_schemes(facts)}, misaligned load/store "
             f"{'traps' if facts.misaligned_ldst_traps else 'performed'}",
             "suite\tfiles\tapplies\texcluded\twhy excluded (first reason, counted)"]
    by_suite: dict[str, list[Verdict]] = {}
    for v in verdicts:
        by_suite.setdefault(f"{v.file.split('/')[1]}/{v.suite}", []).append(v)
    for suite, rows in by_suite.items():
        why = Counter(v.reasons[0].split(":")[0] for v in rows if not v.applies)
        lines.append(f"{suite}\t{len(rows)}\t{sum(v.applies for v in rows)}\t{sum(not v.applies for v in rows)}\t"
                     + "; ".join(f"{k} ({n})" for k, n in sorted(why.items())))
    applying = [v for v in verdicts if v.applies]
    lines.append(f"total\t{len(verdicts)}\t{len(applying)}\t{len(verdicts) - len(applying)}")
    tally = Counter(p.split(",")[0] for v in applying for p in v.pieces)
    lines.append("pieces the applicable files need: " + "; ".join(f"{k} ({n})" for k, n in sorted(tally.items())))
    return lines


def write(out: Path, verdicts: list[Verdict], facts: Facts) -> list[str]:
    out.mkdir(parents=True, exist_ok=True)
    rows = ["file\tsuite\tverdict\treasons\trequired\tpieces"]
    rows += [f"{v.file}\t{v.suite}\t{'applies' if v.applies else 'excluded'}\t{' | '.join(v.reasons)}\t"
             f"{' '.join(v.required)}\t{' | '.join(v.pieces)}" for v in verdicts]
    (out / f"{facts.unit}.tsv").write_text("\n".join(rows) + "\n")
    lines = summary(verdicts, facts)
    (out / f"{facts.unit}-summary.txt").write_text("\n".join(lines) + "\n")
    return lines


def self_test() -> int:
    npass = nfail = 0

    def arm(name: str, ok: bool, detail: str) -> None:
        nonlocal npass, nfail
        if ok:
            npass += 1
        else:
            nfail += 1
            print(f"probe_act4_applicability self-test MISS: {name} ({detail})", file=sys.stderr)

    def header(required: str, params: str = "# params:\n#   MXLEN: 64", defines: str = "",
               body: str = "") -> str:
        return (f"//\n{START}\n# REQUIRED_EXTENSIONS: {required}\n{params}\n# MARCH: rv64i\n{END}\n\n"
                f"#define SIGUPD_COUNT 4\n\n{EXTRA} (if needed)\n{defines}\n\n{INCLUDE}\n{body}\n")

    def verdict(text: str, facts: Facts) -> tuple[bool, tuple[str, ...], tuple[str, ...]]:
        h = parse_header(text, "synthetic")
        applies, reasons = judge(h, facts, "synthetic")
        return applies, reasons, pieces(h)

    def refused(text: str, facts: Facts) -> str:
        try:
            verdict(text, facts)
        except Refusal as error:
            return str(error)
        return ""

    gc = Facts("gc", "RV64I", 64, frozenset("M A F D C Zicntr Zicsr Zifencei Sstc Svade".split()),
               frozenset("M S U".split()), frozenset({0, 8}), True)
    scalar = Facts("scalar", "RV64I", 64, frozenset(), frozenset({"M"}), frozenset(), True)
    no_d = Facts("no-d", "RV64I", 64, gc.extensions - {"D"}, gc.modes, gc.satp_modes, True)

    a, r, _ = verdict(header("['I']"), gc)
    b, _, _ = verdict(header("['I']"), scalar)
    arm("GREEN an I file applies to both units", a and b, f"{r}")
    a, r, _ = verdict(header("['I', 'Zaamo']"), gc)
    arm("GREEN Zaamo applies through A", a, f"{r}")
    a, _, _ = verdict(header("['I', 'Zmmul']"), gc)
    b, r, _ = verdict(header("['I', 'Zmmul']"), scalar)
    arm("GREEN Zmmul applies through M; RED without M", a and not b and "requires Zmmul" in " ".join(r), f"{r}")
    a, _, _ = verdict(header("['I', 'Zcd', 'D', 'F']"), gc)
    b, r, _ = verdict(header("['I', 'Zcd', 'D', 'F']"), no_d)
    arm("GREEN Zcd applies with C and D; RED without D", a and not b and any("requires Zcd" in x for x in r), f"{r}")
    a, r, p = verdict(header("['I', 'Sv39']", NO_PARAMS, "#define BOOT_TO_SMODE\n#define TRAP_SIGUPD_COUNT 65",
                             "#ifdef S1P12P0_OR_LATER_SUPPORTED\n#endif"), gc)
    arm("GREEN an Sv39 file applies, boots S, needs the trap handler, reads its macro",
        a and "boots S" in p and "trap handler, 65 trap signature slots" in p
        and "reads S1P12P0_OR_LATER_SUPPORTED" in p, f"{r} {p}")
    a, r, p = verdict(header("['I', 'Sm', 'S', 'Svbare']", NO_PARAMS, "#define BOOT_TO_MMODE"), gc)
    arm("GREEN Svbare applies with Bare in satp's MODE set, booting M", a and "boots M" in p, f"{r} {p}")
    a, r, _ = verdict(header("['I', 'Sv48']", NO_PARAMS), gc)
    arm("RED   Sv48 is excluded, naming satp's MODE set", not a and "{Bare, Sv39}" in " ".join(r), f"{r}")
    a, r, _ = verdict(header("['I', 'Sv32']", NO_PARAMS), gc)
    arm("RED   Sv32 is excluded at XLEN 64", not a and "only for SXLEN=32" in " ".join(r), f"{r}")
    a, r, _ = verdict(header("['I', 'Sm', 'Sv39', 'NORUN']", NO_PARAMS), gc)
    arm("RED   a NORUN file is excluded", not a and r == ("the suite marks it NORUN",), f"{r}")
    a, r, _ = verdict(header("['I']", "# params:\n#   MXLEN: 64\n#   MISALIGNED_LDST: true"), gc)
    arm("RED   MISALIGNED_LDST true is excluded when the unit traps", not a and "traps" in " ".join(r), f"{r}")
    a, r, _ = verdict(header("['I']", "# params:\n#   MXLEN: 32"), gc)
    arm("RED   MXLEN 32 is excluded", not a and "MXLEN 32" in " ".join(r), f"{r}")
    a, r, _ = verdict(header("['I', 'Sm']", "# params:\n#   NUM_PMP_ENTRIES: '>0'\n#   PMP_TOR_SUPPORTED: true"), gc)
    arm("RED   a PMP file is excluded from a unit with no entry", not a and "the unit has 0" in " ".join(r), f"{r}")
    pmp = Facts("pmp", "RV64I", 64, gc.extensions, gc.modes, gc.satp_modes, True, 16)
    a, r, _ = verdict(header("['I', 'Sm']", "# params:\n#   NUM_PMP_ENTRIES: '>0'"), pmp)
    why = refused(header("['I', 'Sm']", "# params:\n#   PMP_TOR_SUPPORTED: true"), pmp)
    arm("GREEN a PMP file applies to a unit with entries; RED a PMP mode nobody ruled on refuses", a and "no rule says which PMP" in why, why)
    umbrella = Facts("b", "RV64I", 64, gc.extensions | {"B"}, gc.modes, gc.satp_modes, True)
    why = refused(header("['I', 'Zba']"), umbrella)
    arm("RED   an extension whose implied names nobody reviewed refuses", "composes B, and no rule says" in why, why)
    a, r, _ = verdict(header("['I', 'Sv39']", NO_PARAMS), scalar)
    b, r2, _ = verdict(header("['I', 'Zicsr']"), scalar)
    arm("RED   the scalar unit has no satp and no Zicsr", not a and not b and "no satp" in " ".join(r)
        and "Zicsr" in " ".join(r2), f"{r} {r2}")
    arm("RED   an unknown extension name refuses", "cannot judge: 'Zfoo'" in refused(header("['I', 'Zfoo']"), gc),
        refused(header("['I', 'Zfoo']"), gc))
    why = refused(header("['I']", "# params:\n#   NEWPARAM: 1"), gc)
    arm("RED   an unknown param refuses", "cannot judge: 'NEWPARAM'" in why, why)
    why = refused(header("['I']").replace(START, "#"), gc)
    arm("RED   a file without a header refuses", "not exactly one test-config header" in why, why)
    why = refused(START + "\n" + header("['I']"), gc)
    arm("RED   two start markers refuse", "not exactly one test-config header" in why, why)
    why = refused(header("['I']").replace("# MARCH: rv64i", "# MARCH: rv64i\n# SOMETHING: new"), gc)
    arm("RED   an unreadable header line refuses", "unreadable test-config line" in why, why)
    why = refused(header("['I']", defines="RVTEST_SOMETHING"), gc)
    arm("RED   a non-define among the extra defines refuses", "not a define" in why, why)
    why = refused(header("'I'"), gc)
    arm("RED   REQUIRED_EXTENSIONS that is not a list refuses", "list of distinct names" in why, why)
    why = refused(header("['I']", "# params:\n#   MXLEN: true"), gc)
    arm("RED   a param of the wrong type refuses", "wants a int" in why, why)
    why = refused(header("['I']", "# params:"), gc)
    arm("RED   '# params:' with no param refuses", "either '# params:' with params" in why, why)
    two = [("tests/rv64i/I/I-add-00.S", header("['I']")), ("tests/rv64i/Zmmul/Zmmul-mul-00.S", header("['I', 'Zmmul']")),
           ("tests/rv64i/Zmmul/Zmmul-mulw-00.S", header("['I', 'Zmmul']")),
           ("tests/priv/PMPSm/PMPSm_x-00.S", header("['I', 'Sm']", "# params:\n#   NUM_PMP_ENTRIES: '>0'"))]
    with tempfile.TemporaryDirectory(dir=ROOT / "target/tmp") as scratch:
        listed = Path(scratch) / "act4-suites.sexp"
        listed.write_text(inventory_text(two))
        pin, suites = load_inventory(listed)
        arm("GREEN an inventory reads back as the headers it was written from", pin == ACT4_PIN and applicable_counts(suites, gc)
            == {"tests/priv/PMPSm": 0, "tests/rv64i/I": 1, "tests/rv64i/Zmmul": 2}, f"{suites}")
        arm("RED   the scalar unit has no Zmmul", applicable_counts(suites, scalar)["tests/rv64i/Zmmul"] == 0, "")
        listed.write_text(inventory_text(two).replace('Zmmul") (files 2)', 'Zmmul") (files 3)', 1))
        try:
            why = str(load_inventory(listed))
        except Refusal as error:
            why = str(error)
        arm("RED   an inventory whose counts do not add up refuses", "Zmmul is listed twice, or its headers do not add up" in why, why)
    try:
        pin, suites = load_inventory(ROOT / INVENTORY)
        judged = [applicable_counts(suites, unit_facts(ROOT, u)) for u in ("rv64gc-lab-v0", "rv64i-lab-v0")]
        arm("GREEN the tracked inventory is the pin's, and both units are judged on every suite",
            pin == ACT4_PIN and all(set(j) == set(suites) and any(j.values()) for j in judged), f"{judged}")
        real = unit_facts(ROOT, "rv64gc-lab-v0")
        arm("GREEN rv64gc's tracked facts: satp {0, 8}, M S U, misaligned traps",
            real.satp_modes == {0, 8} and real.modes == {"M", "S", "U"} and real.misaligned_ldst_traps, f"{real}")
        real = unit_facts(ROOT, "rv64i-lab-v0")
        arm("GREEN rv64i's tracked facts: no satp, M only, no extension",
            not real.satp_modes and real.modes == {"M"} and not real.extensions, f"{real}")
    except Refusal as error:
        arm("GREEN the tracked unit facts load", False, str(error))
    print(f"probe_act4_applicability --self-test: {npass} pass / {nfail} fail")
    return 0 if nfail == 0 else 1


def main(argv: list[str]) -> int:
    args = argv[1:]
    if args == ["--self-test"]:
        return self_test()
    if args in (["--inventory"], ["--check-inventory"]):
        try:
            text = inventory_text(pinned_tests(ACT4))
        except Refusal as error:
            print(f"probe_act4_applicability: REFUSED — {error}", file=sys.stderr)
            return 2
        path = ROOT / INVENTORY
        if args == ["--inventory"]:
            path.write_text(text)
        elif not path.is_file() or path.read_text() != text:
            print(f"probe_act4_applicability: {INVENTORY} is not what the pinned clone holds: run --inventory", file=sys.stderr)
            return 1
        _, suites = load_inventory(path)
        print(f"probe_act4_applicability: {INVENTORY} lists {len(suites)} suites, "
              f"{sum(n for h in suites.values() for _, n in h)} files, {sum(map(len, suites.values()))} distinct headers")
        return 0
    unit, out = "rv64gc-lab-v0", ROOT / "target/act4-applicability"
    while args:
        flag = args.pop(0)
        if flag == "--profile" and args:
            unit = args.pop(0)
        elif flag == "--out" and args:
            out = ROOT / args.pop(0)
        else:
            print(__doc__.split("usage: ")[1].strip(), file=sys.stderr)
            return 2
    try:
        facts = unit_facts(ROOT, unit)
        verdicts = survey(ACT4, facts)
    except (Refusal, FileNotFoundError, KeyError) as error:
        print(f"probe_act4_applicability: REFUSED — {error}", file=sys.stderr)
        return 2
    print("\n".join(write(out, verdicts, facts)))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))

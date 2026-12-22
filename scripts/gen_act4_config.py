#!/usr/bin/env python3
"""gen_act4_config.py — write a unit's rvtest_config.h, the arch-test framework's description of the device under test,
from the unit's tracked facts (P4-SYSTEM.22 slice f3).

The pinned framework (tests/env at the ACT4 pin) compiles its boot, its trap handlers and its CSR paths from the macros
this header defines, and an undefined macro compiles a feature out. Upstream derives the header from a UDB description of
the device; here each macro has one rule below, which reads a tracked fact and says which:

  profiles/<unit>/profile.sexp    xlen, base, extensions, privilege_modes
  profiles/<unit>/state.sexp      the implemented CSRs, xtvec's MODE set and BASE field, satp's MODE set
  profiles/<unit>/sources.sexp    the version of the pinned Machine and Supervisor chapters

A macro with no fact behind it is never written. `census` reads the pinned headers and the test files a campaign runs, and
refuses a configuration macro that has no rule, so a feature the framework starts to ask about cannot pass as absent.

The header is generated and not tracked: `make sources` writes profiles/<unit>/act4/rvtest_config.h, and
scripts/run_act4_campaign.py refuses one that is not current. A wrong value is not something the campaign can catch, since
all three models then run the same weaker program (measured: without S_SUPPORTED the S-mode Svbare test still passes three
ways), so the self-test pins both units' headers and what each fact moves, and the campaign's gate row covers the header.

usage: gen_act4_config.py --profile UNIT --out FILE   write the unit's header to FILE
       gen_act4_config.py --profile UNIT --list       print each macro, its value or `undefined`, and the fact behind it
       gen_act4_config.py --self-test                 the RED/GREEN controls, offline
"""

from __future__ import annotations

import re
import sys
import tempfile
from collections.abc import Callable, Iterable
from dataclasses import dataclass, replace
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import dossier_sexp as D  # noqa: E402
import probe_act4_applicability as Applicability  # noqa: E402

ROOT = Applicability.ROOT
NAME = "rvtest_config.h"


class Refusal(Exception):
    """A fact the generator cannot read, or a macro it has no rule for: never a guessed header."""


@dataclass(frozen=True)
class Tvec:
    """An xtvec register: the MODE values it holds, and the alignment in bytes its BASE field imposes."""
    modes: frozenset[int]
    base_alignment: int


@dataclass(frozen=True)
class Facts:
    unit: Applicability.Facts
    csrs: frozenset[str]
    tvec: dict[str, Tvec]
    chapters: dict[str, str]  # a pinned chapter's id -> the version it states


@dataclass(frozen=True)
class Macro:
    name: str
    value: int | None  # None: the macro stays undefined
    fact: str


# The CSRs the framework's machine-mode boot and trap handler use without asking whether each exists (rvtest_setup.h,
# rvtest_trap_handler.h under STANDARD_SM_SUPPORTED). A unit without them has no standard machine mode to set up.
STANDARD_SM_CSRS = ("mstatus", "mtvec", "mie", "mip", "mscratch", "mepc", "mcause", "mtval")

Answer = tuple[int | None, str]
Rule = Callable[[Facts], Answer]


def _when(test: Callable[[Facts], bool], fact: Callable[[Facts], str], value: int = 1) -> Rule:
    return lambda f: (value if test(f) else None, fact(f))


def _extension(name: str) -> Rule:
    return _when(lambda f: name in f.unit.extensions,
                 lambda f: f"{name} {'is' if name in f.unit.extensions else 'is not'} among the extensions (profile.sexp)")


def _mode(name: str) -> Rule:
    return _when(lambda f: name in f.unit.modes,
                 lambda f: f"privilege_modes is {' '.join(sorted(f.unit.modes))} (profile.sexp)")


def _csr(name: str) -> Rule:
    return _when(lambda f: name in f.csrs,
                 lambda f: f"{name} is {'' if name in f.csrs else 'not '}an implemented CSR (state.sexp)")


def _satp(scheme: str, mode: int) -> Rule:
    return _when(lambda f: f.unit.xlen == 64 and mode in f.unit.satp_modes,
                 lambda f: f"satp's MODE set is {sorted(f.unit.satp_modes) or 'absent'}, and {scheme} is {mode} (state.sexp)")


def _standard_sm(f: Facts) -> bool:
    return "M" in f.unit.modes and "Zicsr" in f.unit.extensions and all(c in f.csrs for c in STANDARD_SM_CSRS)


def _sm_fact(f: Facts) -> str:
    missing = [c for c in STANDARD_SM_CSRS if c not in f.csrs]
    if missing:
        return f"the unit implements no {' '.join(missing)} (state.sexp)"
    return f"M-mode with its {len(STANDARD_SM_CSRS)} trap CSRs (profile.sexp, state.sexp)"


def _version(chapter: str, applies: Callable[[Facts], bool], version: str) -> Rule:
    return _when(lambda f: applies(f) and f.chapters.get(chapter) == version,
                 lambda f: f"{chapter} is version {f.chapters.get(chapter)} (sources.sexp)" if applies(f)
                 else f"the unit has no mode {chapter} describes")


def _tvec_mode(csr: str, mode: int) -> Rule:
    return _when(lambda f: csr in f.tvec and mode in f.tvec[csr].modes,
                 lambda f: f"{csr}.MODE holds {sorted(f.tvec[csr].modes)} (state.sexp)" if csr in f.tvec
                 else f"the unit has no {csr} (state.sexp)")


def _tvec_alignment(csr: str) -> Rule:
    return lambda f: ((f.tvec[csr].base_alignment, f"{csr}.BASE starts at the bit of {f.tvec[csr].base_alignment} and "
                       "holds any value (state.sexp)") if csr in f.tvec else (None, f"the unit has no {csr} (state.sexp)"))


def _pmp(f: Facts) -> Answer:
    pmp = sorted(c for c in f.csrs if c.startswith("pmp"))
    if pmp:
        raise Refusal(f"{f.unit.unit}: implements {' '.join(pmp)}, and no rule derives the framework's PMP macros")
    return None, "no pmpcfg or pmpaddr CSR (state.sexp)"


RULES: dict[str, Rule] = {
    "UDB_MXLEN": lambda f: (f.unit.xlen, f"xlen is {f.unit.xlen} (profile.sexp)"),
    "UDB_MXLEN_64": _when(lambda f: f.unit.xlen == 64, lambda f: f"xlen is {f.unit.xlen} (profile.sexp)"),
    "STANDARD_SM_SUPPORTED": _when(_standard_sm, _sm_fact),
    "S_SUPPORTED": _mode("S"),
    "U_SUPPORTED": _mode("U"),
    # The Machine and Supervisor chapters' own versions. The older version's macro is the framework's `else` arm.
    "SM1P13P0_SUPPORTED": _version("RVP-MACHINE", _standard_sm, "1.13"),
    "SM1P12P0_SUPPORTED": _version("RVP-MACHINE", _standard_sm, "1.12"),
    "S1P13P0_SUPPORTED": _version("RVP-SUPERVISOR", lambda f: "S" in f.unit.modes, "1.13"),
    "S1P12P0_SUPPORTED": _version("RVP-SUPERVISOR", lambda f: "S" in f.unit.modes, "1.12"),
    "SV32_SUPPORTED": lambda f: (1 if f.unit.xlen == 32 and 1 in f.unit.satp_modes else None,
                                 f"Sv32 is defined only for SXLEN=32, and xlen is {f.unit.xlen} (profile.sexp)"),
    "SV39_SUPPORTED": _satp("Sv39", 8),
    "UDB_MTVEC_MODES_0": _tvec_mode("mtvec", 0),
    "UDB_MTVEC_MODES_1": _tvec_mode("mtvec", 1),
    "UDB_MTVEC_BASE_ALIGNMENT_DIRECT": _tvec_alignment("mtvec"),
    "UDB_MTVEC_BASE_ALIGNMENT_VECTORED": _tvec_alignment("mtvec"),
    "UDB_STVEC_MODES_0": _tvec_mode("stvec", 0),
    "UDB_STVEC_MODES_1": _tvec_mode("stvec", 1),
    "UDB_STVEC_BASE_ALIGNMENT_VECTORED": _tvec_alignment("stvec"),
    "UDB_VSTVEC_MODES_0": _tvec_mode("vstvec", 0),
    "UDB_VSTVEC_MODES_1": _tvec_mode("vstvec", 1),
    # Defined, the framework reads time from the CSR; undefined beside ZICNTR_SUPPORTED, it emulates it from an mtime device.
    "UDB_TIME_CSR_IMPLEMENTED": _csr("time"),
    "UDB_MCOUNTINHIBIT_IMPLEMENTED": _csr("mcountinhibit"),
    "UDB_NUM_PMP_ENTRIES": _pmp,
    "UDB_NUM_USABLE_PMP_ENTRIES": _pmp,
    "UDB_PMP_GRANULARITY": _pmp,
    "UDB_PMP_NAPOT_SUPPORTED": _pmp,
    "UDB_PMP_TOR_SUPPORTED": _pmp,
    "E_SUPPORTED": _when(lambda f: f.unit.base.endswith("E"), lambda f: f"the base is {f.unit.base} (profile.sexp)"),
    "ZCA_SUPPORTED": _when(lambda f: "C" in f.unit.extensions, lambda f: "Zca is what C always holds (D-EXT-CLOSURE), and C "
                           f"{'is' if 'C' in f.unit.extensions else 'is not'} among the extensions (profile.sexp)"),
}
# Every other feature the framework asks about by name is an extension the profile composes or does not.
for _name in ("F D Q H Sstc Zicntr Zifencei Zfinx Zicfilp Zkr Zve32x Zvl32b Smdbltrp Smepmp Smmpm Smrnmi Smstateen Sscofpmf "
              "Ssstateen").split():
    RULES[f"{_name.upper()}_SUPPORTED"] = _extension(_name)
# The vector unit's widths, read only by vector tests: without V they have no value, and with it they need rules of their own.
VECTOR = ("UDB_ELEN UDB_SEW_MIN UDB_VECTOR_LS_INDEX_MAX_EEW_8 UDB_VECTOR_LS_INDEX_MAX_EEW_16 "
          "UDB_VECTOR_LS_INDEX_MAX_EEW_32 UDB_VECTOR_LS_INDEX_MAX_EEW_64 UDB_VECTOR_LS_INDEX_MAX_EEW_XLEN").split()


def _vector(f: Facts) -> Answer:
    vector = sorted(e for e in f.unit.extensions if e == "V" or e.startswith(("Zve", "Zvl")))
    if vector:
        raise Refusal(f"{f.unit.unit}: composes {' '.join(vector)}, and no rule derives the framework's vector macros")
    return None, "no vector extension (profile.sexp)"


for _name in VECTOR:
    RULES[_name] = _vector


def _tvec(unit: str, row: dict) -> Tvec:
    fields = {f.get("id"): f for f in row.get("fields", [])}
    mode, base = fields.get("MODE", {}).get("legalize", {}), fields.get("BASE", {})
    if mode.get("kind") != "one-of" or not mode.get("values") or base.get("legalize", {}).get("kind") != "any":
        raise Refusal(f"{unit}: {row.get('id')} does not hold a one-of MODE and an unconstrained BASE (state.sexp)")
    return Tvec(frozenset(mode["values"]), 1 << base["bit_lo"])


def read_facts(root: Path, unit: str) -> Facts:
    try:
        applicability = Applicability.unit_facts(root, unit)
    except Applicability.Refusal as error:
        raise Refusal(str(error)) from error
    rows = D.load(root / f"profiles/{unit}/state.sexp").get("csr", [])
    sources = D.load(root / f"profiles/{unit}/sources.sexp").get("source", [])
    return Facts(applicability, frozenset(r["id"] for r in rows),
                 {r["id"]: _tvec(unit, r) for r in rows if r["id"] in ("mtvec", "stvec", "vstvec")},
                 {s["id"]: s["chapter_version"] for s in sources
                  if s.get("id") in ("RVP-MACHINE", "RVP-SUPERVISOR") and s.get("chapter_version")})


def macros(facts: Facts) -> list[Macro]:
    out = [Macro(name, *rule(facts)) for name, rule in sorted(RULES.items())]
    defined = {m.name for m in out if m.value is not None}
    for chapter, needed, pair in (("RVP-MACHINE", "STANDARD_SM_SUPPORTED", ("SM1P12P0_SUPPORTED", "SM1P13P0_SUPPORTED")),
                                  ("RVP-SUPERVISOR", "S_SUPPORTED", ("S1P12P0_SUPPORTED", "S1P13P0_SUPPORTED"))):
        if needed in defined and not defined & set(pair):
            raise Refusal(f"{facts.unit.unit}: {chapter}'s version {facts.chapters.get(chapter)!r} is none the framework "
                          "names (sources.sexp)")
    return out


def render(facts: Facts) -> str:
    rows = macros(facts)
    lines = [f"/* {NAME}: {facts.unit.unit} as the arch-test framework sees it.",
             " * GENERATED by scripts/gen_act4_config.py from the unit's tracked facts; not tracked, do not edit. */",
             "#ifndef RVTEST_CONFIG_H", "#define RVTEST_CONFIG_H", ""]
    lines += [f"#define {m.name} {m.value} /* {m.fact} */" for m in rows if m.value is not None]
    lines += ["", "/* Left undefined, each for its fact:"]
    lines += [f" *   {m.name}: {m.fact}" for m in rows if m.value is None]
    return "\n".join([*lines, " */", "", "#endif /* RVTEST_CONFIG_H */", ""])


_CONFIG = re.compile(r"\b(UDB_[A-Z0-9_]+|[A-Z][A-Z0-9_]*_SUPPORTED)\b")
_DEFINES = re.compile(r"\s*(?:#\s*define|\.macro)\s+(\w+)")


def asked(texts: Iterable[str]) -> set[str]:
    """The configuration macros the texts read and do not define themselves, comments aside."""
    read: set[str] = set()
    own: set[str] = set()
    for text in texts:
        for line in re.sub(r"/\*.*?\*/", " ", text, flags=re.S).splitlines():
            code = line.split("//")[0]
            if m := _DEFINES.match(code):
                own.add(m.group(1))
                code = code[m.end():]
            read.update(_CONFIG.findall(code))
    return read - own


def census(files: Iterable[Path]) -> set[str]:
    """Every configuration macro the framework or a test asks about has a rule here; a macro without one refuses."""
    names = asked(p.read_text() for p in files)
    if not names:
        raise Refusal("the files ask about no configuration macro: an empty census is never a result")
    if unknown := sorted(names - RULES.keys()):
        raise Refusal(f"no rule for {', '.join(unknown)}, which the framework reads: say what each is for the unit")
    return names


def headers(clone: Path) -> list[Path]:
    return sorted(p for p in (clone / "tests/env").iterdir() if p.suffix in (".h", ".S", ".c"))


def require_current(root: Path, unit: str, path: Path) -> None:
    """The header at `path` is what the unit's facts say now, else a refusal: a campaign never runs under another one."""
    if not path.is_file():
        raise Refusal(f"{path.name} is absent for {unit}: run `make sources`")
    if path.read_text(encoding="utf-8") != render(read_facts(root, unit)):
        raise Refusal(f"{path.name} is not what {unit}'s facts say now: run `make sources`")


def scratch() -> Path:
    path = ROOT / "target/tmp"
    path.mkdir(parents=True, exist_ok=True)
    return path


def self_test() -> int:
    npass = nfail = 0

    def arm(name: str, ok: bool, detail: object = "") -> None:
        nonlocal npass, nfail
        if ok:
            npass += 1
        else:
            nfail += 1
            print(f"gen_act4_config self-test MISS: {name} ({detail})", file=sys.stderr)

    def values(f: Facts) -> dict[str, int]:
        return {m.name: m.value for m in macros(f) if m.value is not None}

    def refused(fn: Callable[[], object]) -> str:
        try:
            fn()
        except Refusal as error:
            return str(error)
        return ""

    gc, scalar = read_facts(ROOT, "rv64gc-lab-v0"), read_facts(ROOT, "rv64i-lab-v0")
    want = {"UDB_MXLEN": 64, "UDB_MXLEN_64": 1, "UDB_MTVEC_BASE_ALIGNMENT_DIRECT": 4, "UDB_MTVEC_BASE_ALIGNMENT_VECTORED": 4,
            "UDB_STVEC_BASE_ALIGNMENT_VECTORED": 4}
    want |= dict.fromkeys("STANDARD_SM_SUPPORTED S_SUPPORTED U_SUPPORTED SM1P13P0_SUPPORTED S1P13P0_SUPPORTED SV39_SUPPORTED "
                          "F_SUPPORTED D_SUPPORTED ZCA_SUPPORTED SSTC_SUPPORTED ZICNTR_SUPPORTED ZIFENCEI_SUPPORTED "
                          "UDB_TIME_CSR_IMPLEMENTED UDB_MTVEC_MODES_0 UDB_MTVEC_MODES_1 UDB_STVEC_MODES_0 "
                          "UDB_STVEC_MODES_1".split(), 1)
    arm("GREEN rv64gc's header is its modes, extensions, translation, chapter versions and xtvec", values(gc) == want,
        set(values(gc).items()) ^ set(want.items()))
    arm("GREEN rv64i's header is its XLEN alone", values(scalar) == {"UDB_MXLEN": 64, "UDB_MXLEN_64": 1}, values(scalar))

    def moved(csrs=None, modes=None, extensions=None, satp=None, tvec=None, chapters=None, xlen=None) -> Facts:
        unit = replace(gc.unit, modes=gc.unit.modes if modes is None else modes, xlen=xlen or gc.unit.xlen,
                       extensions=gc.unit.extensions if extensions is None else extensions,
                       satp_modes=gc.unit.satp_modes if satp is None else satp)
        return replace(gc, unit=unit, csrs=gc.csrs if csrs is None else csrs, tvec=gc.tvec if tvec is None else tvec,
                       chapters=gc.chapters if chapters is None else chapters)

    # Each fact moved alone moves exactly the macros it carries.
    for name, facts, change in (
            ("no S-mode", moved(modes=gc.unit.modes - {"S"}), {"S_SUPPORTED", "S1P13P0_SUPPORTED"}),
            ("no U-mode", moved(modes=gc.unit.modes - {"U"}), {"U_SUPPORTED"}),
            ("no mepc", moved(csrs=gc.csrs - {"mepc"}), {"STANDARD_SM_SUPPORTED", "SM1P13P0_SUPPORTED"}),
            ("no time CSR", moved(csrs=gc.csrs - {"time"}), {"UDB_TIME_CSR_IMPLEMENTED"}),
            ("a mcountinhibit CSR", moved(csrs=gc.csrs | {"mcountinhibit"}), {"UDB_MCOUNTINHIBIT_IMPLEMENTED"}),
            ("no Sv39", moved(satp=frozenset({0})), {"SV39_SUPPORTED"}),
            ("no Sstc", moved(extensions=gc.unit.extensions - {"Sstc"}), {"SSTC_SUPPORTED"}),
            ("no C", moved(extensions=gc.unit.extensions - {"C"}), {"ZCA_SUPPORTED"}),
            ("Smepmp", moved(extensions=gc.unit.extensions | {"Smepmp"}), {"SMEPMP_SUPPORTED"}),
            ("mtvec direct only", moved(tvec={**gc.tvec, "mtvec": Tvec(frozenset({0}), 4)}), {"UDB_MTVEC_MODES_1"}),
            ("a 1.12 Supervisor chapter", moved(chapters={**gc.chapters, "RVP-SUPERVISOR": "1.12"}),
             {"S1P12P0_SUPPORTED", "S1P13P0_SUPPORTED"})):
        differ = {n for n, _ in set(values(facts).items()) ^ set(values(gc).items())}
        arm(f"RED   {name} moves exactly {' '.join(sorted(change))}", differ == change, sorted(differ))
    arm("RED   mtvec.BASE aligned to 64 bytes moves both of mtvec's alignments",
        [values(moved(tvec={**gc.tvec, "mtvec": Tvec(frozenset({0, 1}), 64)}))[f"UDB_MTVEC_BASE_ALIGNMENT_{k}"]
         for k in ("DIRECT", "VECTORED")] == [64, 64])

    why = refused(lambda: macros(moved(csrs=gc.csrs | {"pmpcfg0"})))
    arm("RED   a unit with PMP refuses rather than reading as one without", "no rule derives the framework's PMP" in why, why)
    why = refused(lambda: macros(moved(extensions=gc.unit.extensions | {"V"})))
    arm("RED   a unit with V refuses rather than reading as one without", "no rule derives the framework's vector" in why, why)
    why = refused(lambda: macros(moved(chapters={**gc.chapters, "RVP-MACHINE": "1.14"})))
    arm("RED   a chapter version the framework does not name refuses", "'1.14' is none the framework names" in why, why)
    why = refused(lambda: _tvec("t", {"id": "mtvec", "fields": [{"id": "MODE", "legalize": {"kind": "any"}}]}))
    arm("RED   an xtvec whose MODE set the generator cannot read refuses", "does not hold a one-of MODE" in why, why)

    reads = asked(["#ifdef FOO_SUPPORTED // BAR_SUPPORTED\n/* BAZ_SUPPORTED */\n#define OWN_SUPPORTED\n#if OWN_SUPPORTED\n",
                   ".macro CALL_IF_SUPPORTED\n CALL_IF_SUPPORTED\n .balign UDB_X\n#define Y UDB_Z\n"])
    arm("GREEN the census reads what the files ask, not their comments or their own macros",
        reads == {"FOO_SUPPORTED", "UDB_X", "UDB_Z"}, sorted(reads))
    text = render(gc)
    arm("GREEN each macro is written or listed with its fact", all(
        (f"#define {m.name} {m.value} /* {m.fact} */" if m.value is not None else f" *   {m.name}: {m.fact}") in text
        for m in macros(gc)))
    with tempfile.TemporaryDirectory(prefix="gen-act4-config.", dir=scratch()) as held:
        path = Path(held) / NAME
        why = refused(lambda: require_current(ROOT, "rv64gc-lab-v0", path))
        arm("RED   an absent header is refused by name", "is absent for rv64gc-lab-v0" in why, why)
        path.write_text(text, encoding="utf-8")
        why = refused(lambda: require_current(ROOT, "rv64gc-lab-v0", path))
        arm("GREEN the header the facts give is current", why == "", why)
        path.write_text(text.replace("#define S_SUPPORTED 1", "#define S_SUPPORTED 0"), encoding="utf-8")
        why = refused(lambda: require_current(ROOT, "rv64gc-lab-v0", path))
        arm("RED   an edited header is refused by name", "is not what rv64gc-lab-v0's facts say now" in why, why)
    print(f"gen_act4_config --self-test: {npass} pass / {nfail} fail")
    return 0 if nfail == 0 else 1


def main(argv: list[str]) -> int:
    args = argv[1:]
    if args == ["--self-test"]:
        return self_test()
    if len(args) not in (3, 4) or args[0] != "--profile" or args[2:] != ["--list"] and args[2] != "--out":
        print(__doc__.split("usage: ")[1].strip(), file=sys.stderr)
        return 2
    try:
        if args[2] == "--list":
            for m in macros(read_facts(ROOT, args[1])):
                print(f"{m.name}\t{'undefined' if m.value is None else m.value}\t{m.fact}")
        else:
            Path(args[3]).write_text(render(read_facts(ROOT, args[1])), encoding="utf-8")
    except (Refusal, FileNotFoundError, KeyError, IndexError) as error:
        print(f"gen_act4_config: REFUSED — {error}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))

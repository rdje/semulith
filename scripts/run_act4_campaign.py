#!/usr/bin/env python3
"""Run the ACT4 external campaign (P2-SCALAR.5 strand 2): the pinned riscv-arch-test
RV64I suite against semulith, with Sail-derived expectations and spike as the control.

Per test file (`tests/rv64i/I/I-*.S` of the pinned sparse clone): assemble + link with
the pinned toolchain (clang 21.1.8 + ld.lld, the `build_c_guest.sh` discovery) against
the laboratory's own DUT-side pieces (`profiles/<unit>/act4/`; `make sources` writes
the configuration header among them from the unit's tracked facts, by
`gen_act4_config.py`, P4-SYSTEM.22 slice f3), run the SIGNATURE-mode ELF on all three models, and extract from each store trace:

  - the SIGNATURE — the ordered stores into `[begin_signature, end_signature)`; each
    8-byte slot is one RVTEST_SIGUPD result word. sail-riscv 0.14's signature IS the
    expected values (ACT derives its expectations from a configured Sail model — the
    `references.sexp` independence inventory records that shared ancestry; this is
    EXTERNAL-TEST evidence, never a second independent semantics, `EVD-04`);
  - the VERDICT — the HTIF pair (store of 1|3 to `tohost` low word, then 0 to the high
    word); a console pair stores the byte low and 0x01010000 high;
  - the comparison — semulith's signature against the Sail-derived one, word by word
    (first mismatch is the minimized discrepancy, `EVD-02`, named by sigupd ordinal),
    and spike's against sail's (the control pair: the genuine differential);
  - the TRAPS — semulith's stores to the framework's trap counter against Sail's, so a trap the framework absorbs
    outside the signature still has to agree (P4-SYSTEM.22 slice f2).

⛔ NOT A COMMIT GATE. It needs the untracked sparse clone (`scripts/fetch_act4.sh`) and
the reference binaries (`scripts/fetch_references.sh`) — the same standing as
`run_semulith_smoke.py`. The commit-gate side of the campaign is the recorded dossier
(`profiles/rv64i-lab-v0/act4.sexp`) and its schema check.

usage: run_act4_campaign.py [I-add-00 ...]   (default: I-add-00 — the slice-(b) probe)
       run_act4_campaign.py --all            (the full RV64I suite)
       run_act4_campaign.py --self-test      (the RED/GREEN controls)
       run_act4_campaign.py --profile UNIT … (P4-SYSTEM.15 slice a: the same pinned suite run
                                              against another unit's model, its own DUT pieces
                                              under profiles/UNIT/act4/, its own act4.sexp)
       run_act4_campaign.py --suites I,M,Zaamo,Zalrsc,Zca,F,D,Zcd,Zifencei …  (P4-SYSTEM.15 slices b, c and
                                              P4-SYSTEM.22 slice c: the suites of the same pin to run;
                                              default I; --record needs each complete)
       run_act4_campaign.py --jobs N …        (P4-SYSTEM.22 slice f3: how many files run at once, default 4; each
                                              file is its own build and three runs, and its output prints whole)
       run_act4_campaign.py --list           (P4-SYSTEM.22 slice f1: print the files --all would run for the
                                              selected suites, one per line, and run nothing)

`--all` runs, and `--record` requires, every file of each selected suite that applies to the unit, as
`probe_act4_applicability.py` judges it from the file's own test-config header against the unit's tracked facts
(P4-SYSTEM.22 slice f1). An unprivileged suite applies whole to rv64gc; a privileged one also holds files for
translation schemes the unit does not have.
"""

from __future__ import annotations

import contextlib
import io
import json
import re
import subprocess
import sys
import tempfile
import time
from collections.abc import Iterable, Iterator
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import dossier_sexp as D
import gen_act4_config as Config
import prepare_div_inputs as P
import probe_act4_applicability as Applicability
import probe_csr_author_engine as EngineCopy
import riscv_toolchain as T

ROOT = Path(subprocess.run(["git", "rev-parse", "--show-toplevel"],
                           capture_output=True, text=True, check=True).stdout.strip())
# The unit under test: rv64i by default (every existing command line and record unchanged);
# `--profile UNIT` selects another unit's model, DUT pieces and record (P4-SYSTEM.15 slice a).
# Spike's ISA/privilege strings are the unit's declared profile; the I suite needs no more.
PROFILES = {
    "rv64i-lab-v0": {"spike_isa": "rv64i", "spike_priv": "m"},
    "rv64gc-lab-v0": {"spike_isa": "rv64gc", "spike_priv": "msu"},
}
PROFILE = "rv64i-lab-v0"
ACT4 = ROOT / "target/refs/riscv-arch-test"
ACT4_PIN = "e2216915d9a17acc142610831d88de8b65683866"
DUT = ROOT / f"profiles/{PROFILE}/act4"
SAIL = ROOT / "target/refs/sail-riscv-Mac-arm64/bin/sail_riscv_sim"
SPIKE = ROOT / "target/refs/spike-build/spike"
OUT = ROOT / "target/refs/guests/act4"
DEFAULT_JOBS = 4
# Each suite's Sail configuration, written once by the parent before any file runs: a worker that wrote its own could
# truncate the one another worker's Sail is reading (P4-SYSTEM.22 slice f3).
SAIL_CONFIGS: dict[str, Path] = {}
# The engine a campaign runs: a private copy, because every `cargo run` replaces the binary under any other one that is
# starting (docs/knowledge/two-cargo-runs-of-one-binary-race.md; 11 of 300 parallel starts were killed, none of 1,500 of
# the binary itself). None, as for the workload campaign's one run at a time: `cargo run`.
ENGINE: Path | None = None
# The suites of the pinned commit this campaign may run, with their file counts at the pin (the census
# fetch_act4.sh verifies). An unprivileged suite's files are `<Suite>-<mnemonic>-<nn>.S` under tests/rv64i/<Suite>/;
# a privileged suite's are `<Suite>_<what>-<nn>.S` under tests/priv/<Suite>/ (P4-SYSTEM.22 slice f1). No suite's
# name holds a `-` or a `_`, so a file's stem up to the first of either names its suite.
SUITES = {"I": 51, "M": 13, "Zaamo": 18, "Zalrsc": 4, "Zca": 32, "F": 84, "D": 116, "Zcd": 4, "Zifencei": 1, "Zicsr": 6, "Zicntr": 2,
          "Zmmul": 5,
          "ExceptionsSv": 4, "ExceptionsSvSm": 8, "ExceptionsSvZaamo": 4, "ExceptionsSvZaamoSm": 6, "ExceptionsSvZalrsc": 4,
          "ExceptionsSvZalrscSm": 6, "Sv": 109, "SvSm": 27, "Svade": 8, "Svbare": 2, "SvbareSm": 1}
PRIVILEGED = frozenset({"ExceptionsSv", "ExceptionsSvSm", "ExceptionsSvZaamo", "ExceptionsSvZaamoSm", "ExceptionsSvZalrsc",
                        "ExceptionsSvZalrscSm", "Sv", "SvSm", "Svade", "Svbare", "SvbareSm"})
# TEST_FLEN is the width a test file was written for (its data layout and signature stride are baked in):
# 64 for the D suite (P4-SYSTEM.15 slice c) and for Zcd, whose compressed loads and stores move doubles
# (P4-SYSTEM.22 slice c), 32 for every other suite here.
TEST_FLEN = {"D": 64, "Zcd": 64}
DEFAULT_SUITES = ("I",)
# A suite whose tests need what the unit's references leave off as invoked for every other suite carries its own reference
# configuration, as a case does (decision_reference-config-per-case.md; P4-SYSTEM.22 slice e). rv64gc composes Zicntr
# (D-ZICNTR): spike implements its counters only with `zicntr` in the ISA string, and the profile override gives Sail no
# CLINT, its one source of time, so it leaves Zicntr off. The Zicntr suite therefore runs spike with `zicntr` and Sail under
# the overlay the counters case uses, applied through the same function: the result is that case's pinned
# reference-config.json, byte for byte. It is not profile-wide: Sail's CLINT resets mtimecmp to 0, so mip.MTIP reads set
# where the laboratory declares no such device (the decision's measurement).
SUITE_REFERENCE = {
    ("rv64gc-lab-v0", "Zicntr"): {
        "spike_isa": "rv64gc_zicntr",
        "sail_overlay": {"extensions": ["Zicntr"], "clint_base": 0x2000000, "clint_size": 0xC000,
                         "instructions_per_tick": 1},
    },
    # state.sexp selects satp's Bare MODE, and the profile override says Sail does not support it, so Sail ignores every
    # Bare write (measured: 2 of the 55 privileged files; P4-SYSTEM.22 slice f4). The override itself waits for the next
    # contract window, since the credited cases were captured under it.
    **{("rv64gc-lab-v0", suite): {"sail_overlay": {"extensions": ["Svbare"]}} for suite in sorted(PRIVILEGED)},
}
# The suites that raise misaligned atomics. The architecture lets one report address-misaligned (4, 6) or access-fault
# (5, 7); spike reports the first, and the unit and its Sail configuration the second (D-ATOMIC-MISALIGN).
ATOMIC_LATITUDE = frozenset({"ExceptionsSvZaamo", "ExceptionsSvZaamoSm", "ExceptionsSvZalrsc", "ExceptionsSvZalrscSm"})
SELECTED = list(DEFAULT_SUITES)


def suite_path(suite: str) -> str:
    """The suite's directory at the pin, relative to the clone: what a record lists as one of its `sparse_paths`."""
    return f"{'tests/priv' if suite in PRIVILEGED else 'tests/rv64i'}/{suite}"


def suite_dir(suite: str) -> Path:
    return ACT4 / suite_path(suite)


_SUITE_NAME = re.compile(r"[^-_]+")


def suite_of(name: str) -> str:
    """`Zaamo-amoadd.d-00` → `Zaamo`, `Sv_sv39_VA_all_ones_Smode-00` → `Sv`: the stem up to its first `-` or `_` names its
    suite."""
    m = _SUITE_NAME.match(name)
    suite = m.group(0) if m else ""
    if suite not in SUITES:
        raise Refusal(f"{name}: no suite named {suite!r} in this campaign ({', '.join(SUITES)})")
    return suite


def resolve_march(march: str, xlen: int, name: str) -> str:
    """A header's MARCH with `${XLEN}` resolved to the unit's XLEN: the privileged headers write `rv${XLEN}i_…`. Any other
    `${…}` refuses, so no placeholder reaches the compiler."""
    resolved = march.replace("${XLEN}", str(xlen))
    if "${" in resolved:
        raise Refusal(f"{name}: an unresolved placeholder in MARCH {march!r}")
    return resolved


def unit_facts(profile: str) -> Applicability.Facts:
    try:
        return Applicability.unit_facts(ROOT, profile)
    except Applicability.Refusal as error:
        raise Refusal(f"{profile}: {error}") from error


def applicable(profile: str, suites: list[str]) -> list[str]:
    """The stems `--all` runs and `--record` requires, suite by suite in the order given, each suite's sorted: every file
    that applies to the unit, as the applicability probe judges it from the file's test-config header."""
    try:
        verdicts = Applicability.survey(ACT4, unit_facts(profile))
    except Applicability.Refusal as error:
        raise Refusal(str(error)) from error
    by_suite: dict[str, list[str]] = {}
    for v in verdicts:
        if v.applies:
            by_suite.setdefault(v.suite, []).append(Path(v.file).stem)
    return [stem for s in suites for stem in sorted(by_suite.get(s, []))]

failures: list[str] = []


def say(ok: bool, label: str, detail: str = "") -> None:
    print(f"  {'PASS' if ok else 'FAIL'}  {label}{('  ' + detail) if detail else ''}")
    if not ok:
        failures.append(label)


class Refusal(Exception):
    """A missing input or an unparseable observation — never an empty pass."""


def require() -> None:
    if not ACT4.is_dir():
        raise Refusal(f"{ACT4} is absent — fetch it with scripts/fetch_act4.sh")
    head = subprocess.run(["git", "-C", str(ACT4), "rev-parse", "HEAD"],
                          capture_output=True, text=True, check=False).stdout.strip()
    if head != ACT4_PIN:
        raise Refusal(f"the ACT4 clone is at {head or '?<unreadable>'}, not the pinned "
                      f"{ACT4_PIN} — re-run scripts/fetch_act4.sh")
    for tool, hint in ((SAIL, "fetch_references.sh"), (SPIKE, "fetch_references.sh")):
        if not tool.exists():
            raise Refusal(f"{tool} is missing — {hint}")


def toolchain() -> tuple[str, list[str], str]:
    """Use the same pinned identities and backend probe as the C guest build."""
    try:
        tools = T.select(OUT, require_nm=True)
    except T.Refusal as error:
        raise Refusal(str(error)) from error
    assert tools.nm is not None
    return tools.clang, list(tools.lld), tools.nm


def require_config(names: list[str]) -> None:
    """The unit's rvtest_config.h is current, and its generator has a rule for every configuration macro the framework's
    headers and these files ask about: an unknown macro would read as an absent feature on all three models."""
    files = [suite_dir(suite_of(n)) / f"{n}.S" for n in names]
    if absent := [f for f in files if not f.is_file()]:
        raise Refusal(f"{absent[0]} is not in the sparse clone")
    try:
        Config.require_current(ROOT, PROFILE, DUT / Config.NAME)
        Config.census([*Config.headers(ACT4), *files])
    except Config.Refusal as error:
        raise Refusal(f"{PROFILE}: {error}") from error


def build(clang: str, lld: list[str], name: str) -> Path:
    src = suite_dir(suite_of(name)) / f"{name}.S"
    if not src.is_file():
        raise Refusal(f"{src} is not in the sparse clone")
    obj, elf = OUT / f"{name}.o", OUT / f"{name}.elf"
    march = None
    for line in src.read_text().splitlines():
        m = re.match(r"# MARCH: (\S+)", line)
        if m:
            march = m.group(1)
            break
    if march is None:
        raise Refusal(f"{name}: no MARCH key in the test-config header")
    march = resolve_march(march, unit_facts(PROFILE).xlen, name)
    proc = subprocess.run(
        [clang, "--target=riscv64-unknown-elf", f"-march={march}", "-mabi=lp64",
         "-mno-relax", f"-I{ACT4}/tests/env", f"-I{DUT}",
         f"-DTEST_FILE=\"{name}.S\"", f"-DTEST_FLEN={TEST_FLEN.get(suite_of(name), 32)}",
         "-DSAIL_CLINT_BASE_ADDRESS=0x2000000",
         "-DSAIL_SIMPLE_INTERRUPT_GENERATOR_BASE_ADDRESS=0xC000000",
         "-c", str(src), "-o", str(obj)],
        capture_output=True, text=True, check=False)
    if proc.returncode != 0:
        raise Refusal(f"{name}: clang refused the build:\n{proc.stderr[:2000]}")
    proc = subprocess.run([*lld, "-T", str(DUT / "link.ld"), "-o", str(elf), str(obj)],
                          capture_output=True, text=True, check=False)
    if proc.returncode != 0:
        raise Refusal(f"{name}: ld.lld refused the link:\n{proc.stderr[:2000]}")
    return elf


def symbols(nm: str, elf: Path) -> dict[str, int]:
    out = subprocess.run([nm, str(elf)], capture_output=True, text=True,
                         check=True).stdout
    syms = {}
    for line in out.splitlines():
        parts = line.split()
        if len(parts) >= 3 and parts[2] in ("begin_signature", "end_signature",
                                            "tohost", "rvtest_entry_point", TRAP_COUNTER):
            syms[parts[2]] = int(parts[0], 16)
    missing = {"begin_signature", "end_signature", "tohost",
               "rvtest_entry_point"} - syms.keys()
    if missing:
        raise Refusal(f"{elf.name}: the ELF exports no {sorted(missing)} — the "
                      f"signature region and the verdict channel are unobservable")
    return syms


# ---- the three store vocabularies, each MEASURED (P2-SCALAR.5 strand 2b) -------------
# semulith --trace-stores:  mem[8,0x0000000080015e20] <- 0x0000000000000001   (width ours)
# sail --trace-mem:         mem[W,0x0000000080015E28] <- 0x7CFF6728488620D9   (W = write)
# spike -l --log-commits:   core   0: 3 0x... (0x...) mem 0x0000000080015e28 0x7cff...
#                           (a load's line ends `mem 0xADDR` with NO value — the
#                           anchored two-group match below can only take a store)
_SEMULITH_STORE = re.compile(r"^mem\[\d+,0x([0-9a-f]+)\] <- 0x([0-9a-f]+)$")
_SAIL_STORE = re.compile(r"^mem\[W,0x([0-9A-Fa-f]+)\] <- 0x([0-9A-Fa-f]+)$")
_SPIKE_STORE = re.compile(r"^core\s+\d+:.*\smem 0x([0-9a-f]+) 0x([0-9a-f]+)$")


# The framework's global trap counter (tests/env/rvtest_setup.h at the pin): a doubleword in .data, outside the signature
# region, that every mode's trap handler increments, including for a trap it absorbs without writing the signature (an
# illegal instruction from M-mode with a0 zero). The boot clears it before the test begins. Optional in `symbols`, which the
# workload campaign shares; an ACT4 experiment requires it (P4-SYSTEM.22 slice f2).
TRAP_COUNTER = "rvtest_trap_count"


def counter_stores(st: list[tuple[int, int]], counter: int) -> list[tuple[int, int]]:
    """The stores into the trap counter's doubleword, in order."""
    return [(a, v) for a, v in st if counter <= a < counter + 8]


def without_atomic_latitude(spike: list[tuple[int, int]], sail: list[tuple[int, int]]) -> tuple[list[tuple[int, int]], int]:
    """(spike's signature with each cause that only takes the architecture's other choice read as Sail's, how many did).

    The framework records a trap as four words: mode, cause, epc, tval. A cause is read as Sail's only when spike's is the
    address-misaligned one of the same access (4 for 5, 6 for 7), the record's other three words agree, and its tval is a
    misaligned address. Any other difference stays one."""
    out, taken = list(spike), 0
    for i in range(1, min(len(spike), len(sail)) - 2):
        (at, ours), (there, theirs) = spike[i], sail[i]
        if (at == there and (theirs, ours) in ((5, 4), (7, 6)) and spike[i - 1] == sail[i - 1]
                and spike[i + 1:i + 3] == sail[i + 1:i + 3] and sail[i + 2][1] % 4):
            out[i], taken = sail[i], taken + 1
    return out, taken


def counter_mismatch(a: list[tuple[int, int]], b: list[tuple[int, int]], names: tuple[str, str]) -> str | None:
    """None when two models stored the same sequence to the trap counter, so took the same traps, absorbed ones included;
    otherwise the first difference (decision_the-csr-set-meets-its-pinned-minimum.md: the signature cannot see an absorbed
    trap, and the counter can)."""
    if a == b:
        return None
    i = next((k for k in range(min(len(a), len(b))) if a[k] != b[k]), min(len(a), len(b)))
    first = (f"{names[0]} stored {a[i][1]:#x}" if i < len(a) else f"{names[0]} stored nothing more") + ", " + (
        f"{names[1]} stored {b[i][1]:#x}" if i < len(b) else f"{names[1]} stored nothing more")
    return (f"TRAP COUNT MISMATCH: {names[0]} stored to {TRAP_COUNTER} {len(a)} time(s), {names[1]} {len(b)}; "
            f"at store #{i} {first} — a trap the framework absorbs outside the signature differs")


def stores(lines: Iterable[str], pattern: re.Pattern[str], who: str) -> list[tuple[int, int]]:
    """Every store crossing, in order. The lines are read one at a time: a workload's spike trace is 1.36 GB, since spike runs
    on in the halt loop to its instruction limit, and read whole it took more than 3.8 GB (P4-SYSTEM.22 slice f3)."""
    out = [(int(m.group(1), 16), int(m.group(2), 16))
           for line in lines if (m := pattern.match(line.strip()))]
    if not out:
        raise Refusal(f"{who}: no store crossings parsed — an unparseable trace is "
                      f"never an empty match")
    return out


def signature(st: list[tuple[int, int]], lo: int, hi: int) -> list[tuple[int, int]]:
    return [(a, v) for a, v in st if lo <= a < hi]


def verdict(st: list[tuple[int, int]], tohost: int) -> tuple[int, str]:
    """The first HTIF verdict pair: (tohost <- 1|3) immediately followed by
    (tohost+4 <- 0). A console pair stores the byte low and 0x01010000 high, so the
    high-word value is what distinguishes the channels."""
    console = bytearray()
    for i in range(len(st) - 1):
        (a0, v0), (a1, v1) = st[i], st[i + 1]
        if a0 == tohost and a1 == tohost + 4:
            if v1 == 0 and v0 in (1, 3):
                return v0, console.decode(errors="replace")
            if v1 == 0x01010000:
                console.append(v0 & 0xFF)
    raise Refusal("no HTIF verdict pair in the store trace — the test neither passed "
                  "nor failed observably (a hang, a wrong tohost, or a truncated run)")


def sail_config(profile: str, suite: str) -> Path:
    """The Sail configuration a suite runs under: the unit's profile override, under the suite's overlay if it carries one
    (SUITE_REFERENCE), materialized untracked beside the guests."""
    base = D.materialize_sail_override(ROOT, profile)
    overlay = SUITE_REFERENCE.get((profile, suite), {}).get("sail_overlay")
    if overlay is None:
        return base
    try:
        config = P.apply_overlay(json.loads(base.read_text()), overlay)
    except P.CurationRefused as error:
        raise Refusal(f"{profile} {suite}: the suite's Sail overlay is refused: {error}") from error
    out = OUT / f"sail-{profile}-{suite}.json"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(config, indent=2) + "\n")
    return out


def spike_isa(profile: str, suite: str) -> str:
    """The ISA string spike runs a suite with: the suite's own when it carries one (SUITE_REFERENCE), else the unit's."""
    return SUITE_REFERENCE.get((profile, suite), {}).get("spike_isa", PROFILES[profile]["spike_isa"])


def run_model(model: str, elf: Path, budget: int | None, suite: str | None = None) -> list[tuple[int, int]]:
    """Run one ELF on one model. `suite` names the ACT4 suite, so a suite's own reference configuration applies
    (SUITE_REFERENCE); callers outside the campaign, such as the workload campaign, pass none and get the unit's."""
    trace = OUT / f"{elf.stem}.{model}.trace"
    if model == "semulith":
        assert budget is not None
        proc = subprocess.run(
            [*([str(ENGINE)] if ENGINE else ["cargo", "run", "--quiet", "-p", "semulith-cli", "--"]), "run", str(elf),
             f"--profile={PROFILE}", f"--steps={budget}", "--trace-stores"],
            capture_output=True, text=True, check=False)
        if proc.returncode != 0:
            raise Refusal(f"semulith run failed (rc={proc.returncode}):\n{proc.stderr}")
        return stores(proc.stdout.splitlines(), _SEMULITH_STORE, model)
    if model == "sail":
        subprocess.run(
            [str(SAIL), "--config-override",
             str((SAIL_CONFIGS.get(suite) or sail_config(PROFILE, suite)) if suite
                 else D.materialize_sail_override(ROOT, PROFILE)),
             "--inst-limit", str(budget or 10_000_000),
             "--trace-instr", "--trace-mem", "--trace-output", str(trace), str(elf)],
            capture_output=True, text=True, check=False)
        with trace.open() as lines:
            return stores(lines, _SAIL_STORE, model)
    if model == "spike":
        subprocess.run(
            [str(SPIKE), f"--isa={spike_isa(PROFILE, suite) if suite else PROFILES[PROFILE]['spike_isa']}",
             f"--priv={PROFILES[PROFILE]['spike_priv']}", "-l", "--log-commits",
             f"--log={trace}",
             f"--instructions={(budget or 10_000_000) + 5}", str(elf)],
            capture_output=True, text=True, check=False)
        with trace.open() as lines:
            return stores(lines, _SPIKE_STORE, model)
    raise AssertionError(model)


def first_mismatch(a: list[tuple[int, int]], b: list[tuple[int, int]],
                   names: tuple[str, str]) -> str | None:
    """None on agreement; the minimized discrepancy otherwise (EVD-02). The slot index
    names the RVTEST_SIGUPD ordinal — the testcase."""
    n = min(len(a), len(b))
    for i in range(n):
        if a[i] != b[i]:
            return (f"sigupd #{i}: {names[0]} stored 0x{a[i][1]:016x} at "
                    f"0x{a[i][0]:016x}, {names[1]} stored 0x{b[i][1]:016x} at "
                    f"0x{b[i][0]:016x}")
    if len(a) != len(b):
        return (f"LENGTH MISMATCH: {names[0]} wrote {len(a)} signature slot(s), "
                f"{names[1]} wrote {len(b)} — a shorter signature is not agreement")
    return None


def experiment(clang: str, lld: list[str], nm: str, name: str) -> dict:
    print(f"\n== {name} ==")
    elf = build(clang, lld, name)
    syms = symbols(nm, elf)
    lo, hi, tohost = syms["begin_signature"], syms["end_signature"], syms["tohost"]
    if TRAP_COUNTER not in syms:
        raise Refusal(f"{elf.name}: the ELF exports no {TRAP_COUNTER} — the traps the framework absorbs are unobservable")
    say(True, f"{name}: built",
        f"entry {syms['rvtest_entry_point']:#x}, signature [{lo:#x}, {hi:#x}) "
        f"({(hi - lo) // 8} slots incl. canaries/offsets), tohost {tohost:#x}")

    # sail first, WITH instruction tracing: its executed step count sets semulith's
    # budget (sail and spike self-terminate on the HTIF verdict; semulith's halt is a
    # store loop stopped only by the budget — a fixed budget would spin it into a
    # giant trace). The margin covers the halt loop. A budget too short cannot pass:
    # the run ends before it stores a verdict, and is refused by name (measured 2 short).
    sail_trace = OUT / f"{elf.stem}.sail.trace"
    suite = suite_of(name)
    sail_st = run_model("sail", elf, None, suite)
    spike_st = run_model("spike", elf, None, suite)
    sail_steps = sum(1 for line in sail_trace.read_text().splitlines()
                     if re.match(r"^\[\d+\]\s+\[\w+\]:", line.strip()))
    if sail_steps == 0:
        raise Refusal(f"{name}: sail executed no instruction — an unparseable trace "
                      f"is never an empty match")
    budget = sail_steps + 10_000
    semulith_st = run_model("semulith", elf, budget, suite)
    say(True, f"{name}: budgets", f"sail executed {sail_steps} steps; semulith ran "
        f"with a budget of {budget}")

    sigs = {}
    verdicts = {}
    for model, st in (("sail", sail_st), ("spike", spike_st),
                      ("semulith", semulith_st)):
        v, console = verdict(st, tohost)
        verdicts[model] = v
        sigs[model] = signature(st, lo, hi)
        say(v == 1, f"{name}: {model} HTIF verdict", console.strip().splitlines()[-1]
            if console else f"tohost <- {v}")

    # The evidence: semulith vs the SAIL-DERIVED signature (external tests, EVD-04 —
    # never a second opinion); the control: spike vs sail (the genuine differential).
    comparisons, taken = {}, 0
    if suite in ATOMIC_LATITUDE:
        sigs["spike"], taken = without_atomic_latitude(sigs["spike"], sigs["sail"])
        say(True, f"{name}: spike's misaligned atomics", f"{taken} report the address-misaligned cause where Sail reports the "
            "access fault (D-ATOMIC-MISALIGN's latitude); every other slot is compared as it stands")
    for left, right, key, label in (
            ("semulith", "sail", "signature", "semulith vs the Sail-derived signature"),
            ("spike", "sail", "control", "spike vs sail — the control pair")):
        mismatch = first_mismatch(sigs[left], sigs[right], (left, right))
        comparisons[key] = mismatch
        say(mismatch is None, f"{name}: {label}",
            f"{len(sigs[left])} slots agree" if mismatch is None else mismatch)
    # Every trap, absorbed ones included: semulith's stores to the trap counter against Sail's (P4-SYSTEM.22 slice f2).
    # Spike is not compared here: it implements the performance monitor registers the profile leaves out, so its boot
    # takes fewer traps than the profile's Sail configuration does, by design.
    counts = {model: counter_stores(st, syms[TRAP_COUNTER]) for model, st in (("sail", sail_st), ("semulith", semulith_st))}
    mismatch = counter_mismatch(counts["semulith"], counts["sail"], ("semulith", "sail"))
    say(mismatch is None, f"{name}: semulith vs sail — every trap, absorbed ones included",
        f"{len(counts['sail'])} trap-counter stores agree" if mismatch is None else mismatch)
    return {"file": f"{name}.S", "signature_slots": len(sigs["sail"]),
            "verdict_semulith": "pass" if verdicts["semulith"] == 1 else "fail",
            "verdict_sail": "pass" if verdicts["sail"] == 1 else "fail",
            "verdict_spike": "pass" if verdicts["spike"] == 1 else "fail",
            "signature": "agree" if comparisons["signature"] is None else "mismatch",
            "control": "agree" if comparisons["control"] is None else "mismatch", "latitude": taken}


def _worker(profile: str, configs: dict[str, Path], engine: Path | None) -> None:
    """A worker process starts from the module's defaults: give it the parent's unit, engine and the configurations it wrote."""
    global PROFILE, DUT, ENGINE
    PROFILE, DUT, ENGINE = profile, ROOT / f"profiles/{profile}/act4", engine
    SAIL_CONFIGS.update(configs)


def _captured(clang: str, lld: list[str], nm: str, name: str) -> tuple[dict | None, str, list[str], str]:
    """One file's experiment in a worker: (its row, what it printed, the checks that failed, its refusal or "")."""
    failures.clear()
    printed = io.StringIO()
    try:
        with contextlib.redirect_stdout(printed):
            row = experiment(clang, lld, nm, name)
    except Refusal as error:
        return None, printed.getvalue(), list(failures), str(error)
    return row, printed.getvalue(), list(failures), ""


def run_files(names: list[str], jobs: int, tools: tuple[str, list[str], str], run=_captured) -> Iterator[dict]:
    """Every file's row, in the order given, `jobs` files at a time. Each file's output prints whole, and its failed checks
    join `failures`. The first refusal in that order is raised, and the files not yet started are dropped."""
    SAIL_CONFIGS.update({s: sail_config(PROFILE, s) for s in dict.fromkeys(suite_of(n) for n in names)})
    with ProcessPoolExecutor(min(jobs, len(names)), initializer=_worker, initargs=(PROFILE, dict(SAIL_CONFIGS), ENGINE)) as pool:
        waiting = [pool.submit(run, *tools, name) for name in names]
        for future in waiting:
            row, printed, failed, refusal = future.result()
            print(printed, end="", flush=True)
            failures.extend(failed)
            if refusal:
                pool.shutdown(wait=False, cancel_futures=True)
                raise Refusal(refusal)
            yield row


def rerun_command(profile: str, selected: list[str]) -> str:
    """The command that re-records this campaign as the record holds it. It names `--suites` whenever the selection is
    not the default, so following a record's own re-run line runs every suite the record covers: without it, the run
    is suite I alone, and rv64gc-lab-v0's 318-test record came back with 51 rows (P4-SYSTEM.20 g brief)."""
    suites = "" if tuple(selected) == DEFAULT_SUITES else f" --suites {','.join(selected)}"
    return f"scripts/run_act4_campaign.py --profile {profile}{suites} --record"


def self_test() -> int:
    """RED/GREEN controls for the extractor and the comparator — a campaign that has
    only ever said AGREE is not known to disagree (the `NO CONTROL` doctrine)."""
    npass = nfail = 0

    def arm(name: str, ok: bool, want_sub: str, detail: str) -> None:
        nonlocal npass, nfail
        if ok and want_sub in detail:
            npass += 1
        else:
            nfail += 1
            print(f"run_act4_campaign self-test MISS: {name} "
                  f"(ok={ok}, detail={detail!r})", file=sys.stderr)

    sig = [(0x1000 + 8 * i, 0xA000 + i) for i in range(4)]
    arm("GREEN identical signatures", (m := first_mismatch(sig, sig, ("a", "b"))) is None,
        "", m or "")
    arm("RED   a wrong value is caught at its ordinal",
        (m := first_mismatch(sig, sig[:2] + [(0x1010, 0xDEAD)] + sig[3:], ("a", "b"))) is not None,
        "sigupd #2", m or "")
    arm("RED   a shorter signature is not agreement",
        (m := first_mismatch(sig, sig[:3], ("a", "b"))) is not None,
        "LENGTH MISMATCH", m or "")

    tohost = 0x2000
    pass_seq = sig + [(tohost, 1), (tohost + 4, 0)]
    console_then_fail = (sig + [(tohost, 0x52), (tohost + 4, 0x01010000),
                                (tohost, 3), (tohost + 4, 0)])
    v, _ = verdict(pass_seq, tohost)
    arm("GREEN the pass verdict is read", v == 1, "", f"v={v}")
    v, con = verdict(console_then_fail, tohost)
    arm("GREEN a console byte is not a verdict; the fail verdict follows it",
        v == 3 and con == "R", "", f"v={v} console={con!r}")
    try:
        verdict(sig, tohost)
        arm("RED   no verdict pair refuses", False, "", "no refusal")
    except Refusal as exc:
        arm("RED   no verdict pair refuses", True, "no HTIF verdict", str(exc))
    arm("RED   a store-less trace refuses", True, "no store crossings",
        _refused(lambda: stores([], _SAIL_STORE, "sail")))

    # The record's re-run line runs what the record holds (P4-SYSTEM.20 g1).
    every = list(SUITES)
    line = rerun_command("rv64gc-lab-v0", every)
    arm("RED   a record of every suite names them all in its re-run line", f"--suites {','.join(every)}" in line,
        "--record", line)
    line = rerun_command("rv64i-lab-v0", list(DEFAULT_SUITES))
    arm("GREEN the default suite's re-run line needs no --suites", "--suites" not in line,
        "--profile rv64i-lab-v0 --record", line)

    # A suite's own reference configuration (P4-SYSTEM.22 slice e): Zicntr's Sail overlay enables Zicntr with a CLINT, every
    # other suite runs the profile override unchanged, and an overlay that changes nothing is refused, never run silently.
    counters = json.loads(sail_config("rv64gc-lab-v0", "Zicntr").read_text())
    arm("GREEN the Zicntr suite's Sail configuration implements Zicntr, with a CLINT",
        counters["extensions"]["Zicntr"] == {"supported": True} and counters["platform"]["clint"]["supported"] is True,
        "", json.dumps(counters["platform"]["clint"]))
    plain = sail_config("rv64gc-lab-v0", "I")
    arm("GREEN every other suite runs the profile override itself",
        plain == D.materialize_sail_override(ROOT, "rv64gc-lab-v0") and spike_isa("rv64gc-lab-v0", "I") == "rv64gc",
        "", str(plain))
    SUITE_REFERENCE[("rv64gc-lab-v0", "I")] = {"sail_overlay": {"extensions": []}}
    try:
        arm("RED   an overlay that changes nothing is refused", True, "changes nothing",
            _refused(lambda: sail_config("rv64gc-lab-v0", "I")))
    finally:
        del SUITE_REFERENCE[("rv64gc-lab-v0", "I")]

    # The privileged layout (P4-SYSTEM.22 slice f1): a privileged file ends its suite's name at the first `_` and lives under
    # tests/priv/, its MARCH names `${XLEN}`, and a suite outside the campaign still refuses by name.
    named = {n: _answer(lambda n=n: suite_of(n)) for n in ("Sv_sv39_VA_all_ones_Smode-00",
                                                           "ExceptionsSvZaamoSm_sv39_medeleg_Zaamo_Smode-00",
                                                           "Zaamo-amoadd.d-00", "D-fcvt.l.d-00")}
    arm("RED   a privileged file's suite is its stem up to the first `_`, an unprivileged one's up to the first `-`",
        named == {"Sv_sv39_VA_all_ones_Smode-00": "Sv", "ExceptionsSvZaamoSm_sv39_medeleg_Zaamo_Smode-00": "ExceptionsSvZaamoSm",
                  "Zaamo-amoadd.d-00": "Zaamo", "D-fcvt.l.d-00": "D"}, "", str(named))
    arm("RED   a privileged suite's path is under tests/priv/, an unprivileged one's under tests/rv64i/",
        (suite_path("Svbare"), suite_path("ExceptionsSv"), suite_path("I")) == ("tests/priv/Svbare", "tests/priv/ExceptionsSv",
                                                                                 "tests/rv64i/I"), "", suite_path("Svbare"))
    arm("GREEN every privileged suite is one this campaign may run", PRIVILEGED <= SUITES.keys(), "",
        str(sorted(PRIVILEGED - SUITES.keys())))
    march = _answer(lambda: resolve_march("rv${XLEN}i_zicsr_zifencei", 64, "t"))
    arm("RED   `${XLEN}` in MARCH resolves to the unit's XLEN", march == "rv64i_zicsr_zifencei", "", march)
    arm("RED   any other placeholder in MARCH refuses", True, "unresolved placeholder",
        _refused(lambda: resolve_march("rv${FLEN}i", 64, "t")))
    arm("RED   a file of a suite outside the campaign refuses by its suite's name", True, "no suite named 'Misalign'",
        _refused(lambda: suite_of("Misalign-lh-00")))

    # Every trap, absorbed ones included (P4-SYSTEM.22 slice f2): the counter's stores are compared, a store beside it is not
    # one, and one more absorbed trap is caught with both counts named.
    ctr = 0x3000
    trace = [(ctr, 1), (0x2FF8, 7), (ctr, 2), (ctr + 8, 9), (ctr, 0)]
    arm("RED   only stores into the trap counter's doubleword are its stores", counter_stores(trace, ctr) ==
        [(ctr, 1), (ctr, 2), (ctr, 0)], "", str(counter_stores(trace, ctr)))
    same = counter_stores(trace, ctr)
    arm("GREEN the same trap-counter stores agree", counter_mismatch(same, same, ("a", "b")) is None, "", "")
    extra = [(ctr, 1), (ctr, 2), (ctr, 3), (ctr, 0)]
    arm("RED   one more absorbed trap is caught, with both counts", (m := counter_mismatch(extra, same, ("a", "b"))) is not None,
        "a stored to rvtest_trap_count 4 time(s), b 3", m or "")

    # The control pair's one named latitude (P4-SYSTEM.22 slice f4): a misaligned atomic's cause, and nothing near it.
    sail_trap = [(0x0, 0xc000661), (0x8, 7), (0x10, 0x80000314), (0x18, 0x140006002)]
    def with_slot(i, value):
        return [*sail_trap[:i], (sail_trap[i][0], value), *sail_trap[i + 1:]]
    arm("GREEN spike's address-misaligned cause for a misaligned atomic reads as Sail's access fault",
        without_atomic_latitude(with_slot(1, 6), sail_trap) == (sail_trap, 1), "", "")
    for what, spike_trap, sail_side in (
            ("another cause", with_slot(1, 5), sail_trap),
            ("the load's cause for the store's", with_slot(1, 4), sail_trap),
            ("an epc that differs too", [*with_slot(1, 6)[:2], (0x10, 0x80000318), sail_trap[3]], sail_trap),
            ("a tval that differs too", [*with_slot(1, 6)[:3], (0x18, 0x140006001)], sail_trap),
            ("an aligned tval", [*with_slot(1, 6)[:3], (0x18, 0x140006000)], with_slot(3, 0x140006000)),
            ("Sail's side taking spike's choice", sail_trap, with_slot(1, 6))):
        arm(f"RED   {what} stays a mismatch", without_atomic_latitude(spike_trap, sail_side) == (spike_trap, 0)
            and first_mismatch(spike_trap, sail_side, ("spike", "sail")) is not None, "", "")

    plain, took = {"file": "I-add-00.S", "latitude": 0}, {"file": "ExceptionsSvZaamo_x_Smode-00.S", "latitude": 2}
    arm("GREEN a record that used no latitude and no privileged suite says nothing of either", reference_notes([plain]) == "", "", "")
    arm("RED   a record names each file whose causes were read as Sail's, and how many", "In 1 file(s)" in (n := reference_notes([plain, took]))
        and "with 2 such causes" in n and "ExceptionsSvZaamo_x_Smode-00.S 2" in n and "Svbare" in n, "", n)

    # Files in parallel (P4-SYSTEM.22 slice f3): rows keep the order given whichever file ends first, a file's failed checks
    # reach the campaign's, and a refusal in a worker is the campaign's refusal.
    with contextlib.redirect_stdout(io.StringIO()) as printed:
        rows = list(run_files(["I-slow-00", "I-fast-00"], 2, ("", [], ""), _synthetic))
    arm("RED   rows and output keep the order given, not the order files end in",
        [r["file"] for r in rows] == ["I-slow-00", "I-fast-00"] and printed.getvalue() == "ran I-slow-00\nran I-fast-00\n",
        "", f"{rows} {printed.getvalue()!r}")
    with contextlib.redirect_stdout(io.StringIO()):
        list(run_files(["I-fast-00", "I-bad-00"], 2, ("", [], ""), _synthetic))
    arm("RED   a check that fails in a worker fails the campaign", failures == ["I-bad-00: check"], "", str(failures))
    failures.clear()
    arm("RED   a refusal in a worker is the campaign's refusal", True, "I-gone-00 refused",
        _refused(lambda: list(run_files(["I-gone-00"], 2, ("", [], ""), _synthetic))))

    print(f"run_act4_campaign --self-test: {npass} pass / {nfail} fail")
    return 0 if nfail == 0 else 1


def _synthetic(_clang: str, _lld: list[str], _nm: str, name: str) -> tuple[dict | None, str, list[str], str]:
    """A stand-in for `_captured` in the self-test's worker processes: no tool runs."""
    if name == "I-slow-00":
        time.sleep(0.5)
    if name == "I-gone-00":
        return None, "", [], f"{name} refused"
    return {"file": name}, f"ran {name}\n", [f"{name}: check"] if name == "I-bad-00" else [], ""


def _refused(fn) -> str:
    try:
        fn()
    except Refusal as exc:
        return str(exc)
    return ""


def _answer(fn) -> str:
    """fn's value, or its refusal named as one: an arm whose subject refuses misses by name instead of ending the self-test."""
    try:
        return fn()
    except Refusal as exc:
        return f"REFUSED: {exc}"


def reference_notes(results: list[dict]) -> str:
    """What a record's rows rest on beyond the plain comparison, said in its note: every cause read as Sail's, by file, and
    the privileged suites' Sail configuration. Empty for a record that used neither."""
    taken = [(r["file"], r["latitude"]) for r in results if r.get("latitude")]
    note = ""
    if taken:
        note += (f" In {len(taken)} file(s) spike reports a misaligned atomic as address-misaligned (cause 4 or 6) where Sail and"
                 " semulith report an access fault (5 or 7), a choice the architecture leaves open (D-ATOMIC-MISALIGN): their"
                 f" control rows agree with {sum(n for _, n in taken)} such causes read as Sail's, every other word compared as it"
                 f" stands: {', '.join(f'{f} {n}' for f, n in taken)}.")
    if any(suite_of(r["file"]) in PRIVILEGED for r in results):
        note += (" The privileged suites ran with Svbare declared to Sail, as state.sexp declares satp's Bare MODE; the profile's"
                 " Sail override does not declare it yet.")
    return note


def write_record(results: list[dict], clang: str, lld: list[str]) -> Path:
    """Emit the campaign dossier `profiles/<unit>/act4.sexp` from the MEASURED rows —
    a recorded experiment (schema `schema/act4.sexp`; the `run` counts re-derived from
    the rows here so the dossier never carries a number its rows contradict)."""
    compiler = subprocess.run([clang, "--version"], capture_output=True, text=True,
                              check=True).stdout.splitlines()[0]
    linker = subprocess.run([*lld, "--version"], capture_output=True, text=True,
                            check=True).stdout.splitlines()[0]
    passed = sum(1 for r in results
                 if r["verdict_semulith"] == r["verdict_sail"] == r["verdict_spike"]
                 == "pass" and r["signature"] == r["control"] == "agree")
    rows = []
    for r in results:
        rows.append(
            f'  (test (file "{r["file"]}") (signature_slots {r["signature_slots"]})\n'
            f'        (verdict_semulith "{r["verdict_semulith"]}") '
            f'(verdict_sail "{r["verdict_sail"]}") (verdict_spike "{r["verdict_spike"]}")\n'
            f'        (signature "{r["signature"]}") (control "{r["control"]}"))')
    import datetime
    doc = f"""(comment "GENERATED by scripts/run_act4_campaign.py --record from a live three-way run."
         "Canonical inputs: the pinned sparse clone (suite.pin), the DUT-side pieces"
         " profiles/{PROFILE}/act4/ (its rvtest_config.h by scripts/gen_act4_config.py), the pinned reference binaries (references.sexp)."
         " The inputs are untracked by design: this is a RECORDED experiment — the commit"
         " gate checks shape and internal consistency (RECORD-SCHEMA rule 13), never"
         " re-execution. Re-run: scripts/fetch_act4.sh && python3"
         " {rerun_command(PROFILE, SELECTED)}.")
(act4-campaign
  (profile "{PROFILE}")
  (suite (origin "https://github.com/riscv/riscv-arch-test") (branch "act4")
         (pin "{ACT4_PIN}")
         (sparse_paths "tests/env"){"".join(f' (sparse_paths "{suite_path(s)}")' for s in SELECTED)}
         (sparse_paths "config"))
  (toolchain (compiler "{compiler}") (linker "{linker}"))
  (run (date "{datetime.date.today().isoformat()}") (tests {len(results)})
       (signature_slots {sum(r["signature_slots"] for r in results)})
       (verdicts "{passed} pass / {len(results) - passed} fail"))
  (evidence_note "External tests with Sail-derived expectations — ACT derives its expected results from a configured Sail model, so agreement with sail-riscv is one semantics answering twice (EVD-04; the shared ancestry is the recorded independence row in references.sexp). spike vs sail is the control pair: the genuine differential. A slot is one RVTEST_SIGUPD result word, read from the store trace's writes into [begin_signature, end_signature). Each row also had semulith's stores to rvtest_trap_count, which every trap handler increments, equal Sail's, so no trap the framework absorbs outside the signature differs; spike is not compared there, since it implements the performance monitor registers the profile leaves out.{reference_notes(results)}")
{chr(10).join(rows)})
"""
    out = ROOT / f"profiles/{PROFILE}/act4.sexp"
    out.write_text(doc)
    return out


def main(argv: list[str]) -> int:
    global PROFILE, DUT, ENGINE
    names = argv[1:]
    if "--profile" in names:
        at = names.index("--profile")
        if at + 1 >= len(names) or names[at + 1] not in PROFILES:
            print(f"run_act4_campaign: --profile needs one of {sorted(PROFILES)}", file=sys.stderr)
            return 2
        PROFILE = names[at + 1]
        DUT = ROOT / f"profiles/{PROFILE}/act4"
        del names[at:at + 2]
    global SELECTED
    if "--suites" in names:
        at = names.index("--suites")
        chosen = names[at + 1].split(",") if at + 1 < len(names) else []
        if not chosen or any(s not in SUITES for s in chosen) or len(set(chosen)) != len(chosen):
            print(f"run_act4_campaign: --suites wants distinct names among {', '.join(SUITES)}", file=sys.stderr)
            return 2
        SELECTED = chosen
        del names[at:at + 2]
    jobs = DEFAULT_JOBS
    if "--jobs" in names:
        at = names.index("--jobs")
        if at + 1 >= len(names) or not re.fullmatch(r"[1-9][0-9]?", names[at + 1]):
            print("run_act4_campaign: --jobs wants a number of files to run at once, 1 to 99", file=sys.stderr)
            return 2
        jobs = int(names[at + 1])
        del names[at:at + 2]
    if names == ["--self-test"]:
        return self_test()
    record = False
    if "--record" in names:
        names.remove("--record")
        record = True
    if names in (["--all"], ["--list"]) or record:
        try:
            require()
            every = applicable(PROFILE, SELECTED)
        except Refusal as exc:
            print(f"run_act4_campaign: REFUSED — {exc}", file=sys.stderr)
            return 2
        if not every:
            print(f"run_act4_campaign: no file of the suites {','.join(SELECTED)} applies to {PROFILE}", file=sys.stderr)
            return 2
        if names == ["--list"]:
            print("\n".join(every))
            return 0
        if names == ["--all"] or (record and not names):
            names = every
        if record and names != every:
            print("run_act4_campaign: --record requires every applicable file of each selected suite (--all) — a "
                  "partial record would masquerade as the campaign", file=sys.stderr)
            return 2
    if not names:
        names = ["I-add-00"]
    print(f"the ACT4 external campaign for {PROFILE} "
          f"(pinned riscv-arch-test {ACT4_PIN[:12]}…, suites {','.join(SELECTED)}, {len(names)} test file(s))")
    results = []
    try:
        require()
        clang, lld, nm = toolchain()
        require_config(names)
        (ROOT / "target/tmp").mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(prefix="act4-campaign.", dir=ROOT / "target/tmp") as scratch:
            ENGINE = EngineCopy.private_engine(Path(scratch))
            results.extend(run_files(names, jobs, (clang, lld, nm)))
    except EngineCopy.EngineUnbuilt as exc:
        print(f"run_act4_campaign: REFUSED — the engine did not build {exc}", file=sys.stderr)
        return 2
    except Refusal as exc:
        print(f"run_act4_campaign: REFUSED — {exc}", file=sys.stderr)
        return 2
    print()
    if failures:
        print(f"run_act4_campaign: FAILED ({len(failures)} check(s)): "
              f"{', '.join(failures)}", file=sys.stderr)
        return 1
    print("run_act4_campaign: ok — every verdict is pass and every signature agrees "
          "(semulith vs the Sail-derived expectations; spike vs sail, the control), and semulith took Sail's traps")
    if record:
        out = write_record(results, clang, lld)
        print(f"run_act4_campaign: recorded {out.relative_to(ROOT)} "
              f"({len(results)} test rows)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))

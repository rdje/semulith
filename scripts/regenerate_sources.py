#!/usr/bin/env python3
"""Write the generated files that builds, tests and books read (GEN-UNTRACK.5 to .8): the step that runs before the build.

First the ten definition fragments, definitions/riscv/*.sexp, which scripts/gen_fragments.py writes from the opcode tables
acquired from one pinned upstream commit (GEN-UNTRACK.7 b). They come first because the profiles' encodings compose them,
so the crates' generated sources read them. The generator checks every table against the ledgers' pins before reading
it; without the acquisition it stops, naming `make refs` (network, once), and nothing is installed. The fragments are
installed whole or not at all, before the next stage runs.

Then the 42 owned rv64gc expectation records, profiles/rv64gc-lab-v0/guests/<guest>.expected.sexp, which
scripts/gen_owned_expectations.py writes from the guests' tracked sources through the pinned spec-side author (GEN-UNTRACK.8
a). They come second because the author's assembler reads the GC encoding, which composes the fragments, and before the
crates' files because gen_guests.py composes them into the guests' module. They too are installed whole or not at all.

Then the files that the crates compile or read are written by eight generators, one invocation each, from tracked inputs only
(the profiles' encoding, state and guest descriptors, the arithmetic module, and the generators' own modules; measured
2026-11-30, target/gen-untrack/gu0032 and gu0033):

  crates/semulith-core/src/definition{,_rv64gc,_e31,_hazard3}.rs   scripts/gen_definition.py
  crates/semulith-core/src/state{,_rv64gc,_e31,_hazard3}.rs        scripts/gen_state.py
  crates/semulith-armv6m/src/definition.rs                         scripts/gen_thumb.py
  crates/semulith-armv7m/src/definition.rs                         scripts/gen_thumb2.py
  crates/semulith-avr/src/definition.rs                            scripts/gen_avr.py
  crates/semulith-verify/src/guests{,_rv64gc,_e31,_hazard3}.rs     scripts/gen_guests.py
  crates/semulith-core/src/fp/tests/vectors.rs, fixtures.txt       scripts/gen_fp_vectors.py
  crates/semulith-verify/src/m_vectors/vectors.txt                 scripts/gen_m_vectors.py

With them, each arch-test unit's description of itself to the framework, which scripts/run_act4_campaign.py compiles the
tests under (P4-SYSTEM.22 slice f3); no crate reads it, and no doctrine compares it: the runner refuses a stale one.

  profiles/<unit>/act4/rvtest_config.h                             scripts/gen_act4_config.py

Each of the crates' invocations passes the arguments its doctrine driver passes (DEF-GEN, STATE-GEN, GUEST-GEN, FP-VECTORS,
M-VECTORS), so a file written here is the file the doctrine compares with its generator: an invocation that drifted
from its driver is refused there. None of them reads another's output.

Then each board, which declares itself by profiles/<board>/board.sexp as both of its generators discover it (GEN-UNTRACK.6,
measured target/gen-untrack/gu0035). An xtask test reads two of its outputs, and the board's unit book includes two:

  profiles/<board>/composition.sexp, requirements.sexp, contract-obligations.sexp,
    sources.sexp, encoding.sexp, hardware.sexp, map.md, map.rs,
    probes.rs for a board with probes/                                scripts/gen_board.py (BOARD-GEN)
  profiles/<board>/platform.sexp                                      scripts/gen_platform.py (PLATFORM-GEN)

Both generators write the board's path into what they emit, so each reads the board's own directory and only its output
directory moves into scratch. gen_platform.py reads one of gen_board.py's outputs from that directory, the composed
obligations, so it runs in a second stage after the boards' artifacts are installed.

Last, the self-test fixtures that copy generated files (GEN-UNTRACK.9): scripts/write_fixture_copies.py writes each row of
scripts/fixtures/generated-copies.tsv from its live file, which an earlier stage wrote, only while the live digest equals
the row's pin, and refuses by name otherwise. A refusal leaves every earlier stage installed and names the row.
After them, GUEST-GEN's frozen owned records (GEN-UNTRACK.9 c): scripts/write_frozen_owned.py derives each from its frozen
guest source with the pinned deriver under DEF-GEN's frozen encoding, which composes the fragment copies just installed,
and writes it only when its digest equals its pin in scripts/fixtures/guest-gen/owned-records.tsv. In the same stage, the
golden snapshots four generator self-tests compare with (GEN-UNTRACK.9 e): scripts/write_fixture_snapshots.py runs each
generator on its family's frozen inputs and writes the snapshot only when its digest equals its pin.
The history seals' navigation stubs (GEN-UNTRACK.10): scripts/write_history_stubs.py derives each from its authenticated
seal with the seal's own reader and writes it only when it equals the pin the seal's descriptor holds.

Each generator writes into a scratch directory under target/tmp, and a file is installed (by rename, so a reader never
sees half of one) only when it is missing or its bytes differ. A current file keeps its modification time, so cargo,
which fingerprints a path dependency's sources by that time, recompiles nothing after a run that changed nothing:
`make check` and `make test` run this step first. The first stage, the crates' files and the boards' artifacts, is
installed whole or not at all: gen_definition.py pins the state descriptor by digest, so half an update could pair a
fresh pin with a stale module. If the second stage fails, the first stays installed and the step says so: the platform
export is then missing or stale, and PLATFORM-GEN names it. The bytes are identical under Python 3.11, 3.12 and 3.14 (measured).

  python3 -B scripts/regenerate_sources.py           write every generated file missing or stale (`make sources`)
  python3 -B scripts/regenerate_sources.py --list    print each file and the command that writes it

Exit: 0 every file current; 1 a generator failed, its output shown, and its stage not installed (the stages before it
stay installed, and the step says so).
"""
from __future__ import annotations

import argparse
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parent.parent
CORE = "crates/semulith-core/src"
ARMV6M = "crates/semulith-armv6m/src"
ARMV7M = "crates/semulith-armv7m/src"
AVR = "crates/semulith-avr/src"
VERIFY = "crates/semulith-verify/src"
RV64I = "profiles/rv64i-lab-v0"
RV64GC = "profiles/rv64gc-lab-v0"
E31 = "profiles/e31-lab-v0"
HAZARD3 = "profiles/hazard3-lab-v0"
FRAGMENT_GENERATOR = "scripts/gen_fragments.py"
OWNED_GENERATOR = "scripts/gen_owned_expectations.py"
# The 32-bit units and the authors of every record of their guests (MCU-FE310.1, MCU-RP2350.1)
NARROW = ((E31, "scripts/derive_e31_expectations.py"), (HAZARD3, "scripts/derive_hazard3_expectations.py"))
BOARD_GENERATOR = "scripts/gen_board.py"
FROZEN_BOARDS = "generated/frozen-boards"
PLATFORM_GENERATOR = "scripts/gen_platform.py"
COPIES_WRITER = "scripts/write_fixture_copies.py"
OWNED_WRITER = "scripts/write_frozen_owned.py"
SNAPSHOT_WRITER = "scripts/write_fixture_snapshots.py"
STUB_WRITER = "scripts/write_history_stubs.py"

# The crates' files and the arch-test configuration headers: (the generator and its fixed arguments, then each output as
# (the flag that names it, its path)), in `--list` order. scripts/gate_report.py counts these as held where they are
# present (`_tracked`): the gate records cover two of the crates' files by path, and each header with its act4/ folder.
SOURCES: tuple[tuple[tuple[str, ...], tuple[tuple[str, str], ...]], ...] = (
    (("scripts/gen_definition.py", "--encoding", f"{RV64I}/encoding.sexp", "--state", f"{RV64I}/state.sexp"),
     (("--out", f"{CORE}/definition.rs"),)),
    (("scripts/gen_definition.py", "--encoding", f"{RV64GC}/encoding.sexp", "--state", f"{RV64GC}/state.sexp"),
     (("--out", f"{CORE}/definition_rv64gc.rs"),)),
    (("scripts/gen_definition.py", "--encoding", f"{E31}/encoding.sexp", "--state", f"{E31}/state.sexp"),
     (("--out", f"{CORE}/definition_e31.rs"),)),
    (("scripts/gen_definition.py", "--encoding", f"{HAZARD3}/encoding.sexp", "--state", f"{HAZARD3}/state.sexp"),
     (("--out", f"{CORE}/definition_hazard3.rs"),)),
    (("scripts/gen_thumb.py",), (("--out", f"{ARMV6M}/definition.rs"),)),
    (("scripts/gen_thumb2.py",), (("--out", f"{ARMV7M}/definition.rs"),)),
    (("scripts/gen_avr.py",), (("--out", f"{AVR}/definition.rs"),)),
    (("scripts/gen_state.py", "--state", f"{RV64I}/state.sexp", "--arith", f"{CORE}/arith.rs"),
     (("--out", f"{CORE}/state.rs"),)),
    (("scripts/gen_state.py", "--state", f"{RV64GC}/state.sexp", "--arith", f"{CORE}/arith.rs"),
     (("--out", f"{CORE}/state_rv64gc.rs"),)),
    (("scripts/gen_state.py", "--state", f"{E31}/state.sexp", "--arith", f"{CORE}/arith.rs"),
     (("--out", f"{CORE}/state_e31.rs"),)),
    (("scripts/gen_state.py", "--state", f"{HAZARD3}/state.sexp", "--arith", f"{CORE}/arith.rs"),
     (("--out", f"{CORE}/state_hazard3.rs"),)),
    (("scripts/gen_guests.py", "--encoding", f"{RV64I}/encoding.sexp", "--guests-dir", f"{RV64I}/guests"),
     (("--out", f"{VERIFY}/guests.rs"),)),
    (("scripts/gen_guests.py", "--encoding", f"{RV64GC}/encoding.sexp", "--guests-dir", f"{RV64GC}/guests",
      "--image-format", "bytes"),
     (("--out", f"{VERIFY}/guests_rv64gc.rs"),)),
    (("scripts/gen_guests.py", "--encoding", f"{E31}/encoding.sexp", "--guests-dir", f"{E31}/guests",
      "--image-format", "bytes", "--types-from", "crate::guests_rv64gc"),
     (("--out", f"{VERIFY}/guests_e31.rs"),)),
    (("scripts/gen_guests.py", "--encoding", f"{HAZARD3}/encoding.sexp", "--guests-dir", f"{HAZARD3}/guests",
      "--image-format", "bytes", "--types-from", "crate::guests_rv64gc"),
     (("--out", f"{VERIFY}/guests_hazard3.rs"),)),
    (("scripts/gen_fp_vectors.py",),
     (("--out", f"{CORE}/fp/tests/vectors.rs"), ("--fixtures-out", f"{CORE}/fp/tests/fixtures.txt"))),
    (("scripts/gen_m_vectors.py",),
     (("--out", f"{VERIFY}/m_vectors/vectors.txt"),)),
    *((("scripts/gen_act4_config.py", "--profile", Path(unit).name), (("--out", f"{unit}/act4/rvtest_config.h"),))
      for unit in (RV64I, RV64GC)),
)


class Job:
    """One generator invocation: the command, its arguments that point its outputs into `scratch`, and each output as
    (where the generator writes it in scratch, where it is installed)."""

    def __init__(self, shown: list[str], redirect: list[str], outputs: list[tuple[Path, Path]]):
        self.shown, self.redirect, self.outputs = shown, redirect, outputs


def fragments() -> list[str]:
    """The definition fragments' paths, read from their generator: the one list of them."""
    scripts = str(ROOT / "scripts")
    if scripts not in sys.path:
        sys.path.insert(0, scripts)
    import gen_fragments  # noqa: E402 — FRAGMENTS names each output
    return [row[0] for row in gen_fragments.FRAGMENTS]


def owned_expectations() -> list[str]:
    """The owned expectation records' paths, read from their generator: the one list of them."""
    scripts = str(ROOT / "scripts")
    if scripts not in sys.path:
        sys.path.insert(0, scripts)
    import gen_owned_expectations  # noqa: E402 — owned() names each output
    return gen_owned_expectations.owned()


def covered() -> list[str]:
    """The generated files the gate records cover by path (scripts/gate_report.py `_tracked` counts each one present):
    the crates' sources, the arch-test configuration headers and the definition fragments."""
    return [path for _, outputs in SOURCES for _, path in outputs] + fragments()


def boards() -> list[str]:
    """Every board directory, relative to the root, discovered as gen_board.py and gen_platform.py discover them."""
    return sorted(p.parent.relative_to(ROOT).as_posix() for p in (ROOT / "profiles").glob("*/board.sexp"))


def board_artifacts(board: str) -> tuple[tuple[str, ...], str]:
    """One board's artifact names, read from the generators themselves: gen_board.py's, then gen_platform.py's one."""
    scripts = str(ROOT / "scripts")
    if scripts not in sys.path:
        sys.path.insert(0, scripts)
    import gen_board  # noqa: E402 — the one list of the board's artifacts
    import gen_platform  # noqa: E402 — and the platform export's name
    return gen_board.artifacts(ROOT / board), gen_platform.ARTIFACT


def fixture_copies() -> list[str]:
    """The fixtures that copy generated files, read from their manifest through their writer: the one list of them."""
    scripts = str(ROOT / "scripts")
    if scripts not in sys.path:
        sys.path.insert(0, scripts)
    import write_fixture_copies  # noqa: E402 — rows() reads the manifest
    return [row["fixture"] for row in write_fixture_copies.rows(ROOT) if row["step"] == "sources"]


def frozen_boards() -> dict[str, list[str]]:
    """The frozen boards some fixture copies compose from (P5-BOARD.13): each board's directory and the artifacts the
    copies' manifest names under FROZEN_BOARDS. The self-tests keep judging the frozen board when the live one moves."""
    scripts = str(ROOT / "scripts")
    if scripts not in sys.path:
        sys.path.insert(0, scripts)
    import write_fixture_copies  # noqa: E402 — rows() reads the manifest
    found: dict[str, list[str]] = {}
    for row in write_fixture_copies.rows(ROOT):
        if row["live"].startswith(f"{FROZEN_BOARDS}/"):
            name, artifact = row["live"].removeprefix(f"{FROZEN_BOARDS}/").split("/")
            found.setdefault(name, []).append(artifact)
    return found


def narrow_expectations(unit: str) -> list[str]:
    """The records of a 32-bit unit's guests: one beside each tracked guest."""
    return [guest.with_suffix(".expected.sexp").relative_to(ROOT).as_posix()
            for guest in sorted((ROOT / unit / "guests").glob("*.s"))]


def frozen_owned_records() -> list[str]:
    """GUEST-GEN's frozen owned records, read from their manifest through their writer: the one list of them."""
    scripts = str(ROOT / "scripts")
    if scripts not in sys.path:
        sys.path.insert(0, scripts)
    import write_frozen_owned  # noqa: E402 — rows() reads the manifest
    return [record for record, _ in write_frozen_owned.rows(ROOT)]


def fixture_snapshots() -> list[str]:
    """The golden snapshots, read from their manifest through their writer: the one list of them."""
    scripts = str(ROOT / "scripts")
    if scripts not in sys.path:
        sys.path.insert(0, scripts)
    import write_fixture_snapshots  # noqa: E402 — rows() reads the manifest
    return [snapshot for snapshot, _ in write_fixture_snapshots.rows(ROOT)]


def history_stubs() -> list[str]:
    """The history seals' navigation stubs, read from their writer: the one list of them (GEN-UNTRACK.10)."""
    scripts = str(ROOT / "scripts")
    if scripts not in sys.path:
        sys.path.insert(0, scripts)
    import write_history_stubs  # noqa: E402 — paths() reads the seals' readers' constants
    return write_history_stubs.paths()


def stages(scratch: Path) -> tuple[list[Job], list[Job], list[Job], list[Job], list[Job], list[Job]]:
    """The fragments' stage (with the history seals' navigation stubs, GEN-UNTRACK.10), the owned expectations'
    stage, the first (the crates' files, then each board's artifacts and each frozen board's), the second (each board's platform export),
    the fixture copies' stage, which copies outputs of the others, and the frozen owned records' stage, which reads
    the copies."""
    out = scratch / "fragments"
    zero = [Job(["python3", "-B", FRAGMENT_GENERATOR], [FRAGMENT_GENERATOR, "--out-dir", str(out)],
                [(out / path, ROOT / path) for path in fragments()])]
    out = scratch / "history-stubs"
    zero.append(Job(["python3", "-B", STUB_WRITER], [STUB_WRITER, "--out-dir", str(out)],
                    [(out / path, ROOT / path) for path in history_stubs()]))
    out = scratch / "owned"
    owned = [Job(["python3", "-B", OWNED_GENERATOR], [OWNED_GENERATOR, "--out-dir", str(out)],
                 [(out / path, ROOT / path) for path in owned_expectations()]),
             *(Job(["python3", "-B", author], [author, "--out-dir", str(out)],
                   [(out / path, ROOT / path) for path in narrow_expectations(unit)]) for unit, author in NARROW)]
    first: list[Job] = []
    for index, (command, outputs) in enumerate(SOURCES):
        fresh = [(scratch / f"{index}-{Path(path).name}", ROOT / path) for _, path in outputs]
        first.append(Job(["python3", "-B", *command, *(word for pair in outputs for word in pair)],
                         [*command, *(word for (flag, _), (temporary, _) in zip(outputs, fresh)
                                      for word in (flag, str(temporary)))], fresh))
    second: list[Job] = []
    for index, board in enumerate(boards()):
        artifacts, export = board_artifacts(board)
        out = scratch / f"board-{index}"
        first.append(Job(["python3", "-B", BOARD_GENERATOR, "--board-dir", board],
                         [BOARD_GENERATOR, "--board-dir", board, "--out-dir", str(out)],
                         [(out / name, ROOT / "generated" / board / name) for name in artifacts]))
        out = scratch / f"platform-{index}"
        second.append(Job(["python3", "-B", PLATFORM_GENERATOR, "--board-dir", board],
                          [PLATFORM_GENERATOR, "--board-dir", board, "--out-dir", str(out)],
                          [(out / export, ROOT / "generated" / board / export)]))
    for index, (name, artifacts) in enumerate(sorted(frozen_boards().items())):
        board, out = f"scripts/fixtures/{name}", scratch / f"frozen-board-{index}"
        first.append(Job(["python3", "-B", BOARD_GENERATOR, "--board-dir", board, "--out-dir", f"{FROZEN_BOARDS}/{name}"],
                         [BOARD_GENERATOR, "--board-dir", board, "--out-dir", str(out)],
                         [(out / artifact, ROOT / FROZEN_BOARDS / name / artifact) for artifact in artifacts]))
    out = scratch / "copies"
    copies = [Job(["python3", "-B", COPIES_WRITER, "--step", "sources"], [COPIES_WRITER, "--step", "sources", "--out-dir", str(out)],
                  [(out / path, ROOT / path) for path in fixture_copies()])]
    out = scratch / "frozen-owned"
    frozen = [Job(["python3", "-B", OWNED_WRITER], [OWNED_WRITER, "--out-dir", str(out)],
                  [(out / path, ROOT / path) for path in frozen_owned_records()])]
    out = scratch / "snapshots"
    frozen.append(Job(["python3", "-B", SNAPSHOT_WRITER], [SNAPSHOT_WRITER, "--out-dir", str(out)],
                      [(out / path, ROOT / path) for path in fixture_snapshots()]))
    return zero, owned, first, second, copies, frozen


def generate(jobs: list[Job]) -> Job | None:
    """Runs every job into scratch; returns the first that failed, with its output printed, or None."""
    for job in jobs:
        done = subprocess.run([sys.executable, "-B", *job.redirect], cwd=ROOT, capture_output=True, text=True)
        if done.returncode != 0 or not all(temporary.is_file() for temporary, _ in job.outputs):
            print(f"REGENERATE-SOURCES: {' '.join(job.shown)} failed (exit {done.returncode}):\n"
                  f"{done.stdout}{done.stderr}", file=sys.stderr)
            return job
    return None


def install(fresh: Path, path: Path) -> bool:
    """Moves `fresh` to `path` unless `path` already holds its bytes. Returns whether it wrote. The scratch directory is
    under the repository's own target/, on the same volume, so the move is one atomic rename."""
    if path.is_file() and path.read_bytes() == fresh.read_bytes():
        return False
    path.parent.mkdir(parents=True, exist_ok=True)
    os.replace(fresh, path)
    return True


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--list", action="store_true", help="print each file and the command that writes it")
    args = parser.parse_args(argv)
    if args.list:
        zero, owned, first, second, copies, frozen = stages(ROOT / "target/tmp/regenerate-sources.list")
        for job in zero + owned + first + second + copies + frozen:
            for _, path in job.outputs:
                print(f"{path.relative_to(ROOT).as_posix()}\t{' '.join(job.shown)}")
        return 0
    (ROOT / "target/tmp").mkdir(parents=True, exist_ok=True)
    scratch = Path(tempfile.mkdtemp(prefix="regenerate-sources.", dir=ROOT / "target/tmp"))
    try:
        zero, owned, first, second, copies, frozen = stages(scratch)
        # The fragments come first: the profiles' encodings compose them, and the first stage reads them where they
        # are installed. Generated whole before any is installed, so a failure leaves every file as it was.
        if generate(zero) is not None:
            print("REGENERATE-SOURCES: nothing installed", file=sys.stderr)
            return 1
        written = sum(install(temporary, path) for job in zero for temporary, path in job.outputs)
        # The owned expectations next: their author's assembler reads the encoding the fragments compose, and the guests'
        # module the first stage writes reads them where they are installed. Generated whole before any is installed.
        if generate(owned) is not None:
            print(f"REGENERATE-SOURCES: the fragments are installed ({written} file(s) written); nothing else is",
                  file=sys.stderr)
            return 1
        written += sum(install(temporary, path) for job in owned for temporary, path in job.outputs)
        # The first stage is generated whole before any of it is installed.
        if generate(first) is not None:
            print(f"REGENERATE-SOURCES: the fragments and the owned expectations are installed ({written} file(s) "
                  "written); nothing else is", file=sys.stderr)
            return 1
        written += sum(install(temporary, path) for job in first for temporary, path in job.outputs)
        # The second stage reads the first's installed outputs (the platform export reads the composed obligations).
        failed = generate(second)
        if failed is not None:
            print(f"REGENERATE-SOURCES: the first stage is installed ({written} file(s) written); "
                  f"{failed.outputs[0][1].relative_to(ROOT).as_posix()} is not current, and PLATFORM-GEN will name it",
                  file=sys.stderr)
            return 1
        written += sum(install(temporary, path) for job in second for temporary, path in job.outputs)
        # Last, the fixtures that copy generated files: every earlier stage is installed, so each live file is current.
        if generate(copies) is not None:
            print(f"REGENERATE-SOURCES: every generated file is installed ({written} file(s) written); the fixture "
                  "copies are not, and the refusal above names each row", file=sys.stderr)
            return 1
        written += sum(install(temporary, path) for job in copies for temporary, path in job.outputs)
        # Last, the frozen owned records: their deriver reads DEF-GEN's frozen encoding, which composes the copies.
        if generate(frozen) is not None:
            print(f"REGENERATE-SOURCES: every other generated file is installed ({written} file(s) written); the frozen "
                  "owned records are not, and the refusal above names each", file=sys.stderr)
            return 1
        written += sum(install(temporary, path) for job in frozen for temporary, path in job.outputs)
    finally:
        shutil.rmtree(scratch, ignore_errors=True)
    files = sum(len(job.outputs) for job in zero + owned + first + second + copies + frozen)
    print(f"REGENERATE-SOURCES: {len(zero) + len(owned) + len(first) + len(second) + len(copies) + len(frozen)} generator invocation(s) run; {written} file(s) written, "
          f"{files - written} already current")
    return 0


if __name__ == "__main__":
    sys.exit(main())

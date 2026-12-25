#!/usr/bin/env python3
"""The work that a Linux system does on files, and what it must print (P7-COMPUTER.3; systems/<id>/system.sexp, `work`).

The same text runs twice. On the modelled machine the distribution's tools carry it out; here the host's own tools do, other programs by
other people. What this host prints is the expected result, and the document pins its hash, so it was fixed before any run. A console then
has to hold exactly these lines between the two lines that name the work, and the exit status that the host saw.

  kind script   a POSIX shell script, called with an archive and an empty folder: `files`, W-FILES
  kind program  a C program, compiled on the machine and here, called with two words: `program.c`, W-PROGRAM

`made()` builds the archive: 1,020 short files whose text follows a rule, so nobody has to keep them. `packed()` reads the archive that the machine made of
its results, and holds each file in it to the rule.

  python3 scripts/linux_work.py --expect systems/<id>/<file> --kind script     what this host prints, and its hash
  python3 scripts/linux_work.py --self-test
"""
from __future__ import annotations

import argparse
import io
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
from linux_disk import Refused, require, sha  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
WORDS = ("amber basin cedar delta ember fjord grove heron inlet jetty karst lemur marsh nadir oasis prism quartz ridge shoal tundra umber vault wharf "
         "xylem yacht zenith").split()
FOLDERS, EACH, TIME = 60, 17, 1_700_000_000
LONGEST = 600  # seconds that the host may need for one of them


# --- the archive ------------------------------------------------------------------------------------------------------------------------------------
def numbers(seed: int):
    """Whole numbers from a linear congruential generator: a file's text needs its place in the tree and nothing else."""
    x = seed
    while True:
        x = (x * 1103515245 + 12345) % 2**31
        yield x >> 8


def text(folder: int, number: int) -> bytes:
    n = numbers(folder * 1000 + number + 1)
    return "".join(f"{next(n) % 10000} " + " ".join(WORDS[next(n) % len(WORDS)] for _ in range(2 + next(n) % 9)) + "\n" for _ in range(1 + next(n) % 5)).encode()


def tree() -> dict[str, bytes]:
    return {f"tree/part{f:02}/{WORDS[(f * 7 + i) % len(WORDS)]}-{i:03}.txt": text(f, i) for f in range(FOLDERS) for i in range(EACH)}


def made() -> bytes:
    out = io.BytesIO()
    with tarfile.open(fileobj=out, mode="w", format=tarfile.USTAR_FORMAT) as tar:
        def add(name: str, data: bytes | None) -> None:
            info = tarfile.TarInfo(name)
            info.mtime, info.mode, info.type, info.size = TIME, 0o755 if data is None else 0o644, tarfile.DIRTYPE if data is None else tarfile.REGTYPE, len(data or b"")
            tar.addfile(info, io.BytesIO(data or b""))
        files = tree()
        for folder in ["tree", *dict.fromkeys(name.rsplit("/", 1)[0] for name in files)]:
            add(folder, None)
        for name, data in files.items():
            add(name, data)
    return out.getvalue()


def packed(data: bytes) -> list[str]:
    """What is wrong with the archive that `files` leaves: ten folders with each heron in capitals, and one that was moved."""
    want = {}
    for name, held in tree().items():
        _, folder, file = name.split("/")
        if folder.startswith("part0"):
            want[f"made/{folder}/{file}"] = held.replace(b"heron", b"HERON")
        elif folder == "part10":
            want[f"made/ten/{file}"] = held
    try:
        with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as tar:
            found = {m.name: tar.extractfile(m).read() for m in tar if m.isfile()}
    except (tarfile.TarError, OSError, EOFError) as error:
        return [f"the archive that the machine packed cannot be read: {error}"]
    return ([f"the packed archive lacks {name}" for name in sorted(want.keys() - found.keys())[:3]] + [f"the packed archive has {name}, which nobody packed" for name in sorted(found.keys() - want.keys())[:3]]
            + [f"the packed archive's {name} has other bytes" for name in sorted(want.keys() & found.keys()) if want[name] != found[name]][:3])


# --- the host's side --------------------------------------------------------------------------------------------------------------------------------
def host(kind: str, file: Path) -> tuple[bytes, int]:
    """What this host prints for the work, and the status it ends with."""
    require(file.is_file(), f"{file} is absent")
    scratch = ROOT / "target" / "tmp"
    scratch.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="linux-work-", dir=scratch) as name:
        folder = Path(name)
        around = {"PATH": os.environ.get("PATH", "/usr/bin:/bin"), "LC_ALL": "C", "HOME": name, "TMPDIR": name, "COPYFILE_DISABLE": "1"}
        if kind == "script":
            (folder / "archive.tar").write_bytes(made())
            (folder / "empty").mkdir()
            command = ["/bin/sh", str(file.resolve()), str(folder / "archive.tar"), str(folder / "empty")]
        else:
            require(kind == "program", f"{kind}: no such kind of work")
            built = subprocess.run([shutil.which("cc") or "cc", "-std=c11", "-O2", "-ffp-contract=off", str(file.resolve()), "-o", str(folder / "program")], capture_output=True, env=around, check=False)
            require(built.returncode == 0, f"the host's compiler refuses {file.name}: {built.stderr.decode(errors='replace')[-300:]}")
            command = [str(folder / "program"), "one", "two"]
        done = subprocess.run(command, capture_output=True, env=around, cwd=folder, timeout=LONGEST, check=False)
        require(not done.stderr, f"{file.name} complains on this host: {done.stderr.decode(errors='replace')[:300]}")
        return done.stdout, done.returncode


def judge(console: str, work: dict, printed: bytes, status: int) -> list[str]:
    """What the console's part for this work lacks of the host's. The machine's lines end as a terminal's do, with a return before the feed."""
    lines = console.replace("\r\n", "\n").split("\n")
    begins, ends = f"=== {work['id']} ===", re.compile(rf"=== {re.escape(work['id'])} ended with (\d+) ===")
    if lines.count(begins) != 1:
        return [f"{work['id']}: the console names its beginning {lines.count(begins)} times"]
    after = lines[lines.index(begins) + 1:]
    end = next((n for n, line in enumerate(after) if ends.fullmatch(line)), None)
    if end is None:
        return [f"{work['id']}: the console never says that it ended"]
    # the kernel writes to the same line, each time with its clock before the text
    said = [line for line in after[:end] if not re.match(r"\[ *\d+\.\d{6}\] ", line)]
    want = printed.decode().splitlines()
    faults = [f"{work['id']}: it ended with {ends.fullmatch(after[end])[1]}, and on the host with {status}"] if int(ends.fullmatch(after[end])[1]) != status else []
    differ = next((n for n in range(max(len(said), len(want))) if said[n:n + 1] != want[n:n + 1]), None)
    if differ is not None:
        faults.append(f"{work['id']}: line {differ + 1} is {said[differ] if differ < len(said) else 'missing'!r}, and on the host {want[differ] if differ < len(want) else 'there is none'!r}")
    return faults


# --- its own controls -------------------------------------------------------------------------------------------------------------------------------
def self_test() -> int:
    passed, missed = 0, []

    def arm(name: str, want: str | None, call) -> None:
        nonlocal passed
        try:
            told = "; ".join(call() or [])
        except Refused as error:
            told = str(error)
        good = told == "" if want is None else want in told
        passed += good
        if not good:
            missed.append(f"{name}: {told or 'nothing was said'}")
    first = tree()
    archive = made()
    arm("GREEN the archive is the same bytes at each call", None, lambda: [] if archive == made() and len(first) == FOLDERS * EACH else ["it differs"])
    with tarfile.open(fileobj=io.BytesIO(archive)) as tar:
        back = {m.name: tar.extractfile(m).read() for m in tar if m.isfile()}
    arm("GREEN the archive holds the tree", None, lambda: [] if back == first else ["it differs"])

    def pack(change) -> bytes:
        files = {n: d for n, d in [(f"made/{n.split('/', 1)[1]}", d.replace(b"heron", b"HERON")) for n, d in first.items() if n.startswith("tree/part0")]
                 + [(f"made/ten/{n.rsplit('/', 1)[1]}", d) for n, d in first.items() if n.startswith("tree/part10/")]}
        change(files)
        out = io.BytesIO()
        with tarfile.open(fileobj=out, mode="w:gz") as tar:
            for name, data in files.items():
                info = tarfile.TarInfo(name)
                info.size = len(data)
                tar.addfile(info, io.BytesIO(data))
        return out.getvalue()
    some = "made/part03/" + next(n for n in first if n.startswith("tree/part03/")).rsplit("/", 1)[1]
    arm("GREEN what the machine packed", None, lambda: packed(pack(lambda files: None)))
    arm("RED a packed file with another byte", f"{some} has other bytes", lambda: packed(pack(lambda files: files.update({some: files[some] + b"x"}))))
    arm("RED a file that was not packed", f"lacks {some}", lambda: packed(pack(lambda files: files.pop(some))))
    arm("RED a file that nobody packed", "made/more, which nobody packed", lambda: packed(pack(lambda files: files.update({"made/more": b""}))))
    arm("RED an archive that is cut off", "cannot be read", lambda: packed(pack(lambda files: None)[:5000]))
    work, right = dict(id="W-X"), "boot\r\n=== W-X ===\r\none\r\n[   12.000001] the kernel speaks\r\ntwo\r\n=== W-X ended with 7 ===\r\nend\r\n"
    ask = lambda console, status=7: judge(console, work, b"one\ntwo\n", status)  # noqa: E731
    arm("GREEN the host's lines, with one of the kernel's between them", None, lambda: ask(right))
    arm("RED another line", "line 2 is 'tow', and on the host 'two'", lambda: ask(right.replace("two", "tow")))
    arm("RED a line too few", "line 2 is 'missing', and on the host 'two'", lambda: ask(right.replace("two\r\n", "")))
    arm("RED a line too many", "line 3 is 'three', and on the host 'there is none'", lambda: ask(right.replace("two\r\n", "two\r\nthree\r\n")))
    arm("RED another status", "ended with 7, and on the host with 0", lambda: ask(right, 0))
    arm("RED a work that does not end", "never says that it ended", lambda: ask(right.replace("ended with", "goes on with")))
    arm("RED a work that did not begin", "names its beginning 0 times", lambda: ask("boot\r\n"))
    arm("RED a work that ran twice", "names its beginning 2 times", lambda: ask(right + right))
    scratch = ROOT / "target" / "tmp"
    scratch.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="linux-work-test-", dir=scratch) as name:
        def write(file: str, body: str) -> Path:
            (Path(name) / file).write_text(body)
            return Path(name) / file
        arm("GREEN a program built here", None, lambda: [] if host("program", write("a.c", '#include <stdio.h>\nint main(int n, char **w) { printf("%d %s\\n", n, w[2]); return 7; }\n')) == (b"3 two\n", 7) else ["other output"])
        arm("RED a program that does not compile", "the host's compiler refuses b.c", lambda: host("program", write("b.c", "int main(void) { return x; }\n")) and [])
        arm("GREEN a script gets the archive and an empty folder", None, lambda: [] if host("script", write("c", 'tar tf "$1" | grep -c txt; ls "$2"\n')) == (b"1020\n", 0) else ["other output"])
        arm("RED a script that complains", "d complains on this host", lambda: host("script", write("d", "echo no >&2\n")) and [])
        arm("RED a kind that is not there", "no such kind", lambda: host("song", write("e", "")) and [])
    for line in missed:
        print(f"LINUX-WORK self-test MISS: {line}")
    print(f"LINUX-WORK --self-test: {passed} pass / {len(missed)} fail")
    return 1 if missed else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    what = parser.add_mutually_exclusive_group(required=True)
    what.add_argument("--expect", type=Path, metavar="FILE")
    what.add_argument("--self-test", action="store_true")
    parser.add_argument("--kind", choices=("script", "program"), default="script")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    try:
        printed, status = host(args.kind, args.expect)
    except (Refused, OSError, subprocess.SubprocessError) as error:
        print(f"LINUX-WORK: REFUSED — {error}", file=sys.stderr)
        return 2
    sys.stdout.write(printed.decode())
    print(f"status {status}, SHA-256 {sha(printed)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

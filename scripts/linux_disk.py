#!/usr/bin/env python3
"""The disk of a software system (the `disk` and `drivers` of systems/<id>/system.sexp, P7-COMPUTER.2 g): made on the host, and looked at on the host after the last run.

  linux_disk.py --self-test    the controls, offline, without the file system's tools

`linux_system.py` fetches, builds, runs and judges; this module is what it needs for a system with a disk:

  drivers()   the kernel modules that a system names and the ones they need, in the order of the kernel package's own `modules.dep`
  tools()     e2fsprogs, built from the source that the document names, once, on this repository's volume
  image()     an ext4 disk with the root archive's files, the authored files and /sums, the same bytes each time: no clock, no user and no random number of this computer reaches it
  left()      the bytes of each file that a run must leave, computed from the rule in the document and never read back from a run
  inspect()   what is wrong with the disk after the last run: e2fsprogs' own check, the files left and the files gone"""
from __future__ import annotations

import gzip
import hashlib
import io
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile
import zlib

CONFIGURE = ("--disable-nls", "--disable-uuidd", "--disable-fuse2fs", "--disable-elf-shlibs", "--without-libarchive")
PROGRAMS = {"mke2fs": "misc/mke2fs", "debugfs": "debugfs/debugfs", "e2fsck": "e2fsck/e2fsck"}


class Refused(Exception):
    """An input or a disk that is not what it must be."""


def require(ok: bool, why: str) -> None:
    if not ok:
        raise Refused(why)


def sha(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


# --- the drivers ------------------------------------------------------------------------------------------------------------------------------------
def drivers(package: bytes, wanted: list[str]) -> list[tuple[str, bytes]]:
    """(name, module) for each driver in `wanted` (a path such as `fs/ext4/ext4`) and for all that they need, each after what it needs."""
    held = {}
    with tarfile.open(fileobj=io.BytesIO(package)) as archive:
        for m in archive:
            if m.isfile() and m.name.startswith("lib/modules/") and m.name.endswith((".ko.gz", "/modules.dep")):
                held[m.name.split("/", 3)[3]] = archive.extractfile(m).read()
    require("modules.dep" in held, "the kernel package has no modules.dep")
    needs = {line.split(":")[0]: line.split(":")[1].split() for line in held["modules.dep"].decode().splitlines()}
    order: list[str] = []

    def add(path: str, above: tuple[str, ...] = ()) -> None:
        require(path in needs and path in held, f"the kernel package has no driver {path}")
        require(path not in above, f"the driver {path} needs itself")
        for need in reversed(needs[path]):
            add(need, (*above, path))
        if path not in order:
            order.append(path)
    for name in wanted:
        add(f"kernel/{name}.ko.gz")
    return [(path.rsplit("/", 1)[1].removesuffix(".ko.gz"), gzip.decompress(held[path])) for path in order]


# --- the file system's tools --------------------------------------------------------------------------------------------------------------------------
def tools(source: bytes, store: Path) -> dict[str, Path]:
    """The three programs, built once from the archive `source` in a folder of `store` that its digest names."""
    home = store / f"tools-{sha(source)[:16]}"
    built = home / "build"
    if not (home / "built").is_file():
        shutil.rmtree(home, ignore_errors=True)
        built.mkdir(parents=True)
        with tarfile.open(fileobj=io.BytesIO(source)) as archive:
            tops = {m.name.split("/", 1)[0] for m in archive}
            require(len(tops) == 1, f"the tools' source has {len(tops)} folders at its top, not one")
            archive.extractall(home, filter="data")
        (home / tops.pop()).rename(home / "source")
        log = home / "build.log"
        with log.open("wb") as said:
            for command in (["../source/configure", *CONFIGURE], ["make", f"-j{min(8, os.cpu_count() or 1)}", "libs"],
                            *(["make", "-C", part.split("/")[0], part.split("/")[1]] for part in PROGRAMS.values()), ["make", "-C", "misc", "mke2fs.conf"]):
                done = subprocess.run(command, cwd=built, stdout=said, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL, check=False)
                require(done.returncode == 0, f"the file system's tools do not build ({' '.join(command)}); {log} says why")
        (home / "built").write_text(sha(source) + "\n")
    found = {name: built / path for name, path in PROGRAMS.items()} | {"config": built / "misc" / "mke2fs.conf"}
    for name, path in found.items():
        require(path.is_file(), f"{name} was not built; remove {home} and build again")
    return found


# --- the disk ---------------------------------------------------------------------------------------------------------------------------------------
def files_of(package: bytes) -> bytes:
    """The tar archive with a package's files: an .apk is a signature, a description and the files, each compressed on its own."""
    parts = []
    while package:
        one = zlib.decompressobj(31)
        try:
            parts.append(one.decompress(package) + one.flush())
        except zlib.error as error:
            raise Refused(f"a package is not made of compressed parts: {error}") from error
        require(one.eof, "a package is cut off")
        package = one.unused_data
    require(len(parts) == 3, f"a package has {len(parts)} parts, not a signature, a description and its files")
    return parts[2]


def image(disk: dict, archive: bytes, authored: dict[str, tuple[int, bytes]], with_tools: dict[str, Path], out: Path, packages: tuple[bytes, ...] = ()) -> int:
    """Write the disk to `out` and return how many files /sums lists. `authored` gives path -> (mode, bytes) and stands above the archive's file of the same path. No package may bring a file that is there."""
    tree = out.with_suffix(".tree")
    shutil.rmtree(tree, ignore_errors=True)
    tree.mkdir(parents=True)
    owners, sums = {"/": (0, 0)}, {}

    def place(name: str, mode: int, data: bytes) -> None:
        path = tree / name
        require(path.parent.is_dir(), f"/{name}: its folder is not on the disk")
        path.unlink(missing_ok=True)
        path.write_bytes(data)
        path.chmod(mode)
        sums["/" + name] = sha(data)
    for whose, bytes_held in (("the root archive", archive), *(("a package", files_of(package)) for package in packages)):
        with tarfile.open(fileobj=io.BytesIO(bytes_held)) as held:
            for m in held:
                name = m.name.removeprefix("./").strip("/")
                if not name or name == ".":
                    continue
                require(".." not in name.split("/"), f"{whose} names {name}")
                require(m.isdir() or not os.path.lexists(tree / name), f"{whose} brings {name}, which is there already")
                owners["/" + name] = (m.uid, m.gid)
                if m.isdir():
                    (tree / name).mkdir(exist_ok=True)
                    (tree / name).chmod(m.mode | 0o700)
                elif m.issym():
                    (tree / name).symlink_to(m.linkname)
                else:
                    require(m.isfile() or m.islnk(), f"{whose}'s {name} is neither a file, a folder nor a link")
                    place(name, m.mode, held.extractfile(m).read())
    for path, (mode, data) in authored.items():
        for folder in reversed([str(p) for p in Path(path).parents if not (tree / str(p).strip("/")).exists()]):
            (tree / folder.strip("/")).mkdir()
            owners[folder] = (0, 0)
        place(path.strip("/"), mode, data)
        owners[path] = (0, 0)
    listed = [f"{value}  {name}\n" for name, value in sums.items()]
    place("sums", 0o644, "".join(listed).encode())
    owners["/sums"] = owners["/lost+found"] = (0, 0)
    when, name = disk["time"], disk["uuid"]
    around = {**os.environ, "SOURCE_DATE_EPOCH": str(when), "MKE2FS_CONFIG": str(with_tools["config"]), "MKE2FS_DETERMINISTIC": "1"}
    out.unlink(missing_ok=True)
    called([with_tools["mke2fs"], "-q", "-t", "ext4", "-b", "4096", "-I", "256", "-U", name, "-L", "root", "-O", "^metadata_csum_seed,^orphan_file",
            "-E", f"hash_seed={name},root_owner=0:0,lazy_itable_init=0,lazy_journal_init=0,nodiscard", "-d", tree, out, f"{disk['mebibytes']}M"], env=around)
    # The host's user and clock came with the files: the archive's owners and the document's time take their place.
    times = [(field + extra, value) for field in ("atime", "ctime", "mtime", "crtime") for extra, value in (("", f"@{when}"), ("_extra", "0"))]
    orders = "".join(f"sif {path} {field} {value}\n" for path, (user, group) in owners.items() for field, value in [("uid", user), ("gid", group), *times])
    said = called([with_tools["debugfs"], "-w", "-f", "/dev/stdin", out], env=around, input=orders.encode())
    wrong = [line for line in said.decode(errors="replace").splitlines() if line and not line.startswith("debugfs:")]
    require(not wrong, f"debugfs: {'; '.join(wrong[:3])}")
    shutil.rmtree(tree)
    return len(listed)


def called(command: list, **more) -> bytes:
    done = subprocess.run([str(word) for word in command], capture_output=True, check=False, **more)
    require(done.returncode == 0, f"{Path(command[0]).name} ended with {done.returncode}: {(done.stdout + done.stderr).decode(errors='replace').strip()[-300:]}")
    return done.stdout


# --- after the last run -----------------------------------------------------------------------------------------------------------------------------
def left(disk: dict, after: int | None = None) -> dict[str, bytes]:
    """Path -> bytes of each file that the runs must leave, or the first `after` of them: `line`, `times` times, each with its line end."""
    return {f["path"]: (f["line"] + "\n").encode() * f["times"] for f in disk["left"] if after is None or f["run"] <= after}


def left_sum(disk: dict, after: int | None = None) -> str:
    """What `sha256sum` prints for the files left, in the order of their paths' bytes, hashed once more: one line that a program on the disk can print."""
    return sha("".join(f"{sha(data)}  {path}\n" for path, data in sorted(left(disk, after).items(), key=lambda f: f[0].encode())).encode())


def there(path: str, at: Path, with_tools: dict[str, Path], call=called) -> bytes:
    """A file's bytes, read from the disk by e2fsprogs."""
    return call([with_tools["debugfs"], "-R", f"cat {path}", at])


def inspect(disk: dict, at: Path, with_tools: dict[str, Path], call=called) -> list[str]:
    """What is wrong with the disk that the last run left, found by programs that are not part of the machine."""
    faults = []
    try:
        call([with_tools["e2fsck"], "-f", "-n", at])
    except Refused as refused:
        faults.append(f"the file system on the disk is not whole: {refused}")
    for path, must in left(disk).items():
        found = there(path, at, with_tools, call)
        if found != must:
            faults.append(f"{path} on the disk has {len(found)} bytes, SHA-256 {sha(found)}, and the document's rule gives {len(must)}, {sha(must)}")
    for path in disk["gone"]:
        if b"Inode:" in call([with_tools["debugfs"], "-R", f"stat {path}", at]):
            faults.append(f"{path} is still on the disk")
    return faults


# --- the controls -----------------------------------------------------------------------------------------------------------------------------------
def self_test() -> int:
    passed, missed = 0, []

    def arm(label: str, wanted: str | None, act) -> None:
        nonlocal passed
        try:
            got = "; ".join(act() or [])
        except Refused as refused:
            got = str(refused)
        if (not got and wanted is None) or (wanted is not None and wanted in got):
            passed += 1
        else:
            missed.append(f"{label}: wanted {wanted!r}, got {got!r}")

    def package(needs: str, *names: str) -> bytes:
        out = io.BytesIO()
        with tarfile.open(fileobj=out, mode="w") as archive:
            for name, data in [("modules.dep", needs.encode()), *((f"kernel/{n}.ko.gz", gzip.compress(n.encode(), mtime=0)) for n in names)]:
                info = tarfile.TarInfo(f"lib/modules/7/{name}")
                info.size = len(data)
                archive.addfile(info, io.BytesIO(data))
        return out.getvalue()
    line = lambda name, *needs: f"kernel/{name}.ko.gz: {' '.join(f'kernel/{n}.ko.gz' for n in needs)}\n"  # noqa: E731
    whole = line("ring") + line("bus", "ring") + line("disk", "bus", "ring") + line("fs")

    def ordered(needs: str = whole, wanted: tuple[str, ...] = ("fs", "disk"), names: tuple[str, ...] = ("ring", "bus", "disk", "fs")) -> list[str]:
        found = drivers(package(needs, *names), list(wanted))
        return [] if found == [(n, n.encode()) for n in ("fs", "ring", "bus", "disk")] else [f"the order is {[n for n, _ in found]}"]
    arm("GREEN each driver after what it needs, and once", None, ordered)
    arm("RED a package whose list says otherwise", "the order is", lambda: ordered(line("ring", "bus") + line("bus") + line("disk", "bus", "ring") + line("fs")))
    arm("RED a driver that the package lacks", "no driver kernel/net.ko.gz", lambda: ordered(wanted=("net",)))
    arm("RED a needed driver that the package lacks", "no driver kernel/ring.ko.gz", lambda: ordered(names=("bus", "disk", "fs")))
    arm("RED two drivers that need each other", "needs itself", lambda: ordered(line("ring", "bus") + line("bus", "ring") + line("disk", "bus") + line("fs")))

    def packaged(names: dict[str, bytes], parts: int = 3) -> bytes:
        out = io.BytesIO()
        with tarfile.open(fileobj=out, mode="w") as archive:
            for name, data in names.items():
                info = tarfile.TarInfo(name)
                info.size = len(data)
                archive.addfile(info, io.BytesIO(data))
        return b"".join(gzip.compress(part, mtime=0) for part in [b"signature", b"description", out.getvalue()][3 - parts:])
    program = {"usr": b"a program"}
    with tarfile.open(fileobj=io.BytesIO(files_of(packaged(program)))) as archive:
        arm("GREEN a package's files are its third part", None, lambda: [] if archive.extractfile("usr").read() == b"a program" else ["other bytes"])
    arm("RED a package that is cut off", "a package is cut off", lambda: files_of(packaged(program)[:-9]) and [])
    arm("RED a package without its signature", "a package has 2 parts", lambda: files_of(packaged(program, 2)) and [])
    arm("RED a package that is something else", "not made of compressed parts", lambda: files_of(b"no package") and [])
    scratch = Path(__file__).resolve().parent.parent / "target" / "tmp"
    scratch.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="linux-disk-", dir=scratch) as name:
        root = io.BytesIO(files_of(packaged(program))).getvalue()
        arm("RED a package that brings a file which is there", "a package brings usr, which is there already", lambda: [str(image({}, root, {}, {}, Path(name) / "d.img", (packaged(program),)))])

    disk = dict(left=[dict(path="/b", line="two", times=2, run=1), dict(path="/a", line="one", times=1, run=2)], gone=["/c"])
    known = {"cat /a": b"one\n", "cat /b": b"two\ntwo\n", "stat /c": b"/c: File not found by ext2_lookup\n"}

    def looked(broken: bool = False, **change) -> list[str]:
        holds = known | {name.replace("_", " /"): data for name, data in change.items()}

        def call(command: list) -> bytes:
            if str(command[0]) == "e2fsck":
                require(not broken, "e2fsck ended with 4: Free blocks count wrong")
                return b""
            return holds[command[2]]
        return inspect(disk, Path("disk"), {"e2fsck": Path("e2fsck"), "debugfs": Path("debugfs")}, call)
    arm("GREEN a disk with the files left and without the one removed", None, looked)
    arm("RED a file system that is not whole", "Free blocks count wrong", lambda: looked(broken=True))
    arm("RED a file with one line too few", "/b on the disk has 4 bytes", lambda: looked(cat_b=b"two\n"))
    arm("RED a file that is not there", "/a on the disk has 0 bytes", lambda: looked(cat_a=b""))
    arm("RED a removed file that came back", "/c is still on the disk", lambda: looked(stat_c=b"Inode: 14   Type: regular\n"))
    two = f"{sha(b'one' + bytes([10]))}  /a\n{sha((b'two' + bytes([10])) * 2)}  /b\n"
    arm("GREEN the sum is over the files in the order of their paths", None, lambda: [] if left_sum(disk) == sha(two.encode()) else ["another sum"])
    arm("GREEN the sum after the first run leaves out what the second one wrote", None, lambda: [] if left_sum(disk, 1) == sha(two.split(chr(10), 1)[1].encode()) else ["another sum"])
    for text in missed:
        print(f"LINUX-DISK self-test MISS: {text}")
    print(f"LINUX-DISK --self-test: {passed} pass / {len(missed)} fail")
    return 1 if missed else 0


if __name__ == "__main__":
    sys.exit(self_test() if sys.argv[1:] == ["--self-test"] else print(__doc__) or 2)

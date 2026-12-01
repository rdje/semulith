#!/usr/bin/env python3
"""Write the retained specification excerpts from their pages, each checked against the digest its module pins.

Thirty excerpts under profiles/rv64gc-lab-v0/retained/ quote the RISC-V manual statements the matched cases cite. Each is
the output of one retain module's pure transformation of two pages of the versioned specification site, the statement
page and the licence-evidence page (GEN-UNTRACK.7 a2, decision_acquired-inputs-are-fetched-by-pin.md):

  retained/div-statement.html            scripts/retain_div_statement.py
  retained/m-statements.html             scripts/retain_m_statements.py
  retained/rv64i-statements.html         scripts/retain_rv64i_statements.py
  retained/<the other 27>.html           scripts/retain_statements.py (its EXCERPTS table)

A case's declared tool reads its excerpt, so `python3 -B scripts/case_outcome.py --regenerate` needs them all: a fresh
clone runs this step first.

Where a page comes from. The modules pin each page by digest, and `.materials/riscv/pinned-v20260120/`, an untracked
cache that exists on the host that captured it, holds those exact bytes. The site no longer serves them byte for byte:
it re-rendered its theme in 2026, and the quoted statements stayed the same (measured, target/gen-untrack/gu0042: all 30
excerpts regenerate from the served pages). So each page is read from the cache when the cache holds its pinned bytes;
otherwise from the pages `--acquire` fetched into target/sources/retained-pages/. A cache file that differs from its pin
is refused, never passed over.

What binds the result. From the cached pages, the module's transformation runs unchanged, so it checks both pages' pins
itself. From a served page, the page's digest is provenance: for that one call, the module's pin check keeps its byte
bound and type and drops only the digest comparison (`page_digests_as_provenance`), and every other check the
transformation makes still runs (the licence statement, each statement's presence, uniqueness, markup and bounds). The
excerpt must then equal the digest its module pins, which is the reviewed text byte for byte. A re-render that changes a
quoted statement is refused, naming the excerpt: re-review it, never re-track it. scripts/retain_div_statement.py is
not edited to take a parameter: the 44 untracked dependency manifests and authority records pin it, and a change would
lapse every case credit on this host.

An excerpt already on disk with its pinned bytes is current: no page is read for it, since its pin is all it could be.
So the step reads no page and needs no network wherever the excerpts are present, and `--rebuild` regenerates every
excerpt from its pages anyway, to prove that they still yield it. Every excerpt that is regenerated is generated before
any is installed, so a refusal leaves every file as it was. A file is installed (by rename, from target/tmp on the same
volume) only when it is missing or its bytes differ.

  python3 -B scripts/regenerate_excerpts.py             write every excerpt missing or stale (offline)
  python3 -B scripts/regenerate_excerpts.py --acquire   first fetch the pages those excerpts need, unless cached (network)
  python3 -B scripts/regenerate_excerpts.py --rebuild   regenerate every excerpt from its pages, current or not
  python3 -B scripts/regenerate_excerpts.py --list      print each excerpt, its module and its two pages

Exit: 0 every excerpt current; 1 an excerpt refused, nothing installed; 2 a page is unavailable here (neither cached
nor acquired) or unreachable, nothing installed.
"""
from __future__ import annotations

import argparse
import contextlib
from dataclasses import dataclass
import hashlib
import os
from pathlib import Path
import shutil
import sys
import tempfile
from typing import Callable, Iterator
import urllib.request

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))
import retain_div_statement as D  # noqa: E402
import retain_m_statements as M  # noqa: E402
import retain_rv64i_statements as V  # noqa: E402
import retain_statements as RS  # noqa: E402

CACHE = RS.PAGES  # .materials/riscv/pinned-v20260120/ — the pinned bytes, where this host holds them
ACQUIRED = "target/sources/retained-pages/"  # what --acquire writes: the pages as the site serves them now
SITE = RS.SITE  # https://docs.riscv.org/reference/isa/v20260120/
FETCH_SECONDS = 60
EXCERPT_BYTES = RS.RETAINED_BYTES  # the largest bound any module puts on its excerpt (8192 B)


class Refused(Exception):
    """An excerpt that cannot be written as reviewed; nothing is installed."""


class Unavailable(Exception):
    """A page this host neither caches nor has acquired; nothing is installed."""


@dataclass(frozen=True)
class Page:
    """One input page: its path under the site (and under both page directories), its pinned digest, its byte bound."""
    file: str
    sha256: str
    limit: int


@dataclass(frozen=True)
class Job:
    """One excerpt: where it is installed and the digest it must have; its two pages; the modules whose pin check a
    served page relaxes; and the module's transformation, from (statement page, licence page) to the excerpt's bytes."""
    input_id: str
    path: str
    sha256: str
    source: Page
    licence: Page
    modules: tuple
    emit: Callable[[bytes, bytes], bytes]
    module: str


def _cached(path: str) -> str:
    """A module's cache path, relative to the cache: its path under the site."""
    if not path.startswith(CACHE):
        raise Refused(f"{path} is not under {CACHE}")
    return path[len(CACHE):]


def jobs() -> list[Job]:
    """The thirty excerpts, read from their modules: the one list is theirs."""
    unprivileged = Page(_cached(D.LICENCE_PATH), D.LICENCE_SHA, D.LICENCE_BYTES)
    division = Page(_cached(D.SOURCE_PATH), D.SOURCE_SHA, D.SOURCE_BYTES)
    found = [
        # retain_m_statements checks both pages through retain_div_statement's pin check, so that is the one relaxed.
        Job("RVI-M-DIV-STATEMENT", D.RETAINED_PATH, D.RETAINED_SHA, division, unprivileged, (D,), D.retain_statement,
            "scripts/retain_div_statement.py"),
        Job(M.RETAINED_ID, M.RETAINED_PATH, M.RETAINED_SHA, division, unprivileged, (D,), M.retain_statements,
            "scripts/retain_m_statements.py"),
        Job(V.RETAINED_ID, V.RETAINED_PATH, V.RETAINED_SHA, Page(_cached(V.SOURCE_PATH), V.SOURCE_SHA, V.SOURCE_BYTES),
            unprivileged, (V,), V.retain_statements, "scripts/retain_rv64i_statements.py"),
    ]
    for excerpt in RS.EXCERPTS.values():
        found.append(Job(excerpt.input_id, excerpt.retained_path, excerpt.retained_sha256,
                         Page(excerpt.source.file, excerpt.source.sha256, RS.PAGE_BYTES),
                         Page(excerpt.licence.file, excerpt.licence.sha256, RS.LICENCE_BYTES), (RS,),
                         lambda source, licence, excerpt=excerpt: RS.retain_statements(excerpt, source, licence),
                         "scripts/retain_statements.py"))
    return found


def _sha(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def _read(path: Path, limit: int) -> bytes:
    """At most `limit` + 1 bytes of a regular file, never through a symbolic link (the module bounds the rest)."""
    descriptor = os.open(path, os.O_RDONLY | getattr(os, "O_NOFOLLOW", 0))
    with os.fdopen(descriptor, "rb") as handle:
        return handle.read(limit + 1)


def page_bytes(root: Path, page: Page) -> tuple[bytes, bool]:
    """The page's bytes and whether they are the pinned ones: the cache when it holds the page, else the acquisition."""
    for directory, pinned in ((CACHE, True), (ACQUIRED, False)):
        path = root / directory / page.file
        if path.is_symlink():
            raise Refused(f"{directory}{page.file} is a symbolic link")
        if not path.is_file():
            continue
        data = _read(path, page.limit)
        if pinned and _sha(data) != page.sha256:
            raise Refused(f"the cache's {page.file} differs from its pin {page.sha256[:12]}…: the cache holds the "
                          f"pinned bytes or nothing")
        return data, pinned
    raise Unavailable(f"{page.file} is neither in {CACHE} nor acquired in {ACQUIRED}: "
                      f"python3 -B scripts/regenerate_excerpts.py --acquire fetches it")


def current(root: Path, job: Job) -> bool:
    """Whether the excerpt is on disk, a regular file, with its pinned bytes: then none of its pages is read."""
    path = root / job.path
    if path.is_symlink() or not path.is_file():
        return False
    return _sha(_read(path, EXCERPT_BYTES)) == job.sha256


@contextlib.contextmanager
def page_digests_as_provenance(modules: tuple) -> Iterator[None]:
    """For one call, each module's `pinned` keeps its byte bound and type check and drops only the digest comparison.

    The caller then compares the excerpt with the digest its module pins. A module that no longer has `pinned` fails
    here by name (AttributeError) rather than passing unchecked; every module's own function is restored on exit."""
    saved = []
    try:
        for module in modules:
            saved.append((module, module.pinned))

            def bound_only(data, limit, digest, name, module=module):
                module.require(type(data) is bytes and 1 <= len(data) <= limit, name + " byte bound/type")

            module.pinned = bound_only
        yield
    finally:
        for module, original in saved:
            module.pinned = original


def emit(root: Path, job: Job) -> tuple[bytes, bool]:
    """The excerpt's bytes, equal to its pin, and whether both pages were the pinned ones."""
    (source, source_pinned), (licence, licence_pinned) = page_bytes(root, job.source), page_bytes(root, job.licence)
    pinned = source_pinned and licence_pinned
    try:
        with contextlib.nullcontext() if pinned else page_digests_as_provenance(job.modules):
            data = job.emit(source, licence)
    except (ValueError, UnicodeError) as exc:  # each module's RetentionError is a ValueError
        raise Refused(f"{job.input_id}: {job.module} refuses the {'pinned' if pinned else 'served'} pages: {exc}")
    if _sha(data) != job.sha256:
        raise Refused(f"{job.input_id}: the served pages yield {_sha(data)[:12]}…, not its pin {job.sha256[:12]}…: a "
                      f"quoted statement changed upstream; re-review the excerpt, never re-track it")
    return data, pinned


def stale(root: Path, found: list[Job], rebuild: bool) -> list[Job]:
    """The excerpts to regenerate: every one under `rebuild`, else those not current."""
    return list(found) if rebuild else [job for job in found if not current(root, job)]


def acquire(root: Path, found: list[Job], fetch: Callable[[str], bytes], rebuild: bool = False) -> list[str]:
    """Fetches every page the excerpts to regenerate need and the cache does not hold into the acquisition directory;
    returns one line per page fetched. A page served with a digest other than its pin is expected (the theme
    re-render) and is provenance only."""
    pages = {page.file: page for job in stale(root, found, rebuild) for page in (job.source, job.licence)}
    lines = []
    for file, page in sorted(pages.items()):
        cached = root / CACHE / file
        if cached.is_file() and not cached.is_symlink():
            continue  # page_bytes judges the cache, pinned bytes or a refusal
        try:
            data = fetch(SITE + file)
        except OSError as exc:
            raise Unavailable(f"{SITE}{file} is unreachable: {exc}") from exc
        if not 1 <= len(data) <= page.limit:
            raise Refused(f"{SITE}{file} served {len(data)} B, outside 1..{page.limit}")
        target = root / ACQUIRED / file
        target.parent.mkdir(parents=True, exist_ok=True)
        temporary = target.with_name(target.name + ".part")
        temporary.write_bytes(data)
        os.replace(temporary, target)
        lines.append(f"  {'MATCH  ' if _sha(data) == page.sha256 else 'SERVED '} {file} "
                     f"{'(its pinned bytes)' if _sha(data) == page.sha256 else '(rendered since its pin; provenance only)'}")
    return lines


def _fetch(url: str) -> bytes:
    with urllib.request.urlopen(url, timeout=FETCH_SECONDS) as response:
        if response.status != 200:
            raise OSError(f"HTTP {response.status}")
        return response.read(RS.PAGE_BYTES + 1)


def regenerate(root: Path, found: list[Job], rebuild: bool = False) -> tuple[int, int, int, int]:
    """Writes every excerpt missing or stale (every one under `rebuild`), all generated before any is installed.
    Returns (written, regenerated from the pinned pages, from the served pages, current with no page read)."""
    made = [(job, *emit(root, job)) for job in stale(root, found, rebuild)]
    (root / "target/tmp").mkdir(parents=True, exist_ok=True)
    scratch = Path(tempfile.mkdtemp(prefix="regenerate-excerpts.", dir=root / "target/tmp"))
    written = 0
    try:
        for job, data, _ in made:
            path = root / job.path
            if path.is_symlink():
                raise Refused(f"{job.path} is a symbolic link")
            if path.is_file() and path.read_bytes() == data:
                continue
            fresh = scratch / Path(job.path).name
            fresh.write_bytes(data)
            path.parent.mkdir(parents=True, exist_ok=True)
            os.replace(fresh, path)
            written += 1
    finally:
        shutil.rmtree(scratch, ignore_errors=True)
    pinned = sum(1 for _, _, from_cache in made if from_cache)
    return written, pinned, len(made) - pinned, len(found) - len(made)


def main(argv: list[str] | None = None, root: Path = ROOT, fetch: Callable[[str], bytes] = _fetch) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    actions = parser.add_mutually_exclusive_group()
    actions.add_argument("--acquire", action="store_true", help="fetch the pages the excerpts to write need, then write")
    parser.add_argument("--rebuild", action="store_true", help="regenerate every excerpt from its pages, current or not")
    actions.add_argument("--list", action="store_true", help="print each excerpt, its module and its two pages")
    args = parser.parse_args(argv)
    try:
        found = jobs()
        if args.list:
            for job in found:
                print(f"{job.path}\t{job.module}\t{job.source.file}\t{job.licence.file}")
            return 0
        if args.acquire:
            lines = acquire(root, found, fetch, args.rebuild)
            print(f"REGENERATE-EXCERPTS: {len(lines)} page(s) fetched from {SITE} into {ACQUIRED}")
            for line in lines:
                print(line)
        written, pinned, served, unread = regenerate(root, found, args.rebuild)
    except Unavailable as exc:
        print(f"REGENERATE-EXCERPTS: unavailable here — {exc}; nothing installed", file=sys.stderr)
        return 2
    except Refused as exc:
        print(f"REGENERATE-EXCERPTS: refused — {exc}; nothing installed", file=sys.stderr)
        return 1
    print(f"REGENERATE-EXCERPTS: {len(found)} excerpt(s): {unread} current with their pinned bytes (no page read); "
          f"{pinned + served} regenerated, {pinned} from the pinned pages and {served} from the served pages, each equal "
          f"to its pin; {written} file(s) written")
    return 0


if __name__ == "__main__":
    sys.exit(main())

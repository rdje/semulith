#!/usr/bin/env python3
"""Cache-free synthetic controls for the excerpts' regeneration step (`scripts/regenerate_excerpts.py`, GEN-UNTRACK.7 a2).

Every control builds a synthetic statement page and licence page, a synthetic row of `retain_statements`' table pinned
to them, and a temporary repository root under target/, so no control reads the specification cache, the network or a
tracked excerpt. `--mutation` runs the same controls against a copy of the step with one guard removed; each must fail.
"""

from __future__ import annotations

import argparse
import hashlib
import os
from pathlib import Path
import sys
import tempfile
import types
import unittest

import regenerate_excerpts as R

ROOT = Path(__file__).resolve().parent.parent
MUTATIONS = {
    "excerpt-pin": ("    if _sha(data) != job.sha256:\n", "    if False:\n"),
    "cache-pin": ("        if pinned and _sha(data) != page.sha256:\n", "        if False:\n"),
    "served-bound": ('module.require(type(data) is bytes and 1 <= len(data) <= limit, name + " byte bound/type")',
                     'module.require(True, name + " byte bound/type")'),
    "restore": ("            module.pinned = original\n", "            pass\n"),
    "all-or-nothing": ("    made = [(job, *emit(root, job)) for job in stale(root, found, rebuild)]\n",
                       "    made = []\n    for job in stale(root, found, rebuild):\n        made.append((job, *emit(root, job)))\n"
                       "        (root / job.path).parent.mkdir(parents=True, exist_ok=True)\n"
                       "        (root / job.path).write_bytes(made[-1][1])\n"),
    "current-pin": ("    return _sha(_read(path, EXCERPT_BYTES)) == job.sha256\n", "    return True\n"),
    "rebuild": ("    return list(found) if rebuild else", "    return list(found) if False else"),
}
NAMES = (("norm:first", "§1"), ("norm:second", "§2"))
THEME = b'<meta name="antora-ui-version" content="a7f720f0">'


def sha(data):
    return hashlib.sha256(data).hexdigest()


def span(name, text=b"a synthetic <code>statement</code>, kept byte for byte\n"):
    return b'<span id="' + name.encode() + b'">' + text + b"</span>"


class RegenerationTests(unittest.TestCase):
    def setUp(self):
        R.RS.pinned = PINNED  # a mutated restore must fail its own control, not every control after it
        self.root = self.temporary_root()
        self.licence = b"preface\n" + R.RS.LICENCE_STATEMENT + b"\nafter"

    def temporary_root(self):
        base = ROOT / "target/excerpt-regeneration-controls"
        base.mkdir(parents=True, exist_ok=True)
        temporary = tempfile.TemporaryDirectory(dir=base)
        self.addCleanup(temporary.cleanup)
        return Path(temporary.name)

    def page(self, statements=None, theme=THEME):
        statements = statements or {name: span(name) for name, _ in NAMES}
        return b"<html>" + theme + b"<nav>site</nav>" + b"between".join(statements.values()) + b"</html>"

    def job(self, number, source, licence=None, *, pin_source=None, pin_licence=None):
        """A synthetic job pinned to `pin_source` (default `source`), whose excerpt pin is what those pages yield."""
        licence = self.licence if licence is None else licence
        pinned_source, pinned_licence = pin_source or source, pin_licence or licence
        excerpt = R.RS.Excerpt(f"SYNTHETIC-{number}", "A synthetic heading",
                               R.RS.Page(f"SYNTHETIC-{number}", f"priv/page-{number}.html", sha(pinned_source), "a page"),
                               R.RS.Page("SYNTHETIC-LICENCE", "priv/preface.html", sha(pinned_licence), "a preface"),
                               f"profiles/synthetic/retained/excerpt-{number}.html", "0" * 64, NAMES, "No acceptance.")
        expected = R.RS.retain_statements(excerpt, pinned_source, pinned_licence)
        return R.Job(excerpt.input_id, excerpt.retained_path, sha(expected),
                     R.Page(excerpt.source.file, excerpt.source.sha256, R.RS.PAGE_BYTES),
                     R.Page(excerpt.licence.file, excerpt.licence.sha256, R.RS.LICENCE_BYTES), (R.RS,),
                     lambda s, l, excerpt=excerpt: R.RS.retain_statements(excerpt, s, l),
                     "scripts/retain_statements.py"), expected

    def put(self, directory, file, data):
        path = self.root / directory / file
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
        return path

    def cache(self, job, source, licence=None):
        self.put(R.CACHE, job.source.file, source)
        self.put(R.CACHE, job.licence.file, self.licence if licence is None else licence)

    def served(self, job, source, licence=None):
        self.put(R.ACQUIRED, job.source.file, source)
        self.put(R.ACQUIRED, job.licence.file, self.licence if licence is None else licence)

    def test_the_pinned_cache_writes_the_excerpt(self):
        source = self.page()
        job, expected = self.job(1, source)
        self.cache(job, source)
        self.assertEqual(R.regenerate(self.root, [job]), (1, 1, 0, 0))
        self.assertEqual((self.root / job.path).read_bytes(), expected)

    def test_a_current_excerpt_is_not_rewritten(self):
        source = self.page()
        job, expected = self.job(1, source)
        self.cache(job, source)
        path = self.put("", job.path, expected)
        os.utime(path, ns=(1, 1))
        self.assertEqual(R.regenerate(self.root, [job]), (0, 0, 0, 1))
        self.assertEqual(path.stat().st_mtime_ns, 1)

    def test_a_current_excerpt_needs_no_page(self):
        """Its pin is all it could be: with no cache and no acquisition, the step reads nothing and fetches nothing."""
        job, expected = self.job(1, self.page())
        self.put("", job.path, expected)
        self.assertEqual(R.regenerate(self.root, [job]), (0, 0, 0, 1))
        self.assertEqual(R.acquire(self.root, [job], lambda url: self.fail(f"fetched {url}")), [])

    def test_rebuild_reads_the_pages_of_a_current_excerpt(self):
        source = self.page()
        job, expected = self.job(1, source)
        path = self.put("", job.path, expected)
        with self.assertRaisesRegex(R.Unavailable, "--acquire fetches it"):
            R.regenerate(self.root, [job], rebuild=True)
        self.cache(job, source)
        os.utime(path, ns=(1, 1))
        self.assertEqual(R.regenerate(self.root, [job], rebuild=True), (0, 1, 0, 0))
        self.assertEqual(path.stat().st_mtime_ns, 1)

    def test_a_stale_excerpt_is_rewritten_from_its_pages(self):
        source = self.page()
        job, expected = self.job(1, source)
        path = self.put("", job.path, expected + b"edited by hand")
        self.cache(job, source)
        self.assertEqual(R.regenerate(self.root, [job]), (1, 1, 0, 0))
        self.assertEqual(path.read_bytes(), expected)

    def test_a_rerendered_served_page_yields_the_pinned_excerpt(self):
        """The site's theme hash changed and no statement did: the page's pin differs, the excerpt's holds."""
        pinned = self.page()
        rendered = self.page(theme=b'<meta name="antora-ui-version" content="3a2643c8">')
        rendered_licence = b"<meta re-rendered>" + self.licence
        job, expected = self.job(1, pinned)
        self.served(job, rendered, rendered_licence)
        self.assertNotEqual(sha(rendered), job.source.sha256)
        self.assertEqual(R.regenerate(self.root, [job]), (1, 0, 1, 0))
        self.assertEqual((self.root / job.path).read_bytes(), expected)

    def test_a_changed_statement_refuses_by_name_and_installs_nothing(self):
        source = self.page()
        first, _ = self.job(1, source)
        second, _ = self.job(2, source)
        self.served(first, source)
        changed = self.page({"norm:first": span("norm:first", b"a CHANGED statement\n"),
                             "norm:second": span("norm:second")})
        self.put(R.ACQUIRED, second.source.file, changed)
        with self.assertRaisesRegex(R.Refused, "SYNTHETIC-2: the served pages yield .*never re-track"):
            R.regenerate(self.root, [first, second])
        self.assertFalse((self.root / first.path).exists())
        self.assertFalse((self.root / second.path).exists())

    def test_a_cache_page_that_differs_from_its_pin_refuses_even_beside_a_good_acquisition(self):
        source = self.page()
        job, _ = self.job(1, source)
        self.cache(job, source + b"tampered")
        self.served(job, source)
        with self.assertRaisesRegex(R.Refused, "the cache's priv/page-1.html differs from its pin"):
            R.regenerate(self.root, [job])

    def test_a_missing_page_is_unavailable_and_names_the_acquisition(self):
        job, _ = self.job(1, self.page())
        with self.assertRaisesRegex(R.Unavailable, r"--acquire fetches it"):
            R.regenerate(self.root, [job])

    def test_a_symlinked_page_refuses(self):
        source = self.page()
        job, _ = self.job(1, source)
        target = self.put(R.ACQUIRED, "elsewhere.html", source)
        link = self.root / R.ACQUIRED / job.source.file
        link.parent.mkdir(parents=True, exist_ok=True)
        link.symlink_to(target)
        self.put(R.ACQUIRED, job.licence.file, self.licence)
        with self.assertRaisesRegex(R.Refused, "is a symbolic link"):
            R.regenerate(self.root, [job])

    def test_the_relaxation_ends_with_the_call_even_when_it_refuses(self):
        source = self.page()
        job, _ = self.job(1, source)
        self.served(job, source, b"a licence page without the reviewed statement")
        with self.assertRaisesRegex(R.Refused, "reviewed licence statement is absent"):
            R.regenerate(self.root, [job])
        self.assertIs(R.RS.pinned, PINNED)

    def test_a_served_page_keeps_its_byte_bound(self):
        source = self.page()
        job, _ = self.job(1, source)
        self.served(job, source + b" " * R.RS.PAGE_BYTES)
        with self.assertRaisesRegex(R.Refused, "byte bound/type"):
            R.regenerate(self.root, [job])

    def test_the_acquisition_fetches_only_what_the_cache_lacks(self):
        source = self.page()
        job, expected = self.job(1, source)
        self.put(R.CACHE, job.licence.file, self.licence)
        asked = []

        def fetch(url):
            asked.append(url)
            return source

        lines = R.acquire(self.root, [job], fetch)
        self.assertEqual(asked, [R.SITE + job.source.file])
        self.assertTrue(lines[0].lstrip().startswith("MATCH"), lines)
        self.assertEqual(R.regenerate(self.root, [job]), (1, 0, 1, 0))
        self.assertEqual((self.root / job.path).read_bytes(), expected)

    def test_an_unreachable_page_is_unavailable(self):
        job, _ = self.job(1, self.page())

        def fetch(url):
            raise OSError("no route")

        with self.assertRaisesRegex(R.Unavailable, "is unreachable: no route"):
            R.acquire(self.root, [job], fetch)

    def test_the_real_jobs_are_the_modules_thirty_excerpts(self):
        """One job per excerpt the four modules pin, each relaxing the module that checks its pages."""
        found = R.jobs()
        expected = {R.D.RETAINED_PATH: R.D.RETAINED_SHA, R.M.RETAINED_PATH: R.M.RETAINED_SHA,
                    R.V.RETAINED_PATH: R.V.RETAINED_SHA}
        expected.update({e.retained_path: e.retained_sha256 for e in R.RS.EXCERPTS.values()})
        self.assertEqual(len(found), 30)
        self.assertEqual({job.path: job.sha256 for job in found}, expected)
        self.assertEqual({job.modules for job in found}, {(R.D,), (R.V,), (R.RS,)})
        for job in found:
            self.assertFalse(job.source.file.startswith(R.CACHE), job.source.file)


PINNED = R.RS.pinned


def main():
    global R, PINNED
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--mutation", choices=sorted(MUTATIONS))
    args = parser.parse_args()
    if args.mutation:
        path = ROOT / "scripts/regenerate_excerpts.py"
        source = path.read_text()
        before, after = MUTATIONS[args.mutation]
        if source.count(before) != 1:
            raise RuntimeError("mutation no longer selects exactly one guard")
        module = types.ModuleType("mutated_regenerate_excerpts")
        module.__file__ = str(path)
        sys.modules[module.__name__] = module  # dataclasses resolve their module while the copy executes
        exec(compile(source.replace(before, after), str(path), "exec"), module.__dict__)
        R = module
        PINNED = R.RS.pinned
    result = unittest.TextTestRunner(verbosity=1).run(unittest.defaultTestLoader.loadTestsFromTestCase(RegenerationTests))
    print(f"EXCERPT-REGENERATION: {result.testsRun} tests / {len(result.failures)} failures / "
          f"{len(result.errors)} errors; synthetic pages, no cache, no network")
    return 0 if result.wasSuccessful() else 1


if __name__ == "__main__":
    sys.exit(main())

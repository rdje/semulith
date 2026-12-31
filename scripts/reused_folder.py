#!/usr/bin/env python3
"""One scratch folder for all tests of a class, restored before each of them (XTASK.36).

A test that builds its own folder and removes it again costs the operating system several file events for every file. The
self-tests of PROFILE-CONSISTENCY did that 1.6 million times at every commit, and on 2026-12-31 macOS's `fseventsd`, which
keeps such events in memory, had grown to 33 GB. `@reused_folder` above a `setUp` keeps what each test is given and drops
the cost: the first test of the class builds as before, and every later one gets the same folder, in which only what the
test before it changed is put back, and its own copy of the attributes that `setUp` made.

What is put back is decided by the file system and not by the test: every entry's kind, mode, inode, size and times of
change are compared with those of the built folder. If the folder cannot be put back, it is built anew.

  python3 scripts/reused_folder.py --self-test     (run by the xtask test `reused_folder`)
"""
from copy import deepcopy
import functools
import gc
import os
from pathlib import Path
import shutil
import stat
import sys
import tempfile
import unittest
from unittest import mock
import warnings

ROOT = Path(__file__).resolve().parent.parent


def _mark(path):
    """What tells whether an entry was touched: a directory only by its mode, since its entries are compared themselves."""
    s = os.lstat(path)
    if stat.S_ISDIR(s.st_mode):
        return (s.st_mode,)
    return (s.st_mode, s.st_ino, s.st_nlink, s.st_size, s.st_mtime_ns, s.st_ctime_ns)


def _entries(root):
    """Every path below `root`, parents first."""
    found, waiting = [], [str(root)]
    while waiting:
        folder = waiting.pop()
        with os.scandir(folder) as listing:
            for entry in listing:
                found.append(entry.path)
                if entry.is_dir(follow_symlinks=False):
                    waiting.append(entry.path)
    return found


class Folder:
    """A built folder with the bytes, link targets and modes to put it back."""

    def __init__(self, root):
        self.root, self.mark, self.content = str(root), {}, {}
        self.root_mark = _mark(self.root)
        for path in _entries(self.root):
            self.mark[path] = mark = _mark(path)
            if stat.S_ISLNK(mark[0]):
                self.content[path] = os.readlink(path)
            elif stat.S_ISREG(mark[0]):
                with open(path, "rb") as file:
                    self.content[path] = file.read()
            elif not stat.S_ISDIR(mark[0]):
                raise OSError(f"neither a file, a folder nor a link: {path}")

    def restore(self):
        """Puts back what differs and returns how many entries that were."""
        changed = 0
        # A folder that a test made unreadable must be open before it can be listed. Below anything that is no longer a folder
        # nothing is looked at: through a link the path would lead out of `root`.
        real = {os.path.dirname(self.root)}
        for path, mark in [(self.root, self.root_mark), *self.mark.items()]:
            if stat.S_ISDIR(mark[0]) and os.path.dirname(path) in real and os.path.lexists(path):
                now = _mark(path)
                if stat.S_ISDIR(now[0]):
                    real.add(path)
                    if now != mark:
                        os.chmod(path, stat.S_IMODE(mark[0]))
                        changed += 1
        for path in _entries(self.root):
            if not os.path.lexists(path):
                continue  # it went with a folder removed just now
            if path not in self.mark or _mark(path) != self.mark[path]:
                if stat.S_ISDIR(os.lstat(path).st_mode):
                    shutil.rmtree(path)
                else:
                    os.unlink(path)
        for path, mark in self.mark.items():  # parents first
            if os.path.lexists(path):
                continue
            changed += 1
            if stat.S_ISDIR(mark[0]):
                os.mkdir(path)
                os.chmod(path, stat.S_IMODE(mark[0]))
            elif stat.S_ISLNK(mark[0]):
                os.symlink(self.content[path], path)
            else:
                with open(path, "xb") as file:
                    file.write(self.content[path])
                os.chmod(path, stat.S_IMODE(mark[0]))
            self.mark[path] = _mark(path)
        return changed


def reused_folder(build):
    """Decorates a `setUp` that makes its folder with `tempfile.TemporaryDirectory`."""
    built = {}

    def first(test):
        folders, cleanups, before = [], [], dict(test.__dict__)
        real = tempfile.TemporaryDirectory

        def recorded(*args, **kwargs):
            folders.append(real(*args, **kwargs))
            return folders[-1]

        # The folder must outlive this test, so what `setUp` registers belongs to the class.
        # A module that imported the name itself is given the recording one too.
        own = {"TemporaryDirectory": recorded} if "TemporaryDirectory" in build.__globals__ else {}
        with mock.patch.object(tempfile, "TemporaryDirectory", recorded), mock.patch.dict(build.__globals__, own), \
                mock.patch.object(test, "addCleanup", lambda call, *a, **k: cleanups.append((call, a, k))):
            try:
                build(test)
            except BaseException:
                for call, a, k in reversed(cleanups):
                    call(*a, **k)
                raise
        if not folders or not cleanups:
            raise TypeError("this setUp makes no folder with TemporaryDirectory, or registers no clean-up for it")
        made = {name: value for name, value in test.__dict__.items() if name not in before or before[name] is not value}
        same = {id(folder): folder for folder in folders}  # the folders themselves are shared and never copied
        kept = (deepcopy(made, dict(same)), [Folder(folder.name) for folder in folders], cleanups, same)
        built[type(test)] = kept
        type(test).addClassCleanup(finish, type(test), kept)

    def finish(owner, kept):
        if built.get(owner) is kept:
            del built[owner]
            for call, a, k in reversed(kept[2]):
                call(*a, **k)

    @functools.wraps(build)
    def setUp(test):
        kept = built.get(type(test))
        if kept is None:
            return first(test)
        try:
            for folder in kept[1]:
                folder.restore()
        except OSError:
            finish(type(test), kept)
            return first(test)
        test.__dict__.update(deepcopy(kept[0], dict(kept[3])))

    return setUp


def _state(root):
    """Everything a test can see of a folder: the entries with their modes, bytes and link targets."""
    seen = {".": stat.S_IMODE(os.lstat(root).st_mode)}
    for path in _entries(root):
        s = os.lstat(path)
        seen[os.path.relpath(path, root)] = (s.st_mode, os.readlink(path) if stat.S_ISLNK(s.st_mode) else
                                             Path(path).read_bytes() if stat.S_ISREG(s.st_mode) else None)
    return seen


# What a test may do to its folder. Each must be gone before the next test.
def _same_size(root):
    s = os.stat(root / "a/one")
    (root / "a/one").write_bytes(b"ENO")
    os.utime(root / "a/one", ns=(s.st_atime_ns, s.st_mtime_ns))


def _replaced(root):
    (root / "a/new").write_bytes(b"other")
    (root / "a/new").rename(root / "a/one")


def _file_for_folder(root):
    shutil.rmtree(root / "a")
    (root / "a").write_bytes(b"")


def _folder_for_file(root):
    (root / "a/one").unlink()
    (root / "a/one/deep").mkdir(parents=True)


def _closed(root):
    (root / "a/b").chmod(0)
    root.chmod(0o500)


CHANGES = {
    "nothing": lambda root: None,
    "other bytes": lambda root: (root / "a/one").write_bytes(b"longer than before"),
    "other bytes, same size and time": _same_size,
    "another file under the name": _replaced,
    "a mode": lambda root: (root / "a/one").chmod(0o600),
    "a file removed": lambda root: (root / "a/one").unlink(),
    "a folder removed": lambda root: shutil.rmtree(root / "a"),
    "a file added": lambda root: (root / "a/b/more").write_bytes(b"more"),
    "a folder added": lambda root: (root / "c/d").mkdir(parents=True),
    "a link turned": lambda root: ((root / "link").unlink(), (root / "link").symlink_to("elsewhere")),
    "a second name for a file": lambda root: os.link(root / "a/one", root / "a/two"),
    "a file where a folder was": _file_for_folder,
    "a folder where a file was": _folder_for_file,
    "folders closed": _closed,
    "the folder itself closed": lambda root: root.chmod(0),
}


def _fill(root):
    (root / "a/b").mkdir(parents=True)
    (root / "a/one").write_bytes(b"one")
    (root / "a/b/run").write_bytes(b"#!/bin/sh\n")
    (root / "a/b/run").chmod(0o755)
    (root / "link").symlink_to("a/one")


class ReusedFolderTests(unittest.TestCase):
    def setUp(self):
        self.base = ROOT / "target/tmp"
        self.base.mkdir(parents=True, exist_ok=True)

    def run_class(self, *bodies, build=None):
        """A class of tests with a reused folder, one test per body: its result and what each test found and where."""
        found, builds = [], []

        class Tests(unittest.TestCase):
            @reused_folder
            def setUp(self):
                folder = tempfile.TemporaryDirectory(prefix="reused-folder-", dir=ROOT / "target/tmp")
                self.addCleanup(folder.cleanup)
                self.root = Path(folder.name)
                self.names = {"a": ["one"]}
                self.same = self.names["a"]
                builds.append(self.root)
                (build or _fill)(self.root)

        for index, body in enumerate(bodies):
            def test(case, body=body):
                found.append((case.root, _state(case.root), deepcopy(case.names)))
                body(case)
            setattr(Tests, f"test_{index:03}", test)
        result = unittest.TestResult()
        unittest.defaultTestLoader.loadTestsFromTestCase(Tests).run(result)
        return result, found, builds

    def test_every_test_finds_the_folder_as_built(self):
        changes = [lambda case, change=change: change(case.root) for change in CHANGES.values()]
        result, found, builds = self.run_class(*changes, lambda case: None)
        self.assertEqual((result.errors, result.failures, result.testsRun), ([], [], len(CHANGES) + 1))
        self.assertEqual(len(builds), 1, "the folder is built once")
        for name, (root, state, _) in zip(["the build", *CHANGES], found):
            self.assertEqual((root, state), found[0][:2], f"after: {name}")

    def test_nothing_outside_is_touched_through_a_link(self):
        with tempfile.TemporaryDirectory(prefix="reused-folder-", dir=self.base) as name:
            inside, outside = Path(name, "inside"), Path(name, "outside")
            for root in (inside, outside):
                root.mkdir()
                _fill(root)
            (outside / "a/b").chmod(0o700)
            (outside / "a/one").write_bytes(b"outside")
            folder, built, left = Folder(inside), _state(inside), _state(outside)
            shutil.rmtree(inside / "a")
            (inside / "a").symlink_to(outside / "a")
            folder.restore()
            self.assertEqual((_state(inside), _state(outside)), (built, left))

    def test_an_unchanged_folder_is_not_written_to(self):
        with tempfile.TemporaryDirectory(prefix="reused-folder-", dir=self.base) as name:
            _fill(Path(name))
            folder = Folder(name)
            before = {path: os.lstat(path).st_ctime_ns for path in [name, *_entries(name)]}
            self.assertEqual(folder.restore(), 0)
            self.assertEqual({path: os.lstat(path).st_ctime_ns for path in [name, *_entries(name)]}, before)
            (Path(name) / "a/one").write_bytes(b"two")
            self.assertEqual((folder.restore(), folder.restore()), (1, 0))

    def test_each_test_has_its_own_attributes(self):
        def body(case):
            case.names["a"].append("changed")
            case.assertIs(case.names["a"], case.same, "what was one object stays one")
            case.names["b"] = []
        result, found, _ = self.run_class(body, body, body)
        self.assertTrue(result.wasSuccessful(), result.failures)
        self.assertEqual([names for _, _, names in found], [{"a": ["one"]}] * 3)

    def test_the_folder_is_gone_after_the_class(self):
        def fails(case):
            case.fail("on purpose")
        result, found, _ = self.run_class(fails, lambda case: None)
        self.assertEqual((len(result.failures), len(result.errors), result.testsRun), (1, 0, 2))
        self.assertFalse(found[0][0].exists())

    def test_a_folder_that_cannot_be_put_back_is_built_anew(self):
        def spoil(case):
            shutil.rmtree(case.root)
        result, found, builds = self.run_class(spoil, lambda case: None)
        self.assertEqual((result.errors, result.failures, len(builds)), ([], [], 2))
        self.assertEqual(found[1][1], found[0][1])
        self.assertFalse(any(root.exists() for root in builds))

    def test_a_failed_build_leaves_nothing_and_is_tried_again(self):
        tries = []

        def build(root):
            _fill(root)
            tries.append(root)
            if len(tries) == 1:
                raise RuntimeError("on purpose")
        with warnings.catch_warnings(record=True) as left_to_python:
            warnings.simplefilter("always")
            result, found, _ = self.run_class(lambda case: None, lambda case: None, build=build)
            gc.collect()
        self.assertEqual((len(result.errors), len(found), len(tries), left_to_python), (1, 1, 2, []))
        self.assertFalse(any(root.exists() for root in tries))

    def test_a_setup_without_a_folder_is_refused(self):
        class Tests(unittest.TestCase):
            @reused_folder
            def setUp(self):
                self.value = 1

            def test(self):
                pass
        result = unittest.TestResult()
        unittest.defaultTestLoader.loadTestsFromTestCase(Tests).run(result)
        self.assertIn("makes no folder", result.errors[0][1])


def self_test():
    result = unittest.TextTestRunner(verbosity=1).run(unittest.defaultTestLoader.loadTestsFromTestCase(ReusedFolderTests))
    print(f"REUSED-FOLDER --self-test: {result.testsRun} tests / {len(result.failures)} failures / {len(result.errors)} errors")
    return 0 if result.wasSuccessful() else 1


if __name__ == "__main__":
    if sys.argv[1:] != ["--self-test"]:
        raise SystemExit("usage: reused_folder.py --self-test")
    raise SystemExit(self_test())

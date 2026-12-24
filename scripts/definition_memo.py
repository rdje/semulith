#!/usr/bin/env python3
"""Read the canonical definition once in a probe that needs it a hundred times (XTASK.27).

`matched_gpr_image.canonical_guest_assembler` reads the guest assembler's whole context at every call: the encoding, the
fragments and semantics it composes, the profile and the state, twenty-three files. A probe that builds a fixture for each of
its tests calls it for each one. `install()` gives it a memory: while the files under it hold the same bytes, a call
returns the context the last read gave. A changed, added or missing file is a new read, and a refusal is never kept.

A probe installs it at the start of its `main`. Only one whose subject lies after the context may: a probe of the assembler
or of its definition must read it every time.

  python3 scripts/definition_memo.py --self-test     (run by the xtask test `definition_memo`)
"""
from __future__ import annotations

import hashlib
from pathlib import Path
import sys

import matched_gpr_image as Image


def files() -> list[Path]:
    """Every file the context may be read from; the self-test holds this list to the files a read opens."""
    unit = (Image.ROOT / Image.ENCODING_PATH).parent
    return [Image.ROOT / Image.ENCODING_PATH, unit / "profile.sexp", unit / "state.sexp",
            *sorted((Image.ROOT / "definitions").rglob("*.sexp"))]


def state() -> tuple:
    """What decides the context: the reader itself, and the name and bytes of each file."""
    return Image.A.Assembler, tuple(
        (str(path), path.is_symlink(), hashlib.sha256(path.read_bytes()).digest() if path.is_file() else None) for path in files())


def install() -> None:
    read, kept = Image.canonical_guest_assembler, {}

    def canonical_guest_assembler():
        now = state()
        if now not in kept:
            context = read()
            kept.clear()
            kept[now] = context
        return kept[now]

    Image.canonical_guest_assembler = canonical_guest_assembler


def self_test() -> int:
    import pickle
    import shutil
    import tempfile
    import unittest
    from unittest import mock

    source = b"addi x1, x0, 5\nc.addi x1, 1\ncsrrw x0, mscratch, x1\nlr.d x5, (x6)\n"
    opened: list[str] | None = None

    def hook(event, args):
        if event == "open" and opened is not None and isinstance(args[0], (str, Path)):
            opened.append(str(args[0]))

    sys.addaudithook(hook)
    fresh = Image.canonical_guest_assembler
    parsing = Path(Image.__file__).resolve().parent.parent

    class Memo(unittest.TestCase):
        def setUp(self):
            base = parsing / "target/tmp"
            base.mkdir(parents=True, exist_ok=True)
            directory = tempfile.TemporaryDirectory(prefix="definition-memo-", dir=base)
            self.addCleanup(directory.cleanup)
            self.root = Path(directory.name).resolve()
            self.unit = self.root / Path(Image.ENCODING_PATH).parent
            for path in files():
                copy = self.root / path.relative_to(parsing)
                copy.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(path, copy)
            self.read = mock.Mock(side_effect=fresh)
            for name, value in (("ROOT", self.root), ("canonical_guest_assembler", self.read)):
                patch = mock.patch.object(Image, name, value)
                patch.start()
                self.addCleanup(patch.stop)
            install()

        def contexts(self, count=2):
            return [Image.canonical_guest_assembler() for _ in range(count)]

        def test_unchanged_files_are_read_once(self):
            first, *others = self.contexts(5)
            self.assertTrue(all(other is first for other in others))
            self.assertEqual(self.read.call_count, 1)

        def test_each_file_a_read_opens_decides_the_context(self):
            nonlocal opened
            opened = []
            fresh()
            read = {Path(name).resolve() for name in opened if name.endswith(".sexp")}
            opened = None
            self.assertGreater(len(read), 20)
            self.assertLessEqual(read, {path.resolve() for path in files()})

        def test_a_change_anywhere_is_a_new_read(self):
            self.contexts()
            changes = 0
            for path in (self.unit / "encoding.sexp", self.unit / "profile.sexp", self.unit / "state.sexp",
                         self.root / "definitions/riscv/a.sem.sexp", self.root / "definitions/riscv/d.sexp"):
                with self.subTest(path=path.name):
                    path.write_bytes(path.read_bytes() + b"; one more line\n")
                    self.contexts()
                    changes += 1
                    self.assertEqual(self.read.call_count, 1 + changes)
            (self.root / "definitions/riscv/added.sexp").write_text("; new\n")
            self.contexts()
            self.assertEqual(self.read.call_count, 2 + changes)

        def test_a_refusal_is_never_kept(self):
            self.contexts()  # a good one is kept when the file breaks
            path = self.unit / "encoding.sexp"
            good = path.read_bytes()
            path.write_bytes(good + b"(")
            for _ in range(2):
                with self.assertRaises(Image.ImageUnavailable):
                    Image.canonical_guest_assembler()
            path.unlink()
            with self.assertRaises(Image.ImageUnavailable):
                Image.canonical_guest_assembler()
            self.assertEqual(self.read.call_count, 4)
            path.write_bytes(good)
            self.assertEqual(self.contexts(1)[0].ialign, 16)

        def test_another_reader_is_a_new_read(self):
            self.contexts()
            with mock.patch.object(Image.A, "Assembler", type("Assembler", (Image.A.Assembler,), {})):
                self.contexts()
            self.assertEqual(self.read.call_count, 2)

        def test_use_leaves_the_kept_context_as_a_fresh_read_gives_it(self):
            kept, = self.contexts(1)
            images = [Image.build_guest_image(source, program="use.s", entry=0x8000_0000) for _ in range(2)]
            self.assertEqual(images[0], images[1])
            self.assertEqual(self.read.call_count, 1)
            self.assertEqual(pickle.dumps(vars(kept)), pickle.dumps(vars(fresh())))

    result = unittest.TextTestRunner(verbosity=1).run(unittest.defaultTestLoader.loadTestsFromTestCase(Memo))
    print(f"DEFINITION-MEMO --self-test: {result.testsRun} tests / {len(result.failures)} failures / {len(result.errors)} errors")
    return int(not result.wasSuccessful())


if __name__ == "__main__":
    if sys.argv[1:] != ["--self-test"]:
        sys.exit(__doc__)
    sys.exit(self_test())

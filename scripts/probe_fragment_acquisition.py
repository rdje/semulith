#!/usr/bin/env python3
"""Controls for the fragments' acquisition check (`scripts/gen_fragments.py`, GEN-UNTRACK.7 b).

A fragment is written only from opcode tables that every profile's ledger pins and that are present here with their
pinned bytes. The controls build synthetic acquisitions and synthetic pins in a temporary directory under target/, so
none reads or writes the real acquisition or `definitions/`; the conflict control copies a real ledger into a temporary
root. `--mutation` runs the same controls against a copy of the generator with one guard removed; each must fail. Every
outcome is caught and compared, so a removed guard shows as a failure, never as an error.
"""

from __future__ import annotations

import argparse
import contextlib
import hashlib
import io
from pathlib import Path
import shutil
import sys
import tempfile
import types
import unittest

import gen_fragments as G
from reused_folder import reused_folder

ROOT = Path(__file__).resolve().parent.parent
MUTATIONS = {
    "pin-compare": ("        elif hashlib.sha256(path.read_bytes()).hexdigest() != pins[name]:\n", "        elif False:\n"),
    "unpinned": ("        if name not in pins:\n", "        if False:\n"),
    "symlink": ("        elif path.is_symlink():\n", "        elif False:\n"),
    "absent": ("    if absent:\n", "    if False:\n"),
    "conflict": ('                if pins.setdefault(row["name"], row["sha256"]) != row["sha256"]:\n',
                 "                if False:\n"),
}
NEEDED = ["rv_i", "arg_lut.csv"]


def sha(data):
    return hashlib.sha256(data).hexdigest()


def outcome(function, *args, **kwargs):
    """("ok", value) or ("raised", the exception's type name): a guard that is gone is a failed comparison."""
    try:
        return "ok", function(*args, **kwargs)
    except BaseException as exc:  # noqa: BLE001 — SystemExit included: a refusal is an outcome here
        return "raised", type(exc).__name__


class AcquisitionTests(unittest.TestCase):
    @reused_folder
    def setUp(self):
        base = ROOT / "target/fragment-acquisition-controls"
        base.mkdir(parents=True, exist_ok=True)
        temporary = tempfile.TemporaryDirectory(dir=base)
        self.addCleanup(temporary.cleanup)
        self.dir = Path(temporary.name)
        self.upstream = self.dir / "riscv-opcodes"
        self.upstream.mkdir()
        self.tables = {"rv_i": b"add rd rs1 rs2 31..25=0 14..12=0 6..2=0x0C 1..0=3\n", "arg_lut.csv": b'"rd", 11, 7\n'}
        self.pins = {name: sha(data) for name, data in self.tables.items()}
        for name, data in self.tables.items():
            (self.upstream / name).write_bytes(data)

    def check(self, pins=None, needed=None):
        return outcome(G.check_acquisition, self.upstream, self.pins if pins is None else pins,
                       NEEDED if needed is None else needed)

    def test_a_complete_pinned_acquisition_passes(self):
        self.assertEqual(self.check(), ("ok", ([], [])))

    def test_an_absent_table_is_unavailable_by_name(self):
        (self.upstream / "rv_i").unlink()
        self.assertEqual(self.check(), ("ok", ([], ["rv_i"])))

    def test_a_table_with_other_bytes_refuses_by_name(self):
        (self.upstream / "rv_i").write_bytes(self.tables["rv_i"] + b"sub rd rs1 rs2\n")
        kind, value = self.check()
        self.assertEqual(kind, "ok", value)
        self.assertEqual(len(value[0]), 1, value)
        self.assertIn("rv_i differs from its pin", value[0][0])

    def test_a_table_no_ledger_pins_refuses_by_name(self):
        kind, value = self.check(pins={"arg_lut.csv": self.pins["arg_lut.csv"]})
        self.assertEqual(kind, "ok", value)
        self.assertEqual(len(value[0]), 1, value)
        self.assertIn("rv_i is read by a fragment but pinned by no ledger", value[0][0])

    def test_a_symbolic_link_refuses_even_to_the_pinned_bytes(self):
        (self.upstream / "rv_i").rename(self.dir / "elsewhere")
        (self.upstream / "rv_i").symlink_to(self.dir / "elsewhere")
        kind, value = self.check()
        self.assertEqual(kind, "ok", value)
        self.assertEqual(len(value[0]), 1, value)
        self.assertIn("rv_i is a symbolic link", value[0][0])

    def run_main(self, upstream):
        """The generator's exit status with its acquisition at `upstream`, writing (if at all) into scratch."""
        saved, G.UPSTREAM = G.UPSTREAM, upstream
        out = self.dir / "out"
        try:
            with contextlib.redirect_stderr(io.StringIO()), contextlib.redirect_stdout(io.StringIO()):
                result = outcome(G.main, ["--out-dir", str(out)])
        finally:
            G.UPSTREAM = saved
        return result, sorted(p.name for p in out.rglob("*.sexp")) if out.exists() else []

    def real_acquisition(self):
        """A copy of this host's pinned tables, or None where they are not acquired (a fresh clone, hosted CI)."""
        refused, absent = G.check_acquisition(G.UPSTREAM, G.pinned_tables(), G.tables_read())
        if refused or absent:
            return None
        copy = self.dir / "real"
        copy.mkdir()
        for name in G.tables_read():
            shutil.copyfile(G.UPSTREAM / name, copy / name)
        return copy

    def test_the_generator_stops_without_the_acquisition_and_writes_nothing(self):
        self.assertEqual(self.run_main(self.dir / "never-acquired"), (("ok", 2), []))

    def test_the_generator_refuses_tables_that_differ_and_writes_nothing(self):
        """Every table present, none with its pinned bytes (the real ledgers' pins): refused before any is parsed."""
        fake = self.dir / "fake"
        fake.mkdir()
        for name in G.tables_read():
            (fake / name).write_bytes(b"not the pinned bytes\n")
        self.assertEqual(self.run_main(fake), (("ok", 1), []))

    def test_the_generator_writes_every_fragment_from_a_complete_acquisition(self):
        copy = self.real_acquisition()
        if copy is None:
            self.skipTest("the opcode tables are not acquired here")
        status, written = self.run_main(copy)
        self.assertEqual(status, ("ok", 0))
        self.assertEqual(written, sorted(Path(row[0]).name for row in G.FRAGMENTS))

    def test_two_ledgers_that_pin_one_table_twice_refuse(self):
        root = self.dir / "root"
        ledger = ROOT / "profiles/rv64i-lab-v0/references.sexp"
        for unit, data in (("a", ledger.read_bytes()), ("b", ledger.read_bytes().replace(b"146e297d", b"046e297d", 1))):
            (root / "profiles" / unit).mkdir(parents=True)
            (root / "profiles" / unit / "references.sexp").write_bytes(data)
        self.assertNotEqual((root / "profiles/a/references.sexp").read_bytes(),
                            (root / "profiles/b/references.sexp").read_bytes())
        self.assertEqual(outcome(G.pinned_tables, root), ("raised", "SystemExit"))

    def test_the_real_ledgers_pin_every_table_a_fragment_reads(self):
        pins = G.pinned_tables()
        self.assertEqual([name for name in G.tables_read() if name not in pins], [])


def main():
    global G
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--mutation", choices=sorted(MUTATIONS))
    args = parser.parse_args()
    if args.mutation:
        path = ROOT / "scripts/gen_fragments.py"
        source = path.read_text()
        before, after = MUTATIONS[args.mutation]
        if source.count(before) != 1:
            raise RuntimeError("mutation no longer selects exactly one guard")
        module = types.ModuleType("mutated_gen_fragments")
        module.__file__ = str(path)
        sys.modules[module.__name__] = module
        exec(compile(source.replace(before, after), str(path), "exec"), module.__dict__)
        G = module
    result = unittest.TextTestRunner(verbosity=1).run(unittest.defaultTestLoader.loadTestsFromTestCase(AcquisitionTests))
    print(f"FRAGMENT-ACQUISITION: {result.testsRun} tests / {len(result.failures)} failures / "
          f"{len(result.errors)} errors; synthetic acquisitions and pins, no network")
    return 0 if result.wasSuccessful() else 1


if __name__ == "__main__":
    sys.exit(main())

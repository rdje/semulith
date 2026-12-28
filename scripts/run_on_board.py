#!/usr/bin/env python3
"""Run a RISC-V assembly file on `netboard-lab-v0` (P5-BOARD.16), `virtboard-lab-v0` (P5-BOARD.15), `computer-lab-v0` (P7-COMPUTER.2), `oddboard-lab-v0` (BOARD-COMPOSE.3) or
`clockboard-lab-v0` (BOARD-COMPOSE.7).

  python3 scripts/run_on_board.py hello.s [--board NAME] [--serial-input TEXT] [--frames FILE] [--steps N] [--semulith BINARY]

The file is assembled with the project's assembler (`scripts/riscv_asm.py`, with `rv64gc-lab-v0`'s encoding) into
`target/board-programs/<name>.elf`, and `semulith board run` runs it: the console text on standard output, what became of the
run on standard error. A program starts where the board's RAM for programs begins (`load-region` in its `board.sexp`), 0x8000_0000 on the first three
boards, in machine mode, with every register zero unless the board's dossier says otherwise. It ends by jumping to itself, or on the other boards by a store to the test device. `--semulith` names a built `semulith`; without it Cargo builds and runs the release one. Operands are written as in `profiles/netboard-lab-v0/probes/`: `lw x6, x5, 0x18` and `sw x6, 0x18, x5`.

An ELF file from any other tool needs no step in between: `cargo run --release -p semulith-cli -- board run program.elf`.
"""
from __future__ import annotations

import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import sexp                                                    # noqa: E402
from riscv_asm import Assembler, AsmError, write_elf64          # noqa: E402

REPO = Path(__file__).resolve().parent.parent
ENTRY = 0x8000_0000


def named(options: list[str], option: str) -> str | None:
    """The value of an option in the command's two forms, `--board NAME` and `--board=NAME`."""
    for at, text in enumerate(options):
        if text == option and at + 1 < len(options):
            return options[at + 1]
        if text.startswith(option + "="):
            return text[len(option) + 1:]
    return None


def entry_on(board: str | None) -> int:
    """Where a program for `board` begins. A board that nobody has described is the command's to refuse."""
    path = REPO / "profiles" / (board or "") / "board.sexp"
    if not board or "/" in board or not path.is_file():
        return ENTRY
    def child(form, head):
        return next(part for part in form if isinstance(part, list) and part[0] == head)
    [definition] = [form for form in sexp.read_file(path) if isinstance(form, list)]
    load = child(child(definition, "boot"), "load-region")[1]
    regions = [part for part in child(definition, "memory-map") if isinstance(part, list) and part[0] == "region"]
    [region] = [region for region in regions if child(region, "name")[1] == load]
    return int(child(region, "base")[1], 0)


def main(argv: list[str]) -> int:
    if not argv or argv[0].startswith("-"):
        print(__doc__, file=sys.stderr)
        return 2
    source, options = Path(argv[0]), argv[1:]
    semulith = ["cargo", "run", "-q", "--release", "--offline", "--manifest-path", str(REPO / "Cargo.toml"), "-p", "semulith-cli", "--"]
    if "--semulith" in options[:-1]:
        at = options.index("--semulith")
        semulith = [options[at + 1]]
        del options[at:at + 2]
    try:
        entry = entry_on(named(options, "--board"))
        lines = source.read_text().splitlines()
        image = Assembler(REPO / "profiles/rv64gc-lab-v0/encoding.sexp").assemble_image(lines, entry)
    except (OSError, UnicodeDecodeError, AsmError) as exc:
        print(f"run_on_board: {source}: {exc}", file=sys.stderr)
        return 2
    if not image:
        print(f"run_on_board: {source}: no instruction", file=sys.stderr)
        return 2
    program = REPO / "target/board-programs" / f"{source.stem}.elf"
    program.parent.mkdir(parents=True, exist_ok=True)
    write_elf64(program, entry, image, 16)
    return subprocess.run([*semulith, "board", "run", str(program), *options]).returncode


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

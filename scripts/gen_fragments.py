#!/usr/bin/env python3
"""Generate the reusable definition FRAGMENTS the repository owns.

A fragment is a complete, independently checkable description of one thing — an ISA base, an
extension — and lives under `definitions/` because it is shared by every unit that composes it.
A unit's `encoding.sexp` names fragments; it never carries a copy of an instruction.

⛔ THE GAP THIS CLOSES, measured. Before this file existed the assembler read its encodings from
`target/refs/riscv-opcodes` — untracked and network-acquired — so `git ls-files | grep -c
riscv-opcodes` returned `0` and a fresh clone could not build a model at all. The project's own
rule is that a constant which is a function of an external document is derived or gated, never
assumed present; its own tooling was breaking that rule.

The fragments are generated outputs (GEN-UNTRACK.7, decision_acquired-inputs-are-fetched-by-pin.md):
`make sources` writes them first, before the crates' sources that compose them, from the opcode
tables `make refs` acquires from one pinned upstream commit (scripts/fetch_references.sh
--encoding-only). Before reading a table this generator checks the acquisition against every
profile's ledger: each table it reads must be pinned there, present, and equal to its pin. A table
that is absent stops it as unavailable here, naming `make refs`; one that differs from its pin, or
that no ledger pins, is refused by name. A fragment is never written from an unchecked table.

Usage:  scripts/gen_fragments.py [--out-dir DIR]   (default: the repository root, so
        definitions/riscv/*.sexp; with DIR, DIR/definitions/riscv/*.sexp)
Exit:   0 written; 1 a table differs from its pin or is pinned nowhere; 2 a table is absent here.
"""

from __future__ import annotations

import argparse
import hashlib
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

ROOT = Path(__file__).resolve().parent.parent
UPSTREAM = ROOT / "target/refs/riscv-opcodes"
LEDGERS = "profiles/*/references.sexp"  # each one's encoding_source rows pin the tables by name and digest
ACQUIRE = "make refs"  # bash scripts/fetch_references.sh --encoding-only, once per profile
SOURCE_FILES = ("rv_i", "rv64_i", "arg_lut.csv", "constants.py")
# Only the operand fields this profile's instructions actually use are emitted: an encoding file
# listing fields nothing references would invite a reader to believe they are supported. `fm`,
# `pred` and `succ` are FENCE's (`P2-SCALAR.1`: a guest assembles `fence`, and the fields come
# from the pinned `arg_lut.csv` like every other — derived, never typed).
USED_FIELDS = ("rd", "rs1", "rs2", "imm12", "imm20", "shamtd", "shamtw",
               "imm12hi", "imm12lo", "jimm20", "bimm12hi", "bimm12lo",
               "fm", "pred", "succ")

def sha256(path: Path) -> str:
    return subprocess.run(["shasum", "-a", "256", str(path)],
                          capture_output=True, text=True, check=True).stdout.split()[0]


RV32C_REGISTERS = ("rd_p", "rs1_p", "rs2_p", "rd_rs1_p", "rd_rs1_n0", "rd_n0", "rd_n2", "rs1_n0", "c_rs1_n0",
                   "c_rs2", "c_rs2_n0")
RV32C_IMMEDIATES = ("c_nzuimm10", "c_uimm7lo", "c_uimm7hi", "c_nzimm6lo", "c_nzimm6hi", "c_imm6lo", "c_imm6hi",
                    "c_nzimm10hi", "c_nzimm10lo", "c_nzimm18hi", "c_nzimm18lo", "c_imm12", "c_bimm9lo", "c_bimm9hi",
                    "c_nzuimm5", "c_nzuimm6lo", "c_uimm8splo", "c_uimm8sphi", "c_uimm8sp_s")

FRAGMENTS = (
    # (output, fragment id, kind, tables, requires, fields, scatter, pseudo, note)
    # requires: the fragment ids this one depends on, one (requires "…") form each — an
    #          empty tuple emits the bare `(requires)` marker.
    # fields:  the operand fields THIS fragment owns (positions from the pinned arg_lut.csv,
    #          derived never typed) — a base defines the formats its extensions reuse; an
    #          extension owns the fields its instructions introduce.
    # scatter: emit the scrambled-immediate layouts (the base's B/J formats).
    # pseudo:  True: also emit the tables' $pseudo_op rows as (pseudo …) assembler spellings —
    #          only for a fragment whose selected forms exist upstream ONLY as pseudo-ops
    #          (Zicntr's counter reads; measured at the P4-SYSTEM.2 re-pin). A tuple of names: those
    #          pseudo rows are INSTRUCTIONS of this fragment, because the instruction they narrow is
    #          not in its composition (RV32's shifts by a constant, MCU-FE310.1). "ROW as NAME" gives
    #          the row the name that the specification has for it.
    ("definitions/riscv/rv64i.sexp", "riscv/rv64i", "isa-base", ("rv_i", "rv64_i"), (),
     USED_FIELDS, True, False,
     "The RV64I base: the 52 instructions every RV64 profile starts from. Carries the operand "
     "field table and the scattered-immediate layouts, because a base defines the formats its "
     "extensions reuse."),
    ("definitions/riscv/m.sexp", "riscv/m", "isa-extension", ("rv_m", "rv64_m"),
     ("riscv/rv64i",), (), False, False,
     "The M extension: integer multiply and divide. REQUIRES a base, because it reuses the base's "
     "R-type operand fields and defines none of its own — a fragment with a hidden dependency is a "
     "fragment that composes by luck."),
    ("definitions/riscv/zicsr.sexp", "riscv/zicsr", "isa-extension", ("rv_zicsr",),
     ("riscv/rv64i",), ("csr", "zimm5"), False, False,
     "The Zicsr extension: the CSR access instructions csrrw/csrrs/csrrc and their immediate "
     "forms. It OWNS the csr and zimm5 operand fields (the base's field table predates them, and "
     "a field nothing owns is a field nobody can check); csr shares bits 31..20 with imm12 and "
     "the pinned arg_lut.csv distinguishes them by field name. REQUIRES a base: it reuses rd/rs1 "
     "from it (P4-SYSTEM.2 slice a)."),
    ("definitions/riscv/zicntr.sexp", "riscv/zicntr", "isa-extension", ("rv_zicntr",),
     ("riscv/rv64i", "riscv/zicsr"), (), False, True,
     "The Zicntr extension: the base counter reads rdcycle/rdtime/rdinstret. It adds NO new "
     "encodings — upstream carries the three only as $pseudo_op rows of Zicsr's csrrs, each "
     "fully fixed by its row — so the fragment carries them as (pseudo …) assembler spellings "
     "and the encoding space is untouched. It REQUIRES Zicsr by name (the pinned rows say "
     "rv_zicsr::csrrs — the realizing instruction lives there), not only the base "
     "(P4-SYSTEM.2 slice a)."),
    ("definitions/riscv/system.sexp", "riscv/system", "isa-extension", ("rv_system", "rv_s"),
     ("riscv/rv64i",), (), False, False,
     "The privileged system instructions: mret and wfi (rv_system), sret and sfence.vma (rv_s) "
     "— the profile's selection from RVP-INSNS 18.1 (D-PRIV-INSNS). REQUIRES a base, because "
     "ecall/ebreak own the neighbouring fixed points of the SYSTEM opcode (P4-SYSTEM.2 "
     "slice a)."),
    ("definitions/riscv/a.sexp", "riscv/a", "isa-extension", ("rv_a", "rv64_a"),
     ("riscv/rv64i",), ("aq", "rl"), False, False,
     "The A extension: the atomic memory operations — Zalrsc's load-reserved/"
     "store-conditional pairs and Zaamo's nine AMOs, each .W and .D (22 forms; the pinned "
     "RVWMO chapter's Tables 6/7 enumerate exactly this set). It OWNS the aq and rl operand "
     "fields (the ordering bits — the pinned arg_lut.csv carries them at 26..26 and 25..25 "
     "and the combined aqrl at 26..25; the tables list aq and rl as separate operand "
     "tokens, and the .aq/.rl/.aqrl mnemonic suffix supplies their VALUES at assembly "
     "time, so they are never positional operand spellings). lr's rs2-must-be-zero rule "
     "is the row's own 24..20=0 fixed field, not a special case. REQUIRES a base: it "
     "reuses rd/rs1/rs2 from it (P4-SYSTEM.4 slice a)."),
    ("definitions/riscv/zifencei.sexp", "riscv/zifencei", "isa-extension", ("rv_zifencei",),
     ("riscv/rv64i",), (), False, False,
     "The Zifencei extension: fence.i, the instruction-fetch synchronization instruction — "
     "ONE form (the pinned table's single row). It owns NO operand fields: imm12/rs1/rd are "
     "the base's, and the chapter's own rule is that base implementations shall IGNORE them "
     "(standard software shall zero them) — they are decoded, never legalization-rejected. "
     "funct3=1 sits beside fence's 0 inside the MISC-MEM opcode (P4-SYSTEM.6 slice a)."),
    ("definitions/riscv/f.sexp", "riscv/f", "isa-extension", ("rv_f", "rv64_f"),
     ("riscv/rv64i",), ("rs3", "rm"), False, False,
     "The F extension: single-precision floating point — 30 forms (26 in rv_f: the "
     "FLW/FSW transfers, the four fused multiply-adds, add/sub/mul/div/sqrt, sign "
     "injection, min/max, the three compares, fclass, the 32-bit integer conversions "
     "and the FMV bit moves; 4 in rv64_f: the 64-bit integer conversions). It OWNS rs3 "
     "(the fused forms' third source) and rm (the rounding-mode field, which sits where "
     "the non-rounding rows carry a fixed funct3 — the rows decide which). rd/rs1/rs2 "
     "and the load/store immediates are the base's fields: which REGISTER FILE an "
     "operand addresses is the instruction's semantics (f.sem.sexp), not its encoding "
     "— the pinned rows name only the field. The tables' 13 $pseudo_op rows are NOT "
     "carried: they spell real forms (the rv64i write-it-out policy), and the pseudo "
     "flag is for forms that exist upstream ONLY as pseudo-ops (P4-SYSTEM.7 slice c2)."),
    ("definitions/riscv/d.sexp", "riscv/d", "isa-extension", ("rv_d", "rv64_d"),
     ("riscv/rv64i", "riscv/f"), (), False, False,
     "The D extension: double-precision floating point — 32 forms (26 in rv_d: the "
     "FLD/FSD transfers, the four fused multiply-adds, add/sub/mul/div/sqrt, sign "
     "injection, min/max, the two format conversions FCVT.S.D/FCVT.D.S, the three "
     "compares, fclass and the 32-bit integer conversions; 6 in rv64_d: the 64-bit "
     "integer conversions and the FMV.X.D/FMV.D.X bit moves). It owns NO operand field: "
     "rs3 and rm are F's, and it REQUIRES riscv/f by name for them — and because the "
     "chapter states it (D depends on F, RVI-D 21.1). The tables' 3 $pseudo_op rows "
     "(fmv.d/fabs.d/fneg.d) are NOT carried: they spell the sign-injection forms (the "
     "rv64i write-it-out policy, as F's) (P4-SYSTEM.7 slice d1)."),
    ("definitions/riscv/c.sexp", "riscv/c", "isa-extension", ("rv_c", "rv64_c", "rv_c_d"),
     ("riscv/rv64i", "riscv/f", "riscv/d"), ('rd_p', 'rs1_p', 'rs2_p', 'rd_rs1_p', 'rd_rs1_n0', 'rd_n0', 'rd_n2', 'rs1_n0', 'c_rs1_n0', 'c_rs2', 'c_rs2_n0', 'c_nzuimm10', 'c_uimm7lo', 'c_uimm7hi', 'c_uimm8lo', 'c_uimm8hi', 'c_nzimm6lo', 'c_nzimm6hi', 'c_imm6lo', 'c_imm6hi', 'c_nzimm10hi', 'c_nzimm10lo', 'c_nzimm18hi', 'c_nzimm18lo', 'c_imm12', 'c_bimm9lo', 'c_bimm9hi', 'c_nzuimm6lo', 'c_nzuimm6hi', 'c_uimm8splo', 'c_uimm8sphi', 'c_uimm8sp_s', 'c_uimm9splo', 'c_uimm9sphi', 'c_uimm9sp_s'), ('c_nzuimm10', 'c_uimm7lo', 'c_uimm7hi', 'c_uimm8lo', 'c_uimm8hi', 'c_nzimm6lo', 'c_nzimm6hi', 'c_imm6lo', 'c_imm6hi', 'c_nzimm10hi', 'c_nzimm10lo', 'c_nzimm18hi', 'c_nzimm18lo', 'c_imm12', 'c_bimm9lo', 'c_bimm9hi', 'c_nzuimm6lo', 'c_nzuimm6hi', 'c_uimm8splo', 'c_uimm8sphi', 'c_uimm8sp_s', 'c_uimm9splo', 'c_uimm9sphi', 'c_uimm9sp_s'), False,
     "The compressed instructions at RV64 with D — Zca (rv_c 23 + rv64_c 10) and Zcd (rv_c_d: "
     "c.fld, c.fsd, c.fldsp, c.fsdsp), 37 16-bit forms; the RV32-only rows (rv32_c, rv32_c_f) are "
     "not carried (RVI-ZC 28.1.4). It OWNS the compressed operand fields: the 3-bit registers "
     "(rd_p, rs1_p, rs2_p, rd_rs1_p — x8..x15), the 5-bit register fields under their upstream "
     "constraint NAMES (rd_n0, rd_n2, c_rs2_n0 …: the names are upstream's, the constraints are "
     "NOT decoded from them — most name HINTs, which execute their expansion), and every scrambled "
     "immediate PIECE (lo/hi), its bits mapped by the pinned descriptor table. The six upstream "
     "overlaps are DECLARED specializations (constants.py overlapping_instructions): the special "
     "row decodes first. It REQUIRES riscv/d for Zcd's transfers (P4-SYSTEM.12 slice a)."),
    # ---- the 32-bit forms (MCU-FE310.1). Their encodings are the same rows; what differs is the width that the semantics
    #      beside them state, and the few rows upstream keeps in its rv32_* tables.
    ("definitions/riscv/rv32i.sexp", "riscv/rv32i", "isa-base", ("rv_i", "rv32_i"), (),
     tuple(f for f in USED_FIELDS if f != "shamtd"), True, ("slli", "srli", "srai"),
     "The RV32I base: rv_i's instructions and the three shifts by a constant, whose amount has 5 bits here. Upstream "
     "lists those three only as pseudo rows of RV64I's, because each fixes one bit more; in RV32I they are the "
     "instructions themselves, so this fragment carries them as such."),
    ("definitions/riscv/rv32m.sexp", "riscv/rv32m", "isa-extension", ("rv_m",),
     ("riscv/rv32i",), (), False, False,
     "The M extension on RV32: the eight forms at the register's width, and none of the *W forms."),
    ("definitions/riscv/rv32a.sexp", "riscv/rv32a", "isa-extension", ("rv_a",),
     ("riscv/rv32i",), ("aq", "rl"), False, False,
     "The A extension on RV32: LR.W, SC.W and the nine AMO*.W. It owns aq and rl, as riscv/a does."),
    ("definitions/riscv/rv32-zicsr.sexp", "riscv/rv32-zicsr", "isa-extension", ("rv_zicsr",),
     ("riscv/rv32i",), ("csr", "zimm5"), False, False,
     "The Zicsr extension over the RV32I base; it owns csr and zimm5, as riscv/zicsr does."),
    ("definitions/riscv/rv32-system.sexp", "riscv/rv32-system", "isa-extension", ("rv_system",),
     ("riscv/rv32i",), (), False, False,
     "The privileged instructions of a hart without supervisor mode: mret and wfi. sret and sfence.vma belong to that "
     "mode (the table rv_s), so on such a hart their words are illegal instructions."),
    ("definitions/riscv/rv32-zifencei.sexp", "riscv/rv32-zifencei", "isa-extension", ("rv_zifencei",),
     ("riscv/rv32i",), (), False, False,
     "The Zifencei extension over the RV32I base: fence.i."),
    ("definitions/riscv/rv32c.sexp", "riscv/rv32c", "isa-extension", ("rv_c", "rv32_c"),
     ("riscv/rv32i",), RV32C_REGISTERS + RV32C_IMMEDIATES, RV32C_IMMEDIATES, ("c.slli", "c.srli", "c.srai"),
     "The compressed instructions of RV32 without floating point: rv_c's rows and rv32_c's c.jal. The three shifts are "
     "carried from upstream's pseudo rows, as RV32I's are: bit 12, the sixth bit of the amount, must be zero, and the "
     "words with that bit set are designated for custom extensions (RVI-C, 27.1.5.2)."),
    # ---- the bit-manipulation and code-size extensions at 32 bits, and a wfi for user mode too (MCU-RP2350.1).
    ("definitions/riscv/rv32-system-user-wait.sexp", "riscv/rv32-system-user-wait", "isa-extension", ("rv_system",),
     ("riscv/rv32i",), (), False, False,
     "mret and wfi of a hart without supervisor mode whose user mode can wait. The words are those of riscv/rv32-system, and "
     "a hart composes one of the two: they differ in what wfi does in user mode."),
    ("definitions/riscv/rv32-zba.sexp", "riscv/rv32-zba", "isa-extension", ("rv_zba",),
     ("riscv/rv32i",), (), False, False,
     "The Zba extension on RV32: the three additions of a shifted register."),
    ("definitions/riscv/rv32-zbb.sexp", "riscv/rv32-zbb", "isa-extension", ("rv_zbb", "rv32_zbb"),
     ("riscv/rv32i",), (), False, ("rev8.rv32 as rev8", "rori.rv32 as rori"),
     "The Zbb extension on RV32. rev8 and rori have words of their own here, which upstream keeps in pseudo rows. "
     "zext.h is not among them: its word is that of Zbkb's pack with x0 as second source, and does the same, so a "
     "hart with both extensions has it there. A hart with Zbb alone would need the row."),
    ("definitions/riscv/rv32-zbs.sexp", "riscv/rv32-zbs", "isa-extension", ("rv_zbs", "rv32_zbs"),
     ("riscv/rv32i",), (), False,
     ("bclri.rv32 as bclri", "bexti.rv32 as bexti", "binvi.rv32 as binvi", "bseti.rv32 as bseti"),
     "The Zbs extension on RV32: one bit cleared, read, turned over or set, its index in a register or in the word. "
     "The four with the index in the word are upstream's pseudo rows, as RV32I's shifts by a constant are."),
    ("definitions/riscv/rv32-zbkb.sexp", "riscv/rv32-zbkb", "isa-extension", ("rv_zbkb", "rv32_zbkb"),
     ("riscv/rv32i", "riscv/rv32-zbb"), (), False, False,
     "What the Zbkb extension has on RV32 beyond Zbb: pack, packh, brev8, zip and unzip. The others of its "
     "instructions (rol, ror, rori, andn, orn, xnor, rev8) are Zbb's, so this fragment requires that one."),
    ("definitions/riscv/rv32-zcb.sexp", "riscv/rv32-zcb", "isa-extension", ("rv_zcb",),
     ("riscv/rv32c", "riscv/rv32m", "riscv/rv32-zbb"), ("c_uimm2", "c_uimm1"), False, False,
     "The Zcb extension on RV32: loads and stores of bytes and halfwords, four widenings, c.not and c.mul in 16 "
     "bits. Upstream's descriptor table has no layout for its two offsets, so the rules take the bits apart."),
    ("definitions/riscv/rv32-zcmp.sexp", "riscv/rv32-zcmp", "isa-extension", ("rv_zcmp",),
     ("riscv/rv32c",), ("c_rlist", "c_spimm", "c_sreg1", "c_sreg2"), False, False,
     "The Zcmp extension on RV32: push, pop and two moves of a pair, each in 16 bits. Its words are those of Zcd's "
     "c.fsdsp, so no hart has both."),
)
# Rows of a fragment's tables that another fragment it requires carries already.
CARRIED_ELSEWHERE = {"riscv/rv32-zbkb": ("rev8.rv32",)}


def tables_read() -> list[str]:
    """Every upstream file a fragment is generated from: each fragment's tables, the field table and the layouts."""
    return sorted({table for row in FRAGMENTS for table in row[3]} | {"arg_lut.csv", "constants.py"})


def pinned_tables(root: Path = ROOT) -> dict[str, str]:
    """Each encoding table some profile's ledger pins, by name, to its digest. Two ledgers that pin one name to two
    digests are refused: the fragments would have no one source."""
    import dossier_sexp as D  # here, not above: the module reads profiles, and only this check needs it
    pins: dict[str, str] = {}
    for ledger in sorted(root.glob(LEDGERS)):
        for source in D.load_references(ledger).get("encoding_source", []):
            for row in source.get("file", []):
                if pins.setdefault(row["name"], row["sha256"]) != row["sha256"]:
                    raise SystemExit(f"gen_fragments: REFUSED — {row['name']} is pinned to two digests "
                                     f"({ledger.relative_to(root).as_posix()} disagrees with another ledger)")
    return pins


def check_acquisition(upstream: Path, pins: dict[str, str], needed: list[str]) -> tuple[list[str], list[str]]:
    """(the findings that refuse, the tables absent here): a needed table no ledger pins, a symbolic link, or a table
    with other bytes than its pin refuses; an absent one is unavailable until it is acquired."""
    refused, absent = [], []
    for name in needed:
        path = upstream / name
        if name not in pins:
            refused.append(f"{name} is read by a fragment but pinned by no ledger ({LEDGERS})")
        elif path.is_symlink():
            refused.append(f"{name} is a symbolic link; an acquisition holds the files themselves")
        elif not path.is_file():
            absent.append(name)
        elif hashlib.sha256(path.read_bytes()).hexdigest() != pins[name]:
            refused.append(f"{name} differs from its pin {pins[name][:12]}… (an acquisition from a moving branch?)")
    return refused, absent


def load_overlaps(path: Path) -> dict[str, set[str]]:
    """The pinned table's own list of instruction pairs that overlap by design
    (`overlapping_instructions`, upstream names with `_` for `.`)."""
    import re
    text = path.read_text()
    body = re.search(r"overlapping_instructions\s*=\s*\{(.*?)\n\}", text, re.S)
    if not body:
        raise SystemExit(f"gen_fragments: {path}: no overlapping_instructions table — the format changed")
    out: dict[str, set[str]] = {}
    for a, rest in re.findall(r'"([a-z0-9_]+)":\s*\{([^}]*)\}', body.group(1)):
        out[a.replace("_", ".")] = {b.replace("_", ".") for b in re.findall(r'"([a-z0-9_]+)"', rest)}
    return out


def specializations(insns: dict, overlaps: dict[str, set[str]], rel: str) -> list[tuple[str, str]]:
    """The declared pairs among THIS fragment's rows, each oriented special ⊂ general by the
    fixed bits — and REFUSED if neither row's word set contains the other's (an overlap that
    is not a specialization is a decode ambiguity no declaration can make legal)."""
    def mv(i):
        m = v = 0
        for hi, lo, val in i.fixed:
            m |= ((1 << (hi - lo + 1)) - 1) << lo
            v |= val << lo
        return m, v
    out = []
    for a, bs in sorted(overlaps.items()):
        for b in sorted(bs):
            if a not in insns or b not in insns:
                continue
            (ma, va), (mb, vb) = mv(insns[a]), mv(insns[b])
            if ma & ~mb == 0 and mb & ~ma and (va ^ vb) & ma == 0:
                out.append((b, a))                      # b's fixed bits ⊋ a's: b is special
            elif mb & ~ma == 0 and ma & ~mb and (va ^ vb) & mb == 0:
                out.append((a, b))
            else:
                raise SystemExit(f"gen_fragments: {rel}: {a} and {b} are listed as overlapping, but "
                                 f"neither's word set strictly contains the other's")
    return sorted(out)


def regenerate(out_root: Path = ROOT) -> int:
    from riscv_asm import AsmError, load_arg_lut, load_encodings, load_immediate_layout, \
        load_pseudo_ops
    arg_lut = load_arg_lut(UPSTREAM / "arg_lut.csv")
    layout = load_immediate_layout(UPSTREAM / "constants.py", arg_lut)
    overlaps = load_overlaps(UPSTREAM / "constants.py")
    for rel, fid, kind, tables, requires, fields, scatter, pseudo, note in FRAGMENTS:
        insns = load_encodings([UPSTREAM / t for t in tables], allow_empty=pseudo is True)
        pseudos = load_pseudo_ops([UPSTREAM / t for t in tables]) if pseudo else {}
        for name in CARRIED_ELSEWHERE.get(fid, ()):
            del insns[name]
        if pseudo and pseudo is not True:
            rows = [n.split(" as ") for n in pseudo]
            pseudo = {row: rest[0] if rest else row for row, *rest in rows}
            unlisted = [n for n in pseudo if n not in pseudos or n in insns]
            if unlisted:
                raise AsmError(f"{rel}: {', '.join(unlisted)}: not a pseudo row of {', '.join(tables)}, "
                               "or an instruction there already")
            insns.update({named: pseudos[row] for row, named in pseudo.items()})
            pseudos = {}
        if not insns and not pseudos:
            raise AsmError(f"{rel}: the pinned tables yielded neither instructions nor "
                           f"pseudo-ops — an empty fragment is not a valid one")
        L = [f";; {Path(rel).name} — a reusable definition FRAGMENT ({kind}).", ";;",
             ";; A fragment is a complete, independently checkable description of ONE thing. It",
             ";; lives here rather than inside a profile because a base ISA is shared by every",
             ";; profile that composes it — copying it per profile would be the duplication the",
             ";; composition model exists to avoid. A unit COMPOSES fragments;",
             ";; `scripts/check_encoding_disjoint.py` decides whether a composition is legal.", ";;",
             f";; {note}", ";;",
             ";; Generated by `scripts/gen_fragments.py`. Do not edit by hand.", "",
             "(fragment", f'  (id "{fid}")', f"  (kind {kind})"]
        if requires:
            L += [f'  (requires "{r}")' for r in requires]
        else:
            L.append("  (requires)")
        L.append("  (source")
        for t in tables:
            L.append(f'    (file (name "{t}") (sha256 "{sha256(UPSTREAM / t)}"))')
        L += ['    (origin "https://github.com/riscv/riscv-opcodes")',
              '    (license "BSD-3-Clause"))', ""]
        if fields:
            L.append("  ;; ---- operand field positions, inclusive bit ranges ------------------")
            for n in fields:
                hi, lo = arg_lut[n]
                L.append(f"  (field (name {n}) (hi {hi}) (lo {lo}))")
            L.append("")
        if scatter:
            # True: the base's scrambled set; a tuple: the fragment's own piece fields (C)
            lay = layout if scatter is True else load_immediate_layout(
                UPSTREAM / "constants.py", arg_lut, scatter)
            L.append("  ;; ---- immediates SCATTERED across their field, MSB piece first -------")
            for n in sorted(lay):
                hi, lo = arg_lut[n]
                pieces = " ".join(f"({h} {l})" for h, l in lay[n])
                L.append(f"  (scatter (name {n}) (hi {hi}) (lo {lo}) (pieces {pieces}))")
            L.append("")
        L.append(f"  ;; ---- {len(insns)} instruction(s) ----")
        for name in sorted(insns):
            i = insns[name]
            fixed = " ".join(f"({h} {lo} {v:#x})" for h, lo, v in i.fixed)
            ops = " ".join(str(o) for o in i.operands)
            L.append(f'  (insn (name {name}) (fixed {fixed}) (operands {ops}) (from "{i.source}"))')
        if pseudos:
            L += ["",
                  "  ;; ---- pseudo-instruction(s): assembler spellings, NOT new encodings ------",
                  "  ;; Each row's fixed bits specialize a real instruction's (the `of` base), so",
                  "  ;; the word it assembles is already in the encoding space.",
                  ]
            for name in sorted(pseudos):
                i = pseudos[name]
                fixed = " ".join(f"({h} {lo} {v:#x})" for h, lo, v in i.fixed)
                ops = " ".join(str(o) for o in i.operands)
                L.append(f'  (pseudo (name {name}) (of "{i.of}") (fixed {fixed}) '
                         f'(operands {ops}) (from "{i.source}"))')
        specs = specializations(insns, overlaps, rel)
        if specs:
            L += ["",
                  "  ;; ---- declared specializations: overlapping BY DESIGN, the special row first ----",
                  ]
            for special, general in specs:
                L.append(f'  (specializes (special {special}) (general {general}) '
                         f'(from "constants.py overlapping_instructions"))')
        L.append(")")
        (out_root / rel).parent.mkdir(parents=True, exist_ok=True)
        (out_root / rel).write_text("\n".join(L) + "\n")
    return len(FRAGMENTS)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--out-dir", type=Path, default=ROOT,
                        help="write DIR/definitions/riscv/*.sexp instead of the repository's own")
    args = parser.parse_args(argv)
    refused, absent = check_acquisition(UPSTREAM, pinned_tables(), tables_read())
    where = UPSTREAM.relative_to(ROOT).as_posix()
    if refused:
        print(f"gen_fragments: REFUSED — {'; '.join(refused)}. Re-acquire with `{ACQUIRE}` after removing "
              f"{where}; never edit a table or a pin by hand", file=sys.stderr)
        return 1
    if absent:
        print(f"gen_fragments: unavailable here — {len(absent)} of the {len(tables_read())} pinned opcode tables are "
              f"absent from {where} ({', '.join(absent)}): `{ACQUIRE}` acquires them (network, once)", file=sys.stderr)
        return 2
    n = regenerate(args.out_dir)
    print(f"regenerated {n} fragment(s) under {(args.out_dir / 'definitions').as_posix()}/, from {len(tables_read())} "
          f"tables each equal to its pin")
    return 0


if __name__ == "__main__":
    sys.exit(main())

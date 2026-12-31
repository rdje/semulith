#!/usr/bin/env python3
"""gen_state.py — generate `semulith-core`'s architectural-state module from the profile's
state descriptor (P1-LAB.3; OWN-01/OWN-03).

The state accessors and inspection metadata DERIVE from `state.sexp` — the descriptor is
the authority (docs/ARCHITECTURE.md §2), the generated module is its derived mirror, and
the pair is governed by the STATE-GEN doctrine (`scripts/check_state_gen.sh`): drift is
`regenerate and diff`, never a hand edit. Emission is byte-deterministic — the same
descriptor bytes always yield the same module bytes, and the input's sha256 rides in the
module header so a reviewer can name the exact bytes the code derives from.

THE THIRD PROFILE, e31-lab-v0 (MCU-FE310.1), takes the privileged branch too: a 32-bit hart without floating point and
without address translation. What it lacks is not emitted. A document beside its descriptor, csr-others.sexp, names the
registers that hold nothing of their own, the upper half of a 64-bit counter and a range of registers fixed at zero; they
become the table CSR_OTHERS (state_e31.rs).

The generator REFUSES (exit 2, naming the construct) on any descriptor shape it does not
know how to emit: a profile id outside its two scoped units, a register family / memory
space / hardware stack (the `P3-BREADTH.5` constructs), a missing xlen, a non-64 width, a
special register it has no mapping for, a missing reset, an alias outside x1..x31, a CSR
shape it cannot legalize (P4-SYSTEM.2 slice c1). A descriptor that grew is generator work,
never silently guessed — that is how "generated" stays a claim instead of a hope.

TWO PROFILES, ONE GENERATOR (P4-SYSTEM.2 slice c1): rv64i-lab-v0's module is the committed
`crates/semulith-core/src/state.rs` (byte-identical re-derivation, gated by STATE-GEN).
rv64gc-lab-v0's descriptor landed tracked at the route flip (P4-SYSTEM.2 slice h) and its
module is the committed `crates/semulith-core/src/state_rv64gc.rs`, gated by the same
STATE-GEN census — both modules regenerate from their tracked descriptors.

Usage:
  python3 scripts/gen_state.py                 # regenerate the committed module
  python3 scripts/gen_state.py --check         # exit 0 iff the committed module is current
  python3 scripts/gen_state.py --state S --arith A --out O   # explicit paths (self-tests)
"""
from __future__ import annotations

import argparse
import difflib
import hashlib
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))
import dossier_sexp as D                                # noqa: E402
import sexp as S                                         # noqa: E402

PROFILE = "rv64i-lab-v0"
PRIVILEGED = ("rv64gc-lab-v0", "e31-lab-v0", "hazard3-lab-v0")  # the profiles whose hart has modes and control registers
PROFILES = ("rv64i-lab-v0", *PRIVILEGED)
STATE = ROOT / "profiles" / PROFILE / "state.sexp"
ARITH = ROOT / "crates" / "semulith-core" / "src" / "arith.rs"
OUT = ROOT / "crates" / "semulith-core" / "src" / "state.rs"

# The one executable owner of XLEN is `arith::XLEN` (REQ-D-XLEN, P1-LAB.2). The generator
# binds the descriptor to it at generation time; the STATE-GEN doctrine then refuses the
# day the two could drift apart in the generated mirror.
XLEN_RE = re.compile(r"pub const XLEN: u32 = (\d+);")
SUPPORTED_WIDTH = 64


class Refusal(Exception):
    """The descriptor (or the arith owner) says something this generator cannot emit."""


def snake(role: str) -> str:
    ident = re.sub(r"[^A-Za-z0-9]+", "_", role).strip("_").upper()
    if not ident or not ident[0].isalpha():
        raise Refusal(f"alias role {role!r} yields no legal constant identifier")
    return ident


def rust_str(text: str) -> str:
    return '"' + text.replace("\\", "\\\\").replace('"', '\\"') + '"'


def load_checked(state_path: Path, arith_path: Path) -> tuple[dict, int]:
    doc = D.load_state(state_path)
    m = XLEN_RE.search(arith_path.read_text(encoding="utf-8"))
    if not m:
        raise Refusal(f"{arith_path.name}: no `pub const XLEN: u32 = N;` — the generator "
                      "cannot bind the descriptor to the one XLEN owner")
    arith_xlen = int(m.group(1))
    xlen = doc.get("xlen")
    if xlen is None:
        raise Refusal("no xlen — this generator binds the descriptor to arith::XLEN, the "
                      "one executable owner (REQ-D-XLEN); a descriptor without xlen is "
                      "generator work (P3-BREADTH.5), never a guessed default")
    if xlen == 32 and doc["profile_id"] in PRIVILEGED:
        doc["others"] = csr_others(state_path.with_name("csr-others.sexp"), doc["profile_id"])
        return doc, xlen  # the module itself states this hart's width (PrivilegedHart::XLEN); arith::XLEN is rv64i's
    if xlen != arith_xlen:
        raise Refusal(f"xlen mismatch: state.sexp declares {xlen}, arith::XLEN is "
                      f"{arith_xlen} — one fact, one owner; resolve the descriptor, do not "
                      "pick a side in the generator")
    return doc, arith_xlen


def validate(doc: dict, arith_xlen: int) -> tuple[list[dict], list[dict], dict]:
    if doc["profile_id"] not in PROFILES:
        raise Refusal(f"profile_id {doc['profile_id']!r} — this generator is scoped to "
                      f"{PROFILES!r}; another profile is generator work, not a config knob")
    if doc["profile_id"] in PRIVILEGED:
        return validate_gc(doc, arith_xlen)
    # P3-BREADTH.5 slice 1: the schema declares these constructs (the exercised target is
    # dsp56300-lab-v0; the census record names the cases) — emitting them is generator
    # work, so a descriptor carrying one is refused BY NAME, never silently dropped.
    if doc.get("register_family"):
        raise Refusal("register_family declared — emitting register families with masked "
                      "widths and part readouts is generator work (P3-BREADTH.5; case "
                      "dsp56300-lab-v0, F1), not silently assumed")
    if doc.get("memory_spaces"):
        raise Refusal("memory_spaces declared — emitting distinct memory spaces is "
                      "generator work (P3-BREADTH.5; case dsp56300-lab-v0, F3), not "
                      "silently assumed")
    if "hardware_stack" in doc:
        raise Refusal("hardware_stack declared — emitting the hardware stack is generator "
                      "work (P3-BREADTH.5; case dsp56300-lab-v0, the census's candidates "
                      "4/6), not silently assumed")
    if doc.get("csr") or "privilege_mode" in doc:
        raise Refusal("csr / privilege_mode declared under rv64i-lab-v0 — the privileged "
                      "constructs belong to rv64gc-lab-v0's descriptor (P4-SYSTEM.2 slice "
                      "c1); emitting them for this profile is generator work, never guessed")
    ir = doc.get("integer_registers")
    if ir is None:
        raise Refusal("no integer_registers — this generator emits the x0-anchored "
                      "integer file; a descriptor with only register families is generator "
                      "work (P3-BREADTH.5), not silently assumed")
    count = ir["count"]
    if ir["width_bits"] != SUPPORTED_WIDTH:
        raise Refusal(f"integer_registers width_bits {ir['width_bits']} — masked fixed-width "
                      "storage for nonstandard widths is generator work "
                      "(docs/ARCHITECTURE.md §4), not silently assumed")
    if ir["ids"] != f"x0..x{count - 1}":
        raise Refusal(f"integer_registers ids {ir['ids']!r} do not enumerate x0..x{count - 1}")
    if not ir["x0"]["hardwired_zero"]:
        raise Refusal("x0 is not declared hardwired_zero — the emitted read/write discipline "
                      "assumes the descriptor's x0 rule; emit something else instead")
    if "reset" not in ir:
        raise Refusal("integer_registers has no reset — REQ-D-ENTRY-STATE is unowned")
    regs = doc["special_registers"]
    for r in regs:
        if r["id"] != "pc":
            raise Refusal(f"special register {r['id']!r} has no emission mapping — extend "
                          "the generator behind the schema layer, never guess")
        if r["width_bits"] != SUPPORTED_WIDTH:
            raise Refusal(f"special register {r['id']!r} width_bits {r['width_bits']} — "
                          "same refusal as the integer file")
    if not regs:
        raise Refusal("no special registers declared — pc is required (RVI-RV32I §1.1.1)")
    census = doc.get("hidden_state_census")
    if census is None:
        raise Refusal("no hidden_state_census (SEM-08) — the universal claim that no hidden "
                      "state exists must be earned by the census, not inferred from silence")
    named = []
    seen: set[str] = set()
    for n in ir["named_by_the_isa_chapter"]:
        m = re.fullmatch(r"x(\d+)", n["reg"])
        if not m or not 1 <= int(m.group(1)) < count:
            raise Refusal(f"named register {n['reg']!r} is not x1..x{count - 1} — aliasing "
                          "outside the integer file has no emission mapping")
        ident = snake(n["role"])
        if ident in seen:
            raise Refusal(f"alias role {n['role']!r} collides after naming — rename in the "
                          "descriptor, not by hand here")
        seen.add(ident)
        named.append({"index": int(m.group(1)), "ident": ident, **n})
    return named, regs, census


def emit(doc: dict, named: list[dict], regs: list[dict], census: dict,
         state_sha: str) -> str:
    ir = doc["integer_registers"]
    count = ir["count"]
    width = ir["width_bits"]
    x0_source = ir["x0"]["source"]
    pc = regs[0]

    w = []
    a = w.append
    a("//! GENERATED — do not edit (OWN-03). Regenerate with `python3 scripts/gen_state.py`;")
    a("//! drift between this module and the descriptor it derives from is refused by the")
    a("//! STATE-GEN doctrine (`scripts/check_state_gen.sh`). The state accessors and")
    a("//! inspection metadata derive from the state/alias descriptors (docs/ARCHITECTURE.md")
    a("//! §2), never maintained by hand.")
    a(f"//! Source: `profiles/{PROFILE}/state.sexp` (sha256 `{state_sha}`).")
    a("//!")
    a(f"//! Architectural state of `{PROFILE}`: {count} × {width}-bit integer registers")
    a("//! (x0 hardwired to zero) and the 64-bit program counter. — REQ-D-XLEN,")
    a("//! REQ-D-ENTRY-STATE (RVI-RV32I §1.1.1; RVI-RV64I §3.1.1)")
    a("")
    a(f"/// Number of integer registers in the architectural register file. — REQ-D-XLEN")
    a(f"pub const INTEGER_COUNT: usize = {count};")
    a("")
    for n in sorted(named, key=lambda d: d["index"]):
        a(f"/// x{n['index']} — alias view, {rust_str(n['role'])} (software convention named")
        a(f"/// by the ISA chapter; authority {n['authority']} — {n['source']}).")
        a("/// Aliases are views over ONE storage: a value written through one name is visible")
        a("/// through every other (catalog C02).")
        a(f"pub const {n['ident']}: u8 = {n['index']};")
        a("")
    a("/// The architectural register file and program counter: one fixed-width storage,")
    a("/// every alias a view over it. 33 × 8 bytes inline, no heap — common scalar execution")
    a("/// takes no per-access allocation (RUST-03).")
    a("pub struct ArchitecturalState {")
    a("    regs: [u64; INTEGER_COUNT],")
    a("    pc: u64,")
    a("}")
    a("")
    a("impl ArchitecturalState {")
    a("    /// Fresh state at the laboratory reset for `entry` (REQ-D-ENTRY-STATE).")
    a("    #[must_use]")
    a("    pub fn zeroed_at(entry: u64) -> Self {")
    a("        Self {")
    a("            regs: [0; INTEGER_COUNT],")
    a("            pc: entry,")
    a("        }")
    a("    }")
    a("")
    a("    /// The laboratory reset (REQ-D-ENTRY-STATE, OB-ENV-RESET): x1..x31 = 0 — a harness")
    a("    /// declaration the base ISA leaves to the execution environment, not an")
    a("    /// architectural guarantee — and pc = the loaded image's declared entry address,")
    a("    /// supplied by the environment. x0 needs no action: it is hardwired to zero.")
    a("    pub fn reset(&mut self, entry: u64) {")
    a("        self.regs = [0; INTEGER_COUNT];")
    a("        self.pc = entry;")
    a("    }")
    a("")
    a("    /// Architectural read of `x(index)`. x0 reads as 0, always — hardwired zero,")
    a("    /// \"a write to it is discarded; a read of it yields 0\" (RVI-RV32I §1.1.1).")
    a("    /// Contract: `index < INTEGER_COUNT`; an out-of-range index is a model error")
    a("    /// (SEM-01) and panics rather than silently reading another register.")
    a("    #[must_use]")
    a("    pub fn read_x(&self, index: u8) -> u64 {")
    a("        debug_assert!(")
    a("            index < INTEGER_COUNT as u8,")
    a("            \"read_x: index {index} out of range\"")
    a("        );")
    a("        if index == 0 {")
    a("            0")
    a("        } else {")
    a("            self.regs[index as usize]")
    a("        }")
    a("    }")
    a("")
    a("    /// Architectural write of `x(index)`; a write to x0 is discarded (hardwired zero).")
    a("    /// Same index contract as [`Self::read_x`].")
    a("    pub fn write_x(&mut self, index: u8, value: u64) {")
    a("        debug_assert!(")
    a("            index < INTEGER_COUNT as u8,")
    a("            \"write_x: index {index} out of range\"")
    a("        );")
    a("        if index != 0 {")
    a("            self.regs[index as usize] = value;")
    a("        }")
    a("    }")
    a("")
    a("    /// The program counter: the address of the current instruction (RVI-RV32I §1.1.1).")
    a("    /// Compositions that advance it (pc+4 sequencing, taken targets) are instruction-")
    a("    /// layer rules; they land with the interpreter slice (P1-LAB.8).")
    a("    #[must_use]")
    a("    pub fn pc(&self) -> u64 {")
    a("        self.pc")
    a("    }")
    a("")
    a("    /// Set the program counter (a control transfer's target).")
    a("    pub fn set_pc(&mut self, value: u64) {")
    a("        self.pc = value;")
    a("    }")
    a("}")
    a("")
    a("/// Static inspection metadata for one architectural state element — what observers,")
    a("/// divergence reports and the gate report read. Values, not storage: reading this")
    a("/// table never touches architectural state and never allocates.")
    a("pub struct StateElement {")
    a("    /// The element's architectural name.")
    a("    pub name: &'static str,")
    a("    /// Its width in bits.")
    a("    pub width_bits: u32,")
    a("    /// Which kind of state it is.")
    a("    pub class: StateClass,")
    a("    /// Software-convention role the ISA chapter itself names; `None` where the")
    a("    /// descriptor records none (ABI names are a calling convention, not")
    a("    /// architecture — see the descriptor's note).")
    a("    pub role: Option<&'static str>,")
    a("    /// The specification locator the descriptor cites for it.")
    a("    pub source: &'static str,")
    a("}")
    a("")
    a("/// Which kind of state an element is; the class set is descriptor-driven, so it is")
    a("/// generated with the elements rather than hand-extended.")
    a("#[derive(Clone, Copy, Debug, PartialEq, Eq)]")
    a("pub enum StateClass {")
    a("    /// A general-purpose integer register.")
    a("    IntegerRegister,")
    a("    /// A special register the descriptor names, such as the program counter.")
    a("    SpecialRegister,")
    a("}")
    a("")
    roles = {n["index"]: n["role"] for n in named}
    a(f"/// The {count} integer registers followed by the special registers, in descriptor")
    a("/// order: one row per state element, the observer's whole view of the file.")
    a(f"pub const ELEMENTS: [StateElement; {count + len(regs)}] = [")
    for i in range(count):
        role = roles.get(i)
        source = x0_source if i == 0 else ir["source"]
        a("    StateElement {")
        a(f"        name: {rust_str(f'x{i}')},")
        a(f"        width_bits: {width},")
        a("        class: StateClass::IntegerRegister,")
        a(f"        role: {f'Some({rust_str(role)})' if role else 'None'},")
        a(f"        source: {rust_str(source)},")
        a("    },")
    for r in regs:
        a("    StateElement {")
        a(f"        name: {rust_str(r['id'])},")
        a(f"        width_bits: {r['width_bits']},")
        a("        class: StateClass::SpecialRegister,")
        a("        role: None,")
        a(f"        source: {rust_str(r['source'])},")
        a("    },")
    a("];")
    a("")
    a("/// SEM-08: required state includes hidden or pending information that can influence")
    a("/// future supported observations. This profile's census answers NO — per candidate,")
    a("/// with the reason — and the answer is carried as data so the interpreter, the gate")
    a("/// report and the reviewer read the same sentence. Every extension added later")
    a("/// reopens the census (the descriptor's own consequence).")
    a("pub struct HiddenStateCandidate {")
    a("    /// The kind of hidden state examined.")
    a("    pub candidate: &'static str,")
    a("    /// Whether the profile carries it.")
    a("    pub present: bool,")
    a("    /// The reason, as the descriptor records it.")
    a("    pub why: &'static str,")
    a("}")
    a("")
    a("/// The census itself: the question, its answer, every candidate and the consequence.")
    a("pub struct HiddenStateCensus {")
    a("    /// The question the census answers.")
    a("    pub question: &'static str,")
    a("    /// The answer, in one sentence.")
    a("    pub answer: &'static str,")
    a("    /// Each candidate examined, with its reason.")
    a("    pub candidates: &'static [HiddenStateCandidate],")
    a("    /// What the answer obliges later work to do.")
    a("    pub consequence: &'static str,")
    a("}")
    a("")
    a("/// This profile's hidden-state census, generated from the state descriptor.")
    a("pub const HIDDEN_STATE_CENSUS: HiddenStateCensus = HiddenStateCensus {")
    a(f"    question: {rust_str(census['question'])},")
    a(f"    answer: {rust_str(census['answer'])},")
    a("    candidates: &[")
    for c in census["candidates_checked"]:
        a("        HiddenStateCandidate {")
        a(f"            candidate: {rust_str(c['candidate'])},")
        a(f"            present: {'true' if c['present'] else 'false'},")
        a(f"            why: {rust_str(c['why'])},")
        a("        },")
    a("    ],")
    a(f"    consequence: {rust_str(census['consequence'])},")
    a("};")
    a("")
    a("#[cfg(test)]")
    a("mod tests;")
    a("")
    return "\n".join(w)


# ---------------------------------------------------------------------------------------
# rv64gc-lab-v0 (P4-SYSTEM.2 slice c1): the privileged-state branch — same integer file,
# plus the current privilege mode and the CSRs of D-CSR-SET with their field tables.
# ---------------------------------------------------------------------------------------
MODE_CODES = {"u": 0, "s": 1, "m": 3}


def _int(value: str, where: str) -> int:
    try:
        return int(str(value), 0)
    except ValueError:
        raise Refusal(f"{where}: reset value {value!r} is not an integer the generator can "
                      f"emit — record the number and carry the prose in the statement")


def _composed_reset(csr: dict) -> int:
    """A CSR's reset, composed from its per-field resets — and checked against the
    csr-level declared value when that value is numeric. The two statements of one fact
    must agree; a disagreement is a descriptor defect, named, never adjudicated here."""
    value = 0
    for f in csr.get("fields", []):
        fv = _int(f["reset"], f"{csr['id']}.{f['id']}")
        width = f["bit_hi"] - f["bit_lo"] + 1
        if fv >= (1 << width):
            raise Refusal(f"{csr['id']}.{f['id']}: reset {fv:#x} does not fit "
                          f"[{f['bit_hi']}:{f['bit_lo']}]")
        value |= fv << f["bit_lo"]
    raw = csr["reset"]["value"]
    try:
        declared = int(str(raw), 0)
    except ValueError:
        return value                       # prose reset (a view's) — nothing to cross-check
    if csr.get("fields") and declared != value:
        raise Refusal(f"{csr['id']}: the per-field resets compose to {value:#x} but the "
                      f"csr-level reset declares {declared:#x} — one reset, one value")
    return declared


def csr_others(path: Path, unit: str) -> dict:
    """The document that names a hart's registers without storage of their own (schema/csr-others.sexp)."""
    if not path.exists():
        return {}
    [form] = S.read_file(path)
    if S.head(form) != "csr_others" or S.field(form, "profile_id") != unit:
        raise Refusal(f"{path.name}: it must be the csr_others document of {unit}")
    return {"version": [S.field(v, "version") for v in S.children(form, "privileged_architecture")],
            "halves": [tuple(S.field(h, k) for k in ("id", "address", "of")) for h in S.children(form, "upper_half")],
            "zeros": [tuple(S.field(z, k) for k in ("ids", "first", "last")) for z in S.children(form, "zero")],
            "cleared": [tuple(S.field(z, k) for k in ("csr", "field", "while", "is")) for z in S.children(form, "cleared")],
            "settled": [(S.field(z, "csr"), [f[1] for f in S.children(z, "field")], [t[1] for t in S.children(z, "to")])
                        for z in S.children(form, "settled")],
            "protection": [tuple(str(S.field(z, k)) for k in ("grain", "rights", "fetch")) for z in S.children(form, "memory_protection")],
            "enable": [str(S.field(z, "binds")) for z in S.children(form, "interrupt_enable")],
            "controller": [(str(S.field(z, "kind")), S.field(z, "lines"), [(S.field(r, "id"), S.field(r, "address")) for r in S.children(z, "register")])
                           for z in S.children(form, "interrupt_controller")]}


# The registers of the interrupt controller that crates/semulith-core/src/xh3irq.rs is, and its lines.
XH3IRQ = [("meiea", 0xBE0), ("meipa", 0xBE1), ("meifa", 0xBE2), ("meipra", 0xBE3), ("meinext", 0xBE4), ("meicontext", 0xBE5)]
XH3IRQ_LINES = 52


def own_controller(doc: dict) -> bool:
    """Whether the hart has an interrupt controller of its own, which must be the one that the engine has."""
    found = (doc.get("others") or {}).get("controller", [])
    if not found:
        return False
    [(_, lines, registers)] = found
    if lines != XH3IRQ_LINES or registers != XH3IRQ:
        raise Refusal(f"interrupt_controller: {lines} lines and {registers}, and the engine's has {XH3IRQ_LINES} and {XH3IRQ}")
    taken = {c["address"] for c in doc["csr"]} & {address for _, address in XH3IRQ}
    if taken:
        raise Refusal(f"interrupt_controller: {sorted(map(hex, taken))} are rows of state.sexp too")
    return True


def settled(doc: dict) -> dict[tuple[str, str], list[int]]:
    """What a field holds after each value that can be written to it, by register and field."""
    out: dict[tuple[str, str], list[int]] = {}
    for csr, names, to in (doc.get("others") or {}).get("settled", []):
        fields = next((c.get("fields", []) for c in doc["csr"] if c["id"] == csr and "view_of" not in c), [])
        for name in names:
            row = next((f for f in fields if f["id"] == name), None)
            legal = (row or {}).get("legalize", {})
            if legal.get("kind") != "one-of" or (csr, name) in out:
                raise Refusal(f"csr {csr!r}: {name!r} is said to settle, and must be one field of it with a list of legal values")
            if len(to) != 1 << row["bit_hi"] - row["bit_lo"] + 1:
                raise Refusal(f"csr {csr!r}: {name!r} settles for {len(to)} values, and that is not how many can be written")
            if set(to) != set(legal["values"]) or any(to[v] != v for v in legal["values"]):
                raise Refusal(f"csr {csr!r}: {name!r} settles to {to}, and must keep each legal value and give no other")
            out[csr, name] = to
    return out


def cleared(doc: dict) -> list[tuple[str, int, int, int]]:
    """Fields that are zero while another field holds a value: (register, the deciding field's bits, its value there, the
    bits that are zero then)."""
    out = []
    for csr, name, decides, value in (doc.get("others") or {}).get("cleared", []):
        fields = next((c.get("fields", []) for c in doc["csr"] if c["id"] == csr and "view_of" not in c), [])
        rows = [next((f for f in fields if f["id"] == n), None) for n in (name, decides)]
        if None in rows or rows[0] is rows[1]:
            raise Refusal(f"csr {csr!r}: {name!r} is said to be zero while {decides!r} is {value}, and both must be fields of it")
        bits = [(1 << f["bit_hi"] + 1) - (1 << f["bit_lo"]) for f in rows]
        held = value << rows[1]["bit_lo"]
        if value < 0 or held & ~bits[1]:
            raise Refusal(f"csr {csr!r}: {decides!r} cannot hold {value}")
        out.append((csr, bits[1], held, bits[0]))
    return out


def _span(ids: str) -> list[str]:
    """The names of a range: `mhpmcounter5h..mhpmcounter31h` counts up the number in its two ends. A name alone is one register."""
    if ".." not in ids:
        return [ids]
    ends = [re.fullmatch(r"([a-z]+)(\d+)([a-z]*)", e) for e in ids.split("..")]
    if len(ends) != 2 or None in ends or ends[0].group(1, 3) != ends[1].group(1, 3):
        raise Refusal(f"registers fixed at zero, {ids!r}: the two ends must be one name with two numbers")
    a, b = (int(e.group(2)) for e in ends)
    return [f"{ends[0].group(1)}{n}{ends[0].group(3)}" for n in range(a, b + 1)]


def others(doc: dict) -> list[tuple[str, int, str]]:
    """The registers without storage of their own beside the views: (name, address, the 64-bit register whose upper half it
    is, or an empty string for a register fixed at zero), in the document's order."""
    rows = doc.get("others") or {"halves": [], "zeros": []}
    wide = {c["id"] for c in doc["csr"] if c["width_bits"] > 32}
    for name, _, of in rows["halves"]:
        if of not in wide or doc["xlen"] != 32:
            raise Refusal(f"csr {name!r} is the upper half of {of!r}, which must be a register of the state document with "
                          f"more than 32 bits, on a 32-bit hart")
    out = list(rows["halves"])
    for ids, first, last in rows["zeros"]:
        names = _span(ids)
        if len(names) != last - first + 1:
            raise Refusal(f"registers fixed at zero, {ids!r}: {len(names)} names for {last - first + 1} addresses")
        out += [(n, first + i, "") for i, n in enumerate(names)]
    return out


def carried(doc: dict, label: str) -> bool:
    """Whether the census declares the optional hart state with this label present."""
    cand = next(c for c, name, _ in REQUIRED_CENSUS_CANDIDATES if name == label)
    return any(c["candidate"] == cand and c["present"]
               for c in doc["hidden_state_census"].get("candidates_checked", []))


def validate_gc(doc: dict, arith_xlen: int) -> tuple[list[dict], list[dict], dict]:
    unit, width = doc["profile_id"], arith_xlen
    # The same construct refusals the rv64i path carries (P4-SYSTEM.3 slice a: the hole
    # the .3 brief's pre-condition 6 names — these constructs were silently IGNORED here,
    # so a descriptor carrying one would have lost data without a word):
    if doc.get("register_family"):
        raise Refusal("register_family declared — emitting register families with masked "
                      "widths and part readouts is generator work (P3-BREADTH.5; case "
                      "dsp56300-lab-v0, F1), not silently assumed")
    if doc.get("memory_spaces"):
        raise Refusal("memory_spaces declared — emitting distinct memory spaces is "
                      "generator work (P3-BREADTH.5; case dsp56300-lab-v0, F3), not "
                      "silently assumed")
    if "hardware_stack" in doc:
        raise Refusal("hardware_stack declared — emitting the hardware stack is generator "
                      "work (P3-BREADTH.5; case dsp56300-lab-v0, the census's candidates "
                      "4/6), not silently assumed")
    ir = doc.get("integer_registers")
    if ir is None or ir["width_bits"] != width or ir["ids"] != "x0..x31":
        raise Refusal(f"{unit}: the integer file must be the RV{width}I x0..x31 file at "
                      f"{width} bits — anything else is generator work")
    if not ir["x0"]["hardwired_zero"]:
        raise Refusal(f"{unit}: x0 is not declared hardwired_zero")
    regs = doc["special_registers"]
    if [r["id"] for r in regs] != ["pc"] or regs[0]["width_bits"] != width:
        raise Refusal(f"{unit}: special registers must be exactly pc at {width} bits")
    pm = doc.get("privilege_mode")
    if pm is None:
        raise Refusal(f"{unit}: no privilege_mode element — the current mode is hart "
                      "state the mode-matrix corpus observes through; it is not optional")
    if not pm["modes"] or set(pm["modes"]) - set(MODE_CODES):
        raise Refusal(f"{unit}: privilege modes {pm['modes']!r} — the generator "
                      f"emits codes for {sorted(MODE_CODES)} only")
    if pm["reset"]["value"] not in pm["modes"]:
        raise Refusal(f"{unit}: mode reset {pm['reset']['value']!r} is not one of "
                      f"the declared modes {pm['modes']!r}")
    fp = doc.get("fp_registers")
    if fp is None and unit != "rv64gc-lab-v0":
        if doc.get("hidden_state_census") and carried(doc, "fp-file"):
            raise Refusal(f"{unit}: the census declares a floating-point file and the document has none")
    elif fp is None:
        raise Refusal("rv64gc-lab-v0: no fp_registers element — F and D are selected "
                      "(D-FP-DEFER resolved at P4-SYSTEM.7); the f-file is hart state the "
                      "descriptor must declare")
    if fp is not None and (fp["count"] != 32 or fp["width_bits"] != SUPPORTED_WIDTH or fp["ids"] != "f0..f31"):
        raise Refusal(f"{unit}: the FP file is f0..f31 at FLEN=64 — got count "
                      f"{fp['count']}, width {fp['width_bits']}, ids {fp['ids']!r}; "
                      f"anything else is generator work")
    csrs = doc.get("csr") or []
    if not csrs:
        raise Refusal(f"{unit}: no csr elements — a privileged profile without its "
                      "CSR state is not extractable")
    rows = others(doc)
    ids = [c["id"] for c in csrs] + [name for name, _, _ in rows]
    if len(ids) != len(set(ids)):
        raise Refusal(f"{unit}: duplicate csr id in the descriptor")
    addrs = [c["address"] for c in csrs] + [address for _, address, _ in rows]
    if len(addrs) != len(set(addrs)):
        raise Refusal(f"{unit}: duplicate csr address in the descriptor")
    if any(not 0 <= a <= 0xFFF for a in addrs):
        raise Refusal(f"{unit}: a csr address lies outside the 12-bit space")
    for c in csrs:
        halved = [n for n, _, of in rows if of == c["id"]]
        if c["width_bits"] != width and not (width == 32 and halved and 32 < c["width_bits"] <= 64):
            raise Refusal(f"csr {c['id']!r} width_bits {c['width_bits']} — non-{width} storage "
                          f"is generator work, as for the integer file")
        for v in c.get("view_of", "").split(","):
            v = v.strip()
            if v and v not in ids:
                raise Refusal(f"csr {c['id']!r} is a view of {v!r}, which the descriptor "
                              f"does not declare — a view of nothing has no storage to read")
        if "reset" not in c:
            raise Refusal(f"csr {c['id']!r}: carries no (reset …) — an engine cannot "
                          f"extract where this element starts")
        spans = sorted((f["bit_lo"], f["bit_hi"]) for f in c.get("fields", []))
        prev = -1
        for lo, hi in spans:
            if not 0 <= lo <= hi < c["width_bits"]:
                raise Refusal(f"csr {c['id']!r}: field range [{hi}:{lo}] outside the register")
            if lo <= prev:
                raise Refusal(f"csr {c['id']!r}: fields overlap at bit {lo}")
            prev = hi
        if c.get("fields") and sum(hi - lo + 1 for lo, hi in spans) != c["width_bits"]:
            raise Refusal(f"csr {c['id']!r}: the field table leaves bits unaccounted — a "
                          f"legalization table with a hole guesses at the hole")
        for f in c.get("fields", []):
            lg = f.get("legalize")
            if f["discipline"] in ("warl", "wlrl") and lg is None:
                raise Refusal(f"csr {c['id']!r}.{f['id']!r}: {f['discipline']} without a "
                              f"(legalize …) — WARL/WLRL name what they do NOT define; the "
                              f"legal rule is the field's to state")
            if f["discipline"] == "wpri" and lg is not None:
                raise Refusal(f"csr {c['id']!r}.{f['id']!r}: a WPRI field carries no "
                              f"legalize — the discipline itself is the whole rule")
            if lg and lg["kind"] == "read-only" and _int(f["reset"], c["id"]) != lg["value"]:
                raise Refusal(f"csr {c['id']!r}.{f['id']!r}: read-only {lg['value']} but "
                              f"reset {f['reset']} — one constant, stated once")
        c["_reset"] = _composed_reset(c)
    census = doc.get("hidden_state_census")
    if census is None:
        raise Refusal(f"{unit}: no hidden_state_census (SEM-08) — the re-earned "
                      "census for the privileged state is the point of the document")
    # The carried hart state the census must ACCOUNT FOR before the generator will emit
    # its storage — a descriptor silent about one is an incomplete census, refused by
    # name (P4-SYSTEM.3 slice d's TLB gate, generalised at P4-SYSTEM.4 slice c).
    for cand, label, why in REQUIRED_CENSUS_CANDIDATES:
        # rv64gc carries all of them; another hart must answer for each, and carries those it declares present
        found = [c for c in census.get("candidates_checked", [])
                 if c.get("candidate") == cand and (c.get("present") or (
                     unit != "rv64gc-lab-v0" and label in ("translation-cache", "fp-file")))]
        if not found:
            raise Refusal(f"{unit}: the hidden-state census does not declare a "
                          f"present {label} candidate — {why}")
    named = []
    for n in ir["named_by_the_isa_chapter"]:
        m = re.fullmatch(r"x(\d+)", n["reg"])
        named.append({"index": int(m.group(1)), "ident": snake(n["role"]), **n})
    return named, regs, census


# The census must ACCOUNT FOR each piece of optional hart state the module carries,
# before the generator will emit its storage — a descriptor silent about one is an
# incomplete census, refused by name. P4-SYSTEM.3 slice (d) introduced the gate for the
# TLB; P4-SYSTEM.4 slice (c) generalised it when the reservation joined the carried
# state: (the census's candidate name, the refusal's short label, the owning slice).
REQUIRED_CENSUS_CANDIDATES = (
    ("address-translation caches (TLBs)", "translation-cache",
     "the TLB is hart state the census must account for before the module can carry it "
     "(P4-SYSTEM.3 slice d)"),
    ("reservation set (LR/SC)", "reservation",
     "the reservation is hart state the census must account for before the module can "
     "carry it (P4-SYSTEM.4 slice c)"),
    ("hart wait state (ACTIVE/WAITING)", "wait-state",
     "the wait state is hart state the census must account for before the module can "
     "carry it (P4-SYSTEM.5 slice c)"),
    ("floating-point registers f0-f31 and the fcsr behaviour", "fp-file",
     "the FP register file is hart state the census must account for before the module "
     "can carry it (P4-SYSTEM.7 slice b)"),
    ("environment state (mtime, interrupt sources, the time register's value)", "environment-input",
     "what the machine drives is state the census must account for before the module can "
     "carry it (P4-SYSTEM.26)"),
)


def emit_gc_heading(a, csrs: list[dict]) -> None:
    a("//! Architectural state of `rv64gc-lab-v0`: 32 × 64-bit integer registers (x0")
    a("//! hardwired), the program counter, the current privilege mode, the 32 × 64-bit")
    a(f"//! floating-point file (FLEN=64 — P4-SYSTEM.7 slice b), and the {len(csrs)} CSRs of")
    a("//! D-CSR-SET with their per-field WPRI/WARL/WLRL tables as DATA — legalization is")
    a("//! applied by the engine at lowering (P4-SYSTEM.2 slices c2/d), never by hand here.")


def emit_gc(doc: dict, named: list[dict], regs: list[dict], census: dict,
            state_sha: str, state_rel: str, others_sha: str = "") -> str:
    ir = doc["integer_registers"]
    count = ir["count"]
    pm = doc["privilege_mode"]
    csrs = doc["csr"]
    storage = [c for c in csrs if "view_of" not in c]
    fp, tlb, rest = "fp_registers" in doc, carried(doc, "translation-cache"), others(doc)
    unit, width = doc["profile_id"], doc["xlen"]

    w = []
    a = w.append
    a("//! GENERATED — do not edit (OWN-03). Regenerate with `python3 scripts/gen_state.py`;")
    a("//! drift between this module and the descriptor it derives from is refused by the")
    a("//! STATE-GEN doctrine (`scripts/check_state_gen.sh`).")
    a(f"//! Source: `{state_rel}` (sha256 `{state_sha}`).")
    if others_sha:
        a(f"//! Source: `{Path(state_rel).with_name('csr-others.sexp')}` (sha256 `{others_sha}`).")
    a("//!")
    if not fp:
        a(f"//! Architectural state of `{unit}`: 32 × {width}-bit integer registers (x0 hardwired), the program")
        a(f"//! counter, the current privilege mode, and {len(csrs)} control registers with their per-field tables as data;")
        a(f"//! {len(rest)} further addresses are upper halves of 64-bit registers or registers fixed at zero. A register is held")
        a("//! as a plain number, with zeros above its width (`crate::hart`).")
    else:
        emit_gc_heading(a, csrs)
    a("")
    a("/// Number of integer registers in the architectural register file. — REQ-D-XLEN")
    a(f"pub const INTEGER_COUNT: usize = {count};")
    a("")
    if fp:
        a("/// Number of floating-point registers (f0–f31) at FLEN=64 — D is selected, the")
        a("/// LP64D ABI (RVI-D §21.1.2; P4-SYSTEM.7 slice b).")
        a("pub const FP_COUNT: usize = 32;")
        a("")
    for n in sorted(named, key=lambda d: d["index"]):
        a(f"/// x{n['index']} — alias view, {rust_str(n['role'])} (software convention).")
        a(f"pub const {n['ident']}: u8 = {n['index']};")
        a("")
    a("/// The current privilege mode (hart state, not a CSR): the engine's vocabulary type")
    a("/// — the codes are the architecture's own (the pinned encoding.h's PRV_U/PRV_S/PRV_M).")
    if rest:
        a("pub use crate::privilege::{")
        a("    CsrMeta, CsrOther, FieldDiscipline, FieldMeta, Legalize, PrivilegeMode,")
        a("};")
    else:
        a("pub use crate::privilege::{CsrMeta, FieldDiscipline, FieldMeta, Legalize, PrivilegeMode};")
    a("")
    a(f"/// Number of CSRs with storage ({len(storage)} of {len(csrs)}; the rest are views —")
    if tlb:
        a("/// a view declares no storage: sstatus/sie/sip restrict mstatus/mie/mip, the")
        a("/// counters shadow their machine registers).")
    else:
        a("/// a view declares no storage: the counters shadow their machine registers).")
    a(f"pub const CSR_COUNT: usize = {len(storage)};")
    a("")
    for i, c in enumerate(storage):
        a(f"/// Storage index of `{c['id']}` (address {c['address']:#05x}).")
        a(f"pub const CSR_{c['id'].upper()}: usize = {i};")
        a("")
    a("/// The architectural register file, program counter, current mode and CSR storage:")
    a("/// fixed-width inline, no heap (RUST-03).")
    a("#[derive(Clone, Debug, PartialEq, Eq)]")
    a("pub struct ArchitecturalState {")
    a("    regs: [u64; INTEGER_COUNT],")
    a("    pc: u64,")
    a("    mode: PrivilegeMode,")
    a("    csrs: [u64; CSR_COUNT],")
    # P4-SYSTEM.7 slice (b): the FP register file is hart state, emitted on the
    # TLB/reservation/wait-state discipline (the census's fp-file candidate, the gate at
    # REQUIRED_CENSUS_CANDIDATES) — the descriptor's fp_registers element is its authority.
    if fp:
        a("    fregs: [u64; FP_COUNT],")
    # P4-SYSTEM.3 decision 2: the TLB is hart state, emitted because the descriptor's
    # SEM-08 census declares it (the translation-cache candidate, present true —
    # validate_gc refuses a descriptor that does not account for it).
    if tlb:
        a("    tlb: crate::translation::Tlb,")
    # P4-SYSTEM.4 decision 2: the LR/SC reservation is hart state, emitted on the same
    # discipline (the census's reservation candidate, the gate at
    # REQUIRED_CENSUS_CANDIDATES).
    a("    reservation: crate::reservation::Reservation,")
    # P4-SYSTEM.5 decision 4: the wait state is hart state, emitted on the same
    # discipline (the census's wait-state candidate, the gate at
    # REQUIRED_CENSUS_CANDIDATES).
    a("    hart_state: crate::wait::HartState,")
    # P4-SYSTEM.26: what the machine drives, on the same discipline (the census's
    # environment-state candidate).
    a("    inputs: crate::inputs::Inputs,")
    controller = own_controller(doc)
    if controller:
        a("    xh3irq: crate::xh3irq::Xh3irq,")
    a("}")
    a("")
    a("impl ArchitecturalState {")
    a("    /// Fresh state at the reset for `entry`: the architectural resets of RVP-MACHINE")
    a("    /// §2.1.4, the laboratory's stated values everywhere §2.1.4 says UNSPECIFIED (the")
    a("    /// descriptor's reset rows are the authority).")
    a("    #[must_use]")
    a("    pub fn zeroed_at(entry: u64) -> Self {")
    a("        Self {")
    a("            regs: [0; INTEGER_COUNT],")
    a("            pc: entry,")
    a(f"            mode: PrivilegeMode::{pm['reset']['value'].upper()},")
    # one reset per line: the rustfmt-stable shape (cargo fmt must leave the generated
    # module byte-identical — STATE-GEN's --check compares against regeneration, not
    # against a formatter's second opinion)
    a("            csrs: [")
    for c in storage:
        # full width on the 32-bit hart: rustfmt packs an array of short numbers, and leaves these one to a line
        a(f"                {c['_reset']:#x}," if width == 64 else f"                {c['_reset']:#018x},")
    a("            ],")
    if fp:
        a("            fregs: [0; FP_COUNT],")
    if tlb:
        a("            tlb: crate::translation::Tlb::new(),")
    a("            reservation: crate::reservation::Reservation::new(),")
    a("            hart_state: crate::wait::HartState::new(),")
    a("            inputs: crate::inputs::Inputs::default(),")
    if controller:
        a("            xh3irq: crate::xh3irq::Xh3irq::new(),")
    a("        }")
    a("    }")
    a("")
    a("    /// The laboratory reset (REQ-D-ENTRY-STATE, OB-ENV-RESET).")
    a("    pub fn reset(&mut self, entry: u64) {")
    a("        *self = Self::zeroed_at(entry);")
    a("    }")
    a("")
    a("    /// The machine around the hart drives its lines and its time. Between two steps only.")
    a("    pub fn drive(&mut self, inputs: crate::inputs::Inputs) {")
    a("        self.inputs = inputs;")
    a("    }")
    a("")
    a("    /// A device of the machine has written `length` bytes of memory from the physical `address`.")
    a("    /// A reservation that holds one of them ends. Between two steps only, once for each write and")
    a("    /// before the next step.")
    a("    pub fn memory_written(&mut self, address: u64, length: u64) {")
    a("        self.reservation.written(address, length);")
    a("    }")
    a("")
    a("    /// Architectural read of `x(index)`. x0 reads as 0, always (RVI-RV32I §1.1.1).")
    a("    #[must_use]")
    a("    #[inline]")
    a("    pub fn read_x(&self, index: u8) -> u64 {")
    a("        if index == 0 {")
    a("            0")
    a("        } else {")
    a("            self.regs[index as usize]")
    a("        }")
    a("    }")
    a("")
    a("    /// Architectural write of `x(index)`; a write to x0 is discarded.")
    a("    #[inline]")
    a("    pub fn write_x(&mut self, index: u8, value: u64) {")
    a("        if index != 0 {")
    a("            self.regs[index as usize] = value;")
    a("        }")
    a("    }")
    a("")
    if fp:
        a("    /// Architectural read of `f(index)` — the raw FLEN bits (NaN-boxing is the")
        a("    /// instructions' write-side discipline, P4-SYSTEM.7; the file carries raw")
        a("    /// storage only).")
        a("    #[must_use]")
        a("    #[inline]")
        a("    pub fn read_f(&self, index: u8) -> u64 {")
        a("        self.fregs[index as usize]")
        a("    }")
        a("")
        a("    /// Architectural write of `f(index)` — no hardwired zero in the FP file.")
        a("    #[inline]")
        a("    pub fn write_f(&mut self, index: u8, value: u64) {")
        a("        self.fregs[index as usize] = value;")
        a("    }")
        a("")
    a("    /// The program counter (RVI-RV32I §1.1.1).")
    a("    #[must_use]")
    a("    #[inline]")
    a("    pub fn pc(&self) -> u64 {")
    a("        self.pc")
    a("    }")
    a("")
    a("    /// Set the program counter (a control transfer's target).")
    a("    #[inline]")
    a("    pub fn set_pc(&mut self, value: u64) {")
    a("        self.pc = value;")
    a("    }")
    a("")
    a("    /// The current privilege mode (hart state — RVP-INTRO; reset M, §2.1.4).")
    a("    #[must_use]")
    a("    #[inline]")
    a("    pub fn mode(&self) -> PrivilegeMode {")
    a("        self.mode")
    a("    }")
    a("")
    a("    /// Set the current privilege mode (trap delivery and xret's concern — the")
    a("    /// engine's, slice (d); accessors stay raw here).")
    a("    pub fn set_mode(&mut self, mode: PrivilegeMode) {")
    a("        self.mode = mode;")
    a("    }")
    a("")
    a("    /// Raw read of CSR storage by index. The permission model, view masking and")
    a("    /// WARL/WLRL legalization are the ENGINE's, applied at lowering (slices c2/d) —")
    a("    /// this layer stores and reports, it never adjudicates.")
    a("    #[must_use]")
    a("    pub fn read_csr(&self, index: usize) -> u64 {")
    a("        self.csrs[index]")
    a("    }")
    a("")
    a("    /// Raw write of CSR storage by index; same layering as [`Self::read_csr`].")
    a("    pub fn write_csr(&mut self, index: usize, value: u64) {")
    a("        self.csrs[index] = value;")
    a("    }")
    a("")
    a("    /// The storage index of a csr ADDRESS, or None for an address the profile does")
    a("    /// not implement (an access there is the permission model's illegal instruction,")
    a("    /// decided by the engine).")
    a("    #[must_use]")
    a("    #[inline]")
    a("    pub fn csr_index(address: u16) -> Option<usize> {")
    a("        match address {")
    for i, c in enumerate(storage):
        a(f"            {c['address']:#05x} => Some(CSR_{c['id'].upper()}),")
    a("            _ => None,")
    a("        }")
    a("    }")
    a("}")
    a("")
    a("/// Every CSR the profile implements, in descriptor order (views included) — the")
    a("/// engine's `CsrMeta` vocabulary (`crate::privilege`), the descriptor's data.")
    a(f"pub const CSR_ELEMENTS: [CsrMeta; {len(csrs)}] = [")
    for c in csrs:
        view = f"Some({rust_str(c['view_of'])})" if "view_of" in c else "None"
        a("    CsrMeta {")
        a(f"        name: {rust_str(c['id'])},")
        a(f"        address: {c['address']:#05x},")
        a(f"        view_of: {view},")
        a("    },")
    a("];")
    a("")

    if rest:
        a("/// The registers that have an address and no row above: the upper halves of 64-bit registers, and the registers that")
        a("/// are fixed at zero.")
        a(f"pub const CSR_OTHERS: [CsrOther; {len(rest)}] = [")
        for name, address, of in rest:
            a("    CsrOther {")
            a(f"        name: {rust_str(name)},")
            a(f"        address: {address:#05x},")
            a(f"        high_half_of: {'Some(' + rust_str(of) + ')' if of else 'None'},")
            a("    },")
        a("];")
        a("")
        wide = [c for c in storage if c["width_bits"] not in (width, 64)]
        a("/// The registers with fewer bits than the 64 that their storage has room for: the storage index and the bits kept.")
        a(f"pub const CSR_KEPT: [(usize, u64); {len(wide)}] = [" + ("" if wide else "];"))
        for c in wide:
            a(f"    (CSR_{c['id'].upper()}, {(1 << c['width_bits']) - 1:#x}),")
        if wide:
            a("];")
        a("")
    if cleared(doc):
        a("/// Fields that are zero while another field of their register holds a value: the storage index, the bits of the field that")
        a("/// decides, its value there, and the bits that are zero then.")
        rows = [f"(CSR_{csr.upper()}, {decides:#x}, {held:#x}, {bits:#x})" for csr, decides, held, bits in cleared(doc)]
        head = f"pub const CSR_CLEARED: [(usize, u64, u64, u64); {len(rows)}] = ["
        short = ", ".join(rows)
        if len(short) < 60:  # rustfmt keeps a short array on one line
            a(f"{head}{short}];")
        else:
            a("\n".join([head, *(f"    {row}," for row in rows), "];"]))
        a("")

    def legalize(lg) -> str:
        if lg["kind"] == "any":
            return "Legalize::Any"
        if lg["kind"] == "read-only":
            return f"Legalize::ReadOnly({lg['value']})"
        if lg["kind"] == "one-of":
            vals = ", ".join(str(v) for v in lg["values"])
            return f"Legalize::OneOf(&[{vals}])"
        return "Legalize::Computed"

    nfields, settles = sum(len(c.get("fields", [])) for c in csrs), settled(doc)
    a(f"/// The per-field tables of the {len(csrs)} CSRs, in descriptor order — the")
    a("/// legalization rules as DATA (`crate::privilege::FieldMeta`); the engine applies")
    a("/// them at lowering, this table never adjudicates.")
    a(f"pub const CSR_FIELDS: [FieldMeta; {nfields}] = [")
    for c in csrs:
        for f in c.get("fields", []):
            legal = f"Some({legalize(f['legalize'])})" if "legalize" in f else "None"
            if (to := settles.get((c["id"], f["id"]))) is not None:
                legal = f"Some(Legalize::Settles(&[{', '.join(map(str, to))}]))"
            a("    FieldMeta {")
            a(f"        csr: {rust_str(c['id'])},")
            a(f"        name: {rust_str(f['id'])},")
            a(f"        bit_hi: {f['bit_hi']},")
            a(f"        bit_lo: {f['bit_lo']},")
            a(f"        discipline: FieldDiscipline::{f['discipline'].capitalize()},")
            a(f"        legalize: {legal},")
            a(f"        reset: {_int(f['reset'], c['id'] + '.' + f['id'])},")
            a("    },")
    a("];")
    a("")
    a("/// The engine's privileged-state surface (`crate::privilege::PrivilegedHart`),")
    a("/// implemented over this module's storage and tables — the trait's rules are the")
    a("/// engine's; the data they read is the descriptor's.")
    a("impl crate::privilege::PrivilegedHart for ArchitecturalState {")
    if width != 64:
        a(f"    const XLEN: u32 = {width};")
    for version in doc.get("others", {}).get("version", []):
        if not re.fullmatch(r"1[.][0-9]+", version):
            raise Refusal(f"{unit}: version {version!r} is not one of the privileged architecture's 1.x releases")
        if int(version[2:]) < 12:  # changed in 1.12: "MRET and SRET … clear mstatus.MPRV when leaving M-mode" (the preface)
            a("    const RETURN_ENDS_MPRV: bool = false;")
    if any(c["id"] == "pmpaddr0" for c in storage):
        a("    const PROTECTS: bool = true;")
    for grain, rights, fetch in doc.get("others", {}).get("protection", []):
        if grain != "0":
            a(f"    const PMP_GRAIN: u32 = {grain};")
        if rights == "rwx":
            a("    const PMP_RIGHTS_REVERSED: bool = true;")
        if fetch == "whole":
            a("    const PMP_JUDGES_WHOLE_INSTRUCTIONS: bool = true;")
    if "every-mode" in doc.get("others", {}).get("enable", []):
        a("    const MIE_BINDS_EVERY_MODE: bool = true;")
    stops = [f for c in storage if c["id"] == "mcountinhibit" for f in c.get("fields", []) if "read-only" not in str(f.get("legalize"))]
    if stops:
        a("    const COUNTERS_STOP: bool = true;")
    if controller:
        a("    const HAS_XH3IRQ: bool = true;")
    a("    #[inline]")
    a("    fn mode(&self) -> PrivilegeMode {")
    a("        self.mode")
    a("    }")
    a("    fn set_mode(&mut self, mode: PrivilegeMode) {")
    a("        self.mode = mode;")
    a("    }")
    a("    #[inline]")
    a("    fn csr_raw(&self, index: usize) -> u64 {")
    a("        self.csrs[index]")
    a("    }")
    a("    #[inline]")
    a("    fn csr_write_raw(&mut self, index: usize, value: u64) {")
    a("        self.csrs[index] = value;")
    a("    }")
    a("    #[inline]")
    a("    fn csr_index(&self, address: u16) -> Option<usize> {")
    a("        Self::csr_index(address)")
    a("    }")
    a("    fn csr_meta(&self) -> &'static [CsrMeta] {")
    a("        &CSR_ELEMENTS")
    a("    }")
    a("    fn csr_fields(&self) -> &'static [FieldMeta] {")
    a("        &CSR_FIELDS")
    a("    }")
    if rest:
        a("    #[inline]")
        a("    fn csr_others(&self) -> &'static [CsrOther] {")
        a("        &CSR_OTHERS")
        a("    }")
        a("    fn csr_kept(&self) -> &'static [(usize, u64)] {")
        a("        &CSR_KEPT")
        a("    }")
    if cleared(doc):
        a("    fn csr_cleared(&self) -> &'static [(usize, u64, u64, u64)] {")
        a("        &CSR_CLEARED")
        a("    }")
    if tlb:
        a("    fn tlb(&mut self) -> &mut crate::translation::Tlb {")
        a("        &mut self.tlb")
        a("    }")
    if controller:
        a("    fn xh3irq(&self) -> &crate::xh3irq::Xh3irq {")
        a("        &self.xh3irq")
        a("    }")
        a("    fn xh3irq_mut(&mut self) -> &mut crate::xh3irq::Xh3irq {")
        a("        &mut self.xh3irq")
        a("    }")
    a("    fn reservation(&mut self) -> &mut crate::reservation::Reservation {")
    a("        &mut self.reservation")
    a("    }")
    a("    fn hart_state(&mut self) -> &mut crate::wait::HartState {")
    a("        &mut self.hart_state")
    a("    }")
    a("    #[inline]")
    a("    fn inputs(&self) -> crate::inputs::Inputs {")
    a("        self.inputs")
    a("    }")
    if fp:
        a("    fn fregs(&mut self) -> &mut [u64; 32] {")
        a("        &mut self.fregs")
        a("    }")
    a("}")
    a("")
    a("/// SEM-08: the hidden-state census, re-earned for the privileged state — carried as")
    a("/// data so the interpreter, the gate report and the reviewer read the same sentence.")
    a("pub struct HiddenStateCandidate {")
    a("    /// The kind of hidden state examined.")
    a("    pub candidate: &'static str,")
    a("    /// Whether the profile carries it.")
    a("    pub present: bool,")
    a("    /// The reason, as the descriptor records it.")
    a("    pub why: &'static str,")
    a("}")
    a("")
    a("/// The census itself: the question, its answer, every candidate and the consequence.")
    a("pub struct HiddenStateCensus {")
    a("    /// The question the census answers.")
    a("    pub question: &'static str,")
    a("    /// The answer, in one sentence.")
    a("    pub answer: &'static str,")
    a("    /// Each candidate examined, with its reason.")
    a("    pub candidates: &'static [HiddenStateCandidate],")
    a("    /// What the answer obliges later work to do.")
    a("    pub consequence: &'static str,")
    a("}")
    a("")
    a("/// This profile's hidden-state census, generated from the state descriptor.")
    a("pub const HIDDEN_STATE_CENSUS: HiddenStateCensus = HiddenStateCensus {")
    a(f"    question: {rust_str(census['question'])},")
    a(f"    answer: {rust_str(census['answer'])},")
    a("    candidates: &[")
    for c in census["candidates_checked"]:
        a("        HiddenStateCandidate {")
        a(f"            candidate: {rust_str(c['candidate'])},")
        a(f"            present: {'true' if c['present'] else 'false'},")
        a(f"            why: {rust_str(c['why'])},")
        a("        },")
    a("    ],")
    a(f"    consequence: {rust_str(census['consequence'])},")
    a("};")
    a("")
    return "\n".join(w)


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--state", type=Path, default=STATE)
    ap.add_argument("--arith", type=Path, default=ARITH)
    ap.add_argument("--out", type=Path, default=OUT)
    ap.add_argument("--check", action="store_true",
                    help="exit 0 iff the committed module already matches regeneration")
    args = ap.parse_args(argv)

    try:
        doc, arith_xlen = load_checked(args.state, args.arith)
        named, regs, census = validate(doc, arith_xlen)
        state_sha = hashlib.sha256(args.state.read_bytes()).hexdigest()
        beside = args.state.with_name("csr-others.sexp") if doc.get("others") else None
        others_sha = hashlib.sha256(beside.read_bytes()).hexdigest() if beside else ""
        if doc["profile_id"] in PRIVILEGED:
            text = emit_gc(doc, named, regs, census, state_sha,
                           str(args.state), others_sha)
        else:
            text = emit(doc, named, regs, census, state_sha)
    except (Refusal, D.DossierError) as exc:
        print(f"gen_state: REFUSED — {exc}", file=sys.stderr)
        return 2

    if args.check:
        committed = args.out.read_text(encoding="utf-8") if args.out.exists() else ""
        if committed == text:
            return 0
        diff = "\n".join(difflib.unified_diff(
            committed.splitlines(), text.splitlines(),
            fromfile=str(args.out), tofile=f"{args.out} (regenerated)", n=2))
        print(f"gen_state: DRIFT — {args.out} no longer matches {args.state}:\n"
              f"{diff}\n"
              f"Regenerate — never edit: python3 scripts/gen_state.py", file=sys.stderr)
        return 1

    args.out.write_text(text, encoding="utf-8")
    print(f"gen_state: wrote {args.out} ({len(text)} bytes)")
    return 0


if __name__ == "__main__":
    sys.exit(main())

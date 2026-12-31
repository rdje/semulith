//! The assembler for RISC-V against the tables that it reads, against the manual's list of short names, and by what its
//! longer names do. Whole programs are compared in `semulith-verify`.
use super::*;
use crate::privilege::PrivilegedHart;
use crate::{state_e31, state_hazard3};

fn hazard3() -> state_hazard3::ArchitecturalState {
    state_hazard3::ArchitecturalState::zeroed_at(0)
}

fn words(base: u32, text: &str) -> Vec<u32> {
    let program = assemble(&hazard3(), base, text).unwrap_or_else(|why| panic!("{text}: {why}"));
    program
        .bytes
        .chunks(4)
        .map(|four| u32::from_le_bytes(four.try_into().unwrap()))
        .collect()
}

/// A generator of numbers that look random, always the same ones.
struct Dice(u64);

impl Dice {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 20) as u32
    }
}

/// What the fields of a slot hold in a word, put together again the other way round than the assembler does it.
fn held(fields: &[FieldDef], slot: &[&str], word: u32) -> u32 {
    let mut value = 0;
    for name in slot {
        let field = fields.iter().find(|field| field.name == *name).unwrap();
        let mut at = field.hi + 1;
        let whole = [(field.hi - field.lo, 0)];
        let pieces: &[(u8, u8)] = match *name {
            "imm12hi" => &[(11, 5)],
            "imm12lo" => &[(4, 0)],
            _ if field.scatter.is_empty() => &whole,
            _ => field.scatter,
        };
        for (high, low) in pieces {
            for bit in (*low..=*high).rev() {
                at -= 1;
                value |= (word >> at & 1) << bit;
            }
        }
        assert_eq!(at, field.lo, "{name}");
    }
    value
}

/// How often a test draws for each instruction, and how many values it takes: few under Miri, which is about a thousand times
/// slower (`CI-RECOVERY.7`).
const DRAWS: usize = if cfg!(miri) { 2 } else { 200 };
const VALUES: usize = if cfg!(miri) { 20 } else { 5_000 };

/// Every instruction of four bytes of both tables, with random operands: the word is that instruction and no other one, and each field
/// holds its operand.
fn every_row<H: Hart>(hart: &H, count: usize) {
    let mut dice = Dice(0x5EED_0F7E_8701);
    let rows: Vec<_> = H::insns().iter().filter(|row| row.length == 4).collect();
    assert_eq!(rows.len(), count);
    for row in rows {
        for _ in 0..DRAWS {
            let mut texts = Vec::new();
            let mut wanted = Vec::new();
            for slot in slots(row) {
                let any = dice.next();
                let (text, value) = match slot[0] {
                    "rd" | "rs1" | "rs2" => {
                        let number = any % 32;
                        let text = if any >> 8 & 1 == 0 {
                            format!("x{number}")
                        } else {
                            NAMES[number as usize].into()
                        };
                        (text, number)
                    }
                    "imm12" | "imm12hi" => {
                        let value = (any << 20) as i32 >> 20;
                        (value.to_string(), value as u32 & 0xFFF)
                    }
                    "bimm12hi" => {
                        let distance = ((any << 19) as i32 >> 19) as u32 & !1;
                        (
                            format!("{:#x}", 0x4000_0000_u32.wrapping_add(distance)),
                            distance & 0x1FFE,
                        )
                    }
                    "jimm20" => {
                        let distance = ((any << 11) as i32 >> 11) as u32 & !1;
                        (
                            format!("{:#x}", 0x4000_0000_u32.wrapping_add(distance)),
                            distance & 0x1F_FFFE,
                        )
                    }
                    name => {
                        let field = H::fields().iter().find(|field| field.name == name).unwrap();
                        let value = any & ((1 << (field.hi - field.lo + 1)) - 1);
                        (value.to_string(), value)
                    }
                };
                texts.push(text);
                wanted.push(value);
            }
            let is_atomic = row.operands.contains(&"aq");
            if let Some(last) = texts.last_mut().filter(|_| is_atomic) {
                *last = format!("({last})");
            }
            let (end, order) = [("", 0), (".aq", 2), (".rl", 1), (".aqrl", 3)][if is_atomic {
                dice.next() as usize % 4
            } else {
                0
            }];
            let text = format!("{}{end} {}", row.name, texts.join(", "));
            let program =
                assemble(hart, 0x4000_0000, &text).unwrap_or_else(|why| panic!("{text}: {why}"));
            let word = u32::from_le_bytes(program.bytes.try_into().unwrap());
            let are: Vec<_> = H::insns()
                .iter()
                .filter(|row| row.length == 4 && word & row.mask == row.value)
                .map(|row| row.name)
                .collect();
            assert_eq!(are, [row.name], "{text}: {word:#010x}");
            for (slot, value) in slots(row).into_iter().zip(wanted) {
                assert_eq!(
                    held(H::fields(), slot, word),
                    value,
                    "{text}: {slot:?} of {word:#010x}"
                );
            }
            if is_atomic {
                assert_eq!(word >> 25 & 3, order, "{text}");
            }
        }
    }
}

#[test]
fn every_instruction_of_the_hazard3() {
    every_row(&hazard3(), H3);
}

#[test]
fn every_instruction_of_the_e31() {
    every_row(&state_e31::ArchitecturalState::zeroed_at(0), E31);
}

/// The instructions of four bytes that each processor has.
const H3: usize = 103;
const E31: usize = 68;

/// The short names, as chapter 2 of the manual and its sections 6.1 and 24 explain them, against the instructions that they stand for.
#[test]
fn the_short_names() {
    let pairs = "
        nop | addi x0, x0, 0
        mv a0, s1 | addi x10, x9, 0
        not a0, s1 | xori x10, x9, -1
        neg a0, s1 | sub x10, x0, x9
        zext.b a0, s1 | andi x10, x9, 0xFF
        seqz a0, s1 | sltiu x10, x9, 1
        snez a0, s1 | sltu x10, x0, x9
        sltz a0, s1 | slt x10, x9, x0
        sgtz a0, s1 | slt x10, x0, x9
        sgt a0, s1, t0 | slt x10, x5, x9
        beqz a0, 0x120 | beq x10, x0, 0x120
        bnez a0, 0x120 | bne x10, x0, 0x120
        blez a0, 0x120 | bge x0, x10, 0x120
        bgez a0, 0x120 | bge x10, x0, 0x120
        bltz a0, 0x120 | blt x10, x0, 0x120
        bgtz a0, 0x120 | blt x0, x10, 0x120
        bgt a0, s1, 0x120 | blt x9, x10, 0x120
        ble a0, s1, 0x120 | bge x9, x10, 0x120
        bgtu a0, s1, 0x120 | bltu x9, x10, 0x120
        bleu a0, s1, 0x120 | bgeu x9, x10, 0x120
        j 0x80 | jal x0, 0x80
        jal 0x80 | jal x1, 0x80
        jr t0 | jalr x0, x5, 0
        jalr t0 | jalr x1, 0(x5)
        ret | jalr x0, 0(x1)
        csrr a0, mstatus | csrrs x10, 0x300, x0
        csrw mtvec, a0 | csrrw x0, 0x305, x10
        csrs mie, a0 | csrrs x0, 0x304, x10
        csrc mie, a0 | csrrc x0, 0x304, x10
        csrwi mscratch, 7 | csrrwi x0, 0x340, 7
        csrsi mstatus, 8 | csrrsi x0, 0x300, 8
        csrci mstatus, 8 | csrrci x0, 0x300, 8
        fence | fence 0, 15, 15, x0, x0
        fence rw, w | fence 0, 3, 1, x0, x0
        fence iorw, ir | fence 0, 15, 10, x0, x0
        fence.i | fence.i 0, x0, x0
        lw a0, (sp) | lw x10, x2, 0
        lw a0, -4(sp) | lw x10, x2, -4
        sw a0, 8(sp) | sw x10, 8, x2
        lw fp, lo(0x12345FFC)(gp) | lw x8, x3, -4
        lui a0, hi(0x12345FFC) | lui x10, 0x12346
        li a0, 2047 | addi x10, x0, 2047
        li a0, -2048 | addi x10, x0, -2048
        li a0, 0xFFFFFFFF | addi x10, x0, -1
        li a0, 0x40000000 | lui x10, 0x40000";
    let mut count = 0;
    for line in pairs.lines().filter(|line| !line.trim().is_empty()) {
        let (short, long) = line.split_once('|').unwrap();
        assert_eq!(words(0x100, short), words(0x100, long), "{line}");
        count += 1;
    }
    assert_eq!(count, 45);
    let named = |name: &str| {
        pairs
            .lines()
            .any(|line| line.trim().split([' ', '|']).next() == Some(name))
    };
    assert!(
        SHORT.iter().all(|row| named(row.0)),
        "a short name has no line here"
    );
}

/// The value that LUI or AUIPC and the instruction behind it make.
fn made(at: u32, two: &[u32]) -> u32 {
    let start = if two[0] & 0x7F == 0x17 { at } else { 0 };
    let low = (two[1] as i32 >> 20) as u32;
    start.wrapping_add(two[0] & 0xFFFF_F000).wrapping_add(low)
}

#[test]
fn a_value_of_any_size() {
    let mut dice = Dice(0x11_5EED);
    let edges = [
        0x7FF,
        0x800,
        0xFFF,
        0x1000,
        0x7FFF_F7FF,
        0x7FFF_F800,
        0x7FFF_FFFF,
        0x8000_0000,
        0xFFFF_F7FF,
        0xFFFF_F800,
    ];
    for n in 0..VALUES {
        let value = edges
            .get(n)
            .copied()
            .unwrap_or_else(|| dice.next() >> (dice.next() % 32));
        let made_of = words(0, &format!("li t0, {value:#x}"));
        let result = match made_of[..] {
            [one] if one & 0x7F == 0x37 => one & 0xFFFF_F000,
            [one] => (one as i32 >> 20) as u32,
            _ => made(0, &made_of),
        };
        assert_eq!(result, value, "{made_of:x?}");
        assert_eq!(
            made_of.len() == 1,
            low(value) == value || value & 0xFFF == 0,
            "{value:#x}"
        );
        // with a name there are always two
        let named = words(0, &format!(".equ size, {value:#x}\nli t0, size"));
        assert_eq!((named.len(), made(0, &named)), (2, value));
    }
}

#[test]
fn a_place_far_away() {
    for (at, place) in [
        (0, 0x2000_0000),
        (0x2000_0000, 0),
        (0x1000, 0x17FF),
        (0x1000, 0x1800),
        (0x1000, 0x800),
        (0x1004, 0x7FF),
        (0xFFFF_F000, 8),
    ] {
        for (name, registers) in [
            ("la a1,", [11, 11, 11]),
            ("call", [1, 1, 1]),
            ("tail", [6, 0, 6]),
        ] {
            let two = words(at, &format!("{name} {place:#x}"));
            let [first, then, from] = registers;
            assert_eq!(made(at, &two), place, "{name} from {at:#x}");
            assert_eq!(
                [two[0] >> 7 & 31, two[1] >> 7 & 31, two[1] >> 15 & 31],
                [first, then, from],
                "{name}"
            );
            assert_eq!(two[1] & 0x7F, if name == "la a1," { 0x13 } else { 0x67 });
        }
    }
    // a label behind the statement, with something between
    let program = words(0x40, "start: la a0, text; j start\n.space 8\ntext: .word 7");
    assert_eq!(made(0x40, &program), 0x54);
}

#[test]
fn values_between_the_instructions() {
    let program = assemble(
        &hazard3(),
        0,
        ".half 0x1234, 5; .hword 6, 7\n.balign 4, 0\n.word end, 0x89ABCDEF // the last one\nend:",
    )
    .unwrap();
    assert_eq!(
        program.bytes,
        [0x34, 0x12, 5, 0, 6, 0, 7, 0, 16, 0, 0, 0, 0xEF, 0xCD, 0xAB, 0x89]
    );
}

/// The names of both processors' registers for control and status, and those of the Hazard3's interrupt controller.
#[test]
fn the_registers_for_control() {
    assert_eq!(words(0, "csrr t0, mhartid")[0] >> 20, 0xF14);
    assert_eq!(words(0, "csrr t0, 0xBE5")[0] >> 20, 0xBE5);
    let hart = hazard3();
    for csr in hart.csr_meta() {
        assert_eq!(
            words(0, &format!("csrr t0, {}", csr.name))[0] >> 20,
            csr.address.into(),
            "{}",
            csr.name
        );
    }
}

#[test]
fn what_is_refused() {
    let cases = [
        ("addi a0, a0, 2048", "2048 is not between -2048 and 2047"),
        ("addi a0, a0, -2049", "-2049 is not between -2048 and 2047"),
        ("slli a0, a0, 32", "32 is not between 0 and 31"),
        ("lui a0, 0x100000", "1048576 is not between 0 and 1048575"),
        ("csrw 0x1000, a0", "4096 is not between 0 and 4095"),
        ("csrwi mie, 32", "32 is not between 0 and 31"),
        ("beqz a0, 0x1101", "no instruction can begin at 0x1101"),
        ("beqz a0, 0x1100", "0x1100 is out of reach"),
        ("j 0x100100", "0x100100 is out of reach"),
        ("c.nop", "`c.nop` has two bytes, and no text here"),
        ("add.aq a0, a0, a0", "no instruction `add.aq`"),
        ("lr.w.qa a0, (a1)", "no instruction `lr.w.qa`"),
        ("add a0, a0", "`add` does not take `a0,a0`"),
        ("add a0, a0, 4", "`add` does not take `a0,a0,4`"),
        ("add a0, 4(a0)", "`add` does not take `a0,4(a0)`"),
        ("lr.w a0, a1", "`lr.w` does not take `a0,a1`"),
        ("lr.w a0, 4(a1)", "`lr.w` does not take `a0,4(a1)`"),
        ("ld a0, (a1)", "no instruction `ld`"),
        ("fence wr, w", "`wr` is no value"),
        ("fence ww, w", "`ww` is no value"),
        ("fence 0, 16, 0, x0, x0", "16 is not between 0 and 15"),
        ("mv x32, a0", "`mv` does not take `x32,a0`"),
    ];
    for (text, why) in cases {
        let refused = assemble(&hazard3(), 0x100, text).expect_err(text);
        assert_eq!(refused.line, 1);
        assert!(refused.why.contains(why), "{text}: {}", refused.why);
    }
    // the last places that are in reach
    for text in [
        "beqz a0, 0x10FE",
        "beqz a0, 0xFFFFF100",
        "j 0x1000FE",
        "j 0xFFF00100",
    ] {
        assert_eq!(words(0x100, text).len(), 1, "{text}");
    }
}

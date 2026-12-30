//! Every field of every instruction with every value: which registers, which bits, which addresses. What an instruction does with its operands is
//! in the other tests, for one choice of registers; here the same has to come for all the others.

use crate::definition::PATTERNS;
use crate::processor::{Bus, Options, Processor, Step};
use crate::testing::{op, Machine, OPTIONS};

/// Every register has another value.
fn registers() -> [u8; 32] {
    std::array::from_fn(|n| (n as u8).wrapping_mul(37).wrapping_add(11))
}

/// The registers that a field can name, by their numbers in it: all, or with four and three bits those from r16 on.
fn named(syntax: &str, letter: char) -> Vec<(u32, usize)> {
    let row = PATTERNS.iter().find(|row| row.syntax == syntax).unwrap();
    let first = match row.diagram.chars().filter(|c| *c == letter).count() {
        5 => 0,
        4 | 3 => 16,
        bits => panic!("{syntax}: {bits} bits"),
    };
    let last = if row.diagram.matches(letter).count() == 3 {
        24
    } else {
        32
    };
    (first..last).map(|n| ((n - first) as u32, n)).collect()
}

impl Machine {
    /// Begin again with this instruction, at word 0, with these registers and this status.
    fn again(&mut self, instruction: &[u16], file: [u8; 32], status: u8) -> &mut Self {
        self.memory.program.clear();
        self.memory.program.extend(instruction);
        self.memory.asked.clear();
        self.cpu.set_pc(0);
        *self.cpu.registers_mut() = file;
        self.cpu.set_sreg(status);
        self.run(1)
    }
}

/// With these two values in the registers that the arithmetic tests use: the values afterwards, and the status.
fn base(machine: &mut Machine, syntax: &str, [a, b]: [u8; 2], status: u8) -> ([u8; 32], u8) {
    let number = |letter| {
        named(syntax, letter)
            .iter()
            .find(|(_, n)| *n >= 16)
            .unwrap()
            .0
    };
    let instruction = if syntax.contains("Rr") {
        op(syntax, &[('d', number('d')), ('r', number('r') + 1)])
    } else {
        op(syntax, &[('d', number('d'))])
    };
    let mut file = [0; 32];
    file[16..18].copy_from_slice(&[a, b]);
    machine.again(&instruction, file, status);
    (*machine.cpu.registers(), machine.cpu.sreg())
}

#[test]
fn two_registers() {
    let mut machine = Machine::new(&[]);
    let products = ["MUL", "MULS", "MULSU", "FMUL", "FMULS", "FMULSU"];
    let others = ["ADD", "ADC", "SUB", "SBC", "AND", "OR", "EOR", "CP", "CPC"];
    for name in products.iter().chain(&others) {
        let syntax = format!("{name} Rd,Rr");
        for (d, to) in named(&syntax, 'd') {
            for (r, from) in named(&syntax, 'r') {
                let mut file = registers();
                let (made, status) = base(&mut machine, &syntax, [file[to], file[from]], 1);
                machine.again(&op(&syntax, &[('d', d), ('r', r)]), file, 1);
                if products.contains(name) {
                    file[..2].copy_from_slice(&made[..2]);
                } else {
                    file[to] = made[16];
                }
                let seen = (*machine.cpu.registers(), machine.cpu.sreg());
                assert_eq!(seen, (file, status), "{name} r{to}, r{from}");
            }
        }
    }
}

#[test]
fn moves() {
    let mut machine = Machine::new(&[]);
    for (d, to) in named("MOV Rd,Rr", 'd') {
        for (r, from) in named("MOV Rd,Rr", 'r') {
            let mut file = registers();
            machine.again(&op("MOV Rd,Rr", &[('d', d), ('r', r)]), file, 0xA5);
            file[to] = file[from];
            let seen = (*machine.cpu.registers(), machine.cpu.sreg());
            assert_eq!(seen, (file, 0xA5), "r{to}, r{from}");
        }
    }
    for d in 0..16 {
        for r in 0..16 {
            let mut file = registers();
            machine.again(&op("MOVW Rd,Rr", &[('d', d), ('r', r)]), file, 0x5A);
            let (to, from) = (2 * d as usize, 2 * r as usize);
            file.copy_within(from..from + 2, to);
            let seen = (*machine.cpu.registers(), machine.cpu.sreg());
            assert_eq!(seen, (file, 0x5A), "r{to}, r{from}");
        }
    }
    for (d, to) in named("LDI Rd,K", 'd') {
        for k in 0..=255 {
            let mut file = registers();
            machine.again(&op("LDI Rd,K", &[('d', d), ('K', k)]), file, 0);
            file[to] = k as u8;
            assert_eq!(*machine.cpu.registers(), file, "r{to}, {k}");
        }
    }
}

#[test]
fn one_register() {
    let mut machine = Machine::new(&[]);
    for name in ["COM", "NEG", "INC", "DEC", "LSR", "ROR", "ASR", "SWAP"] {
        let syntax = format!("{name} Rd");
        for (d, to) in named(&syntax, 'd') {
            let mut file = registers();
            let (made, status) = base(&mut machine, &syntax, [file[to], 0], 1);
            machine.again(&op(&syntax, &[('d', d)]), file, 1);
            file[to] = made[16];
            let seen = (*machine.cpu.registers(), machine.cpu.sreg());
            assert_eq!(seen, (file, status), "{name} r{to}");
        }
    }
    // With a number, which the arithmetic tests go through.
    for (name, like) in [
        ("SUBI", "SUB"),
        ("SBCI", "SBC"),
        ("ANDI", "AND"),
        ("ORI", "OR"),
        ("CPI", "CP"),
    ] {
        let (syntax, like) = (format!("{name} Rd,K"), format!("{like} Rd,Rr"));
        for (d, to) in named(&syntax, 'd') {
            // The odd registers have even values. With each bit the other way too, a bit of the register's number that
            // gets into the number `k` is seen.
            for (k, flipped) in (0..=255).flat_map(|k| [(k, 0), (k, 0xFF)]) {
                let mut file = registers().map(|value| value ^ flipped);
                let (made, status) = base(&mut machine, &like, [file[to], k], 1);
                machine.again(&op(&syntax, &[('d', d), ('K', k.into())]), file, 1);
                file[to] = made[16];
                let seen = (*machine.cpu.registers(), machine.cpu.sreg());
                assert_eq!(seen, (file, status), "{name} r{to}, {k}");
            }
        }
    }
}

/// Loads and stores with every register. The address is odd, and so a wrong lowest bit is seen. Where the register is a part of the pointer that
/// the same instruction changes, the manual leaves the result open. Here `X+` changes the pointer after the access and `-X` before, as the manual
/// writes it, and a store takes the value of its register before both.
#[test]
fn loads_and_stores() {
    const AT: u16 = 0x03A5;
    let mut machine = Machine::new(&[]);
    machine.memory.data[usize::from(AT)] = 0xC3;
    let mut ways = Vec::new();
    for (letter, first) in [("X", 26), ("Y", 28), ("Z", 30)] {
        ways.push((format!("{letter}+"), None, first, AT, AT + 1));
        ways.push((format!("-{letter}"), None, first, AT + 1, AT));
        if letter != "X" {
            ways.push((
                format!("{letter}+q"),
                Some(('q', 0x2A)),
                first,
                AT - 0x2A,
                0,
            ));
        }
    }
    ways.push(("X".into(), None, 26, AT, 0));
    ways.push(("k".into(), Some(('k', AT.into())), 26, 0, 0));
    for (way, field, first, before, after) in ways {
        let name = match way.as_str() {
            "Y+q" | "Z+q" => ["LDD", "STD"],
            "k" => ["LDS", "STS"],
            _ => ["LD", "ST"],
        };
        for n in 0..32 {
            let mut file = registers();
            if way != "k" {
                file[first..first + 2].copy_from_slice(&before.to_le_bytes());
            }
            let fields = |letter| Vec::from_iter([Some((letter, n)), field].into_iter().flatten());
            let load = op(&format!("{} Rd,{way}", name[0]), &fields('d'));
            let (store, letter) = match way.as_str() {
                "k" => ("STS k,Rd".to_owned(), 'd'),
                _ => (format!("{} {way},Rr", name[1]), 'r'),
            };
            let store = op(&store, &fields(letter));
            let n = n as usize;
            let point = |file: &mut [u8; 32]| {
                if after != 0 {
                    file[first..first + 2].copy_from_slice(&after.to_le_bytes());
                }
            };
            let is_before = way.starts_with('-');
            let mut expected = file;
            if is_before {
                point(&mut expected);
            }
            let stored = file[n];
            expected[n] = 0xC3;
            if !is_before {
                point(&mut expected);
            }
            machine.again(&load, file, 0);
            assert_eq!(*machine.cpu.registers(), expected, "load r{n}, {way}");
            assert_eq!(machine.memory.asked, [(AT, None)], "load r{n}, {way}");
            machine.again(&store, file, 0);
            let mut expected = file;
            point(&mut expected);
            assert_eq!(*machine.cpu.registers(), expected, "store r{n}, {way}");
            assert_eq!(
                machine.memory.asked,
                [(AT, Some(stored))],
                "store r{n}, {way}"
            );
            machine.memory.data[usize::from(AT)] = 0xC3;
        }
    }
    // The stack, and the program as data.
    for n in 0..32 {
        let mut file = registers();
        machine.cpu.reset(0);
        machine.again(&op("PUSH Rd", &[('d', n)]), file, 0);
        machine.again(&op("POP Rd", &[('d', n ^ 1)]), file, 0);
        let n = n as usize;
        file[n ^ 1] = file[n];
        assert_eq!(*machine.cpu.registers(), file, "r{n}");
        for (syntax, after) in [("LPM Rd,Z", 3_u16), ("LPM Rd,Z+", 4)] {
            let mut file = registers();
            file[30..].copy_from_slice(&[3, 0]);
            let program = [op(syntax, &[('d', n as u32)])[0], 0xABCD];
            machine.again(&program, file, 0);
            file[n] = 0xAB;
            if after == 4 || n < 30 {
                file[30..].copy_from_slice(&after.to_le_bytes());
            }
            assert_eq!(*machine.cpu.registers(), file, "{syntax}, r{n}");
        }
    }
}

/// Distances, and addresses: each number that a field has room for, or each of its bits.
#[test]
fn addresses() {
    let mut machine = Machine::new(&[]);
    for q in 0..64 {
        for (letter, first) in [("Y", 28), ("Z", 30)] {
            let mut file = registers();
            file[first..first + 2].copy_from_slice(&[0x40, 3]);
            let at = 0x0340 + q as u16;
            let fields = [('d', 9), ('q', q)];
            machine.again(&op(&format!("LDD Rd,{letter}+q"), &fields), file, 0);
            assert_eq!(machine.memory.asked, [(at, None)], "{letter} {q}");
            let fields = [('r', 9), ('q', q)];
            machine.again(&op(&format!("STD {letter}+q,Rr"), &fields), file, 0);
            assert_eq!(machine.memory.asked, [(at, Some(file[9]))], "{letter} {q}");
        }
    }
    let bits = (6..16).map(|bit| 1 << bit);
    for k in bits.chain([0x60, 0x20, 0x5C, 0xFFFF]) {
        machine.again(&op("LDS Rd,k", &[('d', 1), ('k', k)]), registers(), 0);
        assert_eq!(machine.memory.asked, [(k as u16, None)]);
        machine.again(&op("STS k,Rd", &[('d', 1), ('k', k)]), registers(), 0);
        assert_eq!(machine.memory.asked, [(k as u16, Some(registers()[1]))]);
    }
    // The first 32 are the registers.
    for k in 0..32 {
        let mut file = registers();
        machine.again(&op("LDS Rd,k", &[('d', 7), ('k', k)]), file, 0);
        file[7] = file[k as usize];
        assert_eq!(*machine.cpu.registers(), file, "{k}");
        machine.again(&op("STS k,Rd", &[('d', 9), ('k', k)]), file, 0);
        file[k as usize] = file[9];
        assert_eq!(*machine.cpu.registers(), file, "{k}");
        assert_eq!(machine.memory.asked, []);
    }
    for a in 0..0x3D {
        for n in 0..32 {
            let mut file = registers();
            let at = 0x20 + a as u16;
            machine.memory.data[usize::from(at)] = 0x3C;
            machine.again(&op("IN Rd,A", &[('d', n), ('A', a)]), file, 0);
            file[n as usize] = 0x3C;
            assert_eq!(*machine.cpu.registers(), file);
            assert_eq!(machine.memory.asked, [(at, None)]);
            machine.again(&op("OUT A,Rr", &[('r', n), ('A', a)]), registers(), 0);
            let value = registers()[n as usize];
            assert_eq!(machine.memory.asked, [(at, Some(value))]);
        }
    }
    // The two halves of the stack pointer, whose addresses are 0x5D and 0x5E.
    for (low, high) in [(0x12, 0x34), (0xED, 0xCB)] {
        let mut file = registers();
        file[1..3].copy_from_slice(&[low, high]);
        machine.again(&op("STS k,Rd", &[('d', 1), ('k', 0x5D)]), file, 0);
        machine.again(&op("OUT A,Rr", &[('r', 2), ('A', 0x3E)]), file, 0);
        assert_eq!(machine.cpu.sp(), u16::from_le_bytes([low, high]));
        machine.again(&op("IN Rd,A", &[('d', 3), ('A', 0x3D)]), file, 0);
        assert_eq!(machine.cpu.registers()[3], low);
        machine.again(&op("LDS Rd,k", &[('d', 3), ('k', 0x5E)]), file, 0);
        assert_eq!(machine.cpu.registers()[3], high);
    }
}

#[test]
fn single_bits() {
    let mut machine = Machine::new(&[]);
    for b in 0..8_u32 {
        let mask = 1_u8 << b;
        for n in 0..32_u32 {
            let place = n as usize;
            for is_set in [false, true] {
                // The register has this bit alone, or all but this one.
                let mut file = registers();
                file[place] = if is_set { mask } else { !mask };
                let fields = [('d', n), ('b', b)];
                machine.again(&op("BST Rd,b", &fields), file, 0xBF);
                let status = if is_set { 0xFF } else { 0xBF };
                assert_eq!(machine.cpu.sreg(), status, "BST r{n}, {b}");
                machine.again(
                    &op("BLD Rd,b", &fields),
                    file,
                    if is_set { 0 } else { 0x40 },
                );
                let expected = if is_set { 0 } else { 0xFF };
                file[place] = expected;
                assert_eq!(*machine.cpu.registers(), file, "BLD r{n}, {b}");
                for (syntax, skips) in [("SBRC Rr,b", !is_set), ("SBRS Rr,b", is_set)] {
                    let mut file = registers();
                    file[place] = if is_set { mask } else { !mask };
                    machine.again(&op(syntax, &[('r', n), ('b', b)]), file, 0);
                    assert_eq!(machine.cpu.pc(), 1 + u16::from(skips), "{syntax} r{n}, {b}");
                }
                let at = 0x20 + n as u16;
                machine.memory.data[usize::from(at)] = if is_set { mask } else { !mask };
                for (syntax, skips) in [("SBIC A,b", !is_set), ("SBIS A,b", is_set)] {
                    machine.again(&op(syntax, &[('A', n), ('b', b)]), registers(), 0);
                    assert_eq!(machine.cpu.pc(), 1 + u16::from(skips), "{syntax} {n}, {b}");
                    assert_eq!(machine.memory.asked, [(at, None)]);
                }
            }
            for (syntax, value) in [("SBI A,b", true), ("CBI A,b", false)] {
                machine.memory.bits.clear();
                machine.again(&op(syntax, &[('A', n), ('b', b)]), registers(), 0);
                assert_eq!(machine.memory.bits, [(0x20 + n as u16, b as u8, value)]);
            }
        }
    }
}

/// Every two registers that CPSE compares: r3 and r20 are the same, and each is the same as itself.
#[test]
fn two_registers_that_are_the_same() {
    let mut machine = Machine::new(&[]);
    let mut file = registers();
    file[20] = file[3];
    for d in 0..32 {
        for r in 0..32 {
            machine.again(&op("CPSE Rd,Rr", &[('d', d), ('r', r)]), file, 0);
            let same = d == r || matches!((d, r), (3, 20) | (20, 3));
            assert_eq!(machine.cpu.pc(), 1 + u16::from(same), "r{d}, r{r}");
        }
    }
}

/// Each distance and each address of a jump, in a memory of 64 Kwords.
#[test]
fn jumps() {
    let mut machine = Machine::new(&[]);
    machine.cpu = Processor::new(Options {
        program_words: 1 << 16,
        ..OPTIONS
    });
    let from = |distance: i32| (1 + distance) as u16;
    for s in 0..8 {
        for k in 0..128_i32 {
            let distance = if k < 64 { k } else { k - 128 };
            for (syntax, status) in [("BRBS s,k", 1 << s), ("BRBC s,k", !(1 << s))] {
                let instruction = op(syntax, &[('s', s), ('k', k as u32)]);
                machine.again(&instruction, registers(), status);
                assert_eq!(machine.cpu.pc(), from(distance), "{syntax} {s} {k}");
                machine.again(&instruction, registers(), !status);
                assert_eq!(machine.cpu.pc(), 1, "{syntax} {s} {k}");
            }
        }
    }
    for k in 0..4096_i32 {
        let distance = if k < 2048 { k } else { k - 4096 };
        for syntax in ["RJMP k", "RCALL k"] {
            machine.again(&op(syntax, &[('k', k as u32)]), registers(), 0);
            assert_eq!(machine.cpu.pc(), from(distance), "{syntax} {k}");
        }
    }
    for k in (0..16).map(|bit| 1 << bit).chain([0, 0xFFFF]) {
        for syntax in ["JMP k", "CALL k"] {
            machine.again(&op(syntax, &[('k', k)]), registers(), 0);
            assert_eq!(machine.cpu.pc(), k as u16, "{syntax} {k}");
        }
    }
}

/// A chip that says no more than it has to.
struct Plain {
    program: Vec<u16>,
    data: [u8; 256],
}

impl Bus for Plain {
    fn fetch(&mut self, word: u16) -> u16 {
        self.program[usize::from(word)]
    }

    fn load(&mut self, address: u16) -> u8 {
        self.data[usize::from(address)]
    }

    fn store(&mut self, address: u16, value: u8) {
        self.data[usize::from(address)] = value;
    }
}

/// What the interface does by itself: SBI and CBI read and write the whole register, SPM does nothing, no interrupt comes, and SLEEP sleeps.
#[test]
fn a_chip_that_leaves_the_rest_to_the_interface() {
    for b in 0..8 {
        let fields = [('A', 5), ('b', b)];
        let program = [op("SBI A,b", &fields), op("CBI A,b", &fields)].concat();
        for old in [0, 0xFF, 0xA5] {
            let mut chip = Plain {
                program: program.clone(),
                data: [old; 256],
            };
            let mut cpu = Processor::new(OPTIONS);
            assert_eq!(cpu.step(&mut chip), Step::Instruction);
            assert_eq!(chip.data[0x25], old | 1 << b);
            assert_eq!(cpu.step(&mut chip), Step::Instruction);
            assert_eq!(chip.data[0x25], old & !(1 << b));
        }
    }
    let rest = ["SPM", "WDR", "SLEEP"].map(|name| op(name, &[])).concat();
    let mut chip = Plain {
        program: rest,
        data: [0; 256],
    };
    let mut cpu = Processor::new(OPTIONS);
    cpu.set_sreg(0x80);
    for cycles in [1, 2, 3] {
        assert_eq!(cpu.step(&mut chip), Step::Instruction);
        assert_eq!(cpu.cycles(), cycles);
    }
    assert_eq!(cpu.step(&mut chip), Step::Asleep);
}

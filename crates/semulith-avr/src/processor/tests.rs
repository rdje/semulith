mod arithmetic;
mod around;
mod operands;

use super::{Options, Processor, Step};
use crate::decode;
use crate::definition::PATTERNS;
use crate::testing::{op, Machine, OPTIONS};

/// The cycles of every instruction inside the ATmega328P (data sheet, table of the instruction set), without skips and taken branches.
const CYCLES: [(u32, &[&str]); 3] = [
    (
        2,
        &[
            "adiw",
            "sbiw",
            "mul",
            "muls",
            "mulsu",
            "fmul",
            "fmuls",
            "fmulsu",
            "rjmp",
            "ijmp",
            "lds",
            "ld_x",
            "ld_x_after",
            "ld_x_before",
            "ld_y_after",
            "ld_y_before",
            "ldd_y",
            "ld_z_after",
            "ld_z_before",
            "ldd_z",
            "sts",
            "st_x",
            "st_x_after",
            "st_x_before",
            "st_y_after",
            "st_y_before",
            "std_y",
            "st_z_after",
            "st_z_before",
            "std_z",
            "push",
            "pop",
            "sbi",
            "cbi",
        ],
    ),
    (3, &["jmp", "rcall", "icall", "lpm_0", "lpm", "lpm_after"]),
    (4, &["call", "ret", "reti"]),
];

#[test]
fn every_instruction_has_its_cycles() {
    for row in &PATTERNS {
        let word = if row.wide { row.value >> 16 } else { row.value };
        let mut machine = Machine::new(&[&[word as u16, 0x0100]]);
        // Nothing is skipped, and no branch is taken.
        let status = match row.name {
            "brbc" => 0xFF,
            _ => 0,
        };
        machine.cpu.set_sreg(status);
        machine.cpu.registers_mut()[0] = u8::from(row.name == "sbrc");
        machine.memory.data[0x20] = u8::from(row.name == "sbic");
        if row.name == "cpse" {
            machine.memory.program[0] |= 1;
            machine.cpu.registers_mut()[0] = 1;
        }
        assert_eq!(machine.step(), Step::Instruction, "{}", row.name);
        let name = row.name.replace('-', "_");
        let expected = CYCLES
            .iter()
            .find(|(_, names)| names.contains(&name.as_str()))
            .map_or(1, |&(cycles, _)| cycles);
        let more = if row.name == "spm" { 3 } else { 0 }; // what this machine asks for
        assert_eq!(machine.cpu.cost(), expected + more, "{}", row.name);
        assert_eq!(machine.cpu.cycles(), u64::from(expected + more));
    }
}

#[test]
fn after_a_reset() {
    let cpu = Processor::new(OPTIONS);
    let seen = (cpu.pc(), cpu.sp(), cpu.sreg(), *cpu.registers());
    assert_eq!(seen, (0, 0x08FF, 0, [0; 32]));

    // A reset in the middle of a program keeps the registers and the time.
    let mut machine = Machine::new(&[
        &op("LDI Rd,K", &[('d', 1), ('K', 7)]),
        &op("PUSH Rd", &[('d', 17)]),
        &op("BSET s", &[('s', 7)]),
        &op("SLEEP", &[]),
    ]);
    machine.run(4);
    assert!(machine.cpu.is_asleep());
    machine.cpu.reset(0x3C00);
    let cpu = &machine.cpu;
    let seen = (cpu.pc(), cpu.sp(), cpu.sreg(), cpu.registers()[17]);
    assert_eq!(seen, (0x3C00, 0x08FF, 0, 7));
    assert!(!cpu.is_asleep());
    assert_eq!(cpu.cycles(), 5);
}

#[test]
#[should_panic(expected = "is_power_of_two")]
fn a_program_memory_of_an_odd_size() {
    let _ = Processor::new(Options {
        program_words: 3000,
        ..OPTIONS
    });
}

/// The three ways to go through the memory, for each pair of registers that can hold an address.
#[test]
fn loads_and_stores() {
    for (letter, first) in [("X", 26), ("Y", 28), ("Z", 30)] {
        for (syntax, before, after) in [
            (format!("{letter}+"), 0x0200, 0x0201),
            (format!("-{letter}"), 0x0201, 0x0200),
        ] {
            let mut machine = Machine::new(&[
                &op(&format!("LD Rd,{syntax}"), &[('d', 5)]),
                &op(&format!("ST {syntax},Rr"), &[('r', 6)]),
            ]);
            machine.memory.data[0x0200] = 0x5A;
            machine.cpu.registers_mut()[6] = 0xA5;
            machine.pair(first, before).run(1);
            assert_eq!(machine.cpu.registers()[5], 0x5A, "{syntax}");
            assert_eq!(machine.read_pair(first), after, "{syntax}");
            machine.pair(first, before).run(1);
            assert_eq!(machine.memory.data[0x0200], 0xA5, "{syntax}");
            assert_eq!(machine.read_pair(first), after, "{syntax}");
            let asked = [(0x0200, None), (0x0200, Some(0xA5))];
            assert_eq!(machine.memory.asked, asked, "{syntax}");
        }
    }
    // X has no distance, Y and Z have one of six bits.
    let mut machine = Machine::new(&[
        &op("LD Rd,X", &[('d', 1)]),
        &op("ST X,Rr", &[('r', 2)]),
        &op("LDD Rd,Y+q", &[('d', 31), ('q', 0x2D)]),
        &op("STD Y+q,Rr", &[('r', 0), ('q', 0x12)]),
        &op("LDD Rd,Z+q", &[('d', 3), ('q', 0x3F)]),
        &op("STD Z+q,Rr", &[('r', 4), ('q', 0)]),
    ]);
    machine.pair(26, 0x0300).pair(28, 0x0400).pair(30, 0x0500);
    machine.cpu.registers_mut()[..5].copy_from_slice(&[10, 11, 12, 13, 14]);
    machine.run(2);
    machine.pair(30, 0x0500);
    machine.run(2);
    let end = machine.cpu.registers()[31];
    assert_eq!(end, 0);
    machine.pair(30, 0x0500).run(2);
    let asked = [
        (0x0300, None),
        (0x0300, Some(12)),
        (0x042D, None),
        (0x0412, Some(10)),
        (0x053F, None),
        (0x0500, Some(14)),
    ];
    assert_eq!(machine.memory.asked, asked);
    assert_eq!(
        [26, 28, 30].map(|n| machine.read_pair(n)),
        [0x0300, 0x0400, 0x0500]
    );
}

#[test]
fn an_address_goes_round() {
    let mut machine = Machine::new(&[
        &op("LD Rd,X+", &[('d', 0)]),
        &op("LD Rd,-X", &[('d', 0)]),
        &op("LDD Rd,Y+q", &[('d', 0), ('q', 2)]),
    ]);
    machine.memory.data[0xFFFF] = 9;
    machine.cpu.registers_mut()[1] = 0x77;
    machine.pair(26, 0xFFFF).run(1);
    assert_eq!((machine.read_pair(26), machine.cpu.registers()[0]), (0, 9));
    machine.run(1);
    assert_eq!(machine.read_pair(26), 0xFFFF);
    // 0xFFFF and 2 more is the register r1.
    machine.pair(28, 0xFFFF).run(1);
    assert_eq!(machine.cpu.registers()[0], 0x77);
    assert_eq!(machine.memory.asked, [(0xFFFF, None), (0xFFFF, None)]);
}

/// The registers, the stack pointer and the status register have addresses among the data, and the owner never hears of them.
#[test]
fn what_the_processor_answers_itself() {
    let mut machine = Machine::new(&[
        &op("LDS Rd,k", &[('d', 20), ('k', 7)]),
        &op("STS k,Rd", &[('d', 20), ('k', 31)]),
        &op("IN Rd,A", &[('d', 0), ('A', 0x3D)]),
        &op("IN Rd,A", &[('d', 1), ('A', 0x3E)]),
        &op("OUT A,Rr", &[('r', 20), ('A', 0x3E)]),
        &op("OUT A,Rr", &[('r', 20), ('A', 0x3D)]),
        &op("STS k,Rd", &[('d', 20), ('k', 0x5F)]),
        &op("LDS Rd,k", &[('d', 2), ('k', 0x5F)]),
        &op("IN Rd,A", &[('d', 3), ('A', 0x3F)]),
        &op("OUT A,Rr", &[('r', 5), ('A', 0x3F)]),
    ]);
    machine.cpu.registers_mut()[7] = 0x9A;
    machine.run(2);
    assert_eq!(machine.cpu.registers()[31], 0x9A);
    machine.run(2);
    assert_eq!(machine.cpu.registers()[..2], [0xFF, 0x08]);
    machine.run(1);
    assert_eq!(machine.cpu.sp(), 0x9AFF);
    machine.run(1);
    assert_eq!(machine.cpu.sp(), 0x9A9A);
    machine.run(3);
    let cpu = &machine.cpu;
    let seen = (cpu.sreg(), cpu.registers()[2], cpu.registers()[3]);
    assert_eq!(seen, (0x9A, 0x9A, 0x9A));
    machine.run(1);
    assert_eq!(machine.cpu.sreg(), 0);
    assert_eq!(machine.memory.asked, []);

    // Their neighbours are the owner's.
    let mut machine = Machine::new(&[
        &op("IN Rd,A", &[('d', 0), ('A', 0)]),
        &op("OUT A,Rr", &[('r', 0), ('A', 0x3C)]),
        &op("LDS Rd,k", &[('d', 0), ('k', 0x60)]),
    ]);
    machine.run(3);
    let asked = [(0x20, None), (0x5C, Some(0)), (0x60, None)];
    assert_eq!(machine.memory.asked, asked);
}

#[test]
fn single_bits() {
    let mut machine = Machine::new(&[
        &op("SBI A,b", &[('A', 0x1F), ('b', 7)]),
        &op("CBI A,b", &[('A', 5), ('b', 0)]),
        &op("BST Rd,b", &[('d', 9), ('b', 6)]),
        &op("BLD Rd,b", &[('d', 10), ('b', 1)]),
        &op("BLD Rd,b", &[('d', 11), ('b', 3)]),
        &op("BST Rd,b", &[('d', 9), ('b', 5)]),
        &op("BLD Rd,b", &[('d', 11), ('b', 0)]),
    ]);
    machine.cpu.registers_mut()[9..12].copy_from_slice(&[0b0100_0000, 0, 0xF7]);
    machine.run(2);
    assert_eq!(machine.memory.bits, [(0x3F, 7, true), (0x25, 0, false)]);
    assert_eq!(machine.memory.asked, []);
    machine.run(1);
    assert_eq!(machine.cpu.sreg(), 0x40);
    machine.run(2);
    assert_eq!(machine.cpu.registers()[9..12], [0b0100_0000, 2, 0xFF]);
    machine.run(2);
    assert_eq!(machine.cpu.sreg(), 0);
    assert_eq!(machine.cpu.registers()[11], 0xFE);
}

#[test]
fn the_bits_of_the_status() {
    for bit in 0..8 {
        let mut machine = Machine::new(&[
            &op("BSET s", &[('s', bit)]),
            &op("BSET s", &[('s', bit)]),
            &op("BCLR s", &[('s', bit)]),
        ]);
        machine.run(1);
        assert_eq!(machine.cpu.sreg(), 1 << bit);
        machine.run(1);
        assert_eq!(machine.cpu.sreg(), 1 << bit);
        machine.cpu.set_sreg(0xFF);
        machine.run(1);
        assert_eq!(machine.cpu.sreg(), !(1 << bit));
    }
}

#[test]
fn the_program_as_data() {
    let mut machine = Machine::new(&[
        &op("LPM", &[]),
        &op("LPM Rd,Z", &[('d', 4)]),
        &op("LPM Rd,Z+", &[('d', 5)]),
        &op("LPM Rd,Z+", &[('d', 6)]),
        &op("SPM", &[]),
        &[0xBEEF],
    ]);
    machine.pair(30, 10);
    machine.run(2);
    assert_eq!(machine.read_pair(30), 10);
    machine.run(2);
    assert_eq!(machine.read_pair(30), 12);
    let registers = machine.cpu.registers();
    assert_eq!(
        [registers[0], registers[4], registers[5], registers[6]],
        [0xEF, 0xEF, 0xEF, 0xBE]
    );
    machine.pair(0, 0x1234).run(1);
    assert_eq!(machine.memory.stored, [(12, 0x1234)]);
    assert_eq!(machine.cpu.cost(), 4);
}

#[test]
fn jumps() {
    let mut machine = Machine::new(&[&op("JMP k", &[('k', 0x2345)])]);
    machine.run(1);
    assert_eq!(machine.cpu.pc(), 0x2345);
    // The program counter has fourteen bits, and the instruction 22.
    let mut machine = Machine::new(&[&op("JMP k", &[('k', 0x3F_C001)])]);
    machine.run(1);
    assert_eq!(machine.cpu.pc(), 1);

    // k is a distance from the next word: up to 2,047 words on and 2,048 back.
    for (k, from, to) in [
        (0x7FF, 0, 0x800),
        (0x800, 0x900, 0x101),
        (0xFFF, 5, 5),
        (0xFFE, 0, 0x3FFF),
        (0, 0x3FFF, 0),
    ] {
        let mut machine = Machine::new(&[]);
        machine.memory.program = vec![op("RJMP k", &[('k', k)])[0]; 1 << 14];
        machine.cpu.set_pc(from);
        machine.run(1);
        assert_eq!(machine.cpu.pc(), to);
    }

    let mut machine = Machine::new(&[&op("IJMP", &[])]);
    machine.pair(30, 0x0ABC).run(1);
    assert_eq!(machine.cpu.pc(), 0x0ABC);
    assert_eq!(machine.memory.asked, []);
}

#[test]
fn calls() {
    let mut machine = Machine::new(&[&[0; 0x204]]);
    let place = |machine: &mut Machine, at: usize, words: &[u16]| {
        machine.memory.program[at..at + words.len()].copy_from_slice(words);
    };
    place(&mut machine, 0x1FE, &op("CALL k", &[('k', 0x0010)]));
    place(&mut machine, 0x0010, &op("RCALL k", &[('k', 0x00F)]));
    place(&mut machine, 0x0020, &op("ICALL", &[]));
    place(&mut machine, 0x0030, &op("RET", &[]));
    place(&mut machine, 0x0021, &op("RET", &[]));
    place(&mut machine, 0x0011, &op("RET", &[]));
    machine.cpu.set_pc(0x1FE);
    machine.pair(30, 0x0030).run(3);
    assert_eq!((machine.cpu.pc(), machine.cpu.sp()), (0x0030, 0x08F9));
    // The lower byte is at the higher address.
    let stack = &machine.memory.data[0x08FA..0x0900];
    assert_eq!(stack, [0x00, 0x21, 0x00, 0x11, 0x02, 0x00]);
    machine.run(1);
    assert_eq!((machine.cpu.pc(), machine.cpu.sp()), (0x0021, 0x08FB));
    machine.run(2);
    assert_eq!((machine.cpu.pc(), machine.cpu.sp()), (0x0200, 0x08FF));
}

#[test]
fn the_stack() {
    let mut machine = Machine::new(&[
        &op("PUSH Rd", &[('d', 1)]),
        &op("PUSH Rd", &[('d', 2)]),
        &op("POP Rd", &[('d', 3)]),
        &op("POP Rd", &[('d', 4)]),
    ]);
    machine.cpu.registers_mut()[1..3].copy_from_slice(&[0x11, 0x22]);
    machine.run(2);
    assert_eq!(machine.cpu.sp(), 0x08FD);
    machine.run(2);
    assert_eq!(machine.cpu.registers()[1..5], [0x11, 0x22, 0x22, 0x11]);
    assert_eq!(machine.cpu.sp(), 0x08FF);
    let asked = [
        (0x08FF, Some(0x11)),
        (0x08FE, Some(0x22)),
        (0x08FE, None),
        (0x08FF, None),
    ];
    assert_eq!(machine.memory.asked, asked);
}

#[test]
fn branches() {
    for (syntax, taken_with) in [("BRBS s,k", true), ("BRBC s,k", false)] {
        for bit in 0..8 {
            for is_set in [false, true] {
                // Up to 63 words on and 64 back.
                for (k, to) in [(63, 0x140), (64, 0xC1)] {
                    let mut machine = Machine::new(&[&[0; 0x100]]);
                    machine
                        .memory
                        .program
                        .extend(op(syntax, &[('s', bit), ('k', k)]));
                    machine.cpu.set_pc(0x100);
                    let one = 1 << bit;
                    machine.cpu.set_sreg(if is_set { one } else { !one });
                    machine.run(1);
                    let expected = if is_set == taken_with {
                        (to, 2)
                    } else {
                        (0x101, 1)
                    };
                    let seen = (machine.cpu.pc(), machine.cpu.cost());
                    assert_eq!(seen, expected, "{syntax} {bit} {is_set}");
                }
            }
        }
    }
}

#[test]
fn skips() {
    let next = [
        op("NOP", &[]),
        op("LDS Rd,k", &[('d', 0), ('k', 0x0123)]),
        vec![0xFF08], // no instruction, and one word
    ];
    for next in next {
        for (instruction, r1, r2, device, skips) in [
            (op("CPSE Rd,Rr", &[('d', 1), ('r', 2)]), 5, 5, 0, true),
            (op("CPSE Rd,Rr", &[('d', 1), ('r', 2)]), 5, 4, 0, false),
            (op("SBRC Rr,b", &[('r', 1), ('b', 3)]), 0xF7, 0, 0, true),
            (op("SBRC Rr,b", &[('r', 1), ('b', 3)]), 8, 0, 0, false),
            (op("SBRS Rr,b", &[('r', 1), ('b', 3)]), 8, 0, 0, true),
            (op("SBRS Rr,b", &[('r', 1), ('b', 3)]), 0xF7, 0, 0, false),
            (op("SBIC A,b", &[('A', 9), ('b', 5)]), 0, 0, 0xDF, true),
            (op("SBIC A,b", &[('A', 9), ('b', 5)]), 0, 0, 0x20, false),
            (op("SBIS A,b", &[('A', 9), ('b', 5)]), 0, 0, 0x20, true),
            (op("SBIS A,b", &[('A', 9), ('b', 5)]), 0, 0, 0xDF, false),
        ] {
            let mut machine = Machine::new(&[&instruction, &next]);
            machine.cpu.registers_mut()[1..3].copy_from_slice(&[r1, r2]);
            machine.memory.data[0x29] = device;
            machine.cpu.set_sreg(0xA5);
            machine.run(1);
            let words = next.len() as u16;
            let expected = if skips {
                (1 + words, 1 + u32::from(words))
            } else {
                (1, 1)
            };
            let seen = (machine.cpu.pc(), machine.cpu.cost());
            assert_eq!(seen, expected, "{instruction:x?} {next:x?} {skips}");
            assert_eq!(machine.cpu.sreg(), 0xA5);
        }
    }
}

#[test]
fn moves() {
    let mut machine = Machine::new(&[
        &op("MOV Rd,Rr", &[('d', 0), ('r', 31)]),
        &op("MOVW Rd,Rr", &[('d', 1), ('r', 15)]),
        &op("LDI Rd,K", &[('d', 15), ('K', 0xC3)]),
        &op("NOP", &[]),
        &op("WDR", &[]),
        &op("BREAK", &[]),
    ]);
    machine.cpu.set_sreg(0x5A);
    machine.pair(30, 0x8765).run(6);
    let mut expected = [0; 32];
    expected[0] = 0x87;
    expected[2..4].copy_from_slice(&[0x65, 0x87]);
    expected[30..].copy_from_slice(&[0x65, 0xC3]);
    assert_eq!(*machine.cpu.registers(), expected);
    assert_eq!((machine.cpu.sreg(), machine.memory.watchdog), (0x5A, 1));
}

/// The manual gives no result to a load that changes its own address, and to a store of the address that it changes. They are counted.
#[test]
fn a_result_that_is_undefined() {
    for (letter, first) in [("X", 26), ("Y", 28), ("Z", 30)] {
        for (syntax, field) in [
            (format!("LD Rd,{letter}+"), 'd'),
            (format!("LD Rd,-{letter}"), 'd'),
            (format!("ST {letter}+,Rr"), 'r'),
            (format!("ST -{letter},Rr"), 'r'),
        ] {
            for register in 0..32 {
                let mut machine = Machine::new(&[&op(&syntax, &[(field, register)])]);
                machine.pair(first, 0x0300).run(1);
                let is_undefined = register as usize / 2 == first / 2;
                let count = machine.cpu.undefined_results();
                assert_eq!(count, u64::from(is_undefined), "{syntax} {register}");
            }
        }
    }
    for register in 0..32 {
        let mut machine = Machine::new(&[&op("LPM Rd,Z+", &[('d', register)])]);
        machine.run(1);
        let count = machine.cpu.undefined_results();
        assert_eq!(count, u64::from(register >= 30), "LPM {register}");
    }
    // A load goes into the register after the address has changed.
    let mut machine = Machine::new(&[&op("LD Rd,X+", &[('d', 26)])]);
    machine.memory.data[0x0300] = 0x44;
    machine.pair(26, 0x0300).run(1);
    machine.cpu.reset(0);
    assert_eq!(machine.cpu.undefined_results(), 1);
}

#[test]
fn an_interrupt() {
    let mut machine = Machine::new(&[&op("NOP", &[]), &op("NOP", &[])]);
    machine.memory.interrupts.push_back(0x001A);
    // Nobody asks for one while I is 0.
    machine.run(1);
    machine.cpu.set_sreg(0xFF);
    assert_eq!(machine.step(), Step::Interrupt(0x001A));
    let cpu = &machine.cpu;
    let seen = (cpu.pc(), cpu.sp(), cpu.sreg(), cpu.cost());
    assert_eq!(seen, (0x001A, 0x08FD, 0x7F, 4));
    assert_eq!(machine.memory.data[0x08FE..0x0900], [0, 1]);
    // None comes in the middle of another one.
    machine.memory.interrupts.push_back(0x0002);
    machine.run(1);

    // RETI sets I, and one instruction comes before the next interrupt.
    machine.memory.program.resize(0x40, 0);
    machine.memory.program[0x001B] = op("RETI", &[])[0];
    machine.run(1);
    let cpu = &machine.cpu;
    assert_eq!((cpu.pc(), cpu.sp(), cpu.sreg()), (1, 0x08FF, 0xFF));
    machine.run(1);
    assert_eq!(machine.step(), Step::Interrupt(2));
    assert_eq!(machine.memory.data[0x08FE..0x0900], [0, 2]);
}

#[test]
fn one_instruction_after_sei() {
    let sei = op("BSET s", &[('s', 7)]);
    let nop = op("NOP", &[]);
    let mut machine = Machine::new(&[&sei, &sei, &nop, &nop]);
    machine.memory.interrupts.push_back(4);
    machine.run(3);
    assert_eq!(machine.step(), Step::Interrupt(4));

    // The manual promises it of SEI alone. After a write to the status register, the interrupt comes at once.
    let out = op("OUT A,Rr", &[('A', 0x3F), ('r', 0)]);
    let mut machine = Machine::new(&[&out, &nop]);
    machine.cpu.registers_mut()[0] = 0x80;
    machine.memory.interrupts.push_back(4);
    machine.run(1);
    assert_eq!(machine.step(), Step::Interrupt(4));

    // After SEI and CLI no interrupt comes, and the pause ends with the next instruction.
    let cli = op("BCLR s", &[('s', 7)]);
    let mut machine = Machine::new(&[&sei, &cli, &out, &nop]);
    machine.cpu.registers_mut()[0] = 0x80;
    machine.memory.interrupts.push_back(4);
    machine.run(3);
    assert_eq!(machine.step(), Step::Interrupt(4));
}

#[test]
fn sleep() {
    let sei = op("BSET s", &[('s', 7)]);
    let sleep = op("SLEEP", &[]);
    let nop = op("NOP", &[]);
    let mut machine = Machine::new(&[&sei, &sleep, &nop]);
    machine.run(2);
    assert!(machine.cpu.is_asleep());
    for _ in 0..3 {
        assert_eq!(machine.step(), Step::Asleep);
        assert_eq!(machine.cpu.cost(), 1);
    }
    machine.memory.interrupts.push_back(6);
    assert_eq!(machine.step(), Step::Interrupt(6));
    assert_eq!((machine.cpu.cost(), machine.cpu.is_asleep()), (8, false));
    assert_eq!(machine.memory.data[0x08FE..0x0900], [0, 2]);

    // With I at 0 nothing wakes it.
    let mut machine = Machine::new(&[&sleep, &nop]);
    machine.memory.interrupts.push_back(6);
    machine.run(1);
    assert_eq!(machine.step(), Step::Asleep);
    assert_eq!(machine.memory.interrupts.len(), 1);

    // A chip may ignore the instruction.
    let mut machine = Machine::new(&[&sleep, &nop]);
    machine.memory.stays_awake = true;
    machine.run(2);
    assert_eq!(machine.cpu.pc(), 2);
}

#[test]
fn a_debugger() {
    let mut machine = Machine::new(&[&op("BREAK", &[]), &op("NOP", &[])]);
    machine.cpu = Processor::new(Options {
        debugger: true,
        ..OPTIONS
    });
    machine.memory.interrupts.push_back(6);
    machine.run(1);
    machine.cpu.set_sreg(0x80);
    assert_eq!(machine.step(), Step::Stopped);
    assert_eq!((machine.cpu.pc(), machine.cpu.cost()), (1, 1));
    machine.cpu.set_sreg(0);
    machine.cpu.go_on();
    machine.run(1);
    assert_eq!(machine.cpu.pc(), 2);
}

#[test]
fn a_word_that_is_no_instruction() {
    let word = (0..=u16::MAX).find(|&w| decode::table()[usize::from(w)] == decode::NONE);
    let word = word.expect("some words are no instruction");
    let mut machine = Machine::new(&[&[0, word]]);
    machine.run(1);
    let before = machine.cpu.clone();
    for _ in 0..2 {
        assert_eq!(machine.step(), Step::Reserved(word));
        assert_eq!((machine.cpu.pc(), machine.cpu.cost()), (1, 1));
    }
    assert_eq!(machine.cpu.registers(), before.registers());
    assert_eq!(machine.cpu.sreg(), before.sreg());
}

/// An instruction at the end of the program memory goes on at its beginning, with its second word too.
#[test]
fn the_program_goes_round() {
    let mut machine = Machine::new(&[]);
    let long = op("LDS Rd,k", &[('d', 3), ('k', 0x0200)]);
    machine.memory.program = vec![0; 1 << 14];
    machine.memory.program[0x3FFF] = long[0];
    machine.memory.program[0] = long[1];
    machine.memory.data[0x0200] = 0x66;
    machine.cpu.set_pc(0x3FFF);
    machine.run(1);
    assert_eq!((machine.cpu.pc(), machine.cpu.registers()[3]), (1, 0x66));
}

//! Tables of cases for the 32-bit instructions: constants that the manual does not allow, results of 0, lists with LR and PC, and shifts by
//! a number that the stack pointer allows. The words are put together from the diagrams of chapter A7.

use super::*;

/// The upper halfword of each instruction with a modified constant (§A5.3.1), and whether its result has no register: then Rd is 15.
const WITH_CONSTANT: [(&str, u16, bool); 18] = [
    ("AND", 0xF001, false),
    ("BIC", 0xF021, false),
    ("ORR", 0xF041, false),
    ("ORN", 0xF061, false),
    ("EOR", 0xF081, false),
    ("ADD", 0xF101, false),
    ("ADC", 0xF141, false),
    ("SBC", 0xF161, false),
    ("SUB", 0xF1A1, false),
    ("RSB", 0xF1C1, false),
    ("MOV", 0xF04F, false),
    ("MVN", 0xF06F, false),
    ("ADD SP", 0xF10D, false),
    ("SUB SP", 0xF1AD, false),
    ("TST", 0xF011, true),
    ("TEQ", 0xF091, true),
    ("CMN", 0xF111, true),
    ("CMP", 0xF1B1, true),
];

fn with_constant(first: u16, has_no_result: bool, imm12: u16) -> [u16; 2] {
    let result = if has_no_result { 0xF00 } else { 0 };
    let second = (imm12 >> 8 & 7) << 12 | result | imm12 & 0xFF;
    [first | (imm12 >> 11) << 10, second]
}

/// §A5.3.2, table A5-11: a byte that stands two or four times in the word is not 0; that is UNPREDICTABLE. Every other constant has a meaning.
#[test]
fn a_repeated_byte_of_a_constant_is_not_zero() {
    for (name, first, has_no_result) in WITH_CONSTANT {
        for high in 0..16 {
            for low in [0, 1, 0x80] {
                let mut m = Machine::new(M4, &with_constant(first, has_no_result, high << 8 | low));
                let refused = (1..4).contains(&high) && low == 0;
                let expected = if refused {
                    Step::Exception(3)
                } else {
                    Step::Instruction
                };
                assert_eq!(m.step(), expected, "{name} {high:x} {low:x}");
                assert_eq!(m.cpu.unpredictable(), u64::from(refused), "{name}");
            }
        }
    }
}

/// A result of 0 sets Z and clears N, whatever the instruction.
#[test]
fn a_result_of_zero_is_seen() {
    const ONES: u16 = 0x3FF; // the constant 0xFFFFFFFF
                             // The instruction's name, R1 (or SP), the constant, and the flags NZCV before and after it.
    let rows: [(&str, u32, u16, u32, u32); 19] = [
        ("AND", 6, 1, 0b1011, 0b0111),
        ("BIC", 1, 1, 0b1011, 0b0111),
        ("ORR", 0, 0, 0b1001, 0b0101),
        ("ORN", 0, ONES, 0b1001, 0b0101),
        ("EOR", 1, 1, 0b1001, 0b0101),
        ("ADD", u32::MAX, 1, 0b1001, 0b0110),
        ("ADC", u32::MAX - 1, 1, 0b1011, 0b0110),
        ("SBC", 2, 1, 0b1001, 0b0110),
        ("SBC", 1, 1, 0b1011, 0b0110),
        ("SUB", 1, 1, 0b1001, 0b0110),
        ("RSB", 1, 1, 0b1001, 0b0110),
        ("MOV", 9, 0, 0b1001, 0b0101),
        ("MVN", 9, ONES, 0b1001, 0b0101),
        ("ADD SP", 0xFFFF_FFFC, 4, 0b1001, 0b0110),
        ("SUB SP", 4, 4, 0b1001, 0b0110),
        ("TST", 6, 1, 0b1011, 0b0111),
        ("TEQ", 1, 1, 0b1001, 0b0101),
        ("CMN", u32::MAX, 1, 0b1001, 0b0110),
        ("CMP", 1, 1, 0b1001, 0b0110),
    ];
    for (name, before, imm12, flags, after) in rows {
        let (_, first, has_no_result) =
            WITH_CONSTANT.into_iter().find(|w| w.0 == name).expect(name);
        // Bit 20 asks for flags; the four without a result have it already.
        let mut m = Machine::new(M4, &with_constant(first | 1 << 4, has_no_result, imm12));
        m.cpu.low[0] = OLD;
        let n = if name.ends_with("SP") { 13 } else { 1 };
        m.cpu.set_r(n, before);
        m.cpu.set_flags(flags << 28);
        m.run(1);
        let result = if has_no_result { OLD } else { 0 };
        assert_eq!(
            (m.cpu.low[0], m.cpu.apsr() >> 28),
            (result, after),
            "{name}"
        );
    }
    // ORNS r0, r1, r2: R1 is 0 and R2 all ones.
    let mut m = Machine::new(M4, &[0xEA71, 0x0002]);
    (m.cpu.low[1], m.cpu.low[2]) = (0, u32::MAX);
    m.run(1);
    assert_eq!((m.cpu.low[0], m.cpu.apsr() >> 28), (0, 0b0100));
}

/// N is bit 31 of the result, and not the one below it: ASRS and LSRS r0, r1 by 0.
#[test]
fn a_shift_by_nothing_shows_the_sign() {
    for code in [0x4108, 0x40C8] {
        for (value, flags) in [(0x4000_0000, 0b0000), (0x8000_0000, 0b1000)] {
            let mut m = Machine::new(M4, &[code]);
            (m.cpu.low[0], m.cpu.low[1]) = (value, 0);
            m.run(1);
            assert_eq!(
                (m.cpu.low[0], m.cpu.apsr() >> 28),
                (value, flags),
                "{code:x}"
            );
        }
    }
}

/// SMLAL r0, r3, r1, r2: a lower word that becomes all ones carries nothing. BFI r0, r1, #0, #32 takes all of R1.
#[test]
fn a_sum_and_a_field_reach_their_last_bit() {
    let mut m = Machine::new(M4, &[0xFBC1, 0x0302]);
    (m.cpu.low[0], m.cpu.low[1], m.cpu.low[2], m.cpu.low[3]) = (!7, 7, 1, 5);
    m.run(1);
    assert_eq!((m.cpu.low[0], m.cpu.low[3]), (u32::MAX, 5));
    let mut m = Machine::new(M4, &[0xF361, 0x001F]);
    (m.cpu.low[0], m.cpu.low[1]) = (0, 0x89AB_CDEF);
    m.run(1);
    assert_eq!(m.cpu.low[0], 0x89AB_CDEF);
}

/// A list has two registers or more, and LR and PC count as such (§A7.7.41, §A7.7.99 and others). The time is a cycle for each and one more,
/// and to load PC fills the pipeline again.
#[test]
fn a_list_counts_lr_and_pc() {
    const LISTS: [(u16, usize); 9] = [
        (1 << 14 | 1 << 12, 2),
        (1 << 14 | 1 << 4, 2),
        (1 << 15 | 1 << 4, 2),
        (1 << 15 | 1 << 12, 2),
        (1 << 15 | 1 << 14 | 1 << 4, 0),
        (1 << 14, 0),
        (1 << 15, 0),
        (1 << 12, 0),
        (1 << 12 | 1 << 4 | 1 << 2, 3),
    ];
    // LDM r1; LDMDB r1; POP.W; STM r1; STMDB r1; PUSH.W
    for first in [0xE891, 0xE911, 0xE8BD, 0xE881, 0xE901, 0xE92D_u16] {
        for (list, count) in LISTS {
            let loads = first & 0x10 != 0;
            let mut m = Machine::new(M4, &[first, list]);
            (m.cpu.low[1], m.cpu.lr) = (RAM + 0x100, 0x77);
            m.cpu.set_r(13, RAM + 0x100);
            for i in 0..80 {
                m.memory.set_word(RAM + 0xC0 + 4 * i, 0x501);
            }
            let has_pc = list >> 15 != 0;
            let step = m.step();
            if count == 0 || has_pc && !loads {
                assert_eq!(
                    (step, m.cpu.unpredictable()),
                    (Step::Exception(3), 1),
                    "{first:x} {list:x}"
                );
                continue;
            }
            assert_eq!(step, Step::Instruction, "{first:x} {list:x}");
            assert_eq!(m.memory.accesses.len(), count);
            let refill = if has_pc { M4.refill } else { 0 };
            assert_eq!(
                m.cpu.cost(),
                1 + count as u32 + refill,
                "{first:x} {list:x}"
            );
            assert_eq!(m.cpu.pc(), if has_pc { 0x500 } else { START + 4 });
            let moved = match first {
                0xE8BD => 4 * count as u32,
                0xE92D => (4 * count as u32).wrapping_neg(),
                _ => 0,
            };
            assert_eq!(m.cpu.r(13), (RAM + 0x100).wrapping_add(moved));
            if loads && list >> 14 & 1 != 0 {
                assert_eq!(m.cpu.r(14), 0x501);
            }
        }
    }
}

/// §A7.7.6 and §A7.7.175: what is added to or taken from SP, if the result goes to SP, is shifted to the left by 3 at most. For another register
/// every shift will do.
#[test]
fn the_stack_pointer_moves_by_a_small_shift_only() {
    for first in [0xEB0D, 0xEBAD_u16] {
        for (rd, second, allowed) in [
            (13, 0x0001, true),
            (13, 0x00C1, true),
            (13, 0x1001, false),
            (13, 0x0011, false),
            (13, 0x0051, false),
            (0, 0x1001, true),
            (0, 0x0051, true),
        ] {
            let mut m = Machine::new(M4, &[first, second | rd << 8]);
            m.cpu.low[1] = 4;
            assert_eq!(
                m.step() == Step::Instruction,
                allowed,
                "{first:x} {rd} {second:x}"
            );
        }
    }
}

/// §B5.2.3: without the DSP instructions there are no bits GE, and to write them is UNPREDICTABLE. MSR APSR_nzcvq, r1; APSR_g; APSR_nzcvqg.
#[test]
fn a_processor_without_dsp_has_no_ge_bits_to_write() {
    for dsp in [false, true] {
        for (mask, touches_ge) in [(0x8800, false), (0x8400, true), (0x8C00, true)] {
            let mut m = Machine::new(Options { dsp, ..M4 }, &[0xF381, mask]);
            m.cpu.low[1] = 0xF80F_0000;
            let refused = touches_ge && !dsp;
            assert_eq!(m.step() == Step::Exception(3), refused, "{mask:x} {dsp}");
            assert_eq!(m.cpu.unpredictable(), u64::from(refused));
        }
    }
}

/// Table A5-30: what each part of the space of coprocessor instructions is, by the six bits behind 111x11. Where the table has nothing, the
/// encoding is undefined, whatever coprocessor its lower halfword names.
#[test]
fn a_gap_among_the_coprocessor_instructions_is_undefined() {
    for (op1, number, kind) in (0..64).flat_map(|op1| [0, 6, 10, 15].map(|n| (op1, n, op1 >> 4))) {
        let is_gap = kind == 0b11 || op1 >> 1 == 0;
        for first in [0xEC00, 0xFC00] {
            let mut m = Machine::new(M4, &[first | op1 << 4 | 1, 0x2000 | number << 8]);
            m.step();
            let status = m.read(0xE000_ED28);
            assert_eq!(
                status,
                if is_gap { 1 << 16 } else { 1 << 19 },
                "{first:x} {op1:b} {number}"
            );
        }
    }
}

/// The instructions for signals at the last number that still fits, and one behind it: Q, GE and the upper word tell both apart.
#[test]
fn signals_reach_their_last_number() {
    // The words; R0 to R3 before; R0, R3, Q and GE after.
    type Case = (&'static str, [u16; 2], [u32; 4], [u32; 2], bool, u8);
    const TOP_WORD: u32 = 0x7FFF_FFFF;
    let cases: [Case; 20] = [
        (
            "QADD",
            [0xFA82, 0xF081],
            [0, TOP_WORD - 1, 1, 0],
            [TOP_WORD, 0],
            false,
            0,
        ),
        (
            "QADD",
            [0xFA82, 0xF081],
            [0, TOP_WORD, 1, 0],
            [TOP_WORD, 0],
            true,
            0,
        ),
        (
            "QDADD",
            [0xFA82, 0xF091],
            [0, 1, 0x3FFF_FFFF, 0],
            [TOP_WORD, 0],
            false,
            0,
        ),
        (
            "QDSUB",
            [0xFA82, 0xF0B1],
            [0, 0xFFFF_FFFE, 0x3FFF_FFFF, 0],
            [1 << 31, 0],
            false,
            0,
        ),
        (
            "QSUB",
            [0xFA82, 0xF0A1],
            [0, 0x8000_0001, 1, 0],
            [1 << 31, 0],
            false,
            0,
        ),
        (
            "QSUB",
            [0xFA82, 0xF0A1],
            [0, 0x8000_0000, 1, 0],
            [1 << 31, 0],
            true,
            0,
        ),
        (
            "UADD16",
            [0xFA91, 0xF042],
            [0, 0xFFFF_0001, 0x0000_FFFF, 0],
            [0xFFFF_0000, 0],
            false,
            0b0011,
        ),
        (
            "UADD16",
            [0xFA91, 0xF042],
            [0, 0xFFFF_0000, 0x0001_FFFF, 0],
            [0x0000_FFFF, 0],
            false,
            0b1100,
        ),
        (
            "SMMUL",
            [0xFB51, 0xF002],
            [0, 1, u32::MAX, 0],
            [u32::MAX, 0],
            false,
            0,
        ),
        (
            "SMMULR",
            [0xFB51, 0xF012],
            [0, 1, u32::MAX, 0],
            [0, 0],
            false,
            0,
        ),
        (
            "SMMLA",
            [0xFB51, 0x3002],
            [0, 1, u32::MAX, 5],
            [4, 5],
            false,
            0,
        ),
        (
            "SMUAD",
            [0xFB21, 0xF002],
            [0, 0x8000_8000, 0x8000_8000, 0],
            [1 << 31, 0],
            true,
            0,
        ),
        (
            "SMUAD",
            [0xFB21, 0xF002],
            [0, 0x8000_7FFF, 0x8000_7FFF, 0],
            [0x7FFF_0001, 0],
            false,
            0,
        ),
        (
            "UMAAL",
            [0xFBE1, 0x0362],
            [0xFFFF_FFFE, 1, 1, 0],
            [u32::MAX, 0],
            false,
            0,
        ),
        (
            "UMAAL",
            [0xFBE1, 0x0362],
            [0, 1, 1, 0xFFFF_FFFE],
            [u32::MAX, 0],
            false,
            0,
        ),
        (
            "SMLALD",
            [0xFBC1, 0x03C2],
            [0, 0x8000, 0x8000, 0],
            [0x4000_0000, 0],
            false,
            0,
        ),
        (
            "SMLALD",
            [0xFBC1, 0x03C2],
            [0, 0x8000_0000, 0x8000_0000, 0],
            [0x4000_0000, 0],
            false,
            0,
        ),
        (
            "SMLALD",
            [0xFBC1, 0x03C2],
            [0xFFFF_FFFE, 1, 1, 0],
            [u32::MAX, 0],
            false,
            0,
        ),
        (
            "SMLSLD",
            [0xFBD1, 0x03C2],
            [0xFFFF_FFFE, 1, 1, 0],
            [u32::MAX, 0],
            false,
            0,
        ),
        (
            "SMLALBB",
            [0xFBC1, 0x0382],
            [0, 0x8000, 0x8000, 0],
            [0x4000_0000, 0],
            false,
            0,
        ),
    ];
    for (name, code, before, after, q, ge) in cases {
        let mut m = Machine::new(M4, &code);
        m.cpu.low[..4].copy_from_slice(&before);
        m.run(1);
        let seen = ([m.cpu.low[0], m.cpu.low[3]], m.cpu.q, m.cpu.ge);
        assert_eq!(seen, (after, q, ge), "{name} {before:x?}");
        assert_eq!(m.cpu.apsr() >> 28, 0, "{name}");
    }
}

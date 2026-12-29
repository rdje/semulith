//! Every instruction once with values worked out by hand from the manual's operation, and the rules of memory.

use crate::testing::{Machine, HANDLERS, M0P, RAM, START, TOP};
use crate::{Options, Processor, Sleep, Step};

mod second_reading;

const N: u32 = 8;
const Z: u32 = 4;
const C: u32 = 2;
const V: u32 = 1;

/// One instruction with registers and flags before it.
fn one(code: &[u16], regs: &[(u32, u32)], flags: u32) -> Machine {
    let mut m = Machine::new(M0P, code);
    for &(n, value) in regs {
        m.cpu.set_r(n, value);
    }
    m.cpu.set_apsr(flags << 28);
    m
}

#[test]
fn arithmetic_gives_its_result_and_its_flags() {
    const TOP_BIT: u32 = 0x8000_0000;
    const MAX: u32 = u32::MAX;
    // (instruction, registers before, flags before, register, its value after, flags after)
    type Row = (&'static [u16], &'static [(u32, u32)], u32, u32, u32, u32);
    let rows: [Row; 79] = [
        // ADCS r0, r1: with and without the carry
        (&[0x4148], &[(0, 1), (1, 2)], C, 0, 4, 0),
        (&[0x4148], &[(0, MAX), (1, 0)], C, 0, 0, Z | C),
        (&[0x4148], &[(0, 0x7FFF_FFFF), (1, 0)], C, 0, TOP_BIT, N | V),
        // ADDS r2, r1, #7; ADDS r2, #255; ADDS r2, r1, r0; ADD r8, r1; ADD r2, sp, #1020; ADD sp, #508
        (&[0x1DCA], &[(1, 0xFFFF_FFF9)], 0, 2, 0, Z | C),
        (&[0x32FF], &[(2, 1)], N | V, 2, 256, 0),
        (&[0x180A], &[(0, TOP_BIT), (1, TOP_BIT)], 0, 2, 0, Z | C | V),
        (&[0x4488], &[(1, 5), (8, MAX)], N | V, 8, 4, N | V),
        (&[0xAAFF], &[], N, 2, TOP + 1020, N),
        (&[0xB07F], &[], C, 13, TOP + 508, C),
        (&[0x446A], &[(2, 8)], 0, 2, TOP + 8, 0),
        (&[0x4495], &[(2, 16)], 0, 13, TOP + 16, 0),
        // ADR r3, #8: from the address of the instruction plus 4, without its lowest two bits
        (&[0xA302], &[], Z, 3, START + 12, Z),
        (&[0xBF00, 0xA302], &[], Z, 3, START + 12, Z),
        // ANDS, BICS, EORS, ORRS, MVNS r0, r1; TST: the flags alone. Carry and overflow stay.
        (
            &[0x4008],
            &[(0, 0xF0F0), (1, 0xFF00)],
            C | V,
            0,
            0xF000,
            C | V,
        ),
        (
            &[0x4388],
            &[(0, 0xF0F0), (1, 0xFFFF)],
            C | V,
            0,
            0,
            Z | C | V,
        ),
        (&[0x4048], &[(0, TOP_BIT), (1, 1)], 0, 0, 0x8000_0001, N),
        (&[0x4308], &[(0, 0xF0), (1, 0x0F)], N | Z, 0, 0xFF, 0),
        (&[0x43C8], &[(1, 0)], 0, 0, MAX, N),
        (&[0x4208], &[(0, 1), (1, 2)], C, 0, 1, Z | C),
        // ASRS r0, r1, #1; #32 (written as 0); ASRS r0, r1
        (&[0x1048], &[(1, 0x8000_0001)], 0, 0, 0xC000_0000, N | C),
        (&[0x1008], &[(1, TOP_BIT)], 0, 0, MAX, N | C),
        (
            &[0x4108],
            &[(0, TOP_BIT), (1, 0x104)],
            V,
            0,
            0xF800_0000,
            N | V,
        ),
        (&[0x4108], &[(0, TOP_BIT), (1, 200)], 0, 0, MAX, N | C),
        // LSLS r0, r1, #4; LSLS r0, r1 by 32 and by 33; by 0 the carry stays
        (&[0x0108], &[(1, 0x1000_0001)], 0, 0, 0x10, C),
        (&[0x4088], &[(0, 1), (1, 32)], 0, 0, 0, Z | C),
        (&[0x4088], &[(0, 1), (1, 33)], C, 0, 0, Z),
        (&[0x4088], &[(0, 1), (1, 0x100)], C, 0, 1, C),
        // LSRS r0, r1, #32 (written as 0); #1; LSRS r0, r1
        (&[0x0808], &[(1, TOP_BIT)], 0, 0, 0, Z | C),
        (&[0x0848], &[(1, 3)], 0, 0, 1, C),
        (&[0x40C8], &[(0, 0xFF), (1, 4)], 0, 0, 0xF, C),
        // RORS r0, r1: by 4, by 32 (the value stays, the carry is its top bit), by 0
        (&[0x41C8], &[(0, 0x18), (1, 4)], 0, 0, 0x8000_0001, N | C),
        (&[0x41C8], &[(0, TOP_BIT), (1, 32)], 0, 0, TOP_BIT, N | C),
        (&[0x41C8], &[(0, 1), (1, 0)], C, 0, 1, C),
        // CMN r0, r1; CMP r0, r1; CMP r8, r1; CMP r0, #5
        (&[0x42C8], &[(0, 1), (1, MAX)], 0, 0, 1, Z | C),
        (&[0x4288], &[(0, 1), (1, 2)], 0, 0, 1, N),
        (&[0x4288], &[(0, TOP_BIT), (1, 1)], 0, 0, TOP_BIT, C | V),
        (&[0x4588], &[(8, 7), (1, 7)], 0, 8, 7, Z | C),
        (&[0x2805], &[(0, 6)], 0, 0, 6, C),
        // MOVS r3, #200; MOV r8, r1; MOVS r0, r1
        (&[0x23C8], &[], N | C | V, 3, 200, C | V),
        (&[0x4688], &[(1, 0)], N | C, 8, 0, N | C),
        (&[0x0008], &[(1, 0)], N | C | V, 0, 0, Z | C | V),
        (&[0x468D], &[(1, RAM + 7)], 0, 13, RAM + 4, 0),
        // MOV r0, pc: the address of the instruction plus 4
        (&[0x4678], &[], 0, 0, START + 4, 0),
        // MULS r0, r1: carry and overflow stay
        (
            &[0x4348],
            &[(0, 0x10001), (1, 0xFFFF)],
            C | V,
            0,
            MAX,
            N | C | V,
        ),
        (&[0x4348], &[(0, 0x10000), (1, 0x10000)], N, 0, 0, Z),
        // REV, REV16, REVSH r0, r1
        (&[0xBA08], &[(1, 0x1122_3344)], N, 0, 0x4433_2211, N),
        (&[0xBA48], &[(1, 0x1122_3344)], N, 0, 0x2211_4433, N),
        (&[0xBAC8], &[(1, 0x1122_3380)], Z, 0, 0xFFFF_8033, Z),
        (&[0xBAC8], &[(1, 0x1122_8033)], Z, 0, 0x3380, Z),
        // RSBS r0, r1, #0
        (&[0x4248], &[(1, 1)], 0, 0, MAX, N),
        (&[0x4248], &[(1, 0)], 0, 0, 0, Z | C),
        (&[0x4248], &[(1, TOP_BIT)], 0, 0, TOP_BIT, N | V),
        // SBCS r0, r1: a clear carry takes one more
        (&[0x4188], &[(0, 5), (1, 3)], 0, 0, 1, C),
        (&[0x4188], &[(0, 5), (1, 3)], C, 0, 2, C),
        (&[0x4188], &[(0, 3), (1, 3)], 0, 0, MAX, N),
        (&[0x4188], &[(0, TOP_BIT), (1, 0)], 0, 0, 0x7FFF_FFFF, C | V),
        // SUBS r2, r1, #7; SUBS r2, #255; SUBS r2, r1, r0; SUB sp, #508
        (&[0x1FCA], &[(1, 7)], 0, 2, 0, Z | C),
        (&[0x3AFF], &[(2, 0)], 0, 2, 0xFFFF_FF01, N),
        (&[0x1A0A], &[(1, 0), (0, TOP_BIT)], 0, 2, TOP_BIT, N | V),
        (&[0xB0FF], &[], Z, 13, TOP - 508, Z),
        // SXTB, SXTH, UXTB, UXTH r0, r1
        (&[0xB248], &[(1, 0x1234_5680)], C, 0, 0xFFFF_FF80, C),
        (&[0xB208], &[(1, 0x1234_8000)], C, 0, 0xFFFF_8000, C),
        (&[0xB2C8], &[(1, 0x1234_5680)], C, 0, 0x80, C),
        (&[0xB288], &[(1, 0x1234_8000)], C, 0, 0x8000, C),
        // MRS r2, APSR; MSR APSR_nzcvq, r1
        (&[0xF3EF, 0x8200], &[], N | C, 2, 0xA000_0000, N | C),
        (
            &[0xF381, 0x8800],
            &[(1, 0xFFFF_FFFF)],
            0,
            1,
            MAX,
            N | Z | C | V,
        ),
        // MRS r2, MSP; PSP; IPSR; XPSR; PRIMASK; CONTROL
        (&[0xF3EF, 0x8208], &[], 0, 2, TOP, 0),
        (&[0xF3EF, 0x8209], &[(2, 9)], 0, 2, 0, 0),
        (&[0xF3EF, 0x8205], &[(2, 9)], 0, 2, 0, 0),
        (&[0xF3EF, 0x8203], &[], N, 2, 0x8000_0000, N),
        (&[0xF3EF, 0x8210], &[(2, 9)], 0, 2, 0, 0),
        (&[0xF3EF, 0x8214], &[(2, 9)], 0, 2, 0, 0),
        // MSR MSP, r1: the lowest two bits are none
        (
            &[0xF381, 0x8808],
            &[(1, RAM + 0x103)],
            0,
            13,
            RAM + 0x100,
            0,
        ),
        // The hints and the barriers do nothing here: NOP, YIELD, an unallocated hint, DMB, DSB, ISB
        (&[0xBF00], &[(0, 1)], N | V, 0, 1, N | V),
        (&[0xBF10], &[(0, 1)], N | V, 0, 1, N | V),
        (&[0xBFF0], &[(0, 1)], N | V, 0, 1, N | V),
        (&[0xF3BF, 0x8F5F], &[(0, 1)], N | V, 0, 1, N | V),
        (&[0xF3BF, 0x8F4F], &[(0, 1)], N | V, 0, 1, N | V),
        (&[0xF3BF, 0x8F6F], &[(0, 1)], N | V, 0, 1, N | V),
    ];
    for (i, (code, regs, before, n, value, after)) in rows.into_iter().enumerate() {
        let mut m = one(code, regs, before);
        let mut expected = m.state();
        let steps = if code[0] == 0xBF00 && code.len() == 2 {
            2
        } else {
            1
        };
        m.run(steps);
        expected[n as usize] = value;
        expected[15] = START + 2 * code.len() as u32;
        expected[16] = after << 28 | 1 << 24;
        assert_eq!(m.state(), expected, "row {i}: {code:#x?}");
    }
}

#[test]
fn a_branch_is_taken_when_its_condition_holds() {
    // Table A6-1, for conditions 0 to 13 in words that do not follow the code: bit f is the answer for the flags f = NZCV.
    let holds = |cond: u32, f: u32| {
        let (n, z, c, v) = (f & N != 0, f & Z != 0, f & C != 0, f & V != 0);
        [
            z,
            !z,
            c,
            !c,
            n,
            !n,
            v,
            !v,
            c && !z,
            !c || z,
            n == v,
            n != v,
            !z && n == v,
            z || n != v,
        ][cond as usize]
    };
    for cond in 0..14 {
        for flags in 0..16 {
            for (offset, to) in [(0x7F, START + 4 + 254), (0x80, START + 4 - 256)] {
                let mut m = one(&[0xD000 | (cond as u16) << 8 | offset], &[], flags);
                m.run(1);
                let expected = if holds(cond, flags) { to } else { START + 2 };
                assert_eq!(m.cpu.pc(), expected, "condition {cond}, flags {flags:04b}");
            }
        }
    }
}

#[test]
fn a_jump_goes_where_it_says_and_a_call_knows_the_way_back() {
    for (code, regs, to, lr) in [
        (&[0xE3FF][..], &[][..], START + 4 + 2046, 0xFFFF_FFFF), // B, forwards as far as it goes
        (&[0xE400], &[], (START + 4).wrapping_sub(2048), 0xFFFF_FFFF),
        (&[0x4708], &[(1, RAM + 1)], RAM, 0xFFFF_FFFF), // BX r1
        (&[0x4788], &[(1, RAM + 1)], RAM, START + 3),   // BLX r1
        (&[0xF000, 0xF802], &[], START + 4 + 4, START + 5), // BL
        (&[0xF7FF, 0xFFFC], &[], START + 4 - 8, START + 5),
        (&[0xF3FF, 0xD7FF], &[], START + 4 + 0xFF_FFFE, START + 5),
        (
            &[0xF400, 0xD000],
            &[],
            (START + 4).wrapping_sub(0x100_0000),
            START + 5,
        ),
        (&[0x468F], &[(1, RAM + 1)], RAM, 0xFFFF_FFFF), // MOV pc, r1
        (&[0x448F], &[(1, 0x20)], START + 4 + 0x20, 0xFFFF_FFFF), // ADD pc, r1
    ] {
        let mut m = one(code, regs, 0);
        m.run(1);
        assert_eq!((m.cpu.pc(), m.cpu.r(14)), (to, lr), "{code:#x?}");
        assert!(m.cpu.xpsr() >> 24 & 1 != 0, "{code:#x?}");
    }
    // Bit 0 clear asks for another instruction set, which is not there: a HardFault at the target, not at the jump.
    let mut m = one(&[0x4708], &[(1, RAM)], 0);
    m.run(1);
    assert_eq!(m.step(), Step::Exception(3));
    assert_eq!(m.memory.word(TOP - 0x20 + 0x18), RAM);
}

#[test]
fn a_load_takes_its_bytes_and_extends_them() {
    let data = RAM + 0x100;
    for (code, regs, value) in [
        (0x6848, [(1, data), (2, 0)], 0x8899_AABB), // LDR r0, [r1, #4]
        (0x7948, [(1, data), (2, 0)], 0xAA),        // LDRB r0, [r1, #5]
        (0x88C8, [(1, data), (2, 0)], 0x8899),      // LDRH r0, [r1, #6]
        (0x5888, [(1, data), (2, 4)], 0x8899_AABB), // LDR r0, [r1, r2]
        (0x5C88, [(1, data), (2, 4)], 0xBB),        // LDRB
        (0x5A88, [(1, data), (2, 4)], 0xAABB),      // LDRH
        (0x5688, [(1, data), (2, 7)], 0xFFFF_FF88), // LDRSB
        (0x5688, [(1, data), (2, 0)], 0x77),
        (0x5E88, [(1, data), (2, 6)], 0xFFFF_8899), // LDRSH
        (0x5E88, [(1, data), (2, 0)], 0x6677),
        (0x9841, [(13, data - 0x100), (2, 0)], 0x8899_AABB), // LDR r0, [sp, #260]
    ] {
        let mut m = one(&[code], &regs, N | V);
        m.memory.set_word(data, 0x4455_6677);
        m.memory.set_word(data + 4, 0x8899_AABB);
        let mut expected = m.state();
        m.run(1);
        (expected[0], expected[15]) = (value, START + 2);
        assert_eq!(m.state(), expected, "{code:#x}");
        assert_eq!(m.memory.accesses.len(), 1);
    }
    // LDR r0, [pc, #4] at both alignments: from the same word
    for code in [
        &[0x4801, 0xBF00, 0xBF00, 0xBF00, 0x5678, 0x1234][..],
        &[0xBF00, 0x4801, 0xBF00, 0xBF00, 0x5678, 0x1234],
    ] {
        let mut m = one(code, &[], 0);
        m.run(2);
        assert_eq!(m.cpu.r(0), 0x1234_5678);
    }
}

#[test]
fn a_store_writes_its_bytes_and_no_others() {
    let data = RAM + 0x100;
    for (code, offset, value) in [
        (0x6048, 0, [0x1111_1111, 0x89AB_CDEF]), // STR r0, [r1, #4]
        (0x7148, 0, [0x1111_1111, 0x1111_EF11]), // STRB r0, [r1, #5]
        (0x80C8, 0, [0x1111_1111, 0xCDEF_1111]), // STRH r0, [r1, #6]
        (0x5088, 4, [0x1111_1111, 0x89AB_CDEF]), // STR r0, [r1, r2]
        (0x5488, 3, [0xEF11_1111, 0x1111_1111]), // STRB
        (0x5288, 2, [0xCDEF_1111, 0x1111_1111]), // STRH
        (0x9041, 0, [0x1111_1111, 0x89AB_CDEF]), // STR r0, [sp, #260]
    ] {
        let mut m = one(
            &[code],
            &[(0, 0x89AB_CDEF), (1, data), (2, offset), (13, data - 0x100)],
            Z,
        );
        m.memory.set_word(data, 0x1111_1111);
        m.memory.set_word(data + 4, 0x1111_1111);
        let mut expected = m.state();
        m.run(1);
        expected[15] = START + 2;
        assert_eq!(m.state(), expected, "{code:#x}");
        assert_eq!(
            [m.memory.word(data), m.memory.word(data + 4)],
            value,
            "{code:#x}"
        );
    }
}

#[test]
fn several_registers_go_with_one_instruction() {
    let data = RAM + 0x100;
    let regs: Vec<(u32, u32)> = (0..8)
        .map(|n| (n, 0x10 * n + 1))
        .chain([(4, data), (14, 0x77)])
        .collect();
    // STM r4!, {r0, r2, r7}
    let mut m = one(&[0xC485], &regs, 0);
    m.run(1);
    assert_eq!(
        [0, 4, 8, 12].map(|o| m.memory.word(data + o)),
        [1, 0x21, 0x71, 0]
    );
    assert_eq!(m.cpu.r(4), data + 12);
    // LDM r4!, {r0, r2, r7}: the base moves on; LDM r4, {r0, r4}: it is loaded
    for (code, base) in [(0xCC85, data + 12), (0xCC11, 0xB)] {
        let mut m = one(&[code], &regs, 0);
        for (o, v) in [(0, 0xA), (4, 0xB), (8, 0xC)] {
            m.memory.set_word(data + o, v);
        }
        m.run(1);
        assert_eq!((m.cpu.r(0), m.cpu.r(4)), (0xA, base));
        assert_eq!(
            (m.cpu.r(2), m.cpu.r(7)),
            if base == 0xB {
                (0x21, 0x71)
            } else {
                (0xB, 0xC)
            }
        );
    }
    // PUSH {r1, r3, lr}, then POP {r5, r6, pc}
    let mut m = one(&[0xB50A, 0xBD60], &regs, 0);
    m.cpu.set_r(14, START + 0x41);
    m.run(1);
    assert_eq!(m.cpu.r(13), TOP - 12);
    assert_eq!(
        [12, 8, 4].map(|o| m.memory.word(TOP - o)),
        [0x11, 0x31, START + 0x41]
    );
    m.run(1);
    assert_eq!(
        (m.cpu.r(5), m.cpu.r(6), m.cpu.r(13), m.cpu.pc()),
        (0x11, 0x31, TOP, START + 0x40)
    );
}

#[test]
fn an_access_that_is_not_aligned_or_has_no_memory_is_a_hard_fault_that_changed_nothing() {
    let data = RAM + 0x100;
    let nowhere = 0x3000_0000;
    for (code, r1) in [
        (0x6808, data + 2), // LDR
        (0x6008, data + 1), // STR
        (0x8808, data + 1), // LDRH
        (0x8008, data + 3), // STRH
        (0xC903, data + 2), // LDM
        (0xC101, data + 1), // STM
        (0x6808, nowhere),
        (0x7008, nowhere),
        (0xC90C, RAM + 0xFFFC), // the second word of LDM is behind the memory
    ] {
        let mut m = one(&[code], &[(0, 5), (1, r1), (2, 6)], C);
        assert_eq!(m.step(), Step::Exception(3), "{code:#x}");
        let frame: Vec<u32> = (0..8).map(|i| m.memory.word(TOP - 0x20 + 4 * i)).collect();
        assert_eq!(
            frame,
            [5, r1, 6, 0, 0, 0xFFFF_FFFF, START, C << 28 | 1 << 24],
            "{code:#x}"
        );
        assert_eq!(
            [m.memory.word(data), m.memory.word(data + 4)],
            [0, 0],
            "{code:#x}"
        );
        assert_eq!((m.cpu.pc(), m.cpu.r(14)), (HANDLERS + 0x60, 0xFFFF_FFF9));
    }
}

#[test]
fn what_has_no_meaning_is_a_hard_fault() {
    for code in [
        &[0xDE00][..],     // UDF
        &[0xF7F0, 0xA000], // UDF.W
        &[0xB100],         // CBZ, which Armv6-M has not
        &[0xBF08],         // IT, neither
        &[0xB650],         // SETEND
        &[0xF000, 0xB800], // B.W
        &[0xE92D, 0x4010], // PUSH.W
        &[0xBE07],         // BKPT without a debugger
        // open by the manual: BX pc; BLX pc; CMP r0, r1 written for high registers; ADD pc, pc; PUSH {}; POP {}; STM r0!, {}
        &[0x4778],
        &[0x47F8],
        &[0x4508],
        &[0x44FF],
        &[0xB400],
        &[0xBC00],
        &[0xC000],
        // MRS sp, MSP; MRS r0, 4 (no such register)
        &[0xF3EF, 0x8D08],
        &[0xF3EF, 0x8004],
        // BX r0 with a bit that should be 0
        &[0x4701],
    ] {
        let mut m = one(code, &[(0, START | 1)], 0);
        assert_eq!(m.step(), Step::Exception(3), "{code:#x?}");
        assert_eq!(m.memory.word(TOP - 0x20 + 0x18), START, "{code:#x?}");
    }
    // With a debugger, BKPT stops the processor behind it.
    let mut m = Machine::new(
        crate::Options {
            debugger: true,
            ..M0P
        },
        &[0xBE07, 0x2001],
    );
    assert_eq!(m.step(), Step::Halted(7));
    m.run(1);
    assert_eq!((m.cpu.pc(), m.cpu.r(0)), (START + 4, 1));
}

#[test]
fn only_the_processors_own_choice_makes_a_multiplication_long() {
    for multiplier in [1, 32] {
        let mut m = Machine::new(crate::Options { multiplier, ..M0P }, &[0x4348, 0xBF00]);
        m.run(1);
        assert_eq!(m.cpu.cost(), multiplier);
        m.run(1);
        assert_eq!(
            (m.cpu.cost(), m.cpu.cycles()),
            (1, u64::from(multiplier) + 1)
        );
    }
}

#[test]
fn the_cycles_are_those_of_the_manual() {
    // Cortex-M0+ manual, table 3-1, with memory that does not wait.
    let data = RAM + 0x100;
    for (code, flags, cycles) in [
        (&[0x1840][..], 0, 1),     // ADDS
        (&[0x468F], 0, 2),         // MOV pc, r1
        (&[0x448F], 0, 2),         // ADD pc, r1
        (&[0x6808], 0, 2),         // LDR
        (&[0x6008], 0, 2),         // STR
        (&[0xC90D], 0, 4),         // LDM, three registers: 1 + N
        (&[0xC10D], 0, 4),         // STM
        (&[0xB50F], 0, 6),         // PUSH, four and LR: 1 + N
        (&[0xBC0F], 0, 5),         // POP, four
        (&[0xD000], 0, 1),         // BEQ not taken
        (&[0xD000], Z, 2),         // taken
        (&[0xE000], 0, 2),         // B
        (&[0x4708], 0, 2),         // BX
        (&[0x4788], 0, 2),         // BLX
        (&[0xF000, 0xF800], 0, 3), // BL
        (&[0xF3EF, 0x8008], 0, 3), // MRS
        (&[0xF381, 0x8800], 0, 3), // MSR
        (&[0xF3BF, 0x8F4F], 0, 3), // DSB
        (&[0xB672], 0, 1),         // CPSID i
    ] {
        let mut m = one(code, &[(1, data | u32::from(code[0] >> 8 == 0x47))], flags);
        m.run(1);
        assert_eq!(m.cpu.cost(), cycles, "{code:#x?}");
    }
    // POP {r0, r1, pc}: 3 + N, and the PC is one of the N.
    let mut m = one(&[0xBD03], &[(13, data)], 0);
    m.memory.set_word(data + 8, START | 1);
    m.run(1);
    assert_eq!(m.cpu.cost(), 6);
}

#[test]
fn a_processor_that_sleeps_stands_still() {
    let mut m = Machine::new(M0P, &[0xBF30, 0x2001]); // WFI
    m.run(1);
    assert_eq!((m.cpu.sleep(), m.cpu.cost()), (Sleep::Interrupt, 2));
    assert_eq!(
        (m.step(), m.cpu.cost(), m.step(), m.cpu.cycles()),
        (Step::Asleep, 1, Step::Asleep, 4)
    );
    assert_eq!((m.cpu.pc(), m.cpu.r(0)), (START + 2, 0));
}

#[test]
fn a_processor_has_what_the_architecture_allows() {
    let possible = |interrupts, regions| {
        let options = Options {
            interrupts,
            regions,
            ..M0P
        };
        std::panic::catch_unwind(|| Processor::new(options)).is_ok()
    };
    assert_eq!([possible(32, 16), possible(0, 0)], [true, true]);
    assert_eq!([possible(33, 16), possible(32, 17)], [false, false]);
}

//! Instructions with results that were worked out by hand. LLVM's assembler wrote the words.

use super::*;
use crate::testing::{handler, Machine, M4, RAM, START, TOP};
use semulith_core::env::Failure;

mod second_reading;
mod tables;

const CFSR: u32 = 0xE000_ED28;
const CCR: u32 = 0xE000_ED14;
const SHCSR: u32 = 0xE000_ED24;
const MPU: u32 = 0xE000_ED94;

/// What R0 holds before each instruction.
const OLD: u32 = 0xDEAD_BEEF;

/// The instruction; R1, R2, R3 and the flags NZCVQ before it; R0, R3, the flags and the cycles after it.
type Row<'a> = (&'a [u16], [u32; 3], u32, [u32; 2], u32, u32);

#[test]
fn arithmetic_by_hand() {
    let rows: [Row; 50] = [
        // MOVW r0, #0x5678; MOVT r0, #0x1234; MVN r0, #0xFF00FF00
        (&[0xF245, 0x6078], [0, 0, 0], 0, [0x5678, 0], 0, 1),
        (&[0xF2C1, 0x2034], [0, 0, 0], 0, [0x1234_BEEF, 0], 0, 1),
        (
            &[0xF06F, 0x20FF],
            [0, 0, 0],
            0x1F,
            [0x00FF_00FF, 0],
            0x1F,
            1,
        ),
        // ADDS.W r0, r1, r2, LSL #3; ADC.W r0, r1, r2; SBCS.W r0, r1, r2; RSBS r0, r1, #0
        (
            &[0xEB11, 0x00C2],
            [0x8000_0001, 0x1000_0000, 0],
            0,
            [1, 0],
            0b00110,
            1,
        ),
        (&[0xEB41, 0x0002], [1, 2, 0], 0b00100, [4, 0], 0b00100, 1),
        (&[0xEB71, 0x0002], [5, 5, 0], 0, [u32::MAX, 0], 0b10000, 1),
        (&[0xEB71, 0x0002], [5, 5, 0], 0b00101, [0, 0], 0b01101, 1),
        (
            &[0x4248],
            [0x8000_0000, 0, 0],
            0,
            [0x8000_0000, 0],
            0b10010,
            1,
        ),
        // ADD.W r0, r1, #0xAB000; ADDW r0, r1, #0xFFF; SUBW r0, pc, #4; ADR.W r0, #0x100
        (&[0xF501, 0x202B], [1, 0, 0], 0, [0xA_B001, 0], 0, 1),
        (&[0xF601, 0x70FF], [1, 0, 0], 0, [0x1000, 0], 0, 1),
        (&[0xF2AF, 0x0004], [0, 0, 0], 0, [START, 0], 0, 1),
        (&[0xF20F, 0x1000], [0, 0, 0], 0, [START + 0x104, 0], 0, 1),
        // BIC.W r0, r1, r2, ROR #4; ORN r0, r1, r2, ASR #31; EORS.W r0, r1, #0x80000000
        (
            &[0xEA21, 0x1032],
            [u32::MAX, 0xFF, 0],
            0,
            [0x0FFF_FFF0, 0],
            0,
            1,
        ),
        (
            &[0xEA61, 0x70E2],
            [0x10, 0x8000_0000, 0],
            0,
            [0x10, 0],
            0,
            1,
        ),
        (
            &[0xEA61, 0x70E2],
            [0x10, 0x7FFF_FFFF, 0],
            0,
            [u32::MAX, 0],
            0,
            1,
        ),
        (
            &[0xF091, 0x4000],
            [0x8000_0000, 0, 0],
            0b00011,
            [0, 0],
            0b01111,
            1,
        ),
        // TST.W r1, #0xFF; TEQ.W r1, r2, RRX; CMP.W r1, r2, LSR #1; CMN.W r1, #1
        (
            &[0xF011, 0x0FFF],
            [0x100, 0, 0],
            0b00100,
            [OLD, 0],
            0b01100,
            1,
        ),
        (
            &[0xEA91, 0x0F32],
            [0x8000_0000, 1, 0],
            0b00100,
            [OLD, 0],
            0b01100,
            1,
        ),
        (&[0xEBB1, 0x0F52], [3, 8, 0], 0b01110, [OLD, 0], 0b10000, 1),
        (
            &[0xF111, 0x0F01],
            [0x7FFF_FFFF, 0, 0],
            0,
            [OLD, 0],
            0b10010,
            1,
        ),
        // LSLS.W r0, r1, r2, of which the lowest byte counts; RORS.W r0, r1, r2; RRXS r0, r1
        (
            &[0xFA11, 0xF002],
            [3, 0x11F, 0],
            0,
            [0x8000_0000, 0],
            0b10100,
            1,
        ),
        (&[0xFA71, 0xF002], [1, 32, 0], 0b00100, [1, 0], 0, 1),
        (
            &[0xFA71, 0xF002],
            [1, 0x100, 0],
            0b00100,
            [1, 0],
            0b00100,
            1,
        ),
        (&[0xEA5F, 0x0031], [1, 0, 0], 0, [0, 0], 0b01100, 1),
        // MLA r0, r1, r2, r3; MLS r0, r1, r2, r3
        (&[0xFB01, 0x3002], [3, 5, 7], 0, [22, 7], 0, 1),
        (&[0xFB01, 0x3012], [3, 5, 7], 0, [0xFFFF_FFF8, 7], 0, 1),
        // UMULL, SMULL, UMLAL and SMLAL r0, r3, r1, r2: R3 is the upper word.
        (
            &[0xFBA1, 0x0302],
            [u32::MAX, u32::MAX, 5],
            0,
            [1, 0xFFFF_FFFE],
            0,
            1,
        ),
        (&[0xFB81, 0x0302], [u32::MAX, u32::MAX, 5], 0, [1, 0], 0, 1),
        (&[0xFBE1, 0x0302], [0x2152_4111, 1, 5], 0, [0, 6], 0, 1),
        (
            &[0xFBC1, 0x0302],
            [u32::MAX, 1, 5],
            0,
            [0xDEAD_BEEE, 5],
            0,
            1,
        ),
        // UDIV r0, r1, r2; SDIV r0, r1, r2
        (&[0xFBB1, 0xF0F2], [100, 7, 0], 0, [14, 0], 0, 4),
        (&[0xFBB1, 0xF0F2], [100, 0, 0], 0, [0, 0], 0, 2),
        (
            &[0xFB91, 0xF0F2],
            [0xFFFF_FF9C, 7, 0],
            0,
            [0xFFFF_FFF2, 0],
            0,
            4,
        ),
        (
            &[0xFB91, 0xF0F2],
            [0x8000_0000, u32::MAX, 0],
            0,
            [0x8000_0000, 0],
            0,
            12,
        ),
        (&[0xFB91, 0xF0F2], [0x8000_0000, 0, 0], 0, [0, 0], 0, 2),
        // UBFX and SBFX r0, r1, #4, #12; BFI r0, r1, #8, #16; BFC r0, #8, #16
        (&[0xF3C1, 0x100B], [0xABCD_EF12, 0, 0], 0, [0xEF1, 0], 0, 1),
        (
            &[0xF341, 0x100B],
            [0xABCD_EF12, 0, 0],
            0,
            [0xFFFF_FEF1, 0],
            0,
            1,
        ),
        (
            &[0xF361, 0x2017],
            [0x1111_2345, 0, 0],
            0,
            [0xDE23_45EF, 0],
            0,
            1,
        ),
        (&[0xF36F, 0x2017], [0, 0, 0], 0, [0xDE00_00EF, 0], 0, 1),
        // CLZ r0, r1; RBIT r0, r1; REV16.W r0, r1; REVSH.W r0, r1
        (&[0xFAB1, 0xF081], [0x1_0000, 0, 0], 0, [15, 0], 0, 1),
        (&[0xFA91, 0xF0A1], [1, 0, 0], 0, [0x8000_0000, 0], 0, 1),
        (
            &[0xFA91, 0xF091],
            [0x1122_3344, 0, 0],
            0,
            [0x2211_4433, 0],
            0,
            1,
        ),
        (&[0xFA91, 0xF0B1], [0x0080, 0, 0], 0, [0xFFFF_8000, 0], 0, 1),
        // SXTB.W r0, r1, ROR #8; UXTH.W r0, r1, ROR #16
        (&[0xFA4F, 0xF091], [0x8000, 0, 0], 0, [0xFFFF_FF80, 0], 0, 1),
        (&[0xFA1F, 0xF0A1], [0xABCD_1234, 0, 0], 0, [0xABCD, 0], 0, 1),
        // SSAT r0, #8, r1, ASR #4; USAT r0, #8, r1, LSL #1. What is once in Q stays there.
        (
            &[0xF321, 0x1007],
            [0x1000, 0, 0],
            0b11110,
            [127, 0],
            0b11111,
            1,
        ),
        (&[0xF321, 0x1007], [0x7F0, 0, 0], 0, [127, 0], 0, 1),
        (&[0xF321, 0x1007], [0x7F0, 0, 0], 1, [127, 0], 1, 1),
        (&[0xF381, 0x0048], [u32::MAX, 0, 0], 0, [0, 0], 1, 1),
        (&[0xF381, 0x0048], [0x80, 0, 0], 0, [255, 0], 1, 1),
    ];
    for (code, [r1, r2, r3], flags, [r0, upper], flags_after, cycles) in rows {
        let mut m = Machine::new(M4, code);
        (m.cpu.low[0], m.cpu.low[1], m.cpu.low[2], m.cpu.low[3]) = (OLD, r1, r2, r3);
        m.cpu.set_flags(flags << 27);
        m.run(1);
        let after = (m.cpu.low[0], m.cpu.low[3], m.cpu.apsr() >> 27, m.cpu.cost());
        let expected = (
            r0,
            if upper == 0 && r3 != 0 && code[0] >> 8 != 0xFB {
                r3
            } else {
                upper
            },
            flags_after,
            cycles,
        );
        assert_eq!(after, expected, "{code:x?} {r1:#x} {r2:#x}");
        assert_eq!(m.cpu.pc(), START + 2 * code.len() as u32);
        assert_eq!((m.cpu.low[1], m.cpu.low[2]), (r1, r2));
        assert!(m.memory.accesses.is_empty());
    }
}

/// Words from RAM + 0x100 on.
const WORDS: [u32; 5] = [
    0x8765_4321,
    0xFEDC_BA98,
    0x0123_4567,
    0x89AB_CDEF,
    0x0F1E_2D3C,
];

fn with_words(code: &[u16], r1: u32) -> Machine {
    let mut m = Machine::new(M4, code);
    for (i, word) in (0..).zip(WORDS) {
        m.memory.set_word(RAM + 0x100 + 4 * i, word);
    }
    (m.cpu.low[0], m.cpu.low[1], m.cpu.low[2]) = (OLD, RAM + r1, 1);
    m
}

#[test]
fn loads_by_hand() {
    // The instruction, R1 before it, R0, R3, R12 and R1 after it, the cycles, and the size and place of each access
    type Row<'a> = (&'a [u16], u32, [u32; 3], u32, u32, &'a [(u64, u32)]);
    let rows: [Row; 20] = [
        // LDR.W r0, [r1, #0x104]; LDR r0, [r1, #-4]; LDR r0, [r1, #4]!; LDR r0, [r1], #4
        (&[0xF8D1, 0x0104], 4, [WORDS[2], 0, 0], 4, 2, &[(4, 0x108)]),
        (
            &[0xF851, 0x0C04],
            0x104,
            [WORDS[0], 0, 0],
            0x104,
            2,
            &[(4, 0x100)],
        ),
        (
            &[0xF851, 0x0F04],
            0x104,
            [WORDS[2], 0, 0],
            0x108,
            2,
            &[(4, 0x108)],
        ),
        (
            &[0xF851, 0x0B04],
            0x104,
            [WORDS[1], 0, 0],
            0x108,
            2,
            &[(4, 0x104)],
        ),
        // LDR.W r0, [r1, r2, LSL #2], with 1 in R2
        (
            &[0xF851, 0x0022],
            0x104,
            [WORDS[2], 0, 0],
            0x104,
            2,
            &[(4, 0x108)],
        ),
        // LDRH.W, LDRSH.W r0, [r1, #2]; LDRB.W, LDRSB.W r0, [r1, #3]
        (
            &[0xF8B1, 0x0002],
            0x104,
            [0xFEDC, 0, 0],
            0x104,
            2,
            &[(2, 0x106)],
        ),
        (
            &[0xF9B1, 0x0002],
            0x104,
            [0xFFFF_FEDC, 0, 0],
            0x104,
            2,
            &[(2, 0x106)],
        ),
        (
            &[0xF891, 0x0003],
            0x104,
            [0xFE, 0, 0],
            0x104,
            2,
            &[(1, 0x107)],
        ),
        (
            &[0xF991, 0x0003],
            0x104,
            [0xFFFF_FFFE, 0, 0],
            0x104,
            2,
            &[(1, 0x107)],
        ),
        // The same for a program without privilege: LDRT, LDRBT, LDRHT, LDRSBT, LDRSHT
        (
            &[0xF851, 0x0E00],
            0x104,
            [WORDS[1], 0, 0],
            0x104,
            2,
            &[(4, 0x104)],
        ),
        (
            &[0xF811, 0x0E03],
            0x104,
            [0xFE, 0, 0],
            0x104,
            2,
            &[(1, 0x107)],
        ),
        (
            &[0xF831, 0x0E02],
            0x104,
            [0xFEDC, 0, 0],
            0x104,
            2,
            &[(2, 0x106)],
        ),
        (
            &[0xF911, 0x0E03],
            0x104,
            [0xFFFF_FFFE, 0, 0],
            0x104,
            2,
            &[(1, 0x107)],
        ),
        (
            &[0xF931, 0x0E02],
            0x104,
            [0xFFFF_FEDC, 0, 0],
            0x104,
            2,
            &[(2, 0x106)],
        ),
        // LDRD r0, r3, [r1, #8]!; LDM.W r1!, {r0, r3, r12}; LDMDB r1, {r0, r3}
        (
            &[0xE9F1, 0x0302],
            0x104,
            [WORDS[3], WORDS[4], 0],
            0x10C,
            3,
            &[(4, 0x10C), (4, 0x110)],
        ),
        (
            &[0xE8B1, 0x1009],
            0x104,
            [WORDS[1], WORDS[2], WORDS[3]],
            0x110,
            4,
            &[(4, 0x104), (4, 0x108), (4, 0x10C)],
        ),
        (
            &[0xE911, 0x0009],
            0x108,
            [WORDS[0], WORDS[1], 0],
            0x108,
            3,
            &[(4, 0x100), (4, 0x104)],
        ),
        // Between two units: a byte, a halfword and a byte; two halfwords; two bytes
        (
            &[0xF851, 0x0C04],
            0x105,
            [0x9887_6543, 0, 0],
            0x105,
            4,
            &[(1, 0x101), (2, 0x102), (1, 0x104)],
        ),
        (
            &[0xF851, 0x0C04],
            0x106,
            [0xBA98_8765, 0, 0],
            0x106,
            3,
            &[(2, 0x102), (2, 0x104)],
        ),
        (
            &[0xF9B1, 0x0002],
            0x101,
            [0xFFFF_9887, 0, 0],
            0x101,
            3,
            &[(1, 0x103), (1, 0x104)],
        ),
    ];
    for (code, r1, registers, base, cycles, accesses) in rows {
        let mut m = with_words(code, r1);
        m.run(1);
        let what = format!("{code:x?} {r1:#x}");
        assert_eq!([0, 3, 12].map(|n| m.cpu.r(n)), registers, "{what}");
        assert_eq!((m.cpu.r(1), m.cpu.cost()), (RAM + base, cycles), "{what}");
        let seen: Vec<_> = accesses
            .iter()
            .map(|&(size, at)| (false, size, RAM + at))
            .collect();
        assert_eq!(m.memory.accesses, seen, "{what}");
    }
}

#[test]
fn stores_by_hand() {
    // The instruction, R1 before and after it, the cycles, and what changed: the size, the place, the word there afterwards
    type Row<'a> = (&'a [u16], u32, u32, u32, &'a [(u64, u32, u32)]);
    const THREE: u32 = 0x3333_3333;
    let rows: [Row; 13] = [
        // STR.W r0, [r1, r2, LSL #2]; STRH r0, [r1, #-2]; STRB.W r0, [r1, r2, LSL #1]
        (&[0xF841, 0x0022], 0x100, 0x100, 2, &[(4, 0x104, OLD)]),
        (
            &[0xF821, 0x0C02],
            0x104,
            0x104,
            2,
            &[(2, 0x102, 0xBEEF_4321)],
        ),
        (
            &[0xF801, 0x0012],
            0x104,
            0x104,
            2,
            &[(1, 0x106, 0xFEEF_BA98)],
        ),
        // STRT r0, [r1]; STRBT r0, [r1, #3]; STRHT r0, [r1, #2]
        (&[0xF841, 0x0E00], 0x104, 0x104, 2, &[(4, 0x104, OLD)]),
        (
            &[0xF801, 0x0E03],
            0x104,
            0x104,
            2,
            &[(1, 0x107, 0xEFDC_BA98)],
        ),
        (
            &[0xF821, 0x0E02],
            0x104,
            0x104,
            2,
            &[(2, 0x106, 0xBEEF_BA98)],
        ),
        // STRD r0, r3, [r1], #-8; STMDB r1!, {r0, r3}; STM.W r1, {r0, r3}; STM r1!, {r0, r3}
        (
            &[0xE861, 0x0302],
            0x104,
            0xFC,
            3,
            &[(4, 0x104, OLD), (4, 0x108, THREE)],
        ),
        (
            &[0xE921, 0x0009],
            0x104,
            0xFC,
            3,
            &[(4, 0xFC, OLD), (4, 0x100, THREE)],
        ),
        (
            &[0xE881, 0x0009],
            0x104,
            0x104,
            3,
            &[(4, 0x104, OLD), (4, 0x108, THREE)],
        ),
        (
            &[0xC109],
            0x104,
            0x10C,
            3,
            &[(4, 0x104, OLD), (4, 0x108, THREE)],
        ),
        // Between two units; the words show the last state, after all parts.
        (
            &[0xF841, 0x0E00],
            0x101,
            0x101,
            4,
            &[
                (1, 0x101, 0xADBE_EF21),
                (2, 0x102, 0xADBE_EF21),
                (1, 0x104, 0xFEDC_BADE),
            ],
        ),
        (
            &[0xF841, 0x0E00],
            0x102,
            0x102,
            3,
            &[(2, 0x102, 0xBEEF_4321), (2, 0x104, 0xFEDC_DEAD)],
        ),
        (
            &[0xF821, 0x0E02],
            0x101,
            0x101,
            3,
            &[(1, 0x103, 0xEF65_4321), (1, 0x104, 0xFEDC_BABE)],
        ),
    ];
    for (code, r1, base, cycles, changes) in rows {
        let mut m = with_words(code, r1);
        m.cpu.low[3] = THREE;
        m.run(1);
        let what = format!("{code:x?} {r1:#x}");
        let seen: Vec<_> = changes
            .iter()
            .map(|&(size, at, _)| (true, size, RAM + at))
            .collect();
        assert_eq!(m.memory.accesses, seen, "{what}");
        for &(_, at, word) in changes {
            assert_eq!(m.memory.word(RAM + (at & !3)), word, "{what}");
        }
        assert_eq!((m.cpu.r(1), m.cpu.cost()), (RAM + base, cycles), "{what}");
    }
}

#[test]
fn branches_by_hand() {
    // The instruction, R0 to R2, the next address, LR and the cycles after it
    let nothing = u32::MAX;
    type Row<'a> = (&'a [u16], [u32; 3], u32, u32, u32);
    let rows: [Row; 13] = [
        // B; CBZ r0; CBNZ r0; BLX r1; BL; B.W; BNE.W
        (&[0xE080], [0, 0, 0], START + 0x104, nothing, 2),
        (&[0xB180], [0, 0, 0], START + 0x24, nothing, 2),
        (&[0xB180], [1, 0, 0], START + 2, nothing, 1),
        (&[0xB980], [1, 0, 0], START + 0x24, nothing, 2),
        (&[0xB980], [0, 0, 0], START + 2, nothing, 1),
        (&[0x4788], [0, 0x901, 0], 0x900, START + 3, 2),
        (&[0xF001, 0xF800], [0, 0, 0], START + 0x1004, START + 5, 2),
        (
            &[0xF7FF, 0xB800],
            [0, 0, 0],
            (START + 4).wrapping_sub(0x1000),
            nothing,
            2,
        ),
        (&[0xF044, 0x8000], [0, 0, 0], START + 0x4004, nothing, 2),
        // LDR.W pc, [r1]
        (&[0xF8D1, 0xF000], [0, RAM + 0x20, 0], 0x900, nothing, 3),
        // TBB [pc, r1], with the bytes 1, 2, 3 and 4 behind it; TBH [r1, r2, LSL #1], with the halfwords 0x0901 and 0 at R1
        (
            &[0xE8DF, 0xF001, 0x0201, 0x0403],
            [0, 2, 0],
            START + 4 + 6,
            nothing,
            3,
        ),
        (
            &[0xE8D1, 0xF012],
            [0, RAM + 0x20, 0],
            START + 4 + 2 * 0x901,
            nothing,
            3,
        ),
        (&[0xE8D1, 0xF012], [0, RAM + 0x20, 1], START + 4, nothing, 3),
    ];
    for (code, [r0, r1, r2], next, link, cycles) in rows {
        let mut m = Machine::new(M4, code);
        m.memory.set_word(RAM + 0x20, 0x901);
        (m.cpu.low[0], m.cpu.low[1], m.cpu.low[2]) = (r0, r1, r2);
        m.run(1);
        let seen = (m.cpu.pc(), m.cpu.r(14), m.cpu.cost());
        assert_eq!(seen, (next, link, cycles), "{code:x?}");
        assert!(m.cpu.thumb);
        // A refill of three cycles
        let mut m = Machine::new(Options { refill: 3, ..M4 }, code);
        m.memory.set_word(RAM + 0x20, 0x901);
        (m.cpu.low[0], m.cpu.low[1], m.cpu.low[2]) = (r0, r1, r2);
        m.run(1);
        assert_eq!(m.cpu.cost(), if cycles == 1 { 1 } else { cycles + 2 });
    }
    // PUSH.W {r1, r12, lr}; POP.W {r1, r12, pc}
    let mut m = Machine::new(M4, &[0xE92D, 0x5002, 0xE8BD, 0x9002]);
    (m.cpu.low[1], m.cpu.low[12], m.cpu.lr) = (5, 6, 0x901);
    m.run(1);
    assert_eq!((m.cpu.r(13), m.cpu.cost()), (TOP - 12, 4));
    assert_eq!(
        [12, 8, 4].map(|below| m.memory.word(TOP - below)),
        [5, 6, 0x901]
    );
    (m.cpu.low[1], m.cpu.low[12]) = (0, 0);
    m.run(1);
    let seen = [
        m.cpu.r(1),
        m.cpu.r(12),
        m.cpu.pc(),
        m.cpu.r(13),
        m.cpu.cost(),
    ];
    assert_eq!(seen, [5, 6, 0x900, TOP, 5]);
    // LDR pc, [sp], #4, to an address without the Thumb bit: the branch is made, and the next instruction cannot run.
    let mut m = Machine::new(M4, &[0xF85D, 0xFB04]);
    m.memory.set_word(TOP, 0x900);
    m.run(1);
    assert_eq!(
        (m.cpu.pc(), m.cpu.r(13), m.cpu.thumb),
        (0x900, TOP + 4, false)
    );
    assert_eq!((m.step(), m.read(CFSR)), (Step::Exception(3), 1 << 17));
}

#[test]
fn a_block_of_it_runs_what_its_condition_allows() {
    // ITE EQ; ADDEQ r0, r1, r2; ADDNE.W r0, r1, r2: a short one sets no flags in a block, and what is left out takes a cycle.
    for z in [true, false] {
        let mut m = Machine::new(M4, &[0xBF0C, 0x1888, 0xEB01, 0x0002, 0x1888]);
        (m.cpu.low[1], m.cpu.low[2], m.cpu.z) = (0x7FFF_FFFF, 1, z);
        m.run(1);
        assert_eq!((m.cpu.it, m.cpu.cost()), (0b0000_1100, 1));
        assert_eq!(m.cpu.xpsr() & 0x0600_FC00, 0b11 << 10);
        for (runs, it, next) in [(z, 0b0001_1000, START + 4), (!z, 0, START + 8)] {
            m.cpu.low[0] = 0;
            m.run(1);
            assert_eq!(m.cpu.low[0], if runs { 0x8000_0000 } else { 0 });
            assert_eq!((m.cpu.it, m.cpu.pc(), m.cpu.cost()), (it, next, 1));
            assert_eq!(m.cpu.apsr() >> 28, u32::from(z) << 2);
        }
        m.run(1);
        assert_eq!(m.cpu.apsr() >> 28, 0b1001); // the same ADDS behind the block sets them
    }
    // Each condition, by table A7-1
    let holds: [fn([bool; 4]) -> bool; 15] = [
        |[_, z, _, _]| z,
        |[_, z, _, _]| !z,
        |[_, _, c, _]| c,
        |[_, _, c, _]| !c,
        |[n, ..]| n,
        |[n, ..]| !n,
        |[_, _, _, v]| v,
        |[_, _, _, v]| !v,
        |[_, z, c, _]| c && !z,
        |[_, z, c, _]| !c || z,
        |[n, _, _, v]| n == v,
        |[n, _, _, v]| n != v,
        |[n, z, _, v]| !z && n == v,
        |[n, z, _, v]| z || n != v,
        |_| true,
    ];
    for (cond, holds) in (0..).zip(holds) {
        for flags in 0..16_u32 {
            let mut m = Machine::new(M4, &[0xBF08 | cond << 4, 0x2001]); // IT; MOVS r0, #1
            m.cpu.set_flags(flags << 28);
            m.run(2);
            let expected = holds([3, 2, 1, 0].map(|bit| flags >> bit & 1 != 0));
            assert_eq!(m.cpu.low[0] == 1, expected, "{cond} {flags:04b}");
        }
    }
    // An instruction without a meaning is a fault only if its condition holds.
    for z in [true, false] {
        let mut m = Machine::new(M4, &[0xBF08, 0xDE00]);
        m.cpu.z = z;
        m.run(1);
        assert_eq!(m.step() == Step::Exception(3), z);
    }
}

/// The state of an LDM that an interrupt broke off, which a program can only have made itself. This engine never makes one.
#[test]
fn an_ldm_that_was_broken_off_begins_again() {
    let resumes: [&[u16]; 8] = [
        &[0xE8B1, 0x1009], // LDM.W r1!, {r0, r3, r12}
        &[0xE881, 0x0009], // STM.W r1, {r0, r3}
        &[0xE921, 0x0009], // STMDB r1!, {r0, r3}
        &[0xE8BD, 0x5002], // POP.W {r1, r12, lr}
        &[0xC909],         // LDM r1!, {r0, r3}
        &[0xC109],         // STM r1!, {r0, r3}
        &[0xBC02],         // POP {r1}
        &[0xB402],         // PUSH {r1}
    ];
    for code in resumes {
        let after = |it: u8| {
            let mut m = with_words(code, 0x104);
            m.cpu.it = it;
            m.run(1);
            (m.state(), m.memory.accesses.clone(), m.cpu.cost())
        };
        let whole = after(0);
        assert_eq!(after(0x30), whole, "{code:x?}");
        assert_eq!(after(0xF0), whole, "{code:x?}");
    }
    // If it fails, nothing of that number is in the frame.
    let mut m = with_words(resumes[0], 0x104);
    m.cpu.it = 0x30;
    m.memory.broken = Some(RAM + 0x108);
    assert_eq!(m.step(), Step::Exception(3));
    assert_eq!(m.memory.word(TOP - 4), 1 << 24);
    // LDRD; ADD.W; NOP; BKPT; LDR r0, [r1]; PUSH's neighbours CBZ and REV
    let others: [&[u16]; 7] = [
        &[0xE9F1, 0x0302],
        &[0xEB01, 0x0002],
        &[0xBF00],
        &[0xBE00],
        &[0x6808],
        &[0xB180],
        &[0xBA08],
    ];
    for code in others {
        let mut m = with_words(code, 0x104);
        m.cpu.it = 0x30;
        assert_eq!(m.step(), Step::Exception(3), "{code:x?}");
        assert_eq!(m.read(CFSR), 1 << 17, "{code:x?}");
        assert_eq!(m.memory.word(TOP - 4) >> 12 & 0xF, 3);
    }
}

#[test]
fn a_fault_in_the_middle_leaves_the_registers_as_they_were() {
    let rows: [(&[u16], u32, usize); 7] = [
        (&[0xE8B1, 0x1009], 0x104, 1), // LDM.W r1!, {r0, r3, r12}
        (&[0xE9F1, 0x0302], 0x0FC, 1), // LDRD r0, r3, [r1, #8]!
        (&[0xE861, 0x0302], 0x104, 1), // STRD r0, r3, [r1], #-8
        (&[0xE921, 0x0009], 0x10C, 1), // STMDB r1!, {r0, r3}
        (&[0xF851, 0x0F04], 0x104, 0), // LDR r0, [r1, #4]!
        (&[0xF851, 0x0B04], 0x108, 0), // LDR r0, [r1], #4
        (&[0xF851, 0x0C04], 0x10B, 1), // LDR r0, [r1, #-4] at 0x107: a byte, then this word
    ];
    for (code, r1, done) in rows {
        let mut m = with_words(code, r1);
        m.memory.broken = Some(RAM + 0x108);
        let before = m.state();
        assert_eq!(m.step(), Step::Exception(3), "{code:x?}");
        assert_eq!(m.memory.accesses[done].2 & !3, RAM + 0x108, "{code:x?}");
        assert_eq!(m.read(CFSR), 1 << 15 | 1 << 9);
        assert_eq!(m.read(0xE000_ED38), RAM + 0x108, "{code:x?}");
        for n in 0..13 {
            assert_eq!(m.cpu.r(n), before[n as usize], "{code:x?} r{n}");
        }
        let frame = m.frame(TOP - 0x20);
        assert_eq!((frame[6], frame[7]), (before[15], before[16]));
    }
    // PUSH {r1} and POP {r1} leave the stack pointer.
    for code in [0xB402, 0xBC02] {
        let mut m = with_words(&[code], 0x100);
        m.cpu.sp = [TOP, RAM + 0x5000];
        m.cpu.spsel = true;
        m.memory.broken = Some(RAM + 0x5000 - if code == 0xB402 { 4 } else { 0 });
        m.cpu.faultmask = true; // so that no frame is written
        assert_eq!((m.step(), m.cpu.r(13)), (Step::LockedUp, RAM + 0x5000));
    }
}

#[test]
fn some_instructions_want_an_address_that_fits() {
    let strict: [&[u16]; 10] = [
        &[0xE8B1, 0x1009],
        &[0xE881, 0x0009],
        &[0xC909],
        &[0xC109],
        &[0xE9F1, 0x0302],
        &[0xE861, 0x0302],
        &[0xE851, 0x0F01], // LDREX r0, [r1, #4]
        &[0xE841, 0x2001], // STREX r0, r2, [r1, #4]
        &[0xE8D1, 0x0F5F], // LDREXH r0, [r1]
        &[0xE8C1, 0x2F50], // STREXH r0, r2, [r1]
    ];
    for code in strict {
        let mut m = with_words(code, 0x101);
        assert_eq!(m.step(), Step::Exception(3), "{code:x?}");
        assert_eq!((m.read(CFSR), m.memory.accesses.len()), (1 << 24, 8 + 1));
    }
    // The others do only if CCR.UNALIGN_TRP says so.
    for (code, size) in [
        ([0xF851_u16, 0x0E00], 4),
        ([0xF831, 0x0E00], 2),
        ([0xF811, 0x0E00], 1),
        ([0xF841, 0x0E00], 4),
        ([0xF821, 0x0E00], 2),
        ([0xF801, 0x0E00], 1),
    ] {
        for at in 0x100..0x104 {
            for traps in [false, true] {
                let mut m = with_words(&code, at);
                m.write(CCR, 1 << 9 | u32::from(traps) << 3);
                let fails = traps && at % size != 0;
                assert_eq!(m.step() == Step::Exception(3), fails, "{code:x?} {at:#x}");
                assert_eq!(m.read(CFSR), u32::from(fails) << 24);
            }
        }
    }
}

/// Cortex-M4 manual, §3.4.3: the registers of the processor want an address that fits, and what ends right before them does not reach them.
#[test]
fn an_address_that_does_not_fit_may_not_touch_the_registers() {
    // LDR.W r0, [r1]; LDRH.W r0, [r1]
    let (word, half) = ([0xF8D1, 0x0000], [0xF8B1, 0x0000]);
    for (code, at, has_meaning) in [
        (word, 0xDFFF_FFFB, true),
        (half, 0xDFFF_FFFD, true),
        (word, 0xDFFF_FFFD, false),
        (half, 0xDFFF_FFFF, false),
        (word, 0xE000_E011, false),
    ] {
        let mut m = Machine::new(M4, &code);
        m.cpu.low[1] = at;
        assert_eq!(m.step(), Step::Exception(3));
        assert_eq!(m.cpu.unpredictable() == 0, has_meaning, "{at:#x}");
    }
}

/// Cortex-M4 manual, §3.7: every bit of a megabyte has a word of its own.
#[test]
fn a_bit_has_an_address_of_its_own() {
    let bit = |byte: u32, bit: u32| 0x2200_0000 + 32 * byte + 4 * bit;
    for (place, expected) in [
        (bit(0x100, 0), 1),
        (bit(0x100, 1), 0),
        (bit(0x100, 5), 1),
        (bit(0x103, 7), 1),
    ] {
        // LDR r0, [r1]; LDRH; LDRB
        for code in [0x6808, 0x8808, 0x7808] {
            let mut m = with_words(&[code], 0);
            m.cpu.low[1] = place;
            m.run(1);
            assert_eq!(m.cpu.low[0], expected, "{place:#x}");
            let byte = RAM + (place - 0x2200_0000) / 32;
            assert_eq!(m.memory.accesses, [(false, 1, byte)]);
        }
        // STR r0, [r1]; STRH; STRB: the lowest bit counts.
        for code in [0x6008, 0x8008, 0x7008] {
            for value in [0xFFFF_FFFE_u32, 1] {
                let mut m = with_words(&[code], 0);
                (m.cpu.low[0], m.cpu.low[1]) = (value, place);
                m.run(1);
                let (byte, at) = (
                    RAM + (place - 0x2200_0000) / 32,
                    (place - bit(0x100, 0)) / 4,
                );
                assert_eq!(m.memory.accesses, [(false, 1, byte), (true, 1, byte)]);
                let word = WORDS[0] & !(1 << at) | (value & 1) << at;
                assert_eq!(m.memory.word(RAM + 0x100), word, "{place:#x} {value}");
            }
        }
    }
    // The first and the last of both regions, and their neighbours
    let m = Machine::new(M4, &[]);
    for (addr, expected) in [
        (0x21FF_FFFC, None),
        (0x2200_0000, Some((0x2000_0000, 0))),
        (0x2200_0001, Some((0x2000_0000, 0))),
        (0x23FF_FFFF, Some((0x200F_FFFF, 7))),
        (0x2400_0000, None),
        (0x41FF_FFFC, None),
        (0x4200_0020, Some((0x4000_0001, 0))),
        (0x43FF_FFFC, Some((0x400F_FFFF, 7))),
        (0x4400_0000, None),
        (0x0200_0000, None),
        (0x6200_0000, None),
    ] {
        assert_eq!(m.cpu.bit_at(addr), expected, "{addr:#x}");
    }
    let without = Options {
        bit_band: false,
        ..M4
    };
    let m = Machine::new(without, &[]);
    assert_eq!(m.cpu.bit_at(0x2200_0000), None);
}

#[test]
fn a_store_exclusive_needs_a_load_before_it() {
    // The load and the store of a word at R1 + 4, of a halfword and of a byte at R1
    let pairs: [([u16; 2], [u16; 2], u32, u32); 3] = [
        ([0xE851, 0x0F01], [0xE841, 0x2001], 0x100, 0x5555_AAAA),
        ([0xE8D1, 0x0F5F], [0xE8C1, 0x2F50], 0x104, 0xFEDC_AAAA),
        ([0xE8D1, 0x0F4F], [0xE8C1, 0x2F40], 0x104, 0xFEDC_BAAA),
    ];
    for (load, store, r1, word) in pairs {
        let mut m = with_words(&[store, load, store, store].concat(), r1);
        m.cpu.low[2] = 0x5555_AAAA;
        m.run(1);
        assert_eq!((m.cpu.low[0], m.memory.accesses.len()), (1, 0));
        m.run(1);
        let width = [WORDS[1], WORDS[1] & 0xFFFF, WORDS[1] & 0xFF];
        assert!(width.contains(&m.cpu.low[0]));
        assert_eq!(m.cpu.cost(), 2);
        m.run(1);
        assert_eq!((m.cpu.low[0], m.memory.word(RAM + 0x104)), (0, word));
        m.memory.set_word(RAM + 0x104, 7);
        m.run(1);
        assert_eq!((m.cpu.low[0], m.memory.word(RAM + 0x104)), (1, 7));
        // CLREX between them
        let mut m = with_words(&[load, [0xF3BF, 0x8F2F], store].concat(), r1);
        m.run(3);
        assert_eq!((m.cpu.low[0], m.memory.word(RAM + 0x104)), (1, WORDS[1]));
    }
    // A store that is not allowed is a fault, also if it would not write.
    let mut m = with_words(&[0xE841, 0x2001], 0x100);
    m.write(MPU + 12, 5 << 24 | 31 << 1 | 1); // everything may be read, and nothing written
    m.write(MPU, 1);
    m.write(SHCSR, 1 << 16);
    m.cpu.sp[0] = 0; // the frame cannot be written, and that is no matter here
    m.step();
    assert_eq!(m.read(CFSR) & 0b1000_0010, 0b1000_0010);
}

/// LDRT and its like ask what a program without privilege may do.
#[test]
fn a_program_can_lay_down_its_privilege_for_one_access() {
    let codes: [([u16; 2], bool); 8] = [
        ([0xF851, 0x0E00], false),
        ([0xF831, 0x0E00], false),
        ([0xF811, 0x0E00], false),
        ([0xF931, 0x0E00], false),
        ([0xF911, 0x0E00], false),
        ([0xF841, 0x0E00], true),
        ([0xF821, 0x0E00], true),
        ([0xF801, 0x0E00], true),
    ];
    for (access, reads, writes) in [(1, false, false), (2, true, false), (3, true, true)] {
        for (code, is_store) in codes {
            let mut m = with_words(&code, 0x104);
            m.write(MPU + 12, access << 24 | 31 << 1 | 1);
            m.write(MPU, 1);
            let may = if is_store { writes } else { reads };
            assert_eq!(m.step() == Step::Instruction, may, "{access} {code:x?}");
            let mark = if may { 0 } else { 1 << 7 | 1 << 1 };
            assert_eq!(m.read(CFSR), mark);
        }
    }
}

#[test]
fn both_halves_of_an_instruction_must_be_there() {
    // MOVW r0, #0x5678, whose second half lies behind the memory, in a word that fails, or in a region that is closed
    for closed in [false, true] {
        let mut m = Machine::new(M4, &[]);
        m.memory.put(0xFFE, &[0xF245, 0x6078]);
        m.cpu.pc = 0xFFE;
        if closed {
            m.write(MPU + 12, 3 << 24 | 31 << 1 | 1);
            m.write(MPU + 8, 0x1000 | 1 << 4 | 1);
            m.write(MPU + 12, 4 << 1 | 1);
            m.write(MPU, 1);
        } else {
            m.memory.broken = Some(0x1000);
        }
        assert_eq!(m.step(), Step::Exception(3));
        assert_eq!(m.read(CFSR), if closed { 1 } else { 1 << 8 });
        assert_eq!((m.memory.word(TOP - 8), m.cpu.r(0)), (0xFFE, 0));
        // A short one there does not ask for the next halfword.
        let mut m = Machine::new(M4, &[]);
        m.memory.put(0xFFE, &[0x2001]);
        (m.cpu.pc, m.memory.broken) = (0xFFE, Some(0x1000));
        m.run(1);
        assert_eq!((m.cpu.r(0), m.cpu.pc()), (1, 0x1000));
    }
}

#[test]
fn a_division_by_zero_is_a_fault_if_a_program_wants_it() {
    for code in [[0xFBB1, 0xF0F2], [0xFB91, 0xF0F2]] {
        for (traps, b) in [(false, 0), (true, 0), (true, 1)] {
            let mut m = with_words(&code, 0);
            m.write(CCR, u32::from(traps) << 4);
            m.cpu.low[2] = b;
            let fails = traps && b == 0;
            assert_eq!(m.step() == Step::Exception(3), fails);
            assert_eq!(m.read(CFSR), u32::from(fails) << 25);
            let result = [OLD, 0, RAM][usize::from(!fails) + b as usize];
            assert_eq!(m.cpu.r(0), result);
        }
    }
}

#[test]
fn the_stack_pointer_is_a_multiple_of_four_and_its_neighbours_are_what_they_are() {
    let mut m = Machine::new(M4, &[]);
    for n in 0..15 {
        m.cpu.set_r(n, 0x100 + n);
    }
    let seen: Vec<u32> = (0..16).map(|n| m.cpu.r(n)).collect();
    let mut expected: Vec<u32> = (0x100..0x10F).collect();
    expected[13] = 0x10C;
    expected.push(START + 4);
    assert_eq!(seen, expected);
    assert_eq!(m.cpu.stacks(), [0x10C, 0]);
}

/// A step takes the time that it says; `act` leaves that to the chip.
#[test]
fn time_goes_on_by_the_cycles_of_each_step() {
    let mut m = Machine::new(M4, &[0xBF00, 0x6808, 0xE7FC]); // NOP; LDR r0, [r1]; B to the NOP
    m.cpu.low[1] = RAM;
    m.run(6);
    assert_eq!((m.cpu.cycles(), m.cpu.pc()), (2 * (1 + 2 + 2), START));
    assert_eq!(m.cpu.act(&mut m.memory), Ok(Step::Instruction));
    assert_eq!((m.cpu.cycles(), m.cpu.cost()), (10, 1));
    m.cpu.pass(3);
    assert_eq!(m.cpu.cycles(), 13);
    // The barriers and the hints: DSB, DMB, ISB, DBG, PLD, NOP.W
    let code = [
        0xF3BF, 0x8F4F, 0xF3BF, 0x8F5F, 0xF3BF, 0x8F6F, 0xF3AF, 0x80F3, 0xF891, 0xF004, 0xF3AF,
        0x8000,
    ];
    let mut m = Machine::new(M4, &code);
    let costs = [0; 6].map(|_| {
        m.run(1);
        m.cpu.cost()
    });
    assert_eq!(costs, [1, 1, 2, 1, 1, 1]);
    assert!(m.memory.accesses.is_empty());
}

/// An environment that answers something else than it was asked.
struct Wrong(u32);

impl Environment for Wrong {
    fn request(&mut self, request: Request) -> Result<Response, BoundaryError> {
        if self.0 == 0 {
            return Ok(match request {
                Request::Store { .. } => Response::Load(0),
                _ => Response::StoreDone,
            });
        }
        self.0 -= 1;
        Ok(match request {
            Request::FetchParcel { .. } => Response::FetchParcel(0x6008), // STR r0, [r1]
            Request::Load { .. } => Response::Load(1),
            _ => Response::StoreDone,
        })
    }
}

#[test]
fn an_environment_that_breaks_its_contract_ends_the_run() {
    // Of the two reads of a reset, the fetch and the write, each can be the one.
    for right in 0..5 {
        let mut env = Wrong(right);
        let mut cpu = Processor::new(M4);
        let reset = cpu.reset(&mut env);
        assert_eq!(reset.is_ok(), right >= 2, "{right}");
        if reset.is_ok() {
            assert_eq!(cpu.step(&mut env).is_ok(), right == 4, "{right}");
        }
    }
    struct Broken;
    impl Environment for Broken {
        fn request(&mut self, _: Request) -> Result<Response, BoundaryError> {
            Err(BoundaryError::Target(Failure::AccessFault))
        }
    }
    let mut cpu = Processor::new(M4);
    assert!(cpu.reset(&mut Broken).is_ok() && cpu.locked_up());
}

#[test]
fn a_processor_has_only_what_the_architecture_allows() {
    let fits = |options: Options| std::panic::catch_unwind(|| Processor::new(options)).is_ok();
    for (interrupts, expected) in [(0, false), (1, true), (240, true), (241, false)] {
        assert_eq!(fits(Options { interrupts, ..M4 }), expected);
    }
    for (priority_bits, expected) in [(2, false), (3, true), (8, true), (9, false)] {
        assert_eq!(
            fits(Options {
                priority_bits,
                ..M4
            }),
            expected
        );
    }
    for (regions, expected) in [(0, true), (16, true), (17, false)] {
        assert_eq!(fits(Options { regions, ..M4 }), expected);
    }
}

/// The program of an exception ends with BX, POP or LDR to the program counter: each of them asks for the return.
#[test]
fn an_exception_can_end_in_four_ways() {
    // BX lr; POP {pc}; LDR.W pc, [r1]; POP.W {r1, r12, pc}
    let ends: [&[u16]; 4] = [&[0x4770], &[0xBD00], &[0xF8D1, 0xF000], &[0xE8BD, 0x9002]];
    for code in ends {
        let mut m = Machine::new(M4, &[0xDF00]);
        m.memory.put(handler(11), code);
        assert_eq!(m.step(), Step::Exception(11));
        let sp = m.cpu.r(13);
        m.memory.set_word(RAM + 0x20, 0xFFFF_FFF9);
        m.cpu.low[1] = RAM + 0x20;
        // What a POP takes was pushed before.
        let words = [0, 1, 0, 3][ends.iter().position(|end| *end == code).unwrap()];
        for i in 1..=words {
            m.memory.set_word(sp - 4 * i, 0xFFFF_FFF9);
        }
        m.cpu.sp[0] = sp - 4 * words;
        m.run(1);
        assert_eq!((m.cpu.pc(), m.cpu.r(13)), (START + 2, TOP), "{code:x?}");
        assert!(!m.cpu.handler());
    }
}

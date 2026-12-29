//! The regions, against the rules of the manual written down a second time.

use crate::testing::{Machine, M0P, RAM, START, TOP};
use crate::{Options, Step};

const CTRL: u32 = 0xE000_ED94;
const NUMBER: u32 = 0xE000_ED98;
const BASE: u32 = 0xE000_ED9C;
const ATTRIBUTES: u32 = 0xE000_EDA0;

/// A processor with these regions: (number, base, attributes).
fn with(control: u32, regions: &[(u32, u32, u32)]) -> Machine {
    let mut m = Machine::new(M0P, &[]);
    for &(n, base, attributes) in regions {
        m.write(NUMBER, n);
        m.write(BASE, base);
        m.write(ATTRIBUTES, attributes);
    }
    m.write(CTRL, control);
    m
}

/// Read, write, fetch.
fn rights(m: &Machine, addr: u32) -> [bool; 3] {
    [
        m.cpu.allowed(addr, false, false),
        m.cpu.allowed(addr, true, false),
        m.cpu.allowed(addr, false, true),
    ]
}

fn attributes(access: u32, bits: u32) -> u32 {
    access << 24 | (bits - 1) << 1 | 1
}

#[test]
fn without_the_unit_the_default_map_says_where_a_program_may_stand() {
    let m = with(0, &[(0, 0, attributes(0, 32))]);
    for (addr, program) in [
        (0, true),
        (RAM, true),
        (0x3FFF_FFFF, true),
        (0x4000_0000, false),
        (0x5FFF_FFFF, false),
        (0x6000_0000, true),
        (0x9FFF_FFFF, true),
        (0xA000_0000, false),
        (0xDFFF_FFFF, false),
        (0xE010_0000, false),
        (0xFFFF_FFFF, false),
    ] {
        assert_eq!(rights(&m, addr), [true, true, program], "{addr:#x}");
    }
}

#[test]
fn the_access_field_gives_each_level_its_rights() {
    // Table B3-15: (privileged, unprivileged), each: 0 nothing, 1 read, 2 read and write. 4 is reserved and gives nothing.
    for (access, levels) in [
        (0, [0, 0]),
        (1, [2, 0]),
        (2, [2, 1]),
        (3, [2, 2]),
        (4, [0, 0]),
        (5, [1, 0]),
        (6, [1, 1]),
        (7, [1, 1]),
    ] {
        for never in [0, 1] {
            let mut m = with(1, &[(3, RAM, never << 28 | attributes(access, 12))]);
            for (npriv, level) in [false, true].into_iter().zip(levels) {
                m.cpu.npriv = npriv;
                assert_eq!(
                    rights(&m, RAM + 0xFFC),
                    [level > 0, level > 1, level > 0 && never == 0],
                    "{access} {npriv}"
                );
            }
        }
    }
}

#[test]
fn a_region_ends_where_its_size_says() {
    for bits in 8..=32 {
        let base = if bits == 32 {
            0
        } else {
            0x4000_0000 | 1 << bits
        };
        let base = base & !((1u64 << bits) - 1) as u32;
        let m = with(1, &[(0, base, attributes(3, bits))]);
        let last = base.wrapping_add(((1u64 << bits) - 1) as u32);
        assert!(rights(&m, base)[0] && rights(&m, last)[0], "{bits}");
        if bits < 32 {
            assert!(
                !rights(&m, base.wrapping_sub(1))[0] && !rights(&m, last.wrapping_add(1))[0],
                "{bits}"
            );
        }
    }
    // Smaller than 256 bytes there is none, nor one that is switched off.
    for a in [attributes(3, 7), attributes(3, 5), attributes(3, 12) & !1] {
        assert!(!rights(&with(1, &[(0, RAM, a)]), RAM)[0], "{a:#x}");
    }
}

#[test]
fn an_eighth_of_a_region_can_be_left_out() {
    for bits in [8, 11, 32] {
        for part in 0..8 {
            let base = if bits == 32 { 0 } else { RAM };
            let m = with(1, &[(0, base, attributes(3, bits) | 1 << (8 + part))]);
            for k in 0..8 {
                let addr = base + (k << (bits - 3));
                assert_eq!(rights(&m, addr)[0], k != part, "{bits} {part} {k}");
                assert_eq!(
                    rights(&m, addr + ((1 << (bits - 3)) - 1))[0],
                    k != part,
                    "{bits} {part} {k}"
                );
            }
        }
    }
}

#[test]
fn the_highest_region_decides() {
    let small = attributes(0, 8);
    let m = with(
        1,
        &[
            (2, RAM, attributes(3, 12)),
            (5, RAM + 0x100, small),
            (1, RAM + 0x200, small),
        ],
    );
    assert_eq!(
        [0, 0x100, 0x1FF, 0x200].map(|o| rights(&m, RAM + o)[0]),
        [true, false, false, true]
    );
    // Where the higher one leaves an eighth out, the next one counts.
    let m = with(
        1,
        &[
            (2, RAM, attributes(3, 12)),
            (5, RAM + 0x100, small | 1 << 8),
        ],
    );
    assert_eq!(
        [0x100, 0x11F, 0x120].map(|o| rights(&m, RAM + o)[0]),
        [true, true, false]
    );
}

#[test]
fn behind_the_regions_lies_the_default_map_or_nothing() {
    for (control, npriv, expected) in [
        (1, false, [false; 3]),
        (5, false, [true, true, true]),
        (5, true, [false; 3]),
        (4, true, [true; 3]),
    ] {
        let mut m = with(control, &[(0, RAM, attributes(3, 8))]);
        m.cpu.npriv = npriv;
        assert_eq!(rights(&m, 0x100), expected, "{control} {npriv}");
    }
    // Nobody makes the upper half gigabyte a place for programs.
    let m = with(1, &[(0, 0, attributes(3, 32))]);
    assert_eq!(
        (rights(&m, 0xE010_0000), rights(&m, 0x4000_0000)),
        ([true, true, false], [true; 3])
    );
}

#[test]
fn a_hard_fault_has_no_protection_unless_it_is_asked_for() {
    for (control, protected) in [(1, false), (3, true)] {
        for (active, urgent) in [
            (1 << 3, true),
            (1 << 2, true),
            (1 << 16, false),
            (1 << 3 | 1 << 16, true),
        ] {
            let mut m = with(control, &[(0, 0, attributes(0, 32))]);
            m.cpu.active = active;
            m.cpu.ipsr = active.trailing_zeros() as u8;
            assert_eq!(
                rights(&m, RAM),
                [urgent && !protected; 3],
                "{control} {active:#x}"
            );
            assert!(!rights(&m, 0x4000_0000)[2]);
        }
    }
}

#[test]
fn the_registers_show_the_region_that_is_chosen() {
    let mut m = Machine::new(M0P, &[]);
    m.write(BASE, RAM | 0x10 | 6); // VALID: the number comes with the address
    m.write(ATTRIBUTES, attributes(1, 20));
    assert_eq!(
        (m.read(NUMBER), m.read(BASE), m.read(ATTRIBUTES)),
        (6, RAM | 6, attributes(1, 20))
    );
    m.write(BASE, RAM + 0x1105); // without VALID the lowest bits do not count
    assert_eq!((m.read(NUMBER), m.read(BASE)), (6, (RAM + 0x1100) | 6));
    for n in [2, 1, 7] {
        m.write(NUMBER, n);
        assert_eq!(
            (m.read(NUMBER), m.read(BASE), m.read(ATTRIBUTES)),
            (n, n, 0)
        );
    }
    let mut m = Machine::new(Options { regions: 0, ..M0P }, &[]);
    for addr in [0xE000_ED90, CTRL, NUMBER, BASE, ATTRIBUTES] {
        m.write(addr, u32::MAX);
        assert_eq!(m.read(addr), 0, "{addr:#x}");
    }
}

#[test]
fn a_program_that_oversteps_has_a_hard_fault() {
    // A program without privilege: its code, its data, and a word that is not its own.
    let code = [0x6808, 0x6010]; // LDR r0, [r1]; STR r0, [r2]
    const NEVER: u32 = 1 << 28;
    let rows = [
        (RAM, RAM + 4, 0, None),
        (START, RAM, 0, None), // it may read its own code
        (RAM + 0x1000, RAM, 0, Some(0)),
        (RAM, START, 0, Some(2)),
        (RAM, 0xE000_E100, 0, Some(2)),
        (RAM, RAM + 4, NEVER, Some(0)),
    ];
    for (r1, r2, code_is, stops_at) in rows {
        let regions = [
            (0, 0, code_is | attributes(6, 12)),
            (1, RAM, NEVER | attributes(3, 12)),
        ];
        let mut m = Machine::new(M0P, &code);
        for (n, base, attributes) in regions {
            m.write(BASE, base | 0x10 | n);
            m.write(ATTRIBUTES, attributes);
        }
        m.write(CTRL, 5);
        m.cpu.set_r(1, r1);
        m.cpu.set_r(2, r2);
        m.cpu.sp[1] = RAM + 0x800;
        (m.cpu.spsel, m.cpu.npriv) = (true, true);
        let mut fault = None;
        for _ in 0..2 {
            if m.step() == Step::Exception(3) {
                fault = Some(m.memory.word(RAM + 0x800 - 8) - START);
                break;
            }
        }
        assert_eq!(fault, stops_at, "{r1:#x} {r2:#x}");
    }
    // The frame, too, is written with the rights of the program that is interrupted.
    let mut m = Machine::new(M0P, &[0xDF00]);
    m.write(BASE, 0x10);
    m.write(ATTRIBUTES, attributes(6, 12));
    m.write(CTRL, 5);
    m.cpu.sp[1] = RAM + 0x800;
    (m.cpu.spsel, m.cpu.npriv) = (true, true);
    assert_eq!(
        (m.step(), m.cpu.r(14), m.cpu.r(13)),
        (Step::Exception(3), 0xFFFF_FFFD, TOP)
    );
    assert_eq!(m.memory.word(RAM + 0x800 - 8), 0);
    // And it is read with them: the exception's program could, the other one cannot.
    let mut m = Machine::new(M0P, &[0xDF00]);
    m.cpu.sp[1] = RAM + 0x800;
    (m.cpu.spsel, m.cpu.npriv) = (true, true);
    assert_eq!(m.step(), Step::Exception(11));
    m.write(BASE, RAM | 0x10);
    m.write(ATTRIBUTES, attributes(1, 10));
    m.write(CTRL, 5);
    m.memory.put(m.cpu.pc(), &[0x4770]);
    assert_eq!((m.step(), m.cpu.r(14)), (Step::Exception(3), 0xFFFF_FFFD));
}

#[test]
fn one_region_is_enough() {
    let mut m = Machine::new(Options { regions: 1, ..M0P }, &[]);
    assert_eq!(m.read(0xE000_ED90), 1 << 8);
    m.write(NUMBER, 5);
    m.write(BASE, RAM);
    m.write(ATTRIBUTES, attributes(6, 12));
    m.write(CTRL, 5);
    let shown = [NUMBER, BASE, ATTRIBUTES, CTRL].map(|r| m.read(r));
    assert_eq!(shown, [0, RAM, attributes(6, 12), 5]);
    assert_eq!(rights(&m, RAM), [true, false, true]);
}

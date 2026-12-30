//! Who may read, write and execute.

use crate::testing::{Machine, M4};
use crate::Options;

const CTRL: u32 = 0xE000_ED94;
const NUMBER: u32 = 0xE000_ED98;
const BASE_ADDRESS: u32 = 0xE000_ED9C;
const SIZE: u32 = 0xE000_EDA0;

/// A processor whose unit is on, with these regions.
fn protected(control: u32, regions: &[(u32, u32)]) -> Machine {
    let mut m = Machine::new(M4, &[]);
    for (number, &(base, attributes)) in (0..).zip(regions) {
        m.write(BASE_ADDRESS, base | 1 << 4 | number);
        m.write(SIZE, attributes);
    }
    m.write(CTRL, control);
    m
}

/// A region of 2^`bits` bytes with this field AP.
fn region(access: u32, bits: u32) -> u32 {
    access << 24 | (bits - 1) << 1 | 1
}

/// Whether reading, writing and executing are allowed, with privilege and without.
fn rights(m: &Machine, addr: u32) -> [bool; 6] {
    [
        m.cpu.allowed(addr, false, false, true),
        m.cpu.allowed(addr, true, false, true),
        m.cpu.allowed(addr, false, true, true),
        m.cpu.allowed(addr, false, false, false),
        m.cpu.allowed(addr, true, false, false),
        m.cpu.allowed(addr, false, true, false),
    ]
}

const NOTHING: [bool; 6] = [false; 6];

/// Table B3-15, with the field XN 0 and 1. Executing needs the right to read.
#[test]
fn the_field_ap_says_who_may_read_and_write() {
    let table = [
        [false, false, false, false],
        [true, true, false, false],
        [true, true, true, false],
        [true, true, true, true],
        [false, false, false, false],
        [true, false, false, false],
        [true, false, true, false],
        [true, false, true, false],
    ];
    for (access, [reads, writes, user_reads, user_writes]) in (0..).zip(table) {
        for never in [false, true] {
            let attributes = region(access, 16) | u32::from(never) << 28;
            let m = protected(1, &[(0x1_0000, attributes)]);
            let expected = [
                reads,
                writes,
                reads && !never,
                user_reads,
                user_writes,
                user_reads && !never,
            ];
            assert_eq!(rights(&m, 0x1_2345), expected, "{access} {never}");
            assert_eq!(rights(&m, 0x2_0000), NOTHING);
        }
    }
}

/// Table B3-1: no program stands in devices or in the system's half gigabyte, and a region does not change the latter.
#[test]
fn where_a_program_may_stand() {
    let runs = [true, true, false, true, true, false, false, false];
    for (part, runs) in (0..).zip(runs) {
        let addr = part << 29 | 0x120_0000;
        let off = protected(0, &[]);
        assert_eq!(rights(&off, addr), [true, true, runs, true, true, runs]);
        // The same map stands behind the regions, for programs with privilege.
        let behind = protected(0b101, &[]);
        assert_eq!(
            rights(&behind, addr),
            [true, true, runs, false, false, false]
        );
        assert_eq!(rights(&protected(1, &[]), addr), NOTHING);
        let all = protected(1, &[(0, region(3, 32))]);
        let stands = part != 7;
        assert_eq!(rights(&all, addr), [true, true, stands, true, true, stands]);
    }
}

#[test]
fn a_region_begins_and_ends_where_its_size_says() {
    for bits in 5..=31 {
        let (base, size) = (0x8000_0000_u32, 1_u32 << bits);
        let m = protected(1, &[(base, region(3, bits))]);
        for (addr, is_inside) in [
            (base, true),
            (base + (size - 1), true),
            (base - 1, false),
            (base.wrapping_add(size), false),
        ] {
            // The last region of all ends where the addresses do.
            assert_eq!(rights(&m, addr)[0], is_inside, "{bits} {addr:#x}");
        }
    }
    // Sizes under 32 bytes mean nothing, and a region that is switched off holds nothing.
    for attributes in [3 << 24 | 3 << 1 | 1, 3 << 24 | 1, region(3, 16) & !1] {
        assert_eq!(rights(&protected(1, &[(0, attributes)]), 0), NOTHING);
    }
}

/// The highest region that holds an address decides. A part that is left out belongs to those below, from 256 bytes on.
#[test]
fn the_highest_region_decides_and_an_eighth_can_be_left_out() {
    for part in 0..8 {
        for bits in [8, 16] {
            let above = region(5, bits) | 1 << (8 + part);
            let m = protected(1, &[(0, region(3, 20)), (1 << bits, above)]);
            for at in 0..8 {
                let addr = (1 << bits) + at * (1 << (bits - 3)) + 4;
                assert_eq!(rights(&m, addr)[1], at == part, "{part} {at}");
                assert!(rights(&m, addr)[0]);
            }
        }
        // In a smaller one the bits mean nothing.
        let above = region(5, 7) | 1 << (8 + part);
        let m = protected(1, &[(0, region(3, 20)), (1 << 7, above)]);
        assert!((0..8).all(|at| !rights(&m, (1 << 7) + 16 * at)[1]));
    }
    let m = protected(
        1,
        &[(0, region(1, 20)), (0, region(6, 12)), (0, region(0, 8))],
    );
    let reads = [0x10, 0x100, 0x1000].map(|addr| rights(&m, addr)[0]);
    let writes = [0x10, 0x100, 0x1000].map(|addr| rights(&m, addr)[1]);
    assert_eq!((reads, writes), ([false, true, true], [false, false, true]));
}

/// MPU_CTRL.HFNMIENA: whether the unit also judges a program whose priority is under 0.
#[test]
fn a_hard_fault_is_judged_only_if_asked_for() {
    for (control, is_judged) in [(0b001, false), (0b011, true)] {
        let mut m = protected(control, &[(0, region(3, 8))]);
        assert!(!rights(&m, 0x1000)[0]);
        m.cpu.faultmask = true;
        assert_eq!(rights(&m, 0x1000)[0], !is_judged);
        // Then the default map holds, also for its "never execute".
        assert!(!rights(&m, 0x4000_0000)[2]);
        m.cpu.faultmask = false;
        m.cpu.primask = true;
        assert!(!rights(&m, 0x1000)[0]); // a priority of 0 is not under 0
    }
}

#[test]
fn the_registers_show_the_region_that_was_chosen() {
    let mut m = Machine::new(M4, &[]);
    // The lower five bits of an address are the number of the region, and nothing that was written there.
    m.write(BASE_ADDRESS, 0xFFFF_FFEF);
    assert_eq!(m.read(BASE_ADDRESS), 0xFFFF_FFE0);
    m.write(NUMBER, 6);
    assert_eq!(m.read(BASE_ADDRESS), 6);
    m.write(NUMBER, 0);
    for number in 0..8 {
        m.write(NUMBER, number);
        m.write(BASE_ADDRESS, number << 12 | number); // VALID is 0, so the number in it is not looked at
        m.write(SIZE, number << 8 | 1);
    }
    for number in 0..8 {
        m.write(NUMBER, number);
        let pair = [m.read(BASE_ADDRESS), m.read(SIZE)];
        assert_eq!(pair, [number << 12 | number, number << 8 | 1]);
        assert_eq!(m.read(NUMBER), number);
    }
    m.write(BASE_ADDRESS + 8, 0xA000 | 1 << 4 | 5);
    m.write(SIZE + 8, 0x0100_0001);
    assert_eq!(m.read(NUMBER), 5);
    assert_eq!([m.read(BASE_ADDRESS), m.read(SIZE)], [0xA005, 0x0100_0001]);
    // A number that does not exist is the one that is so many less.
    m.write(NUMBER, 0x1B);
    assert_eq!(m.read(NUMBER), 3);
    m.write(BASE_ADDRESS, 1 << 4 | 0xE);
    assert_eq!(m.read(NUMBER), 6);
    // Without a unit there is nothing.
    let mut m = Machine::new(Options { regions: 0, ..M4 }, &[]);
    for offset in (0x90..=0xB8).step_by(4) {
        m.write(0xE000_ED00 + offset, u32::MAX);
        assert_eq!(m.read(0xE000_ED00 + offset), 0);
    }
    assert!(rights(&m, 0x100)[0]);
}

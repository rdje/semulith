//! Every special register, read and written, with and without privilege.

use crate::testing::{Machine, M0P, RAM};
use crate::{special::exists, Options};

const MSP: u32 = 8;
const PSP: u32 = 9;
const PRIMASK: u32 = 16;
const CONTROL: u32 = 20;

/// A processor whose special registers all differ: the exception 21, the flags N and C, two stacks, interrupts masked.
fn full(ipsr: u8, npriv: bool) -> Machine {
    let mut m = Machine::new(M0P, &[]);
    m.cpu.ipsr = ipsr;
    m.cpu.set_apsr(0xA000_0000);
    m.cpu.sp = [RAM + 0x100, RAM + 0x200];
    (m.cpu.primask, m.cpu.npriv) = (true, npriv);
    m
}

#[test]
fn the_numbers_that_name_a_register() {
    let named: Vec<u32> = (0..256).filter(|&n| exists(n)).collect();
    assert_eq!(named, [0, 1, 2, 3, 5, 6, 7, 8, 9, 16, 20]);
}

#[test]
fn reading_with_privilege() {
    let m = full(21, true); // an exception's program always has it
    let status = [0xA000_0000, 0xA000_0015, 0xA000_0000, 0xA000_0015];
    assert_eq!([0, 1, 2, 3].map(|n| m.cpu.special(n)), status);
    assert_eq!([5, 6, 7].map(|n| m.cpu.special(n)), [21, 0, 21]);
    let rest = [MSP, PSP, PRIMASK, CONTROL].map(|n| m.cpu.special(n));
    assert_eq!(rest, [RAM + 0x100, RAM + 0x200, 1, 1]);
    let mut m = full(0, false);
    (m.cpu.primask, m.cpu.spsel) = (false, true);
    assert_eq!([PRIMASK, CONTROL].map(|n| m.cpu.special(n)), [0, 2]);
}

#[test]
fn reading_without_privilege() {
    let mut m = full(0, true);
    m.cpu.spsel = true;
    let rest = [MSP, PSP, PRIMASK, CONTROL].map(|n| m.cpu.special(n));
    assert_eq!(rest, [0, 0, 0, 3]);
    assert_eq!(
        [0, 3, 5].map(|n| m.cpu.special(n)),
        [0xA000_0000, 0xA000_0000, 0]
    );
}

#[test]
fn writing_with_privilege() {
    let mut m = full(0, false);
    for n in 0..4 {
        m.cpu.set_special(n, u32::MAX);
        assert_eq!((m.cpu.special(3), m.cpu.thumb), (0xF000_0000, true), "{n}");
        m.cpu.set_special(n, 0x0FFF_FFFF);
        assert_eq!(m.cpu.special(3), 0, "{n}");
    }
    for n in 5..8 {
        m.cpu.set_special(n, u32::MAX);
        assert_eq!(m.cpu.special(3), 0, "{n}");
    }
    m.cpu.set_special(MSP, 0x1234_5677);
    assert_eq!(m.cpu.sp, [0x1234_5674, RAM + 0x200]);
    m.cpu.set_special(PSP, 0x89AB_CDEF);
    assert_eq!(m.cpu.sp, [0x1234_5674, 0x89AB_CDEC]);
    for (value, masked) in [(0xFFFF_FFFE, false), (1, true), (2, false), (3, true)] {
        m.cpu.set_special(PRIMASK, value);
        assert_eq!(m.cpu.primask, masked, "{value:#x}");
    }
}

#[test]
fn writing_control() {
    for value in 0..8 {
        let (npriv, spsel) = (value & 1 != 0, value & 2 != 0);
        let mut m = full(0, false);
        m.cpu.set_special(CONTROL, value);
        assert_eq!((m.cpu.npriv, m.cpu.spsel), (npriv, spsel), "{value}");
        // In an exception's program the stack stays.
        for before in [false, true] {
            let mut m = full(21, false);
            m.cpu.spsel = before;
            m.cpu.set_special(CONTROL, value);
            assert_eq!((m.cpu.npriv, m.cpu.spsel), (npriv, before), "{value}");
        }
        // A processor with one level keeps it.
        let mut m = Machine::new(
            Options {
                unprivileged: false,
                ..M0P
            },
            &[],
        );
        m.cpu.set_special(CONTROL, value);
        assert_eq!((m.cpu.npriv, m.cpu.spsel), (false, spsel), "{value}");
    }
}

#[test]
fn writing_without_privilege_changes_the_flags_only() {
    let mut m = full(0, true);
    m.cpu.set_special(0, 0x5000_0000);
    for n in [MSP, PSP, CONTROL] {
        m.cpu.set_special(n, 2);
    }
    m.cpu.set_special(PRIMASK, 0);
    m.cpu.mask_interrupts(0);
    assert_eq!(m.cpu.special(0), 0x5000_0000);
    assert_eq!(m.cpu.sp, [RAM + 0x100, RAM + 0x200]);
    assert_eq!(
        (m.cpu.primask, m.cpu.npriv, m.cpu.spsel),
        (true, true, false)
    );
}

#[test]
fn the_instruction_that_masks_interrupts() {
    let mut m = full(0, false);
    m.cpu.mask_interrupts(0);
    assert!(!m.cpu.primask);
    m.cpu.mask_interrupts(1);
    assert!(m.cpu.primask);
}

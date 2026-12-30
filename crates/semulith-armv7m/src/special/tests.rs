use super::*;
use crate::testing::{handler, Machine, M4, RAM, TOP};
use crate::{Options, Step};

/// A processor in which every special register has a value of its own.
fn filled() -> Machine {
    let mut m = Machine::new(M4, &[]);
    m.cpu.sp = [TOP, RAM + 0x5000];
    m.cpu.set_flags(0xA800_0000);
    m.cpu.ge = 0b1001;
    (m.cpu.primask, m.cpu.basepri) = (true, 0x50);
    m
}

const FLAGS: u32 = 0xA809_0000;

/// Table B5-1
#[test]
fn a_number_names_a_register() {
    let numbers: Vec<u32> = (0..256).filter(|&n| exists(n)).collect();
    assert_eq!(numbers, [0, 1, 2, 3, 5, 6, 7, 8, 9, 16, 17, 18, 19, 20]);
}

#[test]
fn what_a_program_reads() {
    let mut m = filled();
    m.cpu.ipsr = 0x1AB;
    let seen =
        |m: &Machine| [0, 1, 2, 3, 5, 6, 7, 8, 9, 16, 17, 18, 19, 20].map(|n| m.cpu.special(n));
    let (flags, both) = (FLAGS, FLAGS | 0x1AB);
    // The bits of the Thumb state and of an IT block always read as zero.
    m.cpu.it = 0x55;
    let low = [flags, both, flags, both, 0x1AB, 0, 0x1AB];
    let high = [TOP, RAM + 0x5000, 1, 0x50, 0x50, 0, 0];
    assert_eq!(seen(&m), [low, high].concat()[..]);
    m.cpu.faultmask = true;
    assert_eq!(m.cpu.special(19), 1);
    // Without privilege: the flags and CONTROL
    m.cpu.ipsr = 0;
    (m.cpu.npriv, m.cpu.spsel) = (true, true);
    let low = [flags, flags, flags, flags, 0, 0, 0];
    assert_eq!(seen(&m), [low, [0, 0, 0, 0, 0, 0, 3]].concat()[..]);
    m.cpu.spsel = false;
    assert_eq!(m.cpu.special(20), 1);
    m.cpu.npriv = false;
    m.cpu.spsel = true;
    assert_eq!(m.cpu.special(20), 2);
}

#[test]
fn what_a_program_writes() {
    // The flags, in two parts
    for sysm in 0..8 {
        for mask in 0..4 {
            let mut m = filled();
            m.cpu.set_special(sysm, mask, 0x5006_01FF);
            let upper = if mask & 2 != 0 && sysm < 4 {
                0x5000_0000
            } else {
                0xA800_0000
            };
            let greater = if mask & 1 != 0 && sysm < 4 {
                0x6_0000
            } else {
                0x9_0000
            };
            assert_eq!(m.cpu.apsr(), upper | greater, "{sysm} {mask}");
            assert_eq!(m.cpu.ipsr, 0);
        }
    }
    for privileged in [true, false] {
        let mut m = filled();
        m.cpu.npriv = !privileged;
        let before = m.cpu.clone();
        for (sysm, value) in [
            (8, RAM + 0x107),
            (9, RAM + 0x203),
            (16, 0xFFFF_FFFE),
            (17, 0x137),
            (19, 3),
        ] {
            m.cpu.set_special(sysm, 2, value);
        }
        m.cpu.set_special(0, 2, 0);
        assert_eq!(m.cpu.apsr(), 0x9_0000); // everybody may write the flags
        if privileged {
            assert_eq!(m.cpu.sp, [RAM + 0x104, RAM + 0x200]);
            assert_eq!(
                (m.cpu.primask, m.cpu.basepri, m.cpu.faultmask),
                (false, 0x30, true)
            );
        } else {
            assert_eq!(m.cpu.sp, before.sp);
            assert_eq!(
                (m.cpu.primask, m.cpu.basepri, m.cpu.faultmask),
                (true, 0x50, false)
            );
            m.cpu.set_special(20, 2, 0);
            assert!(m.cpu.npriv);
        }
    }
    let mut m = Machine::new(M4, &[]);
    for value in [1, 2, 3, 0] {
        m.cpu.set_special(16, 2, value);
        assert_eq!(m.cpu.primask, value & 1 != 0);
    }
}

/// §B5.2.3: BASEPRI_MAX takes a value only if it masks more than there was.
#[test]
fn one_name_of_the_mask_makes_it_only_stronger() {
    for (before, value, after) in [
        (0, 0x80, 0x80),
        (0x80, 0x40, 0x40),
        (0x80, 0x90, 0x80),
        (0x80, 0x80, 0x80),
        (0x80, 0, 0x80),
        (0x80, 0x0F, 0x80), // the lower four bits do not exist here, so that this is a 0
        (0x80, 0x17F, 0x70),
        (0, 0, 0),
    ] {
        let mut m = Machine::new(M4, &[]);
        m.cpu.basepri = before;
        m.cpu.set_special(18, 2, value);
        assert_eq!(m.cpu.basepri, after, "{before:#x} {value:#x}");
    }
    let mut m = Machine::new(
        Options {
            priority_bits: 3,
            ..M4
        },
        &[],
    );
    m.cpu.set_special(17, 2, 0xFF);
    assert_eq!(m.cpu.basepri, 0xE0);
}

/// CONTROL: which stack is chosen in Thread mode only, the privilege everywhere.
#[test]
fn a_program_gives_up_its_privilege_and_chooses_its_stack() {
    let mut m = filled();
    m.cpu.set_special(20, 2, 3);
    assert_eq!(
        (m.cpu.npriv, m.cpu.spsel, m.cpu.r(13)),
        (true, true, RAM + 0x5000)
    );
    m.cpu.set_special(20, 2, 0);
    assert_eq!((m.cpu.npriv, m.cpu.spsel), (true, true));
    for value in [2, 0, 6, 4, 1] {
        let mut m = filled();
        m.cpu.spsel = value & 2 == 0; // so that each value changes it
        m.cpu.set_special(20, 2, value);
        assert_eq!((m.cpu.npriv, m.cpu.spsel), (value == 1, value & 2 != 0));
    }
    // In Handler mode there is always privilege, and the main stack.
    let mut m = filled();
    m.cpu.ipsr = 16;
    for value in [3, 0, 1, 2] {
        m.cpu.set_special(20, 2, value);
        assert_eq!((m.cpu.npriv, m.cpu.spsel), (value & 1 != 0, false));
        assert!(m.cpu.privileged());
    }
}

/// Neither MSR nor CPSID sets FAULTMASK in a program that is as urgent as it already; both can clear it.
#[test]
fn the_fault_mask_is_not_for_a_hard_fault() {
    for (exception, may) in [(0, true), (16, true), (3, false), (2, false)] {
        for by_msr in [false, true] {
            let mut m = Machine::new(M4, &[0xBF00]);
            if exception != 0 {
                m.cpu.ipsr = exception;
                m.cpu.active.set(exception as u8, true);
            }
            let mask = |m: &mut Machine, off: u32| {
                if by_msr {
                    m.cpu.set_special(19, 2, off);
                } else {
                    m.cpu.mask_interrupts(off, 0, 1);
                }
            };
            mask(&mut m, 1);
            assert_eq!(m.cpu.faultmask, may, "{exception} {by_msr}");
            m.cpu.faultmask = true;
            mask(&mut m, 0);
            assert!(!m.cpu.faultmask, "{exception} {by_msr}");
        }
    }
}

#[test]
fn cps_changes_one_mask_or_both() {
    for (primask, faultmask) in [(0, 1), (1, 0), (1, 1), (0, 0)] {
        for privileged in [true, false] {
            let mut m = Machine::new(M4, &[]);
            m.cpu.npriv = !privileged;
            m.cpu.mask_interrupts(1, primask, faultmask);
            let expected = (privileged && primask == 1, privileged && faultmask == 1);
            assert_eq!((m.cpu.primask, m.cpu.faultmask), expected);
            (m.cpu.primask, m.cpu.faultmask) = (true, true);
            m.cpu.mask_interrupts(0, primask, faultmask);
            assert_eq!((!m.cpu.primask, !m.cpu.faultmask), expected);
        }
    }
}

/// The instructions themselves: MSR and MRS of BASEPRI, and one that names no register.
#[test]
fn the_instructions_reach_them() {
    // MOVS r0, #0x60; MSR BASEPRI, r0; MRS r1, BASEPRI; MRS r2, <4>
    let code = [0x2060, 0xF380, 0x8811, 0xF3EF, 0x8111, 0xF3EF, 0x8204];
    let mut m = Machine::new(M4, &code);
    m.run(3);
    assert_eq!((m.cpu.basepri, m.cpu.r(1)), (0x60, 0x60));
    assert_eq!((m.step(), m.cpu.pc()), (Step::Exception(3), handler(3)));
    assert_eq!(m.cpu.unpredictable(), 1);
}

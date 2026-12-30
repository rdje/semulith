//! The registers of the system control space, one by one, and the timer against a clock that ticks one by one.

use super::*;
use crate::testing::{handler, Machine, M0P, RAM, START, TOP};
use crate::{Options, Step};

const CSR: u32 = 0xE000_E010;
const RVR: u32 = 0xE000_E014;
const CVR: u32 = 0xE000_E018;
const CALIB: u32 = 0xE000_E01C;
const ICSR: u32 = 0xE000_ED04;

#[test]
fn a_register_keeps_the_bits_that_it_has() {
    let mut m = Machine::new(M0P, &[]);
    for (addr, after_reset, all) in [
        (CSR, 0, 7),
        (RVR, 0, 0xFF_FFFF),
        (0xE000_E400, 0, 0xC0C0_C0C0),
        (0xE000_E414, 0, 0xC0C0_C0C0),
        (0xE000_E418, 0, 0x0000_C0C0), // 26 interrupts
        (0xE000_E41C, 0, 0),
        (0xE000_ED00, 0x410C_C601, 0x410C_C601),
        (0xE000_ED08, 0, 0xFFFF_FF00),
        (0xE000_ED0C, 0xFA05_0000, 0xFA05_0000),
        (0xE000_ED10, 0, 0x16),
        (0xE000_ED14, 0x208, 0x208),
        (0xE000_ED1C, 0, 0xC000_0000),
        (0xE000_ED20, 0, 0xC0C0_0000),
        (0xE000_ED90, 0x800, 0x800),
        (0xE000_ED94, 0, 7),
        (0xE000_EDA0, 0, 0x173F_FF3F),
        (0xE000_EF00, 0, 0),
        (0xE000_F000, 0, 0),
        (0xE001_E100, 0, 0),
        (CALIB, 0, 0),
    ] {
        assert_eq!(m.read(addr), after_reset, "{addr:#x}");
        m.write(addr, u32::MAX);
        assert_eq!(m.read(addr), all, "{addr:#x}");
        m.write(addr, 0);
        let zero = if all == after_reset { all } else { 0 };
        assert_eq!(m.read(addr), zero, "{addr:#x}");
    }
    assert!(
        m.memory.accesses.is_empty(),
        "the private bus is the processor's own"
    );
}

#[test]
fn every_interrupt_has_a_priority_of_its_own() {
    let mut m = Machine::new(M0P, &[]);
    for n in 0..26u32 {
        m.write(0xE000_E400 + (n & !3), 0x80 << (8 * (n & 3)));
        for k in 0..26u8 {
            let expected = if u32::from(k) >> 2 == n >> 2 && u32::from(k) != n {
                0
            } else {
                2
            };
            if u32::from(k) <= n {
                let last = u32::from(k) | 3;
                let survives = u32::from(k) == last.min(25) || u32::from(k) == n;
                assert_eq!(
                    m.cpu.priority_of(16 + k),
                    if survives { 2 } else { expected.min(0) },
                    "{n} {k}"
                );
            }
        }
    }
    m.write(0xE000_ED1C, 1 << 30);
    m.write(0xE000_ED20, 2 << 30 | 3 << 22);
    assert_eq!(
        [2, 3, 11, 14, 15].map(|n| m.cpu.priority_of(n)),
        [-2, -1, 1, 3, 2]
    );
}

#[test]
fn an_interrupt_is_set_and_cleared_by_ones() {
    let mut m = Machine::new(M0P, &[]);
    m.write(0xE000_E100, 0b1010);
    m.write(0xE000_E100, 0b0100);
    m.write(0xE000_E180, 0b0010);
    assert_eq!((m.read(0xE000_E100), m.read(0xE000_E180)), (0b1100, 0b1100));
    m.write(0xE000_E100, u32::MAX);
    assert_eq!(m.read(0xE000_E100), 0x03FF_FFFF);
    m.write(0xE000_E200, 0b0111);
    m.write(0xE000_E200, 1 << 26);
    m.write(0xE000_E280, 0b0010);
    assert_eq!((m.read(0xE000_E200), m.read(0xE000_E280)), (0b0101, 0b0101));
    // An interrupt whose line is up stays, whatever a program writes.
    m.cpu.drive(0b1000, false);
    m.write(0xE000_E280, u32::MAX);
    assert_eq!(m.read(0xE000_E200), 0b1000);
    m.cpu.drive(0, false);
    assert_eq!(m.read(0xE000_E200), 0b1000);
    m.write(0xE000_E280, u32::MAX);
    assert_eq!(m.read(0xE000_E200), 0);
}

#[test]
fn the_state_register_shows_and_sets_what_waits() {
    let mut m = Machine::new(M0P, &[0xBF00; 4]);
    m.write(ICSR, 1 << 28);
    m.write(ICSR, 1 << 26);
    m.write(ICSR, 0);
    assert_eq!(m.read(ICSR), 1 << 28 | 1 << 26 | 1 << 23 | 14 << 12);
    m.write(ICSR, 1 << 27);
    assert_eq!(m.read(ICSR), 1 << 26 | 1 << 23 | 15 << 12);
    m.write(ICSR, 1 << 25);
    assert_eq!(m.read(ICSR), 0);
    // An external interrupt that is switched off waits, but it is not the next one.
    m.write(0xE000_E200, 1);
    assert_eq!(m.read(ICSR), 1 << 22);
    m.write(0xE000_E100, 1);
    assert_eq!(m.read(ICSR), 1 << 23 | 1 << 22 | 16 << 12);
    assert_eq!(m.step(), Step::Exception(16));
    m.write(ICSR, 1 << 31);
    assert_eq!(m.read(ICSR), 1 << 31 | 1 << 23 | 2 << 12 | 16);
    assert_eq!(m.step(), Step::Exception(2));
    assert_eq!(m.read(ICSR), 2);
    m.write(0xE000_ED24, 0);
    assert_eq!(m.read(0xE000_ED24), 0);
    m.cpu.pend(1 << 11);
    assert_eq!(m.read(0xE000_ED24), 1 << 15);
    // Without the Debug Extension, those fields are not there.
    let mut m = Machine::new(
        Options {
            debug: false,
            timer: false,
            ..M0P
        },
        &[],
    );
    m.write(0xE000_E100, 1);
    m.write(0xE000_E200, 1);
    m.write(ICSR, 1 << 28 | 1 << 26);
    m.cpu.pend(1 << 11);
    assert_eq!((m.read(ICSR), m.read(0xE000_ED24)), (1 << 28 | 11 << 12, 0));
}

#[test]
fn the_table_of_the_exceptions_can_move() {
    let mut m = Machine::new(M0P, &[0xDF00]);
    m.write(0xE000_ED08, RAM + 0x1FF);
    m.memory.set_word(RAM + 0x100 + 4 * 11, handler(20) | 1);
    assert_eq!((m.step(), m.cpu.pc()), (Step::Exception(11), handler(20)));
    m.cpu.reset(&mut m.memory).unwrap();
    assert_eq!((m.read(0xE000_ED08), m.cpu.pc()), (0, START));
}

#[test]
fn a_reset_is_asked_for_with_a_key() {
    let mut m = Machine::new(M0P, &[]);
    for (value, asked) in [
        (4, false),
        (0xFA05_0004, false),
        (0x05FA_0000, false),
        (0x05FA_0003, false),
        (0x05FA_0004, true),
        (0x05FA_0000, true),
    ] {
        m.write(0xE000_ED0C, value);
        assert_eq!(m.cpu.reset_requested(), asked, "{value:#x}");
    }
    m.cpu.reset(&mut m.memory).unwrap();
    assert!(!m.cpu.reset_requested());
}

#[test]
fn the_private_bus_is_for_words_and_for_privilege() {
    // LDR, STR, LDRB, STRB, LDRH, STRH r0, [r1]
    for (code, whole) in [
        (0x6808, true),
        (0x6008, true),
        (0x7808, false),
        (0x7008, false),
        (0x8808, false),
        (0x8008, false),
    ] {
        for npriv in [false, true] {
            let mut m = Machine::new(M0P, &[code]);
            m.cpu.set_r(1, 0xE000_ED08);
            m.cpu.npriv = npriv;
            let expected = if whole && !npriv {
                Step::Instruction
            } else {
                Step::Exception(3)
            };
            assert_eq!(m.step(), expected, "{code:#x} {npriv}");
        }
    }
}

/// The timer as the manual tells it, tick by tick.
struct Slow {
    reload: u32,
    current: u32,
    flag: bool,
    asked: u32,
}

impl Slow {
    fn tick(&mut self) {
        if self.current == 0 {
            self.current = self.reload;
        } else {
            self.current -= 1;
            if self.current == 0 {
                self.flag = true;
                self.asked += 1;
            }
        }
    }
}

#[test]
fn the_timer_counts_many_ticks_as_one_by_one() {
    for reload in [0, 1, 2, 3, 7, 10] {
        for current in [0, 1, 2, 5, 12] {
            for ticks in 0..40 {
                let mut slow = Slow {
                    reload,
                    current,
                    flag: false,
                    asked: 0,
                };
                let interrupts = ticks % 2 == 1;
                let mut fast = SysTick {
                    control: 1 | u32::from(interrupts) << 1,
                    reached: false,
                    reload,
                    current,
                };
                let zero = fast.until_zero();
                let reached = fast.count(ticks);
                for i in 1..=ticks {
                    slow.tick();
                    if slow.asked == 1 && zero != Some(i) {
                        assert!(
                            zero.is_some_and(|z| z < i),
                            "reload {reload}, current {current}: {zero:?}, not {i}"
                        );
                    }
                }
                assert_eq!(
                    (fast.current, fast.reached, reached),
                    (slow.current, slow.flag, slow.flag && interrupts),
                    "reload {reload}, current {current}, {ticks} ticks"
                );
                assert!(zero.is_some() || slow.asked == 0);
            }
        }
    }
    assert_eq!(
        SysTick {
            control: 0,
            reached: false,
            reload: 5,
            current: 3
        }
        .until_zero(),
        None
    );
}

#[test]
fn the_timer_asks_when_it_reaches_zero() {
    let mut m = Machine::new(M0P, &[0xBF00; 64]);
    m.write(RVR, 49);
    m.write(CVR, 5);
    m.write(CSR, 7);
    assert_eq!(m.cpu.timer().until_zero(), Some(50));
    m.run(50);
    assert_eq!(
        (m.step(), m.memory.word(TOP - 8)),
        (Step::Exception(15), START + 100)
    );
    // A look at the flag clears it; a write to the counter clears both and asks for nothing.
    assert_eq!((m.read(CSR), m.read(CSR)), (0x1_0007, 7));
    m.write(CVR, 77);
    assert_eq!(
        (m.read(CVR), m.read(CSR), m.read(ICSR) >> 26 & 1),
        (0, 7, 0)
    );
    // Without its interrupt it only sets the flag.
    let mut m = Machine::new(M0P, &[0xBF00; 64]);
    m.write(RVR, 3);
    m.write(CSR, 5);
    m.run(20);
    assert_eq!(m.read(CSR), 0x1_0005);
    // With the reference clock, only that clock counts, and only while the timer is on.
    let mut m = Machine::new(M0P, &[0xBF00; 64]);
    m.write(RVR, 9);
    m.write(CSR, 3);
    m.run(20);
    m.cpu.pass(100);
    assert_eq!(m.read(CVR), 0);
    m.cpu.reference_ticks(4);
    assert_eq!(m.read(CVR), 6);
    m.write(CSR, 7);
    m.cpu.reference_ticks(4);
    assert_eq!(m.read(CVR), 6);
    m.cpu.pass(5);
    assert_eq!((m.read(CVR), m.cpu.cycles()), (1, 125));
    m.write(CSR, 6);
    m.cpu.pass(5);
    m.cpu.reference_ticks(5);
    assert_eq!(m.read(CVR), 1);
}

#[test]
fn a_timer_without_a_reference_clock_or_without_a_timer() {
    for (calibration, only) in [(0xC000_0000, 4), (0x8000_0000, 4), (0x4000_0000, 0)] {
        let mut m = Machine::new(Options { calibration, ..M0P }, &[]);
        assert_eq!(m.read(CSR), only); // from the reset on
        m.write(CSR, 0);
        assert_eq!((m.read(CSR), m.read(CALIB)), (only, calibration));
    }
    let mut m = Machine::new(
        Options {
            timer: false,
            calibration: 5,
            ..M0P
        },
        &[],
    );
    for addr in [CSR, RVR, CVR, CALIB] {
        m.write(addr, u32::MAX);
        assert_eq!(m.read(addr), 0, "{addr:#x}");
    }
    m.write(0xE000_ED20, u32::MAX);
    assert_eq!(m.read(0xE000_ED20), 0x00C0_0000);
}

/// The answer to whether the timer will ask for its exception is what happens when enough time passes.
#[test]
fn whether_the_timer_will_interrupt() {
    for control in 0..8 {
        for (current, reload) in [(0, 0), (0, 5), (5, 0), (3, 5)] {
            let mut m = Machine::new(M0P, &[]);
            let timer = &mut m.cpu.timer;
            (timer.control, timer.current, timer.reload) = (control, current, reload);
            let will = m.cpu.timer().will_interrupt();
            m.cpu.pass(100);
            m.cpu.reference_ticks(100);
            assert_eq!(will, m.cpu.pending != 0, "{control} {current} {reload}");
        }
    }
}

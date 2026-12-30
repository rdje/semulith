//! The registers from `0xE000_E000`, as a program sees them.

use super::*;
use crate::exceptions::{HARD_FAULT, SV_CALL};
use crate::testing::{handler, Machine, M4, RAM, START, TOP};
use crate::{Options, Step};

const BASE: u32 = 0xE000_E000;
const CTRL: u32 = 0x010;
const LOAD: u32 = 0x014;
const VALUE: u32 = 0x018;
const ENABLE: u32 = 0x100;
const DISABLE: u32 = 0x180;
const PEND: u32 = 0x200;
const UNPEND: u32 = 0x280;
const ACTIVE_BITS: u32 = 0x300;
const PRIORITY: u32 = 0x400;
const ICSR: u32 = 0xD04;
const AIRCR: u32 = 0xD0C;
const CCR: u32 = 0xD14;
const SHCSR: u32 = 0xD24;
const CFSR: u32 = 0xD28;
const DEMCR: u32 = 0xDFC;

struct Bench(Machine);

impl Bench {
    fn new(options: Options) -> Self {
        Self(Machine::new(options, &[0xBF00; 8]))
    }

    fn write(&mut self, offset: u32, value: u32) {
        self.0.write(BASE + offset, value);
    }

    fn read(&mut self, offset: u32) -> u32 {
        self.0.read(BASE + offset)
    }

    /// An access of 1, 2 or 4 bytes.
    fn load(&mut self, bytes: u32, offset: u32, privileged: bool) -> Result<u32, Stop> {
        let m = &mut self.0;
        m.cpu
            .read_as(&mut m.memory, bytes, BASE + offset, privileged)
    }

    fn store(&mut self, bytes: u32, offset: u32, value: u32, privileged: bool) -> Result<(), Stop> {
        let m = &mut self.0;
        m.cpu
            .write_as(&mut m.memory, bytes, BASE + offset, value, privileged)
    }
}

/// Every word from 0xE000_E000 to 0xE000_EFFF after a reset, and after all ones and then all zeros have been written to it alone.
#[test]
fn every_register_holds_what_the_manual_gives_it() {
    let options = Options {
        calibration: 0xC000_0123,
        ..M4
    };
    // The address, the value after a reset, after ones, after zeros
    let mut known = vec![
        (0x004, 1, 1, 1), // 40 interrupts are two words
        (0x008, 0, 7, 0),
        (CTRL, 4, 7, 4), // the calibration register says that there is no reference clock, so CLKSOURCE stays 1
        (LOAD, 0, 0xFF_FFFF, 0),
        (0x01C, 0xC000_0123, 0xC000_0123, 0xC000_0123),
        (ENABLE, 0, u32::MAX, u32::MAX),
        (ENABLE + 4, 0, 0xFF, 0xFF),
        (PEND, 0, u32::MAX, u32::MAX),
        (PEND + 4, 0, 0xFF, 0xFF),
        (0xD00, 0x410F_C241, 0x410F_C241, 0x410F_C241),
        // NMI, PendSV and SysTick become pending; the most urgent is the NMI, and nothing is active.
        (ICSR, 1 << 11, 0x9480_2800, 0x9480_2800),
        (0xD08, 0, 0xFFFF_FF80, 0),
        (AIRCR, 0xFA05_0000, 0xFA05_0000, 0xFA05_0000),
        (0xD10, 0, 0x16, 0),
        (CCR, 1 << 9, 0x31B, 0),
        (0xD18, 0, 0x00F0_F0F0, 0),
        (0xD1C, 0, 0xF000_0000, 0),
        (0xD20, 0, 0xF0F0_00F0, 0),
        (SHCSR, 0, 0x7_FD8B, 0),
        (0xD34, 0, u32::MAX, 0),
        (0xD38, 0, u32::MAX, 0),
        (0xD90, 0x800, 0x800, 0x800),
        (0xD94, 0, 7, 0),
        (0xD98, 0, 7, 0),
        (DEMCR, 0, 0x0103_0000, 0),
    ];
    known.extend((0..10).map(|word| (PRIORITY + 4 * word, 0, 0xF0F0_F0F0, 0)));
    // The pair of a region stands at four places. A one in VALID of the first also chooses region 15, of which there is none: it is 7.
    for pair in (0xD9C..=0xDB4).step_by(8) {
        known.push((pair, 0, 0xFFFF_FFE7, 7));
        known.push((pair + 4, 0, 0x173F_FF3F, 0));
    }
    // ID_PFR0 to ID_ISAR4 (Cortex-M4 manual, table 4-1).
    #[rustfmt::skip]
    let features = [
        0x0000_0030, 0x0000_0200, 0x0010_0000, 0x0000_0000, 0x0010_0030, 0x0000_0000, 0x0100_0000, 0x0000_0000,
        0x0114_1110, 0x0211_2000, 0x2123_2231, 0x0111_1131, 0x0131_0132,
    ];
    known.extend((0..).zip(features).map(|(i, x)| (0xD40 + 4 * i, x, x, x)));
    for offset in (0..0x1000).step_by(4) {
        let row = known.iter().find(|row| row.0 == offset);
        let &(_, reset, ones, zeros) = row.unwrap_or(&(offset, 0, 0, 0));
        let mut bench = Bench::new(options);
        assert_eq!(bench.read(offset), reset, "{offset:#x} after a reset");
        bench.write(offset, u32::MAX);
        // These read as the register beside them; and STIR as nothing.
        if matches!(
            offset,
            DISABLE | 0x184 | UNPEND | 0x284 | CFSR | 0xD2C | 0xD30
        ) {
            assert_eq!(bench.read(offset), 0, "{offset:#x} after ones");
            continue;
        }
        assert_eq!(bench.read(offset), ones, "{offset:#x} after ones");
        bench.write(offset, 0);
        assert_eq!(bench.read(offset), zeros, "{offset:#x} after zeros");
    }
}

#[test]
fn the_interrupts_have_a_bit_in_each_register_and_a_byte_of_priority() {
    for number in [0, 1, 31, 32, 39] {
        let mut bench = Bench::new(M4);
        let (word, bit) = (number / 32 * 4, 1 << (number % 32));
        for (on, off) in [(ENABLE, DISABLE), (PEND, UNPEND)] {
            bench.write(on + word, bit);
            let read = [on, off].map(|register| bench.read(register + word));
            assert_eq!(read, [bit; 2], "{number}");
            assert_eq!(bench.read(on + 4 - word), 0, "{number}");
        }
        let exception = 16 + number as u8;
        assert_eq!(bench.0.step(), Step::Exception(exception));
        assert_eq!(bench.read(ACTIVE_BITS + word), bit);
        assert_eq!(bench.read(ACTIVE_BITS + 4 - word), 0);
        bench.write(PEND + word, bit);
        bench.write(UNPEND + word, !bit);
        assert_eq!(bench.read(PEND + word), bit);
        bench.write(UNPEND + word, bit);
        assert_eq!(bench.read(PEND + word), 0);
        bench.write(DISABLE + word, !bit);
        assert_eq!(bench.read(ENABLE + word), bit);
        bench.write(DISABLE + word, bit);
        assert_eq!(bench.read(ENABLE + word), 0);
        assert!(bench.store(1, PRIORITY + number, 0x5A, true).is_ok());
        assert_eq!(bench.0.cpu.priority_of(exception), 0x50);
        assert_eq!(bench.load(1, PRIORITY + number, true), Ok(0x50));
        let shift = 8 * (number % 4);
        assert_eq!(bench.read(PRIORITY + number / 4 * 4), 0x50 << shift);
    }
    // A line that is up keeps its interrupt pending.
    let mut bench = Bench::new(M4);
    bench.0.cpu.drive(&[0b11, 0, 0, 0, 0, 0, 0, 0], false);
    bench.0.cpu.drive(&[0b10, 0, 0, 0, 0, 0, 0, 0], false);
    bench.write(UNPEND, 0b11);
    assert_eq!(bench.read(PEND), 0b10);
}

/// The register ICTR gives the number of words that the interrupts take, less one.
#[test]
fn the_interrupts_are_counted_in_words_of_32() {
    for (interrupts, shown) in [
        (1, 0),
        (32, 0),
        (33, 1),
        (64, 1),
        (65, 2),
        (224, 6),
        (225, 7),
    ] {
        let options = Options { interrupts, ..M4 };
        assert_eq!(Bench::new(options).read(0x004), shown, "{interrupts}");
    }
}

/// A processor with every interrupt that there can be: 240, in eight words of which the last is half full.
#[test]
fn there_can_be_240_interrupts() {
    let mut bench = Bench::new(Options::CORTEX_M4);
    for word in 0..8 {
        bench.write(ENABLE + 4 * word, u32::MAX);
        let all = if word == 7 { 0xFFFF } else { u32::MAX };
        assert_eq!(bench.read(ENABLE + 4 * word), all, "{word}");
    }
    assert_eq!(bench.read(0x004), 7);
    assert!(bench.store(1, PRIORITY + 239, 0xFF, true).is_ok());
    assert_eq!(bench.read(PRIORITY + 236), 0xFF00_0000);
    bench.0.memory.set_word(4 * 255, handler(20) | 1);
    bench.write(0xF00, 239);
    assert_eq!(bench.0.step(), Step::Exception(255));
}

#[test]
fn what_is_smaller_than_a_word_reaches_the_priorities_and_the_marks_alone() {
    let mut bench = Bench::new(M4);
    assert!(bench.store(2, PRIORITY + 2, 0x7060, true).is_ok());
    assert_eq!(bench.read(PRIORITY), 0x7060_0000);
    assert_eq!(bench.load(2, PRIORITY + 2, true), Ok(0x7060));
    assert_eq!(bench.load(1, PRIORITY + 3, true), Ok(0x70));
    assert!(bench.store(1, 0xD23, 0x90, true).is_ok()); // SysTick
    assert_eq!(bench.0.cpu.priority_of(SYS_TICK), 0x90);
    bench.0.cpu.faults = 0x0303_8383; // a 1 stands right above each part
    for (bytes, offset, seen) in [(1, 0, 0x83), (1, 1, 0x83), (1, 2, 0x03), (2, 0, 0x8383)] {
        assert_eq!(bench.load(bytes, CFSR + offset, true), Ok(seen));
    }
    bench.0.cpu.faults = 0x0302_8283;
    assert_eq!(bench.load(1, CFSR + 1, true), Ok(0x82));
    assert_eq!(bench.load(2, CFSR + 2, true), Ok(0x0302));
    assert!(bench.store(1, CFSR + 1, 0x80, true).is_ok());
    assert_eq!(bench.read(CFSR), 0x0302_0283);
    assert!(bench.store(2, CFSR + 2, 0x0100, true).is_ok());
    assert_eq!(bench.read(CFSR), 0x0202_0283);
    assert_eq!(bench.load(1, CFSR + 3, true), Ok(0x02));
    assert!(bench.store(1, CFSR + 3, 0x02, true).is_ok());
    assert_eq!(bench.read(CFSR), 0x0002_0283);
    for offset in [
        0x004, LOAD, ENABLE, 0x3FC, 0x4F0, 0xD04, 0xD14, SHCSR, 0xD2C, 0xD94,
    ] {
        for bytes in [1, 2] {
            assert_eq!(bench.load(bytes, offset, true), Err(Stop::Unpredictable));
            let stored = bench.store(bytes, offset, 0, true);
            assert_eq!(stored, Err(Stop::Unpredictable), "{offset:#x}");
        }
    }
}

#[test]
fn a_program_without_privilege_may_at_most_trigger_an_interrupt() {
    let refused = |offset| Stop::Fault(Fault::DataBus(BASE + offset));
    let mut bench = Bench::new(M4);
    for offset in [0, ENABLE, PRIORITY, CCR, 0xF00] {
        assert_eq!(bench.load(4, offset, false), Err(refused(offset)));
        assert_eq!(bench.store(4, offset, 1, false), Err(refused(offset)));
    }
    bench.write(CCR, 1 << 1); // USERSETMPEND
    assert_eq!(bench.store(4, ENABLE, 1, false), Err(refused(ENABLE)));
    assert_eq!(bench.load(4, 0xF00, false), Err(refused(0xF00)));
    assert_eq!(bench.store(4, 0xF00, 33, false), Ok(()));
    assert_eq!([bench.read(PEND), bench.read(PEND + 4)], [0, 0b10]);
    // Interrupts that this processor does not have cannot be triggered.
    bench.write(UNPEND + 4, 0b10);
    for number in [40, 64, 0x1FF] {
        bench.write(0xF00, number);
    }
    assert_eq!([bench.read(PEND), bench.read(PEND + 4)], [0, 0]);
    // The other registers of the bus are not modelled: they read as zero, and a write is lost.
    let mut m = Machine::new(M4, &[]);
    for addr in [
        0xE000_0000,
        0xE000_1000,
        0xE000_2000,
        0xE004_2000,
        0xE00F_FFFC,
    ] {
        m.write(addr, u32::MAX);
        assert_eq!(m.read(addr), 0);
        let user = m.cpu.read_as(&mut m.memory, 4, addr, false);
        assert_eq!(user, Err(Stop::Fault(Fault::DataBus(addr))));
    }
}

#[test]
fn the_interrupt_state_shows_what_waits_and_what_runs() {
    let mut bench = Bench::new(M4);
    // Bits that set and bits that clear; a one in VECTPENDING or RETTOBASE does nothing.
    bench.write(ICSR, 1 << 28 | 1 << 26 | 0x3F_FFFF);
    let waits = 1 << 28 | 1 << 26 | 1 << 23 | 14 << 12 | 1 << 11;
    assert_eq!(bench.read(ICSR), waits);
    bench.write(ICSR, 1 << 27);
    assert_eq!(bench.read(ICSR), 1 << 26 | 1 << 23 | 15 << 12 | 1 << 11);
    bench.write(ICSR, 1 << 25);
    assert_eq!(bench.read(ICSR), 1 << 11);
    // An interrupt that waits, switched off: it is shown as pending, and as nothing that will begin.
    bench.write(PEND, 1);
    assert_eq!(bench.read(ICSR), 1 << 22 | 1 << 11);
    bench.write(ENABLE, 1);
    assert_eq!(bench.read(ICSR), 1 << 23 | 1 << 22 | 16 << 12 | 1 << 11);
    assert_eq!(bench.0.step(), Step::Exception(16));
    assert_eq!(bench.read(ICSR), 1 << 11 | 16);
    // RETTOBASE is 0 when another one is active below.
    bench.write(ICSR, 1 << 31);
    assert_eq!(bench.0.step(), Step::Exception(NMI));
    assert_eq!(bench.read(ICSR), 2);
}

#[test]
fn a_program_can_change_what_is_active_and_what_waits() {
    let mut bench = Bench::new(M4);
    let fields = [ACTIVE.as_slice(), &PENDING, &ENABLED].concat();
    assert_eq!(
        fields.iter().fold(0, |all, field| all | 1 << field.0),
        0x7_FD8B
    );
    for (i, &(bit, number)) in fields.iter().enumerate() {
        bench.write(SHCSR, 1 << bit);
        assert_eq!(bench.read(SHCSR), 1 << bit);
        let set = match i {
            0..=6 => &bench.0.cpu.active,
            7..=10 => &bench.0.cpu.pending,
            _ => &bench.0.cpu.enabled,
        };
        assert!(set.has(number), "{bit}");
    }
    // The bits, by the table of §B3.2.13
    let named = |fields: &[(u32, u8)]| fields.to_vec();
    let active = [(0, 4), (1, 5), (3, 6), (7, 11), (8, 12), (10, 14), (11, 15)];
    assert_eq!(named(&ACTIVE), active);
    assert_eq!(named(&PENDING), [(12, 6), (13, 4), (14, 5), (15, 11)]);
    assert_eq!(named(&ENABLED), [(16, 4), (17, 5), (18, 6)]);
    // A call that waits begins, and one that is active holds others back.
    bench.write(SHCSR, 1 << 15);
    assert_eq!(bench.0.step(), Step::Exception(SV_CALL));
    assert_eq!(bench.read(SHCSR), 1 << 7);
}

#[test]
fn the_key_opens_the_reset_and_the_groups() {
    let mut bench = Bench::new(M4);
    bench.write(AIRCR, 0x05FB_0704);
    assert!(!bench.0.cpu.reset_requested());
    assert_eq!(bench.read(AIRCR), 0xFA05_0000);
    bench.write(AIRCR, 0x05FA_0503); // the bits beside it are for a debugger
    assert!(!bench.0.cpu.reset_requested());
    assert_eq!(bench.read(AIRCR), 0xFA05_0500);
    bench.write(AIRCR, 0x05FA_0004);
    bench.write(AIRCR, 0x05FA_0000);
    assert!(bench.0.cpu.reset_requested());
}

#[test]
fn the_monitor_is_switched_on_and_made_to_wait_in_its_own_register() {
    let mut bench = Bench::new(M4);
    bench.write(DEMCR, 1 << 17);
    assert_eq!(bench.read(DEMCR), 1 << 17);
    assert_eq!(bench.0.step(), Step::Instruction); // it is not switched on
    bench.write(DEMCR, 1 << 24 | 1 << 17 | 1 << 16);
    assert_eq!(bench.read(DEMCR), 1 << 24 | 1 << 17 | 1 << 16);
    assert_eq!(bench.0.step(), Step::Exception(DEBUG_MONITOR));
    assert_eq!(bench.read(DEMCR), 1 << 24 | 1 << 16);
    bench.write(DEMCR, 0);
    assert_eq!((bench.read(DEMCR), bench.0.step()), (0, Step::Instruction));
}

#[test]
fn the_timer_counts_cycles_or_ticks_and_interrupts() {
    let mut bench = Bench::new(M4);
    bench.write(LOAD, 9);
    bench.write(VALUE, 1);
    bench.write(CTRL, 0b111);
    bench.0.cpu.pass(1);
    assert_eq!(bench.read(VALUE), 9);
    bench.0.cpu.reference_ticks(5);
    assert_eq!(bench.read(VALUE), 9); // it counts cycles
    bench.0.run(3); // three NOPs
    assert_eq!(bench.read(VALUE), 6);
    bench.0.cpu.pass(6);
    assert_eq!((bench.read(ICSR) >> 26 & 1, bench.0.cpu.cycles()), (1, 10));
    assert_eq!(bench.0.step(), Step::Exception(SYS_TICK));
    assert_eq!(bench.read(CTRL), 1 << 16 | 0b111);
    assert_eq!(bench.read(CTRL), 0b111);
    // The other clock, and no interrupt
    let mut bench = Bench::new(M4);
    bench.write(LOAD, 9);
    bench.write(CTRL, 0b001);
    bench.0.cpu.pass(100);
    assert_eq!(bench.read(VALUE), 0);
    bench.0.cpu.reference_ticks(4);
    assert_eq!(bench.read(VALUE), 6);
    bench.0.cpu.reference_ticks(6);
    assert_eq!((bench.read(ICSR), bench.read(CTRL)), (1 << 11, 1 << 16 | 1));
    bench.write(CTRL, 0b011);
    bench.0.cpu.reference_ticks(10);
    assert_eq!(bench.0.step(), Step::Exception(SYS_TICK));
    assert!(bench.0.cpu.timer().counts_references());
}

/// The registers are reached by ordinary instructions, and a wrong size is an instruction without a meaning.
#[test]
fn a_program_reaches_the_registers() {
    // LDR r0, [r1]; STR r2, [r1]; LDR r0, [r1]; LDRB r0, [r1]
    let mut m = Machine::new(M4, &[0x6808, 0x600A, 0x6808, 0x7808]);
    (m.cpu.low[1], m.cpu.low[2]) = (BASE + 0xD08, RAM);
    m.run(3);
    assert_eq!(m.cpu.low[0], RAM);
    assert!(m.memory.accesses.is_empty());
    m.memory.set_word(RAM + 12, handler(3) | 1);
    assert_eq!(m.step(), Step::Exception(HARD_FAULT));
    assert_eq!((m.cpu.unpredictable(), m.read(BASE + CFSR)), (1, 1 << 16));
    assert_eq!(m.memory.word(TOP - 8), START + 6);
    // Not even a word may lie between two of them (Cortex-M4 manual, §3.4.3), from either side.
    for addr in [BASE + 0xD09, 0xE00F_FFFE, 0xDFFF_FFFE] {
        let mut m = Machine::new(M4, &[0x6808]);
        m.cpu.low[1] = addr;
        assert_eq!(m.step(), Step::Exception(HARD_FAULT), "{addr:#x}");
        assert_eq!(m.cpu.unpredictable(), 1);
    }
}

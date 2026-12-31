//! The devices at their places, without a program: who answers where, who is reset with what, who runs from which clock, and which line is whose.
use super::*;
use semulith_core::env::{Environment, Failure, Request, Response};

const PSM_OFF: u32 = 0x4001_8004;
const PSM_WDSEL: u32 = 0x4001_8008;
const RESETS: u32 = 0x4002_0000;
const WAKE: [u32; 2] = [0x4001_00AC, 0x4001_00B0];
const PERI_CTRL: u32 = 0x4001_0048;
const XOSC: u32 = 0x4004_8000;
const UART: [u32; 2] = [0x4007_0000, 0x4007_8000];
const TIMER: [u32; 2] = [0x400B_0000, 0x400B_8000];
const WATCHDOG: u32 = 0x400D_8000;
const TICKS: u32 = 0x4010_8000;
const SIO: u32 = 0xD000_0000;
const TIMERAWL: u32 = 0x28;
const MTIME: u32 = SIO + 0x1B0;

/// A register of each device that keeps what is written, with a value that fits.
const KEEPS: [(u32, u32); 23] = [
    (TIMER[0] + 0x40, 1),
    (TIMER[1] + 0x40, 2),
    (0x400E_8018, 3),     // PHASE of the ring oscillator
    (0x4000_8004, 4),     // SYSCFG
    (0x4001_008C, 5),     // CLOCKS
    (PSM_WDSEL, 6),       // PSM
    (RESETS + 4, 7),      // RESETS
    (0x4002_8004, 8),     // IO_BANK0
    (0x4003_0014, 9),     // IO_QSPI
    (0x4003_8004, 10),    // PADS_BANK0
    (0x4004_0004, 11),    // PADS_QSPI
    (XOSC + 0xC, 12),     // XOSC
    (0x4005_0008, 13),    // PLL_SYS
    (0x4005_8008, 14),    // PLL_USB
    (UART[0] + 0x24, 15), // UART0
    (UART[1] + 0x24, 16), // UART1
    (0x400C_8014, 20),    // XIP
    (0x400D_0014, 17),    // QMI
    (WATCHDOG + 0xC, 18), // WATCHDOG
    (0x400E_0804, 19),    // BOOTRAM
    (TICKS + 0x1C, 21),   // TICKS
    (SIO + 0x10, 22),     // SIO
    (0x2000_0040, 23),    // a memory
];

/// What each of them has after a reset, in the same order. A memory keeps what it has, and a pad its latch, unless the power was off (§9.7).
fn fresh() -> Vec<u32> {
    let mut bench = Bench::bare();
    KEEPS.map(|(addr, _)| bench.get(addr)).to_vec()
}

/// What a pad whose latch is open has after a reset of its bank. It stays open.
fn without_latch(addr: u32, fresh: u32) -> u32 {
    if matches!(addr, 0x4003_8004 | 0x4004_0004) {
        return fresh & !(1 << 8);
    }
    fresh
}

/// A chip where each of them was written.
fn written() -> Bench {
    let mut bench = Bench::bare();
    KEEPS
        .iter()
        .for_each(|(addr, value)| bench.put(*addr, *value));
    bench
}

/// Table 6: each device is at its own place, and the others have no model or are not there.
#[test]
fn every_place_behind_the_bridge() {
    let mut bench = written();
    for (addr, value) in KEEPS {
        assert_eq!(bench.get(addr), value, "{addr:#x}");
    }
    assert_eq!(bench.get(0x4000_0000) & 0x0FFF_FFFF, 0x0000_4927, "CHIP_ID");
    assert_eq!(bench.get(0x4016_0000), 1, "TBMAN");
    let missing = [
        0x0C, 0x0D, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x18, 0x1E, 0x1F, 0x20, 0x24, 0x25, 0x26,
        0x27, 0x28, 0x29, 0x2A, 0x2B,
    ];
    let nothing = [0x22, 0x23, 0x2D, 0x2E, 0x2F];
    for place in 0..0x30 {
        let (none, before) = (Notes::default(), bench.chip.notes());
        let answer = bench.load(0x4000_0000 + 0x8000 * place, AccessWidth::W);
        let (now, is_fault) = (bench.chip.notes(), answer == Err(Failure::AccessFault));
        let note = Notes {
            unmodelled: now.unmodelled - before.unmodelled,
            unmapped: now.unmapped - before.unmapped,
            ..none
        };
        let expected = match (missing.contains(&place), nothing.contains(&place)) {
            (true, _) => (
                true,
                Notes {
                    unmodelled: 1,
                    ..none
                },
            ),
            (_, true) => (
                true,
                Notes {
                    unmapped: 1,
                    ..none
                },
            ),
            _ => (false, none),
        };
        assert_eq!((is_fault, note), expected, "{place:#x}");
    }
}

/// §2.2: the last byte of each region is in it, and the one behind it is not.
#[test]
fn where_the_regions_end() {
    let is_there = |addr: u32| {
        let mut bench = Bench::bare();
        let _ = bench.load(addr, AccessWidth::B);
        bench.chip.notes().unmapped == 0
    };
    for last in [0x7FFF, 0x2008_1FFF, 0x506F_FFFF, 0xD003_FFFF] {
        assert_eq!([last, last + 1].map(is_there), [true, false], "{last:#x}");
    }
    assert_eq!(
        [
            0x0FFF_FFFF,
            0x1000_0000,
            0x1FFF_FFFF,
            0x2000_0000,
            0x3FFF_FFFF,
            0x4000_0000,
            0x4FFF_FFFF,
            0x5000_0000
        ]
        .map(is_there),
        [false, true, true, true, false, true, false, true]
    );
    let mut bench = Bench::bare();
    bench.connect();
    assert_eq!(
        bench.get(0x1000_0000),
        bench.get(0x1000_0000 + 0x400_0000),
        "the first word, through the cache and past it"
    );
    // a byte at the first place of the memories is not one of the flash memory's
    let mut bench =
        Bench::new("main: li t0, 0x20000000; li a0, 0x5A; sb a0, (t0); lbu a1, (t0)\nend: j end");
    bench.until(0, "end");
    assert_eq!(
        (bench.x(0, A1), bench.chip.notes()),
        (0x5A, Notes::default())
    );
    // what the image of the ROM does not have reads 0
    let mut bench = Bench::bare();
    assert_eq!(bench.get(0x7F00), 0);
}

/// §4.2: which memory has a word, by the note of an access while that one is powered down.
#[test]
fn which_memory_has_a_word() {
    let mut bench = Bench::bare();
    // SRAM0 to SRAM3 take turns, and SRAM4 to SRAM7 behind them; SRAM8 and SRAM9 have 4 KiB each
    let words = [
        (0x2000_0000, 0),
        (0x2000_0004, 1),
        (0x2000_0008, 2),
        (0x2000_000C, 3),
        (0x2000_0010, 0),
        (0x2003_FFFC, 3),
        (0x2004_0000, 4),
        (0x2004_0004, 5),
        (0x2004_0008, 6),
        (0x2007_FFFC, 7),
        (0x2008_0000, 8),
        (0x2008_0FFC, 8),
        (0x2008_1000, 9),
        (0x2008_1FFC, 9),
    ];
    for bank in 0..10 {
        bench.put(0x4000_8010, 1 << bank);
        for (addr, own) in words {
            let before = bench.chip.notes().powered_down;
            bench.get(addr);
            assert_eq!(
                bench.chip.notes().powered_down - before,
                u64::from(bank == own),
                "{addr:#x} without {bank}"
            );
        }
    }
}

/// What a processor fetched is told in one word, the first half lowest, and a load is not one of them.
#[test]
fn the_word_of_an_instruction() {
    let mut bench = Bench::bare();
    bench.put(0x2000_0000, 0x1234_4108);
    let mut bus = bench.bus(true);
    let mut asks = |request| bus.request(request).unwrap();
    asks(Request::Load {
        addr: 0x2000_0000,
        width: AccessWidth::W,
    });
    assert_eq!(bus.word(), None);
    let mut asks = |request| bus.request(request).unwrap();
    assert_eq!(
        asks(Request::FetchParcel { addr: 0x2000_0000 }),
        Response::FetchParcel(0x4108)
    );
    assert_eq!(bus.word(), Some(0x4108));
    bus.request(Request::FetchParcel { addr: 0x2000_0002 })
        .unwrap();
    assert_eq!(bus.word(), Some(0x1234_4108));
}

/// §4.4.6: the three queues have a second place on the faster bus, where no other access makes them wait.
#[test]
fn the_queues_at_their_second_place() {
    const AUX: u32 = 0x5050_0000;
    let mut bench = Bench::bare();
    bench.connect();
    bench.put(0x400C_8014, 0x100);
    bench.put(0x400C_8018, 3);
    bench.pass(4_000);
    assert_eq!(bench.get(AUX), 0x0203_0001);
    assert_eq!(bench.load(AUX, AccessWidth::H), Ok(0x0405));
    bench.pass(4_000);
    assert_eq!(bench.load(AUX + 3, AccessWidth::B), Ok(0x0A));
    // the command to read (03h) with its address, sent and heard by hand
    bench.put(0x400D_0000, 1 << 22 | 1 << 2 | 1);
    for frame in [0x10_0003, 0x10_0000, 0x10_0001, 0x10_0004, 0, 0] {
        bench.put(AUX + 4, frame);
        bench.pass(100);
    }
    assert_eq!([0; 2].map(|_| bench.get(AUX + 8)), [5, 4]);
    let before = bench.chip.notes();
    assert_eq!(
        bench.load(AUX + 12, AccessWidth::W),
        Err(Failure::AccessFault)
    );
    assert_eq!(bench.chip.notes().unmapped, before.unmapped + 1);
}

/// §7.5: each bit of the reset controller resets its own device and no other, and that one answers with 0 as long as it is held.
#[test]
fn each_device_is_reset_by_its_own_bit() {
    let fresh = fresh();
    let bits = [
        (0x4000_8004, 20),
        (0x4002_8004, 6),
        (0x4003_0014, 7),
        (0x4003_8004, 9),
        (0x4004_0004, 10),
        (0x4005_0008, 14),
        (0x4005_8008, 15),
    ];
    let more = [
        (TIMER[0] + 0x40, 23),
        (TIMER[1] + 0x40, 24),
        (UART[0] + 0x24, 26),
        (UART[1] + 0x24, 27),
    ];
    for (own, bit) in bits.into_iter().chain(more) {
        let mut bench = written();
        bench.put(RESETS, 1 << bit);
        let held = bench.chip.notes().held;
        assert_eq!(
            (bench.get(own), bench.chip.notes().held),
            (0, held + 1),
            "{own:#x}"
        );
        bench.put(RESETS, 0);
        for ((addr, value), fresh) in KEEPS.into_iter().zip(&fresh) {
            assert_eq!(
                bench.get(addr),
                if addr == own {
                    without_latch(addr, *fresh)
                } else {
                    value
                },
                "{addr:#x} after a reset of {own:#x}"
            );
        }
    }
}

/// §7.4: a part that the power-on state machine puts into reset takes those with it that come later, and none that comes before.
#[test]
fn a_part_takes_the_later_ones_with_it() {
    let fresh = fresh();
    // PROC_COLD, the ring, the crystal, the reset controller with all that it holds, the clocks, the boot RAM, the flash memory, and the processors' block
    let steps: [(u32, &[u32]); 8] = [
        (0, &[]),
        (2, &[0x400E_8018]),
        (3, &[XOSC + 0xC]),
        (4, &[RESETS + 4]),
        (5, &[0x4001_008C, TICKS + 0x1C]),
        (9, &[0x400E_0804]),
        (20, &[0x400C_8014, 0x400D_0014]),
        (21, &[SIO + 0x10]),
    ];
    let stays = [PSM_WDSEL, WATCHDOG + 0xC, 0x2000_0040];
    for (from, (bit, _)) in steps.into_iter().enumerate() {
        let mut bench = written();
        bench.put(PSM_OFF, 3 << 23 | 1 << bit);
        bench.pass(3);
        bench.put(PSM_OFF, 3 << 23);
        bench.settle();
        for ((addr, value), fresh) in KEEPS.into_iter().zip(&fresh) {
            let own = steps
                .iter()
                .position(|(_, registers)| registers.contains(&addr));
            // what has no step of its own is a device that the reset controller holds
            let is_reset = !stays.contains(&addr) && own.unwrap_or(3) >= from;
            assert_eq!(
                bench.get(addr),
                if is_reset {
                    without_latch(addr, *fresh)
                } else {
                    value
                },
                "{addr:#x} after {bit}"
            );
        }
    }
}

/// A processor that is reset alone (as a program does it with the second one) leaves everything else as it is.
#[test]
fn a_processor_alone() {
    let mut bench = written();
    bench.put(PSM_OFF, 0);
    bench.pass(8);
    bench.put(PSM_OFF, 1 << 24);
    bench.pass(8);
    for (addr, value) in KEEPS {
        assert_eq!(
            bench.get(addr),
            if addr == PSM_OFF { 1 << 24 } else { value },
            "{addr:#x}"
        );
    }
}

/// The ring oscillator begins anew at its first speed, although nothing else has changed that the clocks could notice.
#[test]
fn the_first_clock_after_a_reset() {
    let mut bench = Bench::new("main: j main");
    bench.until(0, "main");
    let first = bench.chip.frequency(Clock::Sys);
    bench.put(0x400E_8014, 0xAA00 + 24);
    bench.pass(1);
    assert_ne!(bench.chip.frequency(Clock::Sys), first);
    bench.put(PSM_WDSEL, 0x1FF_FFFF);
    bench.put(WATCHDOG, 1 << 31);
    while bench.chip.is_out(0) {
        bench.step();
    }
    bench.until(0, "main");
    assert_eq!(bench.chip.frequency(Clock::Sys), first);
}

/// §8.3: the counter of the ring oscillator goes down with its clock.
#[test]
fn the_counter_of_the_ring() {
    let mut bench = Bench::bare();
    bench.put(0x400E_8024, 1000);
    bench.pass(100);
    let left = bench.get(0x400E_8024);
    assert!((850..=905).contains(&left), "{left}");
}

/// While the state machine holds them, the flash memory and the processors' block read 0, and each access is noted. A transfer that was under
/// way is over.
#[test]
fn what_the_state_machine_holds() {
    let mut bench = Bench::bare();
    bench.connect();
    assert_ne!(bench.get(0x1400_0100), 0);
    assert!(bench.chip.rest.busy > 0);
    bench.put(PSM_OFF, 3 << 23 | 1 << 20);
    assert_eq!(bench.chip.rest.busy, 0);
    for (n, addr) in (1..).zip([0x1000_0100, 0x400C_8000, 0x400D_0000, 0x5050_0000, SIO]) {
        assert_eq!(
            (bench.get(addr), bench.chip.notes().held),
            (0, n),
            "{addr:#x}"
        );
    }
    let frames = bench.outside.frames;
    bench.put(0x1400_0100, 1);
    assert_eq!((bench.outside.frames, bench.chip.notes().held), (frames, 6));
}

/// The pin `RUN` takes everything back, and the watchdog only what the two registers name.
#[test]
fn the_pin_and_the_watchdog() {
    let fresh = fresh();
    let mut bench = written();
    bench.chip.set_run(false);
    bench.pass(1);
    assert_eq!(bench.chip.cycles(), bench.outside.cycles);
    bench.chip.set_run(true);
    bench.settle();
    for ((addr, value), fresh) in KEEPS.into_iter().zip(&fresh) {
        assert_eq!(
            bench.get(addr),
            if addr == 0x2000_0040 { value } else { *fresh },
            "{addr:#x}"
        );
    }
    let mut bench = written();
    bench.put(PSM_WDSEL, 1 << 21);
    bench.put(RESETS + 4, 1 << 24);
    bench.put(WATCHDOG, 1 << 31);
    bench.pass(8);
    assert_eq!(bench.get(RESETS), 1 << 24);
    let ours = [
        SIO + 0x10,
        TIMER[1] + 0x40,
        TIMER[0] + 0x40,
        0x400C_8014,
        0x4001_008C,
        WATCHDOG + 0xC,
    ];
    assert_eq!(ours.map(|addr| bench.get(addr)), [0, 0, 1, 20, 5, 18]);
}

/// What the block of the ticks brings in 300 cycles, one for every three: to the two timers and to that of the RISC-V processors.
fn ticks(bench: &mut Bench) -> [u32; 3] {
    let count = |bench: &mut Bench| {
        [TIMER[0] + TIMERAWL, TIMER[1] + TIMERAWL, MTIME].map(|addr| bench.get(addr))
    };
    for at in [0x18, 0x24, 0x3C] {
        bench.put(TICKS + at + 4, 3);
        bench.put(TICKS + at, 1);
    }
    let before = count(bench);
    bench.pass(300);
    let after = count(bench);
    [0, 1, 2].map(|n| after[n] - before[n])
}

/// §8.1.7: a device whose clock is switched off stands, and only that one.
#[test]
fn the_gates_of_the_clocks() {
    let timers = |word: usize, bit: u32| {
        let mut bench = Bench::bare();
        bench.put(WAKE[word], !(1 << bit));
        ticks(&mut bench)
    };
    assert_eq!(ticks(&mut Bench::bare()), [100; 3]);
    assert_eq!(timers(0, 31), [100, 100, 0]);
    assert_eq!(timers(1, 17), [0; 3]);
    assert_eq!(timers(1, 19), [0, 100, 100]);
    assert_eq!(timers(1, 20), [100, 0, 100]);
    assert_eq!(
        [(0, 30), (1, 16), (1, 18), (1, 21), (1, 29)].map(|(word, bit)| timers(word, bit)),
        [[100; 3]; 5]
    );
    // a serial port needs two clocks to send
    let sends = |bit: u32| {
        let mut bench = Bench::bare();
        bench.put(PERI_CTRL, 1 << 11);
        bench.put(WAKE[1], !(1 << bit));
        for uart in UART {
            bench.put(uart + 0x24, 1);
            bench.put(uart + 0x2C, 0x60);
            bench.put(uart + 0x30, 0x301);
            bench.put(uart, 0x55);
        }
        bench.pass(400);
        UART.map(|uart| bench.get(uart + 0x18) >> 3 & 1)
    };
    assert_eq!(
        [21, 22, 23, 24, 25, 26].map(sends),
        [[0, 0], [1, 0], [1, 0], [0, 1], [0, 1], [0, 0]]
    );
    // and the interface of the flash memory one, for what it does by itself
    let streams = |bit: u32| {
        let mut bench = Bench::bare();
        bench.connect();
        bench.put(WAKE[1], !(1 << bit));
        bench.put(0x400C_8018, 5);
        bench.pass(4_000);
        bench.get(0x400C_8018)
    };
    assert_eq!([28, 29, 30].map(streams), [3, 5, 3]);
}

/// A timer that is held in reset does not count, and neither does that of the processors while their block is.
#[test]
fn what_is_held_does_not_count() {
    let mut bench = Bench::bare();
    ticks(&mut bench);
    bench.put(RESETS, 1 << 23);
    bench.pass(300);
    bench.put(RESETS, 0);
    let [first, second] = TIMER.map(|timer| bench.get(timer + TIMERAWL));
    assert!(first < 3 && second >= 200, "{first} {second}");
    let mut bench = Bench::bare();
    ticks(&mut bench);
    bench.put(PSM_OFF, 3 << 23 | 1 << 21);
    bench.pass(300);
    bench.put(PSM_OFF, 3 << 23);
    while bench.chip.rest.out & psm::SIO == 0 {
        bench.pass(1);
    }
    assert!(bench.get(MTIME) < 3);
}

/// Table 95: each source has its own number, and those of the pins come only to the processor that asked.
#[test]
fn every_interrupt_has_its_number() {
    let lines = |bench: &Bench| [0, 1].map(|which| bench.chip.rest.interrupts(which));
    let timers = TIMER
        .into_iter()
        .zip([0, 4])
        .flat_map(|(timer, first)| (0..4).map(move |n| (timer + 0x44, 1 << n, first + n, 3)));
    let others = [
        (0x4002_8260, 1, 21, 1),
        (0x4002_82A8, 1, 21, 2),
        (0x4003_0220, 1, 23, 1),
        (0x4003_022C, 1, 23, 2),
        (0x4001_00CC, 1, 30, 3),
        (0x4005_0018, 1, 42, 3),
        (0x4005_8018, 1, 43, 3),
    ];
    let mut bench = Bench::bare();
    for (force, value, number, who) in timers.chain(others) {
        assert_eq!(lines(&bench), [0; 2]);
        bench.put(force, value);
        assert_eq!(
            lines(&bench),
            [1, 2].map(|bit| u64::from(who & bit != 0) << number),
            "{force:#x} {value}"
        );
        bench.put(force, 0);
    }
    // the serial ports, once a character has left
    bench.put(PERI_CTRL, 1 << 11);
    for (uart, number) in UART.into_iter().zip([33, 34]) {
        bench.put(uart + 0x24, 1);
        bench.put(uart + 0x38, 1 << 5);
        bench.put(uart + 0x30, 0x301);
        bench.put(uart, 0x55);
        bench.pass(400);
        assert_eq!(lines(&bench), [1 << number; 2]);
        bench.put(uart + 0x38, 0);
    }
    // the timer of the processors has a line of its own to each of them, beside its number
    let own = |bench: &Bench| [0, 1].map(|which| bench.chip.rest.inputs(which).machine_timer);
    assert_eq!((lines(&bench), own(&bench)), ([0; 2], [false; 2]));
    bench.put(SIO + 0x1BC, 0);
    bench.put(SIO + 0x1B8, 0);
    assert_eq!((lines(&bench), own(&bench)), ([1 << 29, 0], [true, false]));
}

/// §8.1: the clocks follow their sources, also when one of those begins, ends, or is reset by itself.
#[test]
fn the_clocks_follow_their_sources() {
    let hz = |bench: &Bench, clock| bench.chip.frequency(clock);
    let mut bench = Bench::bare();
    bench.chip.rest.made.clocks_in = [Some(5_000_000), Some(7_000_000)];
    // the crystal, and from it 48 MHz of the second PLL
    bench.put(XOSC + 0xC, 1);
    bench.put(XOSC, 0xFA_BAA0);
    assert_eq!(bench.chip.rest.wiring.crystal, None);
    while bench.get(XOSC + 4) >> 31 == 0 {
        bench.pass(1);
    }
    assert_eq!(bench.chip.rest.wiring.crystal, Some(CRYSTAL));
    for (pll, multiplier) in [(0x4005_0000, 125), (0x4005_8000, 120)] {
        bench.put(pll + 8, multiplier);
        bench.put(pll + 4, 0);
        bench.put(pll + 0xC, 6 << 16 | 5 << 12);
    }
    bench.put(0x4001_0060, 1 << 11);
    bench.pass(20_000);
    assert_eq!(hz(&bench, Clock::Usb), Some(48_000_000));
    bench.put(0x4001_0060, 1 << 11 | 1 << 5);
    bench.pass(20);
    assert_eq!(hz(&bench, Clock::Usb), Some(50_000_000));
    // the two pins for clocks: GPIO20 and GPIO22, once they have that function
    for (source, pin, rate) in [(4, 20, 5_000_000), (5, 22, 7_000_000)] {
        bench.put(0x4001_0060, 1 << 11 | source << 5);
        bench.pass(20);
        assert_eq!(hz(&bench, Clock::Usb), None);
        bench.put(0x4002_8004 + 8 * pin, 9);
        bench.pass(20);
        assert_eq!(hz(&bench, Clock::Usb), Some(rate));
    }
    // the system's clock from the first PLL, which the reset controller stops
    bench.put(0x4001_003C, 0);
    bench.pass(20);
    bench.put(0x4001_003C, 1);
    bench.pass(20);
    assert_eq!(hz(&bench, Clock::Sys), Some(50_000_000));
    bench.put(RESETS, 1 << 14);
    assert_eq!(hz(&bench, Clock::Sys), None);
    // while it stands, a step is a microsecond
    let before = bench.outside.time;
    bench.pass(10);
    assert_eq!(bench.outside.time - before, 10_000_000);
}

/// Another clock keeps its place within a cycle when the system's clock changes, and loses nothing over a long time.
#[test]
fn a_clock_beside_the_systems() {
    let mut rate = Rate { hz: 12, part: 0 };
    assert_eq!([(); 5].map(|()| rate.turns(5, 150)), [0, 0, 1, 0, 1]);
    assert_eq!(rate.part, 0);
    rate.turns(5, 150);
    rate.rebase(150, 300);
    assert_eq!(rate.part, 120);
    rate.rebase(300, 12);
    assert_eq!(rate.part, 4);
}

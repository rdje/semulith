//! The pins and what stands behind them, without a program: each function at its pin, each level where it belongs, and the lines of the flash memory.
use super::*;

const IO: u32 = 0x4002_8000;
const PADS: u32 = 0x4003_8004;
const PADS_FLASH: u32 = 0x4004_0004;
const SIO: u32 = 0xD000_0000;
const UART: [u32; 2] = [0x4007_0000, 0x4007_8000];
/// A pad that is open and can be heard, without a pull, with one to the low level, and with one to the high level.
const OPEN: u32 = 0x52;
const DOWN: u32 = 0x56;
const UP: u32 = 0x5A;

/// Every pin has the function `function`, and its pad is `pad`.
fn pins(function: u32, pad: u32) -> Bench {
    let mut bench = Bench::bare();
    for pin in 0..48 {
        bench.put(IO + 4 + 8 * pin, function);
        bench.put(PADS + 4 * pin, pad);
    }
    bench
}

/// What a program reads of the pins, those of the flash memory in the upper byte of the second word.
fn inputs(bench: &mut Bench) -> u64 {
    u64::from(bench.get(SIO + 8)) << 32 | u64::from(bench.get(SIO + 4))
}

/// Table 645, function 5: each bit of the processors' block is at its own pin, once it is enabled. Nothing else shows at the pin for a moment.
#[test]
fn every_pin_goes_out() {
    let mut bench = pins(5, DOWN);
    assert_eq!(bench.chip.levels(), Levels::default());
    for pin in 0..48 {
        let (half, bit) = (pin / 32 * 4, 1 << (pin % 32));
        let own = 1_u64 << pin;
        bench.put(SIO + 0x18 + half, bit);
        assert_eq!(bench.chip.levels(), Levels::default(), "{pin}");
        let waves = bench.outside.waves.len();
        bench.put(SIO + 0x38 + half, bit);
        let high = Levels {
            driven: own,
            pulled: 0,
            high: own,
        };
        assert_eq!(
            (bench.chip.levels(), bench.outside.waves.len()),
            (high, waves + 1),
            "{pin}"
        );
        // the outside has seen the right level from the first moment
        assert_eq!(
            bench.outside.waves.last().map(|(_, last)| *last),
            Some(high)
        );
        bench.pass(3);
        // it hears itself
        assert_eq!(inputs(&mut bench) & 0xFFFF_FFFF_FFFF, own);
        bench.put(SIO + 0x20 + half, bit);
        assert_eq!(bench.chip.levels(), Levels { high: 0, ..high });
        bench.put(SIO + 0x40 + half, bit);
        assert_eq!(bench.chip.levels(), Levels::default());
    }
}

/// A level from outside is at the pin at once, and a program reads it two cycles later, or at once if it wants to (§12.15.2).
#[test]
fn every_pin_comes_in() {
    let mut bench = pins(5, DOWN);
    let before = inputs(&mut bench);
    for pin in 0..48 {
        let own = 1_u64 << pin;
        for bypass in [0, own, !own] {
            bench.put(0x4000_8004, bypass as u32);
            bench.put(0x4000_8008, (bypass >> 32) as u32);
            bench.outside.levels = Levels {
                driven: own,
                pulled: 0,
                high: own,
            };
            let seen = [(); 4].map(|()| {
                bench.step();
                inputs(&mut bench)
            });
            let late = if bypass == own { before | own } else { before };
            assert_eq!(
                seen,
                [late, late, before | own, before | own],
                "{pin} {bypass:#x}"
            );
            assert_eq!(
                bench.chip.levels(),
                Levels {
                    driven: 0,
                    pulled: 0,
                    high: own
                }
            );
            bench.outside.levels = Levels::default();
            bench.pass(4);
            assert_eq!(inputs(&mut bench), before);
        }
    }
    // the chip has seen it before a program looks
    bench.pass(4);
    bench.outside.levels = Levels {
        driven: 2,
        pulled: 0,
        high: 2,
    };
    bench.step();
    assert_eq!(bench.chip.levels().high, 2);
}

/// A pull from outside gives a pin its level if nobody drives it.
#[test]
fn a_pull_from_outside() {
    let mut bench = pins(5, OPEN);
    let own = 1 << 7;
    bench.outside.levels = Levels {
        driven: 0,
        pulled: own,
        high: own,
    };
    bench.pass(4);
    assert_eq!(
        (inputs(&mut bench) as u32, bench.chip.levels().high),
        (own as u32, own)
    );
    bench.put(SIO + 0x38, own as u32);
    bench.pass(4);
    assert_eq!(
        (inputs(&mut bench) as u32, bench.chip.levels()),
        (
            0,
            Levels {
                driven: own,
                pulled: 0,
                high: 0
            }
        )
    );
    // the pins are free again once the bank with their functions is reset
    bench.put(0x4002_0000, 1 << 6);
    assert_eq!(
        bench.chip.levels(),
        Levels {
            driven: 0,
            pulled: 0,
            high: own
        }
    );
}

/// §3.1.3: the six lines of the flash memory are bits 26 to 31 of the second word. Each pad is told by its own pull.
#[test]
fn the_lines_of_the_flash_memory_as_inputs() {
    let mut bench = Bench::bare();
    // SCLK, SD0, SD1, SD2, SD3 and SS, in the order of their pads
    for (pad, bit) in (0..).zip([26, 28, 29, 30, 31, 27]) {
        for other in 0..6 {
            bench.put(PADS_FLASH + 4 * other, if other == pad { UP } else { DOWN });
        }
        bench.pass(3);
        assert_eq!(bench.get(SIO + 8), 1 << bit, "{pad}");
    }
}

/// A button that pulls the select line low is seen while nobody drives that line, and it does not disturb the interface, which does.
#[test]
fn a_button_at_the_select_line() {
    let mut bench = Bench::bare();
    let line = |bench: &mut Bench| bench.get(SIO + 8) >> 27 & 1;
    let mut seen = [0; 3];
    for (seen, is_pressed) in seen.iter_mut().zip([false, true, false]) {
        bench.outside.is_pressed = is_pressed;
        bench.pass(4);
        *seen = line(&mut bench);
    }
    assert_eq!(seen, [1, 0, 1]);
    bench.connect();
    bench.outside.is_pressed = true;
    bench.pass(4);
    assert_eq!(
        (
            line(&mut bench),
            bench.get(0x1400_0100),
            bench.outside.frames
        ),
        (1, 0x0203_0001, 8)
    );
    // without that function the interface lets the line go
    bench.put(0x4003_001C, 0x1F);
    bench.pass(4);
    assert_eq!(line(&mut bench), 0);
}

/// The memory hears the interface only if each of its six lines has its function and an open pad that both sides hear.
#[test]
fn each_line_of_the_flash_memory_counts() {
    // how many bytes reach the memory in one read, and how many do not
    let reads = |addr: u32, value: u32| {
        let mut bench = Bench::bare();
        bench.connect();
        bench.put(addr, value);
        bench.get(0x1400_0100);
        (bench.outside.frames, bench.chip.notes().silent)
    };
    assert_eq!(reads(PADS_FLASH + 0x1000, 0), (8, 0));
    for line in 0..6 {
        assert_eq!(
            reads(0x4003_0014 + 8 * line, 5),
            (0, 8),
            "the function of line {line}"
        );
        let (pad, pull) = (PADS_FLASH + 4 * line, if line < 3 { DOWN } else { UP });
        // isolated, deaf, and with its output disabled
        for value in [pull | 1 << 8, pull & !(1 << 6), pull | 1 << 7] {
            assert_eq!(reads(pad, value), (0, 8), "{value:#x} at pad {line}");
        }
    }
}

/// A write to the flash memory's window keeps its interface busy like a read. The second memory is selected only if a pin has that function.
#[test]
fn a_write_and_a_second_memory() {
    let mut bench = Bench::bare();
    bench.connect();
    bench.put(0x400C_8000, 3 | 1 << 10);
    bench.put(0x1400_0100, 5);
    assert!(bench.chip.rest.busy > 32, "{}", bench.chip.rest.busy);
    for pin in [0, 8, 19, 47] {
        let mut bench = Bench::bare();
        bench.connect();
        bench.get(0x1500_0100);
        assert!(!bench.outside.has_selected);
        bench.pass(4_000);
        bench.put(IO + 4 + 8 * pin, 9);
        bench.get(0x1500_0100);
        assert!(bench.outside.has_selected, "{pin}");
    }
}

/// Table 645, function 2: the first eight pins are TX, RX, CTS and RTS of the first port and then of the second.
#[test]
fn the_serial_ports_at_their_pins() {
    let mut bench = pins(2, OPEN);
    bench.put(0x4001_0048, 1 << 11);
    let high = |bench: &Bench| {
        (
            bench.chip.levels().driven & 0xFF,
            bench.chip.levels().high & 0xFF,
        )
    };
    assert_eq!(high(&bench), (0x99, 0x99));
    // a break makes TX low, and RTS is low if the port wants more
    for (n, uart) in UART.into_iter().enumerate() {
        bench.put(uart + 0x2C, 1);
        assert_eq!(high(&bench), (0x99, 0x99 & !(1 << (4 * n))));
        bench.put(uart + 0x2C, 0);
        bench.put(uart + 0x30, 1 << 11);
        assert_eq!(high(&bench), (0x99, 0x99 & !(8 << (4 * n))));
        bench.put(uart + 0x30, 0);
    }
    // CTS: the flag is set while the pin is low
    let idle = Levels {
        driven: 0x66,
        pulled: 0,
        high: 0x66,
    };
    let flags = |bench: &mut Bench, bit: u32| UART.map(|uart| bench.get(uart + 0x18) >> bit & 1);
    for (low, clear) in [(0, [0, 0]), (1 << 2, [1, 0]), (1 << 6, [0, 1])] {
        bench.outside.levels = Levels {
            high: 0x66 & !low,
            ..idle
        };
        bench.pass(2);
        assert_eq!(flags(&mut bench, 0), clear, "{low:#x}");
    }
    // RX: a long low level is a character for the port that has the pin
    bench.outside.levels = idle;
    bench.pass(2);
    for uart in UART {
        assert!(![0, 1, 5].map(|pin| bench.chip.hears(pin)).contains(&true));
        bench.put(uart + 0x24, 1);
        bench.put(uart + 0x2C, 0x60);
        bench.put(uart + 0x30, 0x301);
        let n = usize::from(uart == UART[1]);
        assert_eq!(
            [0, 1, 4, 5].map(|pin| bench.chip.hears(pin)),
            [false, n == 0, false, n == 1]
        );
        bench.outside.levels = Levels {
            high: 0x66 & !(2 << (4 * n)),
            ..idle
        };
        bench.pass(400);
        // the flag of an empty queue
        assert_eq!(flags(&mut bench, 4), [u32::from(n == 1), u32::from(n == 0)]);
        bench.outside.levels = idle;
        bench.pass(400);
        bench.get(uart);
        bench.put(uart + 0x30, 0);
    }
}

/// A pin that has a clock is driven, and its level is low, since the clock is too fast to show.
#[test]
fn a_clock_at_a_pin() {
    let mut bench = Bench::bare();
    bench.put(PADS + 4 * 21, DOWN);
    bench.put(IO + 4 + 8 * 21, 9);
    assert_eq!(
        bench.chip.levels(),
        Levels {
            driven: 1 << 21,
            pulled: 0,
            high: 0
        }
    );
}

/// §8.2.7, §8.3.8: an oscillator that sleeps is woken by a pin, and no sooner.
#[test]
fn a_pin_wakes_an_oscillator() {
    let sleeps = |register: u32| {
        let mut bench = pins(5, DOWN);
        bench.put(0x4004_800C, 1);
        bench.put(0x4004_8000, 0xFA_BAA0);
        bench.pass(3_000);
        if register == 0x4004_8008 {
            bench.put(0x4001_0030, 2);
            bench.pass(20);
            bench.put(0x4001_003C, 0);
            bench.pass(20);
        }
        let hz = bench.chip.frequency(Clock::Sys);
        // the level of pin 3, if it is high
        bench.put(IO + 0x2D8, 1 << 13);
        bench.put(register, 0x636F_6D61);
        bench.pass(2_000);
        assert_eq!(bench.chip.frequency(Clock::Sys), None);
        bench.outside.levels = Levels {
            driven: 8,
            pulled: 0,
            high: 8,
        };
        bench.pass(2_000);
        assert_eq!(bench.chip.frequency(Clock::Sys), hz);
        hz
    };
    assert_eq!(sleeps(0x4004_8008), Some(CRYSTAL));
    assert_eq!(sleeps(0x400E_8010), Rosc::new(RING).output());
}

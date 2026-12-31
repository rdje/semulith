//! The functions of the pins against their dossier's tables and expected reads, and against the table of
//! registers.
//!
//! The values come from the expectation files, which were derived from the data sheet by hand.
//! Only the stimulus, prose there, is written here.
use super::*;
use crate::expectations::{pins, steps};
use crate::registers::tests::of_part;
use crate::rp2040_bus::tests::{every_place, single_bits_of_each};
use semulith_core::env::AccessWidth::W;

const FUNCTIONS: &str =
    include_str!("../../../../profiles/rp2350-io-lab-v0/expectations/functions.expected.sexp");
const LED: &str =
    include_str!("../../../../profiles/rp2350-io-lab-v0/expectations/led.expected.sexp");
const FLASH: &str =
    include_str!("../../../../profiles/rp2350-io-lab-v0/expectations/flash.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/rp2350-io-lab-v0/registers.sexp");

const HIGH: Drive = Drive {
    level: true,
    is_enabled: true,
};
const LOW: Drive = Drive {
    level: false,
    is_enabled: true,
};

/// The table of one bank, with the offsets in its own block.
fn table(is_flash: bool) -> String {
    let rows = REGISTERS.lines().filter(|row| row.contains("(register "));
    let mine = rows.filter(|row| (at(row) >= 0x8000) == is_flash);
    let rows = mine.map(|row| {
        let (before, after) = row.split_once("(at 0x").unwrap();
        let after = after.split_once(')').unwrap().1;
        format!("{before}(at {:#x}){after}\n", at(row) % 0x8000)
    });
    rows.collect()
}

fn at(row: &str) -> u64 {
    let digits = row
        .split_once("(at 0x")
        .unwrap()
        .1
        .split_once(')')
        .unwrap()
        .0;
    u64::from_str_radix(digits, 16).unwrap()
}

/// The offset of a register in its own block.
fn offset(name: &str) -> u64 {
    let row = REGISTERS
        .lines()
        .find(|row| row.contains(&format!("(id \"{name}\")")));
    at(row.unwrap()) % 0x8000
}

/// Replay `file`: each step first does its own thing, and then every register that it names is read.
fn hold(file: &str, bank: &mut Bank, stimulus: &[&dyn Fn(&mut Bank)]) {
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        act(bank);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            let (mask, bits) = pins(value);
            let found = bank.load(offset(name), W).unwrap() as u32;
            assert_eq!(
                found & mask,
                bits,
                "step {}: {name} is {found:#x}",
                index + 1
            );
        }
    }
}

fn store(name: &'static str, data: u64) -> impl Fn(&mut Bank) {
    move |bank| bank.store(offset(name), W, data).unwrap()
}

#[test]
fn a_light_that_blinks() {
    let sio = |drive: Drive| {
        move |bank: &mut Bank| {
            bank.drive(|pin, signal| match (pin, signal) {
                (25, Signal::Sio) => drive,
                other => panic!("{other:?} is asked for"),
            });
        }
    };
    hold(
        LED,
        &mut Bank::user(),
        &[
            &|_| {},
            &|bank| {
                store("gpio25_ctrl", 5)(bank);
                sio(HIGH)(bank);
            },
            &|bank| bank.set_pad(25, true),
            &store("proc0_inte3", 0x80),
            &store("intr3", 0x80),
            &|bank| {
                sio(LOW)(bank);
                bank.set_pad(25, false);
            },
            &store("gpio25_ctrl", 0x3005),
            &store("gpio25_ctrl", 0x4005),
            &store("gpio25_ctrl", 0x1000_0005),
            &store("proc1_intf3", 0x40),
        ],
    );
}

#[test]
fn the_select_of_the_flash_memory() {
    hold(
        FLASH,
        &mut Bank::flash(),
        &[
            &|bank| {
                store("gpio_qspi_ss_ctrl", 0)(bank);
                bank.drive(|pin, signal| {
                    assert_eq!((pin, signal), (3, Signal::Flash));
                    LOW
                });
            },
            &|bank| {
                store("gpio_qspi_ss_ctrl", 0x3000)(bank);
                bank.set_pad(3, true);
            },
            &store("dormant_wake_inte", 0x8000),
        ],
    );
}

/// How the data sheet writes a signal, in its two tables.
fn name_of(pin: usize, signal: Signal) -> String {
    use Signal::*;
    match signal {
        SpiRx(n) => format!("SPI{n} RX"),
        SpiSelect(n) => format!("SPI{n} CSn"),
        SpiClock(n) => format!("SPI{n} SCK"),
        SpiTx(n) => format!("SPI{n} TX"),
        UartTx(n) => format!("UART{n} TX"),
        UartRx(n) => format!("UART{n} RX"),
        UartCts(n) => format!("UART{n} CTS"),
        UartRts(n) => format!("UART{n} RTS"),
        I2cData(n) => format!("I2C{n} SDA"),
        I2cClock(n) => format!("I2C{n} SCL"),
        PwmA(n) => format!("PWM{n} A"),
        PwmB(n) => format!("PWM{n} B"),
        Sio => "SIO".to_owned(),
        Pio(n) => format!("PIO{n}"),
        ClockIn(n) => format!("CLOCK GPIN{n}"),
        ClockOut(n) => format!("CLOCK GPOUT{n}"),
        Hstx(n) => {
            assert_eq!(usize::from(n), pin - 12);
            "HSTX".to_owned()
        }
        SecondSelect => "QMI CS1n".to_owned(),
        TraceClock => "TRACECLK".to_owned(),
        TraceData(n) => format!("TRACEDATA{n}"),
        UsbOvercurrent => "USB OVCUR DET".to_owned(),
        UsbPower => "USB VBUS DET".to_owned(),
        UsbPowerOn => "USB VBUS EN".to_owned(),
        Flash => format!(
            "QMI {}",
            ["SCK", "CS0n", "SD0", "SD1", "SD2", "SD3"][pin - 2]
        ),
    }
}

#[test]
fn every_pin_has_the_functions_of_the_tables() {
    let rows = steps(FUNCTIONS);
    assert_eq!(rows.len(), 56);
    for (row, named) in rows.iter().enumerate() {
        let (mut bank, pin) = if row < 48 {
            (Bank::user(), row)
        } else {
            (Bank::flash(), row - 48)
        };
        for function in 0..32 {
            bank.store(8 * pin as u64 + CTRL, W, function).unwrap();
            let wanted = named
                .iter()
                .find(|(name, _)| *name == format!("f{function}"));
            let found = bank.signal(pin).map(|signal| name_of(pin, signal));
            assert_eq!(
                found.as_deref(),
                wanted.map(|(_, signal)| &**signal),
                "pin {pin}, {function}"
            );
        }
    }
}

#[test]
fn a_reset_leaves_what_comes_from_outside() {
    let mut bank = Bank::user();
    bank.set_pad(4, true);
    bank.load(0x180, W).unwrap();
    bank.reset();
    assert_eq!(bank.inputs(), 1 << 4);
    assert_eq!(bank.off_map(), 1);
    let high = u64::from(LEVEL_HIGH) << 16;
    assert_eq!(bank.load(0x230, W), Ok(0x1110_1111 | high), "no edge");
}

/// The three interrupts of each bank, for each pin and each of its four bits.
#[test]
fn every_bit_of_every_pin_interrupts() {
    for new in [Bank::user, Bank::flash] {
        let pins = new().pins.len();
        let halves = pins.div_ceil(32) as u64;
        let first = SUMMARY + 24 * halves;
        let words = pins.div_ceil(8) as u64;
        for (index, to) in [To::First, To::Second, To::Wake].into_iter().enumerate() {
            for bit in 0..4 * pins as u64 {
                let mut bank = new();
                let enabled = first + 4 * (words * (1 + 3 * index as u64) + bit / 32);
                bank.store(enabled, W, 1 << (bit % 32)).unwrap();
                let pin = bit as usize / 4;
                let look = |bank: &mut Bank| {
                    let is_raised = bank.interrupt(to);
                    // The summaries have the pin where the line is raised, and nothing else.
                    for at in 0..6 * halves {
                        let mine = 2 * halves * index as u64 + pin as u64 / 32;
                        let wanted = u64::from(is_raised && at == mine) << (pin % 32);
                        assert_eq!(
                            bank.load(SUMMARY + 4 * at, W),
                            Ok(wanted),
                            "{to:?}, bit {bit}, word {at}"
                        );
                    }
                    is_raised
                };
                let mut seen = vec![look(&mut bank)];
                for level in [true, false] {
                    bank.set_pad(pin, level);
                    seen.push(look(&mut bank));
                }
                let wanted = match bit % 4 {
                    0 => [true, false, true],
                    1 => [false, true, false],
                    2 => [false, false, true],
                    _ => [false, true, true],
                };
                assert_eq!(seen, wanted, "{to:?}, bit {bit} of {pins} pins");
                for other in [To::First, To::Second, To::Wake] {
                    assert!(other == to || !bank.interrupt(other));
                }
            }
        }
    }
}

#[test]
fn every_edge_is_cleared_by_its_own_bit() {
    let mut bank = Bank::user();
    for pin in 0..48 {
        bank.set_pad(pin, true);
        bank.set_pad(pin, false);
    }
    for bit in (0..192).filter(|bit| bit % 4 > 1) {
        let raw = |bank: &mut Bank| {
            [0, 1, 2, 3, 4, 5].map(|word| bank.load(0x230 + 4 * word, W).unwrap())
        };
        let mut wanted = raw(&mut bank);
        assert_ne!(wanted[bit / 32] >> (bit % 32) & 1, 0, "bit {bit}");
        bank.store(0x230 + 4 * (bit as u64 / 32), W, 1 << (bit % 32))
            .unwrap();
        wanted[bit / 32] &= !(1 << (bit % 32));
        assert_eq!(raw(&mut bank), wanted, "bit {bit}");
    }
}

#[test]
fn a_pin_that_loses_its_function_is_not_driven() {
    let mut bank = Bank::user();
    for (function, wanted) in [
        (5, HIGH),
        (31, Drive::default()),
        (5, HIGH),
        (12, Drive::default()),
    ] {
        bank.store(8 * 7 + CTRL, W, function).unwrap();
        bank.drive(|_, _| HIGH);
        assert_eq!(bank.output(7), wanted, "{function}");
    }
}

#[test]
fn single_bits_of_the_registers_that_hold_what_is_written() {
    for (new, is_flash) in [(Bank::user as fn() -> Bank, false), (Bank::flash, true)] {
        let bank = new();
        let holding: Vec<_> =
            of_part(&table(is_flash).replace("(access_bits 8) (access_bits 16) ", ""))
                .into_iter()
                .filter(|register| {
                    register.name.ends_with("_ctrl") || register.name.contains("_int")
                })
                .filter(|register| !register.name.contains("_ints"))
                .map(|register| match bank.place(register.at) {
                    Some(_) => (register.at, u32::MAX),
                    None => (register.at, FIELDS),
                })
                .collect();
        assert_eq!(holding.len(), if is_flash { 14 } else { 84 });
        single_bits_of_each(new, &holding);
    }
}

#[test]
fn both_banks_answer_where_their_registers_are() {
    every_place(&table(false), Bank::user);
    every_place(&table(true), Bank::flash);
}

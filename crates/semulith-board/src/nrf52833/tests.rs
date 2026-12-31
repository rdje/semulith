use super::bus::OnBus;
use super::*;
use crate::nrf52833_ficr::Package;
use crate::nrf52833_spim::tests::Other as SpiOther;
use crate::nrf52833_twim::tests::other::Other;
use semulith_armv7m::asm::{assemble, Program};
use semulith_core::env::{BoundaryError, Environment, Failure, Request, Response};

mod air;
mod converter;
mod edges;
mod links;
mod memory;
mod outside;
mod places;
mod power;
mod pulses;
mod signals;
mod spi;
mod watch;

/// Cycles of 16 MHz in a millisecond.
const MS: u64 = 16_000;

/// The factory registers of the chip of the tests.
pub(super) fn factory() -> Factory {
    Factory {
        identifier: 0x9ABC_DEF0_1234_5678,
        encryption_root: [1, 2, 3, 4],
        identity_root: [5, 6, 7, 8],
        address: 0x1122_3344_5566,
        is_random: true,
        variant: *b"AAB0",
        package: Package::Qi,
        slopes: [0x326, 0x348, 0x3AA, 0x40E, 0x4BD, 0x5A3],
        intercepts: [0x3FEF, 0x3FBE, 0x3FBE, 0x012, 0x124, 0x27C],
        ends: [0xE2, 0x00, 0x19, 0x3C, 0x50],
        tag: [0; 15],
    }
}

/// What stands around the chip in a test: levels at the pins that change at set times, and a record of the chip's.
#[derive(Default)]
struct Outside {
    time: u64,
    /// What the outside does from a time on. The last one stays.
    plan: Vec<(u64, Levels)>,
    /// What the chip does, whenever that changed.
    waves: Vec<(u64, Levels)>,
    /// Pins that are wired to others: from, to.
    wires: Vec<(u32, u32)>,
    /// A device on two wires, with its pins for SCL and SDA.
    other: Option<(Other, [u32; 2])>,
    /// A device for SPI, with its pins for SCK, MOSI and MISO.
    spi: Option<(SpiOther, [u32; 3])>,
    /// Voltages that are neither high nor low: from a time on, at a pin, in microvolts.
    volts: Vec<(u64, u32, Option<i32>)>,
    /// The other end of a conversation by radio.
    friend: Option<air::Friend>,
}

impl Around for Outside {
    fn passes(&mut self, ours: Levels) -> Levels {
        self.time += 1;
        if let Some(friend) = &mut self.friend {
            friend.passes();
        }
        if self.waves.last().is_none_or(|(_, last)| *last != ours) {
            self.waves.push((self.time, ours));
        }
        let due = self.plan.iter().rev().find(|(at, _)| *at <= self.time);
        let mut levels = due.map_or(Levels::default(), |(_, levels)| *levels);
        for (from, to) in &self.wires {
            if ours.driven >> from & 1 != 0 {
                levels.driven |= 1 << to;
                levels.high = levels.high & !(1 << to) | (ours.high >> from & 1) << to;
            }
        }
        if let Some((other, pins)) = &mut self.other {
            let is_free = |pin: u32| (ours.driven & !ours.high) >> pin & 1 == 0;
            for (pin, lets_go) in pins.iter().zip([other.scl, other.sda]) {
                levels.driven |= u64::from(!lets_go) << pin;
            }
            let [scl, sda] = [is_free(pins[0]) && other.scl, is_free(pins[1]) && other.sda];
            other.sees(scl, sda);
        }
        if let Some((other, [sck, mosi, miso])) = &mut self.spi {
            let is_high = |pin: &u32| (ours.driven & ours.high) >> pin & 1 != 0;
            other.sees(is_high(sck), is_high(mosi));
            levels.driven |= 1 << *miso;
            levels.high = levels.high & !(1 << *miso) | u64::from(other.miso()) << *miso;
        }
        levels
    }

    fn microvolts(&mut self, pin: u32) -> Option<i32> {
        let due = |(at, there, _): &&(u64, u32, _)| *there == pin && *at <= self.time;
        self.volts.iter().rev().find(due)?.2
    }

    fn air(&mut self, ours: Option<Signal>) -> Option<Signal> {
        self.friend.as_mut()?.meets(ours)
    }
}

impl Outside {
    /// When the chip drove `pin` from one level to the other one, and to which.
    fn edges(&self, pin: u32) -> Vec<(u64, bool)> {
        let mut edges = Vec::new();
        let mut last = None;
        for (at, levels) in &self.waves {
            let level = (levels.driven >> pin & 1 != 0).then_some(levels.high >> pin & 1 != 0);
            if let (Some(new), true) = (level, level != last) {
                edges.push((*at, new));
            }
            last = level;
        }
        edges
    }

    /// The characters that a listener at `pin` hears: eight bits and a stop bit, each of them `bit` cycles long.
    fn heard(&self, pin: u32, bit: u64) -> String {
        let level = |at: u64| {
            let last = self.waves.iter().rev().find(|(from, _)| *from <= at);
            last.is_none_or(|(_, levels)| {
                levels.high >> pin & 1 != 0 || levels.driven >> pin & 1 == 0
            })
        };
        let (mut text, mut at) = (String::new(), 0);
        while let Some((start, _)) = self.waves.iter().find(|(time, levels)| {
            *time >= at && levels.driven >> pin & 1 != 0 && levels.high >> pin & 1 == 0
        }) {
            let middle = |n: u64| start + bit * n + bit / 2;
            let byte = (0..8).fold(0, |byte, n| byte | u8::from(level(middle(n + 1))) << n);
            assert!(level(middle(9)), "a stop bit at {start}");
            text.push(byte.into());
            at = middle(9);
        }
        text
    }
}

struct Bench {
    chip: Nrf52833,
    outside: Outside,
    program: Program,
}

/// A program for the tests. It begins at `main`; every interrupt goes to `irq`, and every fault to `stuck`, which stays where it is. What
/// `body` does not have sleeps.
fn text(body: &str) -> String {
    let missing: String = ["irq", "tick"]
        .iter()
        .filter(|name| !body.contains(&format!("{name}:")))
        .map(|name| format!("{name}: wfe; b {name}\n"))
        .collect();
    let vectors = "irq+1,".repeat(47);
    format!(
        "
        .word 0x20020000, main+1, stuck+1, stuck+1, stuck+1, stuck+1, stuck+1, 0, 0, 0, 0, stuck+1, 0, 0, stuck+1, tick+1
        .word {vectors} irq+1
        stuck: b stuck
        {missing}
        {body}
        "
    )
}

impl Bench {
    fn new(body: &str) -> Self {
        Self::with(body, &[])
    }

    /// The same with words in the user's settings, by their offsets.
    fn with(body: &str, settings: &[(usize, u32)]) -> Self {
        let text = text(body);
        let program = assemble(0, &text).unwrap_or_else(|refused| panic!("{refused:?}"));
        let mut chip = Nrf52833::new(&Made {
            factory: factory(),
            supply: Supply {
                vdd: 3300,
                vddh: None,
            },
            power_up: 60,
            seed: 1,
            quarters: 100,
        });
        chip.flash_mut().code_mut()[..program.bytes.len()].copy_from_slice(&program.bytes);
        for (offset, word) in settings {
            chip.flash_mut().user_mut()[*offset..offset + 4].copy_from_slice(&word.to_le_bytes());
        }
        chip.start().expect("the contract");
        Self {
            chip,
            outside: Outside::default(),
            program,
        }
    }

    fn step(&mut self) -> Option<Step> {
        self.chip.step(&mut self.outside).expect("the contract")
    }

    /// Steps until `ticks` cycles of 16 MHz have passed since the beginning.
    fn run_to(&mut self, ticks: u64) {
        while self.chip.ticks() < ticks {
            self.step();
        }
    }

    /// Steps until the program is at `label`. The answer is when that was.
    fn run_until(&mut self, label: &str) -> u64 {
        let at = self.at(label);
        for _ in 0..4_000_000 {
            if self.chip.processor().pc() == at {
                return self.chip.ticks();
            }
            self.step();
            let pc = self.chip.processor().pc();
            assert!(
                pc != self.at("stuck") || label == "stuck",
                "a fault: {:#x}, {:?}",
                self.chip.processor().faults(),
                self.chip.notes()
            );
        }
        panic!(
            "the program does not come to {label}: {:#x}",
            self.chip.processor().pc()
        );
    }

    fn at(&self, label: &str) -> u32 {
        self.program.value(label).expect("a label")
    }

    fn r(&self, n: u32) -> u32 {
        self.chip.processor().r(n)
    }

    /// A word of the memory.
    fn word(&self, address: u64) -> u32 {
        let mut bytes = [0; 4];
        self.chip.read_ram(address, &mut bytes).expect("the memory");
        u32::from_le_bytes(bytes)
    }

    /// An access as the processor makes it.
    fn ask(&mut self, request: Request) -> Result<Response, BoundaryError> {
        OnBus::new(&mut self.chip.rest, &mut self.chip.held).request(request)
    }

    fn load(&mut self, addr: u64) -> Result<u64, BoundaryError> {
        let width = AccessWidth::W;
        match self.ask(Request::Load { width, addr })? {
            Response::Load(data) => Ok(data),
            other => panic!("{other:?}"),
        }
    }

    fn store(&mut self, addr: u64, data: u64) -> Result<(), BoundaryError> {
        let width = AccessWidth::W;
        self.ask(Request::Store { width, addr, data }).map(|_| ())
    }
}

fn refused<T: PartialEq + std::fmt::Debug>(answer: Result<T, BoundaryError>) {
    assert_eq!(answer, Err(Failure::AccessFault.into()));
}

#[test]
fn a_program_begins_where_its_first_words_say() {
    let mut bench = Bench::new("main: ldr r0, =0x12345678; mov r1, sp; done: b done");
    bench.run_until("done");
    assert_eq!((bench.r(0), bench.r(1)), (0x1234_5678, 0x2002_0000));
    assert_eq!(bench.chip.notes(), Notes::default());
}

/// A program that only waits is over, and one that a timer will wake is not.
#[test]
fn a_chip_rests_when_nothing_will_come() {
    let mut bench = Bench::new("main: nop; nop; done: wfi; b done");
    assert!(!bench.chip.rests());
    bench.run_to(100);
    assert!(bench.chip.rests());
    let mut bench =
        Bench::new("main: ldr r0, =0x40008000; movs r1, #1; str r1, [r0]; done: wfi; b done");
    bench.run_to(100);
    assert!(!bench.chip.rests());
}

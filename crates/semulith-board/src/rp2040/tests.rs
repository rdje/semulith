use super::bus::OnBus;
use super::*;
use crate::flash::Flash;
use crate::rp2040_pads::Outside as Button;
use crate::spi::Frame;
use semulith_armv6m::asm::{assemble, Program};
use semulith_core::env::{AccessWidth, BoundaryError, Environment, Failure, Request, Response};

mod clocks;
mod memory;
mod outside;
mod power;
mod rom;
mod usb;

/// A millisecond, in picoseconds.
const MS: u64 = 1_000_000_000;

/// What stands around the chip in a test: a flash memory, levels at the pins that change at set times, and a record of the chip's.
struct Outside {
    flash: Flash,
    /// Every level of its select pin that it was told.
    selections: Vec<u32>,
    frames: Vec<Frame>,
    /// Since power was applied, in picoseconds.
    time: u64,
    /// What the outside does from a time on. The last one stays.
    plan: Vec<(u64, Levels)>,
    /// The levels of the pins, whenever they changed, and those that the chip drives.
    waves: Vec<(u64, Levels)>,
    /// Pins that are wired to others: from, to.
    wires: Vec<(u32, u32)>,
    /// What hangs on the line that selects the flash memory.
    on_select: Button,
    /// What is at the USB cable.
    cable: Option<usb::Line>,
}

impl Wires for Outside {
    fn select(&mut self, levels: u32) {
        self.selections.push(levels);
        self.flash.select(levels);
    }

    fn transfer(&mut self, frame: Frame) -> u8 {
        self.frames.push(frame);
        self.flash.transfer(frame)
    }
}

impl Around for Outside {
    fn flash(&mut self) -> &mut dyn Wires {
        self
    }

    fn on_select(&mut self) -> Button {
        self.on_select
    }

    fn pins(&mut self, ours: Levels) -> Levels {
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
        levels
    }

    fn cable(&mut self) -> Option<&mut dyn Host> {
        self.cable.as_mut().map(|line| line as &mut dyn Host)
    }

    fn passes(&mut self, cycles: u64, hz: u64) {
        self.time += cycles * 1_000_000_000_000 / hz;
        for _ in 0..cycles {
            self.flash.passes(hz);
        }
    }
}

impl Outside {
    /// The characters that a listener at `pin` hears: eight bits, one stop bit, `rate` of them in a second.
    fn heard(&self, pin: u32, rate: u64) -> String {
        let bit = 1_000_000_000_000 / rate;
        let level = |at: u64| {
            let last = self.waves.iter().rev().find(|(from, _)| *from <= at);
            last.is_none_or(|(_, levels)| {
                levels.high >> pin & 1 != 0 || levels.driven >> pin & 1 == 0
            })
        };
        let mut text = String::new();
        let mut at = 0;
        while let Some(start) = self.waves.iter().find(|(time, levels)| {
            *time >= at && levels.driven >> pin & 1 != 0 && levels.high >> pin & 1 == 0
        }) {
            let middle = |n: u64| start.0 + bit * n + bit / 2;
            let byte = (0..8).fold(0, |byte, n| byte | u8::from(level(middle(n + 1))) << n);
            assert!(level(middle(9)), "a stop bit at {}", start.0);
            text.push(byte.into());
            at = middle(9);
        }
        text
    }
}

struct Bench {
    chip: Rp2040,
    outside: Outside,
    rom: Program,
}

/// The function of the pin that selects the flash memory.
const SS_CTRL: u32 = 0x4001_800C;

/// The ring, and the clock that comes from it at the start.
const RING: u64 = 104_000_000;
const SLOW: u64 = RING / 16;
const CRYSTAL: u64 = 12_000_000;

/// A ROM for the tests. Processor 0 goes on at `main`, and processor 1 at `other`. Every interrupt goes to `irq`, every fault to `stuck`, and
/// that of the mask that is none to `nmi`. What `body` does not have sleeps.
fn rom(body: &str) -> Program {
    let vectors = "irq+1,".repeat(31);
    let missing: String = ["other", "irq", "nmi"]
        .iter()
        .filter(|name| !body.contains(&format!("{name}:")))
        .map(|name| format!("{name}: wfe; b {name}\n"))
        .collect();
    let text = format!(
        "
        .word 0x20042000, start+1, nmi+1, stuck+1, 0, 0, 0, 0, 0, 0, 0, stuck+1, 0, 0, stuck+1, stuck+1
        .word {vectors} irq+1
stuck:  b stuck
start:  ldr r0, =0xd0000000; ldr r0, [r0]; cmp r0, #0; beq main; b other
{body}
{missing}
        .ltorg
"
    );
    assemble(0, &text).unwrap_or_else(|refused| panic!("{refused}"))
}

impl Bench {
    fn new(body: &str) -> Self {
        let rom = rom(body);
        let made = Made {
            rom: rom.bytes.clone(),
            ring: RING,
            crystal: Some(CRYSTAL),
            clocks_in: [None; 2],
        };
        Self {
            chip: Rp2040::new(made),
            outside: Outside {
                flash: Flash::new(),
                selections: Vec::new(),
                frames: Vec::new(),
                time: 0,
                plan: Vec::new(),
                waves: Vec::new(),
                wires: Vec::new(),
                on_select: Button::Open,
                cable: None,
            },
            rom,
        }
    }

    fn step(&mut self) -> Option<(usize, Step)> {
        self.chip.step(&mut self.outside).expect("the contract")
    }

    /// Run until processor `which` is at the label.
    fn until(&mut self, which: usize, label: &str) -> &mut Self {
        let at = self.rom.value(label).expect(label);
        for _ in 0..2_000_000 {
            let cpu = self.chip.processor(which);
            if self.chip.is_out(which) && cpu.pc() == at {
                return self;
            }
            self.step();
        }
        let pcs = [0, 1].map(|n| self.chip.processor(n).pc());
        panic!(
            "processor {which} never comes to `{label}`: {pcs:x?}, {:?}",
            self.chip.notes()
        );
    }

    /// Run for so many picoseconds.
    fn lasts(&mut self, time: u64) -> &mut Self {
        let end = self.outside.time + time;
        while self.outside.time < end {
            self.step();
        }
        self
    }

    fn r(&self, n: u32) -> u32 {
        self.chip.processor(0).r(n)
    }

    /// A word of the memories.
    fn word(&self, addr: u64) -> u32 {
        let mut bytes = [0; 4];
        self.chip.read_ram(addr, &mut bytes).expect("a memory");
        u32::from_le_bytes(bytes)
    }

    /// An access as an instruction of processor `which` makes it, with the cycles that it waits.
    fn access(&mut self, which: usize, request: Request) -> (Result<u32, Failure>, u64) {
        let mut held = None;
        let mut bus = OnBus::new(&mut self.chip.rest, &mut self.outside, which, &mut held);
        let answer = match bus.request(request) {
            Ok(Response::Load(value)) => Ok(value as u32),
            Ok(Response::FetchParcel(value)) => Ok(value.into()),
            Ok(_) => Ok(0),
            Err(BoundaryError::Target(failure)) => Err(failure),
            Err(BoundaryError::Violation(violation)) => panic!("{violation:?}"),
        };
        (answer, bus.cycles(2) - 1)
    }

    fn read(&mut self, addr: u32) -> u32 {
        let load = Request::Load {
            width: AccessWidth::W,
            addr: addr.into(),
        };
        let (answer, _) = self.access(0, load);
        answer.unwrap_or_else(|failure| panic!("{addr:#x}: {failure:?}"))
    }

    fn write(&mut self, addr: u32, data: u32) {
        let store = Request::Store {
            width: AccessWidth::W,
            addr: addr.into(),
            data: data.into(),
        };
        let (answer, _) = self.access(0, store);
        answer.unwrap_or_else(|failure| panic!("{addr:#x}: {failure:?}"));
        self.chip.rest.settle();
    }
}

/// What most programs begin with: the crystal, and its clock for the system, the peripherals, and the ticks of a microsecond.
const FROM_CRYSTAL: &str = "
        ldr  r0, =0x40024000        @ XOSC
        movs r1, #47; str r1, [r0, #12]
        ldr  r1, =0xfabaa0; str r1, [r0]
stable: ldr  r1, [r0, #4]; asrs r1, r1, #31; beq stable
        ldr  r0, =0x40008000        @ CLOCKS
        movs r1, #2; str r1, [r0, #0x30]
        movs r2, #4
taken:  ldr  r1, [r0, #0x38]; tst r1, r2; beq taken
        ldr  r1, =0x800; str r1, [r0, #0x48]
        ldr  r0, =0x40058000        @ WATCHDOG
        ldr  r1, =0x200+12; str r1, [r0, #0x2c]
";

/// All devices that have a model are let go.
const LET_GO: &str = "
        ldr  r0, =0x4000f000        @ RESETS, bits to clear
        ldr  r1, =0x1ffffff; str r1, [r0]
        ldr  r0, =0x4000c000
let_go: ldr  r2, [r0, #8]; mvns r2, r2; tst r2, r1; bne let_go
";

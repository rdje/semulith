//! The chip by programs that run on it from the first volt. Each program is text ([`semulith_core::asm`]), and the expected values come from the
//! data sheet.
use super::*;
use crate::flash::Flash;
use crate::rp2040_pads::Outside as Hangs;
use crate::rp2350_sio::Side;
use crate::spi::Frame;
use semulith_core::asm::{assemble, Program};
use semulith_core::env::{AccessWidth, Failure};
use semulith_core::exec_rv64gc::NoHartObserver;

mod rom;

mod devices;
mod wires;

/// Clocks: the ring as the chip begins, and the crystal of the Pico 2.
const RING: u64 = 96_000_000;
const CRYSTAL: u64 = 12_000_000;
const SECOND: u64 = 1_000_000_000_000;

/// What stands around the chip in a test: a flash memory, levels at the pins, and a record of the chip's.
struct Outside {
    flash: Flash,
    frames: usize,
    /// The select pin of the second memory was low.
    has_selected: bool,
    /// The button at the select pin of the flash memory is down.
    is_pressed: bool,
    /// Since power was applied, in picoseconds and in cycles, and the most cycles that passed at once.
    time: u64,
    cycles: u64,
    longest: u64,
    levels: Levels,
    /// The levels of the pins whenever they changed.
    waves: Vec<(u64, Levels)>,
}

impl Wires for Outside {
    fn select(&mut self, levels: u32) {
        self.has_selected |= levels >> 1 == 0;
        self.flash.select(levels & 1);
    }

    fn transfer(&mut self, frame: Frame) -> u8 {
        self.frames += 1;
        self.flash.transfer(frame)
    }
}

impl Around for Outside {
    fn flash(&mut self) -> &mut dyn Wires {
        self
    }

    fn on_select(&mut self) -> Hangs {
        if self.is_pressed {
            Hangs::Pulled(false)
        } else {
            Hangs::Open
        }
    }

    fn pins(&mut self, ours: Levels) -> Levels {
        if self.waves.last().is_none_or(|(_, last)| *last != ours) {
            self.waves.push((self.time, ours));
        }
        self.levels
    }

    fn passes(&mut self, cycles: u64, hz: u64) {
        self.time += cycles * SECOND / hz;
        self.cycles += cycles;
        self.longest = self.longest.max(cycles);
        (0..cycles).for_each(|_| self.flash.passes(hz));
    }
}

impl Outside {
    /// The characters that a listener at `pin` hears: eight bits, one stop bit, `rate` of them in a second.
    fn heard(&self, pin: u32, rate: u64) -> String {
        let bit = SECOND / rate;
        let is_low = |levels: &Levels| levels.driven >> pin & 1 != 0 && levels.high >> pin & 1 == 0;
        let level = |at: u64| {
            self.waves
                .iter()
                .rev()
                .find(|(from, _)| *from <= at)
                .is_none_or(|(_, levels)| !is_low(levels))
        };
        let (mut text, mut at) = (String::new(), 0);
        while let Some((start, _)) = self
            .waves
            .iter()
            .find(|(time, levels)| *time >= at && is_low(levels))
        {
            let middle = |n: u64| start + bit * n + bit / 2;
            text.push(
                (0..8)
                    .fold(0, |byte, n| byte | u8::from(level(middle(n + 1))) << n)
                    .into(),
            );
            assert!(level(middle(9)), "a stop bit at {start}");
            at = middle(9);
        }
        text
    }
}

struct Bench {
    chip: Rp2350,
    outside: Outside,
    rom: Program,
}

/// Registers, and what a program does with a device before it can use it.
const NAMES: &str = "
        .equ RESETS, 0x40020000
        .equ CLOCKS, 0x40010000
        .equ XOSC, 0x40048000
        .equ PLL, 0x40050000
        .equ IO, 0x40028000
        .equ IO_FLASH, 0x40030000
        .equ PADS, 0x40038000
        .equ PADS_FLASH, 0x40040000
        .equ UART, 0x40070000
        .equ TIMER, 0x400B0000
        .equ TICKS, 0x40108000
        .equ WATCHDOG, 0x400D8000
        .equ SIO, 0xD0000000
        .equ CLEAR, 0x3000";

/// The chip has the crystal for its reference clock, and 150 MHz for the rest. Changes t0 to t2.
const FAST: &str = "
fast:   li    t0, XOSC
        li    t1, 47
        sw    t1, 0xC(t0)
        li    t1, 0xFABAA0
        sw    t1, (t0)
1f:     lw    t1, 4(t0)
        bgez  t1, 1f
        li    t0, CLOCKS
        li    t1, 2
        sw    t1, 0x30(t0)      # the reference clock from the crystal
        li    t0, RESETS + CLEAR
        li    t1, 1<<14
        sw    t1, (t0)
        li    t0, PLL
        li    t1, 125
        sw    t1, 8(t0)
        li    t2, PLL + CLEAR
        li    t1, 0x21
        sw    t1, 4(t2)
2f:     lw    t1, (t0)
        bgez  t1, 2f
        li    t1, 0x52000
        sw    t1, 0xC(t0)
        li    t1, 8
        sw    t1, 4(t2)
        li    t0, CLOCKS
        li    t1, 1
        sw    t1, 0x3C(t0)      # the system's clock from the PLL
        li    t1, 1<<11
        sw    t1, 0x48(t0)      # and that of the devices from the system's
        ret";

impl Bench {
    /// A chip whose ROM has `body`. Processor 0 goes on at `main` and processor 1 at `other`, or waits.
    fn new(body: &str) -> Self {
        let other = if body.contains("other:") {
            ""
        } else {
            "other: wfi; j other"
        };
        let fast = if body.contains("call  fast") {
            FAST
        } else {
            ""
        };
        // a label of the text is a name, so the numbers of its loops become names
        let fast = fast.replace("1f", "crystal").replace("2f", "lock");
        let text = format!("{NAMES}\n.org 0x100\n{body}\n{other}\n{fast}\nstuck: j stuck\n.org 0x7DE0\nenter: csrr a0, mhartid; bnez a0, second; j main\nsecond: j other\n.org 0x7DFC\nj enter\n");
        let hart = ArchitecturalState::zeroed_at(0);
        Self::with(assemble(&hart, 0, &text).unwrap_or_else(|why| panic!("{why}\n{text}")))
    }

    /// A chip with this ROM, and a flash memory with a pattern.
    fn with(rom: Program) -> Self {
        let mut flash = Flash::new();
        let bytes: Vec<u8> = (0..0x1000_u32).map(|n| (n ^ n >> 8) as u8).collect();
        assert!(flash.put(0, &bytes));
        let chip = Rp2350::new(Made {
            rom: rom.bytes.clone(),
            package: Package::Qfn60,
            ring: RING,
            crystal: Some(CRYSTAL),
            clocks_in: [None; 2],
        });
        let outside = Outside {
            flash,
            frames: 0,
            has_selected: false,
            is_pressed: false,
            time: 0,
            cycles: 0,
            longest: 0,
            levels: Levels::default(),
            waves: Vec::new(),
        };
        Self { chip, outside, rom }
    }

    /// A step, after which the clocks that the devices run from are those that the generators give.
    fn step(&mut self) -> Option<usize> {
        let before = self.outside.cycles;
        let who = self
            .chip
            .step(&mut self.outside, &mut NoHartObserver)
            .unwrap();
        if self.outside.cycles == before {
            // the other processor acts at the same time
            return who;
        }
        let rest = &self.chip.rest;
        let system = rest.clocks.output(Clock::Sys);
        assert_eq!(
            (rest.base, rest.is_still),
            (system.unwrap_or(1_000_000), system.is_none())
        );
        let given = [
            rest.rosc.output(),
            rest.clocks.output(Clock::Ref),
            rest.clocks.output(Clock::Peri),
        ];
        assert_eq!(
            [rest.ring, rest.reference, rest.peripheral].map(|rate| rate.hz),
            given.map(Option::unwrap_or_default)
        );
        assert!([rest.crystal, rest.ring, rest.reference, rest.peripheral]
            .iter()
            .all(|rate| rate.part < rest.base));
        assert_eq!(rest.wiring.crystal.is_some(), rest.xosc.has_output());
        who
    }

    /// The chip without its processors: they are held, so that a step is one cycle. Every device is out of reset.
    fn bare() -> Self {
        let mut bench = Self::new("main: j main");
        bench.settle();
        bench
    }

    /// Until everything is out of reset, but for the processors.
    fn settle(&mut self) {
        while !self.chip.is_out(0) && self.chip.rest.out & psm::SIO == 0 {
            self.step();
        }
        self.put(0x4001_8004, 3 << 23);
        self.put(0x4002_0000, 0);
        while self.chip.rest.out | 3 << 23 != 0x1FF_FFFF {
            self.step();
        }
    }

    /// Processor 0 as the bus sees it.
    fn bus(&mut self, is_secure: bool) -> OnBus<'_, Outside> {
        OnBus::new(&mut self.chip.rest, &mut self.outside, 0, is_secure)
    }

    fn load(&mut self, addr: u32, width: AccessWidth) -> Result<u32, Failure> {
        use semulith_core::env::{BoundaryError, Environment, Request, Response};
        match self.bus(true).request(Request::Load {
            addr: addr.into(),
            width,
        }) {
            Ok(Response::Load(value)) => Ok(value as u32),
            Err(BoundaryError::Target(failure)) => Err(failure),
            other => panic!("{other:?}"),
        }
    }

    fn get(&mut self, addr: u32) -> u32 {
        self.load(addr, AccessWidth::W)
            .unwrap_or_else(|why| panic!("{addr:#x}: {why:?}"))
    }

    /// A store, and one step.
    fn put(&mut self, addr: u32, value: u32) {
        use semulith_core::env::{Environment, Request};
        let store = Request::Store {
            addr: addr.into(),
            width: AccessWidth::W,
            data: value.into(),
        };
        self.bus(true)
            .request(store)
            .unwrap_or_else(|why| panic!("{addr:#x}: {why:?}"));
        self.step();
    }

    fn pass(&mut self, steps: usize) {
        for _ in 0..steps {
            self.step();
        }
    }

    /// The six lines of the flash memory are given to its interface.
    fn connect(&mut self) {
        for line in 0..6 {
            self.put(0x4003_0014 + 8 * line, 0);
            self.put(0x4004_3004 + 4 * line, 1 << 8);
        }
    }

    /// Run until processor `which` is about to do what stands at `label`.
    fn until(&mut self, which: usize, label: &str) -> &mut Self {
        self.until_at(which, self.rom.value(label).expect(label).into(), label)
    }

    fn until_at(&mut self, which: usize, at: u64, label: &str) -> &mut Self {
        for _ in 0..4_000_000 {
            if self.chip.is_out(which)
                && self.chip.hart(which).pc() == at
                && self.chip.cores[which].left == 0
            {
                return self;
            }
            self.step();
        }
        let pc = [0, 1].map(|n| self.chip.hart(n).pc());
        panic!(
            "processor {which} does not come to {label}: {pc:#x?}, {:?}",
            self.chip.notes()
        );
    }

    fn x(&self, which: usize, n: u8) -> u32 {
        self.chip.hart(which).read_x(n) as u32
    }

    fn word(&self, addr: u64) -> u32 {
        let mut bytes = [0; 4];
        self.chip.read_ram(addr, &mut bytes).unwrap();
        u32::from_le_bytes(bytes)
    }
}

const A0: u8 = 10;
const A1: u8 = 11;
const A2: u8 = 12;

/// Both processors begin at the entry, each with its number, once the power-on state machine lets them go. The clock is that of the ring.
#[test]
fn from_the_first_volt() {
    let mut bench = Bench::new("main: li a1, 7; end: j end\nother: li a1, 8; far: j far");
    assert!(!bench.chip.is_out(0) && !bench.chip.is_out(1) && !bench.chip.rests());
    bench.until(0, "end").until(1, "far");
    assert_eq!(
        [0, 1].map(|n| (bench.x(n, A0), bench.x(n, A1))),
        [(0, 7), (1, 8)]
    );
    // two of the eight stages of the ring are fast at random after a reset
    let start = Rosc::new(RING).output();
    assert!(start > Some(RING / 8));
    assert_eq!(bench.chip.frequency(Clock::Sys), start);
    assert_eq!(bench.chip.notes(), Notes::default());
    let who = [(); 8].map(|()| bench.step());
    assert!(who.contains(&Some(0)) && who.contains(&Some(1)));
    assert!(bench.chip.rests());
    // the pin RUN holds everything, and then the way begins again
    bench.chip.set_run(false);
    while bench.chip.is_out(0) {
        bench.step();
    }
    bench.step();
    assert!(!bench.chip.is_out(0) && !bench.chip.is_out(1));
    bench.chip.set_run(true);
    bench.until(0, "main").until(0, "end");
    assert_eq!(bench.x(0, A1), 7);
}

#[test]
fn a_character_leaves_at_150_mhz() {
    let mut bench = Bench::new(
        "main:   li    sp, 0x20082000
        call  fast
        li    t0, RESETS + CLEAR
        li    t1, 0x4000240     # IO_BANK0, PADS_BANK0 and UART0
        sw    t1, (t0)
        li    t0, IO
        li    t1, 2
        sw    t1, 4(t0)         # pin 0 is the output of the first serial port
        li    t0, PADS + CLEAR
        li    t1, 1<<8
        sw    t1, 4(t0)
        li    t0, UART
        li    t1, 81
        sw    t1, 0x24(t0)
        li    t1, 24
        sw    t1, 0x28(t0)
        li    t1, 0x70
        sw    t1, 0x2C(t0)
        li    t1, 0x301
        sw    t1, 0x30(t0)
        la    a0, text
next:   lbu   a1, (a0)
        beqz  a1, sent
        sw    a1, (t0)
        addi  a0, a0, 1
        j     next
sent:   lw    a1, 0x18(t0)
        andi  a1, a1, 8
        bnez  a1, sent
end:    j     end
text:   .ascii \"Hazard3\"
        .byte 0
        .balign 4, 0",
    );
    bench.until(0, "end");
    assert_eq!(bench.chip.frequency(Clock::Sys), Some(150_000_000));
    assert_eq!(bench.chip.frequency(Clock::Ref), Some(CRYSTAL));
    assert_eq!(bench.outside.heard(0, 115_200), "Hazard3");
    assert_eq!(bench.chip.notes(), Notes::default());
}

/// A pad is isolated after a power-up, so a pin moves only once its latch is open.
#[test]
fn a_pin_needs_its_latch() {
    let mut bench = Bench::new(
        "main:   li    t0, RESETS + CLEAR
        li    t1, 0x240         # IO_BANK0 and PADS_BANK0
        sw    t1, (t0)
        li    t0, IO
        li    t1, 5
        sw    t1, 25*8+4(t0)
        li    t0, SIO
        li    t1, 1<<25
        sw    t1, 0x38(t0)
        sw    t1, 0x18(t0)
        nop
shut:   li    t2, PADS + CLEAR
        li    a0, 1<<8
        sw    a0, 4+25*4(t2)
        nop
high:   sw    t1, 0x28(t0)
        nop
low:    lw    a1, 4(t0)
        j     low"
            .replace("25*8+4", "204")
            .replace("4+25*4", "104")
            .as_str(),
    );
    let led = |bench: &Bench| {
        let levels = bench.chip.levels();
        (levels.driven >> 25 & 1, levels.high >> 25 & 1)
    };
    bench.until(0, "shut");
    assert_eq!(led(&bench), (0, 0));
    bench.until(0, "high");
    assert_eq!(led(&bench), (1, 1));
    bench.until(0, "low");
    assert_eq!(led(&bench), (1, 0));
    // an input reaches the program two cycles later
    bench.outside.levels = Levels {
        driven: 1 << 3,
        pulled: 0,
        high: 1 << 3,
    };
    for _ in 0..12 {
        bench.step();
    }
    assert_eq!(
        bench.x(0, A1) >> 3 & 1,
        0,
        "the input of a pad is off after a reset"
    );
}

/// The flash memory answers once its six pads are open; before, its bytes go nowhere.
#[test]
fn the_flash_memory_is_read_through_the_cache() {
    let body = |pads: &str| {
        format!(
            "main:   li    t0, RESETS + CLEAR
        li    t1, 0x480         # IO_QSPI and PADS_QSPI
        sw    t1, (t0)
        li    t0, IO_FLASH
        sw    zero, 0x14(t0); sw zero, 0x1C(t0); sw zero, 0x24(t0); sw zero, 0x2C(t0); sw zero, 0x34(t0); sw zero, 0x3C(t0)
        {pads}
        li    t0, 0x10000100
        lw    a0, 4(t0)
        lw    a1, (t0)
        lw    a2, 0x4(t0)
end:    j     end"
        )
    };
    let open = "li t0, PADS_FLASH + CLEAR; li t1, 1<<8; sw t1, 4(t0); sw t1, 8(t0); sw t1, 12(t0); sw t1, 16(t0); sw t1, 20(t0); sw t1, 24(t0)";
    let mut bench = Bench::new(&body(open));
    bench.until(0, "end");
    assert_eq!(
        [A0, A1, A2].map(|n| bench.x(0, n)),
        [0x0607_0405, 0x0203_0001, 0x0607_0405]
    );
    assert_eq!(bench.chip.notes(), Notes::default());
    // a command, three bytes of the address, and one line of eight bytes
    assert_eq!(bench.outside.frames, 12);
    let mut bench = Bench::new(&body(""));
    bench.until(0, "end");
    assert_eq!((bench.x(0, A0), bench.outside.frames), (0, 0));
    assert_eq!(
        bench.chip.notes(),
        Notes {
            silent: 12,
            ..Notes::default()
        }
    );
}

/// What opens the way to the flash memory.
const CONNECTED: &str = "li t0, RESETS + CLEAR; li t1, 0x480; sw t1, (t0)
        li    t0, IO_FLASH
        sw    zero, 0x14(t0); sw zero, 0x1C(t0); sw zero, 0x24(t0); sw zero, 0x2C(t0); sw zero, 0x34(t0); sw zero, 0x3C(t0)
        li    t0, PADS_FLASH + CLEAR; li t1, 1<<8; sw t1, 4(t0); sw t1, 8(t0); sw t1, 12(t0); sw t1, 16(t0); sw t1, 20(t0); sw t1, 24(t0)";

/// Past the cache, a read that follows soon goes on where the one before ended. After a pause it begins with a command again.
#[test]
fn reads_that_follow_one_another() {
    let mut bench = Bench::new(&format!(
        "main:   {CONNECTED}
        li    t0, 0x14000100
one:    lw    a0, (t0)
two:    lw    a1, 4(t0)
three:  li    t1, 40
pause:  addi  t1, t1, -1
        bnez  t1, pause
four:   lw    a2, 8(t0)
end:    j     end"
    ));
    let steps = [("two", 8), ("three", 12), ("four", 12), ("end", 20)];
    for (label, frames) in steps {
        bench.until(0, label);
        assert_eq!(bench.outside.frames, frames, "{label}");
    }
    assert_eq!(
        [A0, A1, A2].map(|n| bench.x(0, n)),
        [0x0203_0001, 0x0607_0405, 0x0A0B_0809]
    );
}

/// Two processors that read at the same time: one waits for the other.
#[test]
fn one_waits_for_the_flash_memory() {
    let mut bench = Bench::new(&format!(
        "main:   {CONNECTED}
        li    t0, 0x14000100
        li    t1, 0x20000000
one:    sw    t0, (t1)
        lw    a0, (t0)
end:    j     end
other:  li    t0, 0x14000200
        li    t1, 0x20000000
        sw    zero, (t1)
wait:   lw    a0, (t1)
        beqz  a0, wait
        lw    a1, (t0)
done:   j     done"
    ));
    let mut at = |which: usize, label: &str| {
        bench.until(which, label);
        bench.chip.cycles()
    };
    let [begin, first, second] = [at(0, "one"), at(0, "end"), at(1, "done")];
    let alone = first - begin;
    assert!(
        (alone - 10..alone + 10).contains(&(second - first)),
        "{alone} {}",
        second - first
    );
    assert_eq!([bench.x(0, A0), bench.x(1, A1)], [0x0203_0001, 0x0100_0302]);
    // no pin moves later than that
    assert_eq!(bench.outside.longest, 32);
}

/// The pin `RUN` ends an instruction that waits, and one that repeats itself.
#[test]
fn a_reset_forgets_what_was_under_way() {
    let mut bench = Bench::new(&format!(
        "main: {CONNECTED}; li t0, 0x14000100; one: lw a0, (t0); j main\nother: j other"
    ));
    bench.until(0, "one");
    while !(bench.chip.cores[0].left > 60 && bench.chip.cores[1].stays) {
        bench.step();
    }
    bench.chip.set_run(false);
    while bench.chip.is_out(0) {
        bench.step();
    }
    bench.chip.set_run(true);
    while !bench.chip.is_out(0) {
        bench.step();
    }
    assert_eq!(
        [0, 1].map(|n| (
            bench.chip.cores[n].left,
            bench.chip.cores[n].stays,
            bench.chip.hart(n).pc()
        )),
        [(0, false, ENTRY); 2]
    );
}

/// The chip rests if nothing but the outside can move it: not while a program runs, an oscillator starts, a clock is counted, a character leaves,
/// the watchdog counts, or an interrupt waits.
#[test]
fn when_the_chip_rests() {
    let mut bench = Bench::new("main: j main\nother: csrsi mie, 8; far: wfi; j far");
    bench.until(0, "main");
    assert!(!bench.chip.rests(), "it has just come");
    bench.put(0x4002_0000, 0);
    bench.pass(20);
    let busy: [(&str, &[(u32, u32)]); 3] = [
        (
            "the crystal starts",
            &[(0x4004_800C, 1), (0x4004_8000, 0xFA_BAA0)],
        ),
        (
            "a clock is counted",
            &[(0x4001_008C, 12_000), (0x4001_00A0, 1)],
        ),
        (
            "a character leaves",
            &[
                (0x4001_0048, 1 << 11),
                (0x4007_0024, 1),
                (0x4007_002C, 0x60),
                (0x4007_0030, 0x301),
                (0x4007_0000, 1),
            ],
        ),
    ];
    for (what, writes) in busy {
        assert!(bench.chip.rests(), "before {what}");
        writes
            .iter()
            .for_each(|(addr, value)| bench.put(*addr, *value));
        assert!(!bench.chip.rests(), "{what}");
        bench.pass(6_000);
    }
    assert!(bench.chip.rests());
    // processor 1 hears its call although it sleeps, and rests again once that is taken back
    bench.put(0xD000_01A0, 2);
    assert!(!bench.chip.rests());
    bench.put(0xD000_01A0, 2 << 8);
    bench.pass(40);
    assert!(bench.chip.rests());
    // and processor 0, which has not said that it listens, does not hear its own
    bench.put(0xD000_01A0, 1);
    assert!(bench.chip.rests());
    // the ticks alone move nobody, and a watchdog does
    bench.put(0x4010_801C, 511);
    bench.put(0x4010_8018, 1);
    assert!(bench.chip.rests());
    bench.put(0x400D_8000, 1 << 30);
    assert!(!bench.chip.rests());
    bench.put(0x400D_8000, 0);
    assert!(bench.chip.rests());
    bench.put(0x4001_0030, 2);
    bench.pass(20);
    bench.put(0x4004_8000, 0xD1_E000);
    bench.pass(20);
    assert_eq!(bench.chip.frequency(Clock::Ref), None);
    assert!(bench.chip.rests());
    // a program that runs does not rest, unless its clock stands
    let mut bench = Bench::new("main: addi a0, a0, 1; j main");
    bench.until(0, "main").pass(20);
    assert!(!bench.chip.rests());
    bench.put(0x400E_8000, 0xD1_E000);
    bench.pass(3);
    assert_eq!(bench.step(), None);
    assert!(bench.chip.rests());
}

/// What is still to come keeps the chip from its rest if a processor listens to it: an alarm, its own time, and what the serial port says of a
/// character that stays there.
#[test]
fn what_a_processor_awaits() {
    // processor 1 sleeps and listens to the first alarm of the first timer, to the second one of the second, to the first serial port, and to its time
    let mut bench = Bench::new(
        "main: j main
other:  li    t0, 0x880
        csrw  mie, t0
        li    t0, 0x210000
        csrs  0xBE0, t0
        li    t0, 0x20002
        csrs  0xBE0, t0
far:    wfi
        j     far",
    );
    bench.until(0, "main").until(1, "far");
    bench.put(0x4002_0000, 0);
    bench.pass(40);
    assert!(bench.chip.rests());
    assert_eq!(
        [0, 1, 4, 5, 32, 33, 34].map(|line| bench.chip.listens_to(line)),
        [true, false, false, true, false, true, false]
    );
    for (timer, alarm, hears) in [(0, 0, true), (0, 1, false), (1, 0, false), (1, 1, true)] {
        let timer = [0x400B_0000, 0x400B_8000][timer];
        bench.put(timer + 0x10 + 4 * alarm, 100);
        assert!(bench.chip.rests(), "it does not interrupt");
        bench.put(timer + 0x40, 1 << alarm);
        assert_eq!(bench.chip.rests(), !hears, "{timer:#x} {alarm}");
        bench.put(timer + 0x20, 1 << alarm);
        assert!(bench.chip.rests());
    }
    // the time of processor 0 is not its own
    for (which, rests) in [(0, true), (1, false)] {
        let sio = &mut bench.chip.rest.sio;
        sio.store(which, Side::Secure, 0x1BC, AccessWidth::W, 1)
            .unwrap();
        assert_eq!(bench.chip.rests(), rests);
    }
    // it stands
    bench.put(0xD000_01A4, 0);
    assert!(bench.chip.rests());
    // a character has come, and after the time of 32 bits the port would say so, if it were asked to
    for (addr, value) in [(0x4007_0024, 1), (0x4007_002C, 0x70), (0x4007_0030, 0x301)] {
        bench.put(addr, value);
    }
    let port = &mut bench.chip.rest.uarts[0];
    for (level, bits) in [(true, 2), (false, 9), (true, 2)] {
        port.set_rx(level);
        port.advance(16 * bits);
    }
    assert!(!bench.chip.rests());
    bench.chip.rest.uarts[0].advance(16 * 32);
    assert!(bench.chip.rests());
}

/// A jump to where it is ends with an interrupt only if the processor lets it in, and a sleep ends in any case (§3.8.6).
#[test]
fn who_takes_an_interrupt() {
    for (lets_in, rests) in [("", true), ("csrsi mstatus, 8", false)] {
        let mut bench = Bench::new(&format!(
            "main: csrsi mie, 8; {lets_in}\nhere: j here\nother: j other"
        ));
        bench.until(0, "here").pass(40);
        bench.chip.cores[0].stays = true;
        bench.chip.cores[1].stays = true;
        assert!(bench.chip.rests());
        bench.put(0xD000_01A0, 1);
        assert_eq!(bench.chip.rests(), rests);
    }
}

/// An exception takes three cycles (§3.8.7), and who watches the step is told.
#[test]
fn the_time_of_an_exception() {
    #[derive(Default)]
    struct Seen(Vec<HartEvent>);
    impl HartObserver for Seen {
        fn event(&mut self, event: HartEvent) {
            self.0.push(event);
        }
    }
    let mut bench = Bench::new(
        "main: la t0, handler; csrw mtvec, t0\none: ecall\n.balign 4\nhandler: j handler",
    );
    let (before, mut seen) = (bench.until(0, "one").chip.cycles(), Seen::default());
    while bench.chip.hart(0).pc() != u64::from(bench.rom.value("handler").unwrap())
        || bench.chip.cores[0].left > 0
    {
        bench.chip.step(&mut bench.outside, &mut seen).unwrap();
    }
    assert_eq!(bench.chip.cycles() - before, 3);
    assert!(
        matches!(seen.0[..], [HartEvent::Trap { cause: 11, .. }]),
        "{:?}",
        seen.0
    );
}

/// The secure side reaches the other one behind its own (§3.1.1): a word for the other side of processor 1 comes there and not to its own.
#[test]
fn the_other_side_of_the_processors_block() {
    let mut bench = Bench::bare();
    bench.put(0xD002_0054, 7);
    let sio = &mut bench.chip.rest.sio;
    let has_word = [Side::Secure, Side::NonSecure]
        .map(|side| sio.load(1, side, 0x50, AccessWidth::W).unwrap() & 1);
    assert_eq!(has_word, [0, 1]);
}

/// A timer interrupts through the processor's own controller: line 0, and `meinext` says which.
#[test]
fn a_timer_interrupts() {
    let mut bench = Bench::new(
        "main:   li    sp, 0x20082000
        call  fast
        li    t0, RESETS + CLEAR
        li    t1, 1<<23
        sw    t1, (t0)
        li    t0, TICKS
        li    t1, 12
        sw    t1, 0x1C(t0)
        li    t1, 1
        sw    t1, 0x18(t0)      # a tick for each microsecond
        li    t0, TIMER
        sw    t1, 0x40(t0)
        lw    t2, 0x28(t0)
        addi  t2, t2, 100
        sw    t2, 0x10(t0)
        la    t2, handler
        csrw  mtvec, t2
        li    t2, 0x10000
        csrs  0xBE0, t2
        li    t2, 1<<11
        csrs  mie, t2
        csrsi mstatus, 8
wait:   wfi
        j     wait
        .balign 4, 0
handler: csrr a0, 0xBE4
        lw    a1, 0x28(t0)
        lw    a2, 0x10(t0)
end:    j     end",
    );
    bench.until(0, "wait");
    let before = bench.outside.time;
    bench.until(0, "end");
    let took = bench.outside.time - before;
    assert_eq!(bench.x(0, A0), 0, "the timer's first line");
    assert_eq!(bench.x(0, A1), bench.x(0, A2));
    assert!(
        (98..=101).contains(&(took / 1_000_000)),
        "{took} picoseconds"
    );
}

/// Processor 1 gets a word through the mailbox and a call through a bell, and both count with atomic instructions.
#[test]
fn two_processors_work_together() {
    let count = "
        li    a4, 200
        li    a3, 0x20000100
        li    a5, 1
@:      lr.w  a2, (a3)
        addi  a2, a2, 1
        sc.w  a1, a2, (a3)
        bnez  a1, @
        amoadd.w zero, a5, (a3)
        addi  a4, a4, -1
        bnez  a4, @";
    let mut bench = Bench::new(&format!(
        "main:   li    t0, 0x20000100
        sw    zero, (t0)
        li    t0, SIO
        li    t1, 0x1234
        sw    t1, 0x54(t0)
{}
ready:  lw    t1, 0x188(t0)
        beqz  t1, ready
end:    j     end
other:  li    t0, SIO
empty:  lw    t1, 0x50(t0)
        andi  t1, t1, 1
        beqz  t1, empty
        lw    a0, 0x58(t0)
{}
        li    t1, 4
        sw    t1, 0x180(t0)
far:    j     far",
        count.replace('@', "mine"),
        count.replace('@', "yours")
    ));
    bench.until(0, "end").until(1, "far");
    assert_eq!(bench.x(1, A0), 0x1234);
    assert_eq!(bench.word(0x2000_0100), 800);
    assert_eq!(bench.chip.notes(), Notes::default());
}

/// The watchdog takes the processors back to their entry, and what it was told to remember is still there.
#[test]
fn the_watchdog_begins_again() {
    let mut bench = Bench::new(
        "main:   li    t0, WATCHDOG
        lw    a0, 0xC(t0)
        lw    a1, 8(t0)
        bnez  a0, again
        li    t1, 77
        sw    t1, 0xC(t0)
        li    t1, 0x01FFFFFF
        li    t2, 0x40018000
        sw    t1, 8(t2)         # everything that the power-on state machine has
        li    t2, TICKS
        li    t1, 12
        sw    t1, 0x34(t2)
        li    t1, 1
        sw    t1, 0x30(t2)
        li    t1, 50
        sw    t1, 4(t0)
        li    t1, 1<<30
        sw    t1, (t0)
bite:   j     bite
again:  j     again",
    );
    bench.until(0, "bite").until(0, "again");
    assert_eq!((bench.x(0, A0), bench.x(0, A1) & 3), (77, 1));
}

/// A program in user mode has the memories and what is its own; the rest is a fault for it.
#[test]
fn user_mode_reaches_little() {
    let probe = |addr: u32| {
        let mut bench = Bench::new(&format!(
            "main:   li    t0, RESETS + CLEAR
        li    t1, -1
        sw    t1, (t0)
        la    t0, handler
        csrw  mtvec, t0
        li    t0, 0x1F          # one region that has everything
        li    t1, -1
        csrw  pmpaddr0, t1
        csrw  pmpcfg0, t0
        li    t0, 3<<11
        csrc  mstatus, t0
        la    t0, user
        csrw  mepc, t0
        li    a0, 99
        mret
user:   li    t0, {addr:#x}
        lw    a1, (t0)
        ecall
        .balign 4, 0
handler: csrr a0, mcause
end:    j     end"
        ));
        bench.until(0, "end");
        (bench.x(0, A0), bench.chip.notes().forbidden)
    };
    for open in [0x100, 0x2000_0000, 0x2008_1FFC, 0x4000_0000, 0xD000_0000] {
        assert_eq!(probe(open), (8, 0), "{open:#x}");
    }
    for shut in [
        0x4001_0000,
        0x4002_8000,
        0x400D_8000,
        0x5050_0000,
        0xD002_0000,
    ] {
        assert_eq!(probe(shut), (5, 1), "{shut:#x}");
    }
}

/// What has no model, what is not there, and what is held in reset, each with its note.
#[test]
fn every_note() {
    let probe = |addr: u32, is_store: bool| {
        let access = if is_store { "sw" } else { "lw" };
        let mut bench = Bench::new(&format!(
            "main:   la    t0, handler
        csrw  mtvec, t0
        li    a1, 9
        li    t0, {addr:#x}
        {access} a1, (t0)
        li    a0, 0
end:    j     end
        .balign 4, 0
handler: csrr a0, mcause
        j     end"
        ));
        bench.until(0, "end");
        (bench.x(0, A0), bench.x(0, A1), bench.chip.notes())
    };
    let none = Notes::default();
    for addr in [
        0x4006_0000,
        0x4006_8000,
        0x4008_0000,
        0x400A_0000,
        0x4010_0000,
        0x4012_0000,
        0x5000_0000,
        0x5020_0000,
    ] {
        assert_eq!(
            probe(addr, false),
            (
                5,
                9,
                Notes {
                    unmodelled: 1,
                    ..none
                }
            ),
            "{addr:#x}"
        );
    }
    for addr in [
        0x8000,
        0x2008_2000,
        0x4011_0000,
        0x4018_0000,
        0x5070_0000,
        0xE000_0000,
    ] {
        assert_eq!(
            probe(addr, false),
            (
                5,
                9,
                Notes {
                    unmapped: 1,
                    ..none
                }
            ),
            "{addr:#x}"
        );
        assert_eq!(
            probe(addr, true),
            (
                7,
                9,
                Notes {
                    unmapped: 1,
                    ..none
                }
            ),
            "{addr:#x}"
        );
    }
    for addr in [
        0x4000_0000,
        0x4002_8000,
        0x4005_0000,
        0x4007_0000,
        0x400B_0000,
    ] {
        assert_eq!(
            probe(addr, false),
            (0, 0, Notes { held: 1, ..none }),
            "{addr:#x}"
        );
    }
    assert_eq!(
        probe(0x40, true),
        (
            0,
            9,
            Notes {
                rom_writes: 1,
                ..none
            }
        )
    );
}

/// The processor's own times: a loop of three cycles with its branch, a division, a value right after its load, and a jump.
#[test]
fn the_time_of_an_instruction() {
    let mut bench = Bench::new(
        "main: li a1, 100; li t1, 0x20000000; .balign 4
turn:   addi a1, a1, -1; nop; bnez a1, turn
one:    divu a0, a1, a1
two:    lw a0, (t1)
three:  add a0, a0, a0
four:   call end
        nop
end:    j end",
    );
    let mut at = |label: &str| {
        bench.until(0, label);
        bench.chip.cycles()
    };
    let times = ["turn", "one", "two", "three", "four", "end"].map(&mut at);
    let steps: Vec<_> = times.windows(2).map(|two| two[1] - two[0]).collect();
    // two branches of the hundred were not foreseen; `call` is two instructions
    assert_eq!(steps, [302, 18, 1, 2, 3]);
}

/// A program reads the same times from the processor's own counter, once it has let that count (§3.8.9).
#[test]
fn the_counter_of_the_cycles() {
    let mut bench = Bench::new(
        "main: li t0, CLOCKS; li a4, 5; csrr a2, 0xB00
        csrw 0x320, zero
        csrr a0, 0xB00
        divu a5, a4, a4
        lw a5, (t0)
        nop
        csrr a1, 0xB00
        csrw 0x320, a4
        csrr a2, 0xB00
        nop
        csrr a3, 0xB00
end:    j end",
    );
    bench.until(0, "end");
    // the reading itself, a division, a register behind the slower bridge, and one more
    assert_eq!(bench.x(0, A1) - bench.x(0, A0), 1 + 18 + 3 + 1);
    assert_eq!(bench.x(0, A2), bench.x(0, 13));
}

/// An interrupt comes to a processor that is at work, and not only to one that waits for it.
#[test]
fn an_interrupt_comes_to_one_at_work() {
    let mut bench = Bench::new(
        "main:   la    t0, handler
        csrw  mtvec, t0
        csrsi mie, 8
        csrsi mstatus, 8
work:   addi  a5, a5, 1
        j     work
        .balign 4, 0
handler: csrr a0, mcause
end:    j     end",
    );
    bench.until(0, "work").pass(20);
    assert_eq!(bench.x(0, A0), 0);
    bench.put(0xD000_01A0, 1);
    bench.pass(8);
    assert_eq!(bench.x(0, A0), 0x8000_0003);
}

/// Processor 0 listens to the second alarm of the first timer and to the second serial port, and processor 1 to nothing.
#[test]
fn processor_0_awaits_something_too() {
    let mut bench = Bench::new(
        "main:   li    t0, 0x800
        csrw  mie, t0
        li    t0, 0x20000
        csrs  0xBE0, t0
        li    t0, 0x40002
        csrs  0xBE0, t0
far:    wfi
        j     far
other:  j     other",
    );
    bench.until(0, "far").until(1, "other");
    bench.put(0x4002_0000, 0);
    bench.pass(40);
    assert!(bench.chip.rests());
    assert_eq!(
        [0, 1, 33, 34].map(|line| bench.chip.listens_to(line)),
        [false, true, false, true]
    );
    bench.put(0x400B_0014, 100);
    bench.put(0x400B_0040, 2);
    assert!(!bench.chip.rests());
    bench.put(0x400B_0020, 2);
    assert!(bench.chip.rests());
    for (addr, value) in [(0x4007_8024, 1), (0x4007_802C, 0x70), (0x4007_8030, 0x301)] {
        bench.put(addr, value);
    }
    let port = &mut bench.chip.rest.uarts[1];
    for (level, bits) in [(true, 2), (false, 9), (true, 2)] {
        port.set_rx(level);
        port.advance(16 * bits);
    }
    assert!(!bench.chip.rests());
}

/// A processor that sleeps lets the other one go on, and has no turn until something wakes it. Its counter has every cycle of that time.
#[test]
fn a_processor_sleeps() {
    let mut bench = Bench::new(
        "main: li t0, SIO; li t1, 2; li a4, 40; li a5, 7
again: divu a5, a5, a4
        addi a4, a4, -1
        bnez a4, again
        sw t1, 0x1A0(t0)
here:   j here
other:  csrsi mie, 8
        csrw 0x320, zero
first:  csrr a0, 0xB00
        wfi
        csrr a1, 0xB00
last:   j last",
    );
    bench.until(1, "first");
    let from = bench.chip.cycles();
    let mut turns = [0; 2];
    while bench.x(1, A1) == 0 {
        if let Some(which) = bench.step() {
            turns[which] += 1;
        }
    }
    let took = bench.chip.cycles() - from;
    // a sleep of 40 divisions, in which only the other processor has turns
    assert!(took > 40 * 18 && turns[0] > 120, "{took} {turns:?}");
    assert_eq!(turns[1], 3);
    assert_eq!(u64::from(bench.x(1, A1) - bench.x(1, A0)), took - 1);
}

/// A read of a register takes three cycles and a write four; the memories take one.
#[test]
fn the_time_of_an_access() {
    let mut bench = Bench::new("main: li t0, CLOCKS; li t1, 0x20000000\none: lw a0, (t0)\ntwo: sw a0, 0x34(t0)\nthree: lw a0, (t1)\nfour: lw a0, 4(t0)\nend: j end");
    let mut at = |label: &str| {
        bench.until(0, label);
        bench.chip.cycles()
    };
    let times = ["one", "two", "three", "four", "end"].map(&mut at);
    let steps: Vec<_> = times.windows(2).map(|two| two[1] - two[0]).collect();
    assert_eq!(steps, [3, 4, 1, 3]);
}

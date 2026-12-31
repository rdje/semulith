//! What stands behind the pins of the chip: for each pin its function, its pad, and the wire outside; and the lines of the flash memory.
//!
//! The six lines of the flash memory carry what its interface sends only if a program, which is usually the boot program, has given the pins
//! that function and has set up their pads. Until then the memory hears nothing, and each byte for it is counted. That a program moves
//! these lines by hand is not modelled.

use super::{Around, Rest};
use crate::rp2040_io::{Drive, To};
use crate::rp2040_pads::Outside;
use crate::rp2350_io::{Bank, Signal};
use crate::rp2350_pads::Pads;
use crate::rp2350_qmi::Qmi;
use crate::rp2350_xip::{Memory, Xip};
use crate::spi::{Frame, Wires};
use std::collections::VecDeque;

/// How many pins there are for the board. The smaller package has the first 30.
pub const PINS: usize = 48;
/// So many cycles pass until a program sees an input, unless it has switched that off for a pin (`PROC_IN_SYNC_BYPASS`, §12.15.2).
const SYNCHRONISER: u64 = 2;

/// The pads of the lines SCLK, SS, SD0, SD1, SD2 and SD3 (§9.11.4), which are pins 2 to 7 of their bank (§9.11.2).
const PAD: [usize; 6] = [0, 5, 1, 2, 3, 4];
const FIRST: usize = 2;
/// The one of SS among them.
const SELECT: usize = PAD[1];
/// Where the bank of the flash memory begins in the second word of the processors' block.
const FLASH_BITS: u32 = 24;

/// The levels at the pins, a bit for each, and who makes them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Levels {
    /// The pins that are driven.
    pub driven: u64,
    /// The pins that are pulled to a level, and take it if nobody drives them. The chip does not say this of its own pads.
    pub pulled: u64,
    /// The level of each of them.
    pub high: u64,
}

/// What the devices want at the pins.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Wants {
    sio: [u64; 2],
    sends: [bool; 2],
    takes: [bool; 2],
}

/// What the wires had when they were looked at last.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wiring {
    wants: Wants,
    outside: Levels,
    /// What else hangs on the line that selects the flash memory.
    on_select: Outside,
    ours: Levels,
    /// A register of the functions or of the pads may have changed.
    is_rewired: bool,
    /// The inputs of both banks on their way through the synchroniser, with the cycle in which they arrive.
    under_way: VecDeque<(u64, [u32; 2])>,
    seen: [u32; 2],
    arrived: [u32; 2],
    /// The lines of the flash memory carry what the interface sends.
    is_connected: bool,
    /// A pin selects the second memory.
    has_second: bool,
    /// The crystal's clock, as the clock generators have it.
    pub(super) crystal: Option<u64>,
}

impl Wiring {
    pub(super) fn new() -> Self {
        Self {
            wants: Wants::default(),
            outside: Levels::default(),
            on_select: Outside::Open,
            ours: Levels::default(),
            is_rewired: true,
            under_way: VecDeque::new(),
            seen: [0; 2],
            arrived: [0; 2],
            is_connected: false,
            has_second: false,
            crystal: None,
        }
    }

    pub(super) fn ours(&self) -> Levels {
        self.ours
    }

    /// A program has written to a register of the functions or of the pads, or they were reset.
    pub(super) fn rewire(&mut self) {
        self.is_rewired = true;
    }
}

/// The lines from the interface to the memories outside.
struct Lines<'a> {
    wires: &'a mut dyn Wires,
    is_connected: bool,
    has_second: bool,
    silent: &'a mut u64,
}

impl Wires for Lines<'_> {
    fn select(&mut self, levels: u32) {
        if self.is_connected {
            // Without a pin for it the second memory is never selected.
            self.wires.select(levels | u32::from(!self.has_second) << 1);
        }
    }

    fn transfer(&mut self, frame: Frame) -> u8 {
        if self.is_connected {
            return self.wires.transfer(frame);
        }
        *self.silent += 1;
        0
    }
}

/// The interface as the cache reads and writes through it. The cache itself lets an access wait for the one before.
pub(super) struct Behind<'a> {
    qmi: &'a mut Qmi,
    busy: &'a mut u64,
    lines: Lines<'a>,
}

impl Behind<'_> {
    /// Cycles of the system's clock. The interface knows of those that its own accesses take.
    pub(super) fn advance(&mut self, cycles: u64) {
        let own = cycles.min(*self.busy);
        *self.busy -= own;
        self.qmi.advance(cycles - own, &mut self.lines);
    }
}

impl Memory for Behind<'_> {
    fn fetch(&mut self, address: u32, bytes: u32, is_translated: bool) -> Option<(u64, u64)> {
        let (data, cycles) = self
            .qmi
            .fetch(address, bytes, is_translated, &mut self.lines)
            .ok()?;
        *self.busy += cycles;
        Some((data, cycles))
    }

    fn put(&mut self, address: u32, data: &[u8], is_translated: bool) -> Option<u64> {
        let cycles = self
            .qmi
            .put(address, data, is_translated, &mut self.lines)
            .ok()?;
        *self.busy += cycles;
        Some(cycles)
    }
}

/// Give the six lines what drives them, and say whether each has at both levels what the interface gives it, and the interface what the line has.
/// The lines stay at the high level for whoever reads them meanwhile.
fn carries(bank: &mut Bank, pads: &mut Pads) -> bool {
    let is_given = (FIRST..FIRST + PAD.len()).all(|pin| bank.signal(pin) == Some(Signal::Flash));
    [false, true].into_iter().fold(is_given, |carries, level| {
        bank.drive(|_, signal| Drive {
            level,
            is_enabled: signal == Signal::Flash,
        });
        (0..).zip(PAD).fold(carries, |carries, (line, pad)| {
            pads.drive(pad, bank.output(FIRST + line));
            carries & (pads.level(pad) == level) & (pads.input(pad) == level)
        })
    })
}

impl Rest {
    /// The cache, and the interface behind it with its lines to the memories outside.
    pub(super) fn flash_lines<'a>(
        &'a mut self,
        wires: &'a mut dyn Wires,
    ) -> (&'a mut Xip, Behind<'a>) {
        let lines = Lines {
            wires,
            is_connected: self.wiring.is_connected,
            has_second: self.wiring.has_second,
            silent: &mut self.notes.silent,
        };
        (
            &mut self.xip,
            Behind {
                qmi: &mut self.qmi,
                busy: &mut self.busy,
                lines,
            },
        )
    }

    /// The levels at the pins may have changed, from the inside or from the outside.
    pub(super) fn pins_move<A: Around>(&mut self, around: &mut A) {
        let [levels, enabled] = self.sio.outputs();
        let wants = Wants {
            sio: [levels, enabled]
                .map(|[low, high]| u64::from(low) | u64::from(high & 0xFFFF) << 32),
            sends: [self.uarts[0].tx(), self.uarts[1].tx()],
            takes: [self.uarts[0].rts(), self.uarts[1].rts()],
        };
        let on_select = around.on_select();
        if self.wiring.on_select != on_select {
            self.wiring.on_select = on_select;
            self.pads[1].connect(SELECT, on_select);
            self.wiring.is_rewired = true;
        }
        let is_ours = self.wiring.is_rewired || self.wiring.wants != wants;
        if is_ours {
            if self.wiring.is_rewired {
                self.wiring.is_connected = carries(&mut self.banks[1], &mut self.pads[1]);
                self.wiring.has_second =
                    (0..PINS).any(|pin| self.banks[0].signal(pin) == Some(Signal::SecondSelect));
            }
            (self.wiring.is_rewired, self.wiring.wants) = (false, wants);
            self.drive_user(&wants);
        }
        let outside = around.pins(self.wiring.ours);
        let is_theirs = self.wiring.outside != outside;
        if is_theirs {
            for pin in 0..PINS {
                let has = |bits: u64| bits >> pin & 1 != 0;
                let level = has(outside.high);
                self.pads[0].connect(
                    pin,
                    match (has(outside.driven), has(outside.pulled)) {
                        (true, _) => Outside::Driven(level),
                        (_, true) => Outside::Pulled(level),
                        _ => Outside::Open,
                    },
                );
            }
            self.wiring.outside = outside;
        }
        if is_ours || is_theirs {
            self.hear_user();
        }
        if self.banks.iter().any(|bank| bank.interrupt(To::Wake)) {
            self.xosc.wake();
            self.rosc.wake();
            self.is_retimed = true;
            self.clocks_change();
        }
        self.inputs_arrive();
    }

    fn drive_user(&mut self, wants: &Wants) {
        let on = |level| Drive {
            level,
            is_enabled: true,
        };
        let [levels, enabled] = wants.sio;
        self.banks[0].drive(|pin, signal| match signal {
            Signal::Sio => Drive {
                level: levels >> pin & 1 != 0,
                is_enabled: enabled >> pin & 1 != 0,
            },
            Signal::UartTx(n) => on(wants.sends[usize::from(n)]),
            Signal::UartRts(n) => on(wants.takes[usize::from(n)]),
            // A clock is too fast for a level: [`super::Rp2350::frequency`] tells it.
            Signal::ClockOut(_) => on(false),
            _ => Drive::default(),
        });
        let mut driven = 0;
        for pin in 0..PINS {
            self.pads[0].drive(pin, self.banks[0].output(pin));
            driven |= u64::from(self.pads[0].driven(pin).is_some()) << pin;
        }
        self.wiring.ours.driven = driven;
        self.wiring.ours.high = self.high();
    }

    /// The levels on the wires.
    fn high(&self) -> u64 {
        let level = |pin| u64::from(self.pads[0].level(pin)) << pin;
        (0..PINS).fold(0, |high, pin| high | level(pin))
    }

    /// The functions of the pins get their inputs, and the devices theirs.
    fn hear_user(&mut self) {
        self.wiring.ours.high = self.high();
        for pin in 0..PINS {
            self.banks[0].set_pad(pin, self.pads[0].input(pin));
        }
        for (line, pad) in PAD.into_iter().enumerate() {
            self.banks[1].set_pad(FIRST + line, self.pads[1].input(pad));
        }
        for (n, uart) in (0..).zip(&mut self.uarts) {
            uart.set_rx(self.banks[0].input(Signal::UartRx(n)));
            uart.set_cts(self.banks[0].input(Signal::UartCts(n)));
        }
    }

    /// What the pins have reaches the block of the processors two cycles later.
    fn inputs_arrive(&mut self) {
        let (user, flash) = (self.banks[0].inputs(), self.banks[1].inputs() as u32);
        let seen = [user as u32, (user >> 32) as u32 | flash << FLASH_BITS];
        let wiring = &mut self.wiring;
        if wiring.seen != seen {
            wiring.seen = seen;
            wiring
                .under_way
                .push_back((self.cycles + SYNCHRONISER, seen));
        }
        while let Some((_, levels)) = wiring.under_way.pop_front_if(|(at, _)| *at <= self.cycles) {
            wiring.arrived = levels;
        }
        let bypassed = self.settings.bypassed();
        let bypassed = [bypassed as u32, (bypassed >> 32) as u32];
        self.sio
            .set_inputs([0, 1].map(|n| wiring.arrived[n] & !bypassed[n] | seen[n] & bypassed[n]));
    }
}

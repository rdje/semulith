//! What stands behind the pins of the chip: for each pin its function, its pad, and the wire outside.

use super::{flash, Around, Rest};
use crate::rp2040_io::{Drive, Signal, To};
use crate::rp2040_pads::Outside;
use std::collections::VecDeque;

/// How many pins there are for the board.
pub const PINS: usize = 30;
/// So many cycles pass until a program sees an input, unless it has switched that off for a pin (`PROC_IN_SYNC_BYPASS`, §2.21.2).
const SYNCHRONISER: u64 = 2;

/// The levels at the pins, a bit for each, and who makes them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Levels {
    /// The pins that are driven.
    pub driven: u32,
    /// The pins that are pulled to a level, and take it if nobody drives them. The chip does not say this of its own pads.
    pub pulled: u32,
    /// The level of each of them.
    pub high: u32,
}

/// What the devices want at the pins.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Wants {
    sio: [[u32; 2]; 2],
    sends: [bool; 2],
    takes: [bool; 2],
    gives_power: bool,
}

/// What the wires had when they were looked at last.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wiring {
    wants: Wants,
    outside: Levels,
    ours: Levels,
    /// A register of the functions or of the pads may have changed.
    is_rewired: bool,
    /// The inputs of both banks on their way through the synchroniser, with the cycle in which they arrive.
    under_way: VecDeque<(u64, [u32; 2])>,
    seen: [u32; 2],
    arrived: [u32; 2],
    /// The interface wants the flash memory deselected, and the level that the memory has.
    pub(super) deselects: bool,
    pub(super) is_deselected: Option<bool>,
    /// What else hangs on the line that selects it.
    on_select: Outside,
    /// The other five lines have what the interface gives them.
    pub(super) is_plain: bool,
    /// The crystal's clock, as the clock generators have it.
    pub(super) crystal: Option<u64>,
}

impl Wiring {
    pub(super) fn new() -> Self {
        Self {
            wants: Wants::default(),
            outside: Levels::default(),
            ours: Levels::default(),
            is_rewired: true,
            under_way: VecDeque::new(),
            seen: [0; 2],
            arrived: [0; 2],
            deselects: true,
            is_deselected: None,
            on_select: Outside::Open,
            is_plain: false,
            crystal: None,
        }
    }

    pub(super) fn ours(&self) -> Levels {
        self.ours
    }

    /// The levels that a program gives the lines of the flash memory by hand, and which of them it drives.
    pub(super) fn flash_by_hand(&self) -> [u32; 2] {
        self.wants.sio[1]
    }

    /// A program has written to a register of the functions or of the pads, or they were reset.
    pub(super) fn rewire(&mut self) {
        self.is_rewired = true;
    }

    /// The interface for the flash memory was reset.
    pub(super) fn release(&mut self) {
        self.deselects = true;
        self.is_rewired = true;
    }
}

impl Rest {
    /// The levels at the pins may have changed, from the inside or from the outside.
    pub(super) fn pins_move<A: Around>(&mut self, around: &mut A) {
        let wants = Wants {
            sio: self.sio.outputs(),
            sends: [self.uarts[0].tx(), self.uarts[1].tx()],
            takes: [self.uarts[0].rts(), self.uarts[1].rts()],
            gives_power: self.usb.gives_power(),
        };
        let on_select = around.on_select();
        if self.wiring.on_select != on_select {
            self.wiring.on_select = on_select;
            self.pads[1].connect(flash::PAD[flash::SELECT], on_select);
            self.wiring.is_rewired = true;
        }
        let is_ours = self.wiring.is_rewired || self.wiring.wants != wants;
        if is_ours {
            (self.wiring.is_rewired, self.wiring.wants) = (false, wants);
            self.drive_user(&wants);
            let (_, _, mut lines) = self.flash_lines(around.flash());
            lines.look();
        }
        let outside = around.pins(self.wiring.ours);
        let is_theirs = self.wiring.outside != outside;
        if is_theirs {
            for pin in 0..PINS {
                let has = |bits: u32| bits >> pin & 1 != 0;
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
        }
        self.inputs_arrive();
    }

    fn drive_user(&mut self, wants: &Wants) {
        let on = |level| Drive {
            level,
            is_enabled: true,
        };
        let [levels, enabled] = wants.sio[0];
        self.banks[0].drive(|pin, signal| match signal {
            Signal::Sio => Drive {
                level: levels >> pin & 1 != 0,
                is_enabled: enabled >> pin & 1 != 0,
            },
            Signal::UartTx(n) => on(wants.sends[usize::from(n)]),
            Signal::UartRts(n) => on(wants.takes[usize::from(n)]),
            Signal::UsbPowerOn => on(wants.gives_power),
            // A clock is too fast for a level: [`super::Rp2040::frequency`] tells it.
            Signal::ClockOut(_) => on(false),
            _ => Drive::default(),
        });
        let mut driven = 0;
        for pin in 0..PINS {
            self.pads[0].drive(pin, self.banks[0].output(pin));
            driven |= u32::from(self.pads[0].driven(pin).is_some()) << pin;
        }
        self.wiring.ours.driven = driven;
        self.wiring.ours.high = self.high();
    }

    /// The levels on the wires.
    fn high(&self) -> u32 {
        let level = |pin| u32::from(self.pads[0].level(pin)) << pin;
        (0..PINS).fold(0, |high, pin| high | level(pin))
    }

    /// The functions of the pins get their inputs, and the devices theirs.
    fn hear_user(&mut self) {
        self.wiring.ours.high = self.high();
        for pin in 0..PINS {
            self.banks[0].set_pad(pin, self.pads[0].input(pin));
        }
        for (n, uart) in (0..).zip(&mut self.uarts) {
            uart.set_rx(self.banks[0].input(Signal::UartRx(n)));
            uart.set_cts(self.banks[0].input(Signal::UartCts(n)));
        }
        let input = |signal| self.banks[0].input(signal);
        self.usb
            .set_supply(input(Signal::UsbPower), input(Signal::UsbOvercurrent));
    }

    /// What the pins have reaches the block of the processors two cycles later.
    fn inputs_arrive(&mut self) {
        let seen = [self.banks[0].inputs(), self.banks[1].inputs()];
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
        let through = |late: u32, now: u32, bypassed: u32| late & !bypassed | now & bypassed;
        self.sio.set_inputs(
            through(wiring.arrived[0], seen[0], bypassed as u32 & 0x3FFF_FFFF),
            through(wiring.arrived[1], seen[1], (bypassed >> 30) as u32),
        );
    }
}

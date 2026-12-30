//! The lines from the chip to its flash memory: the interface, the functions of the six pins, their pads, and the memory.
//!
//! A frame usually passes as it is. But a program can take the pins away from the interface, turn their levels, or switch the pads'
//! outputs off, and the boot program does so to end a state of the memory. Then the memory gets what the lines really have.

use super::pins::Wiring;
use super::Rest;
use crate::rp2040_io::{Bank, Drive, Signal};
use crate::rp2040_pads::{Outside, Pads};
use crate::rp2040_ssi::Ssi;
use crate::rp2040_xip::{Cache, Memory};
use crate::spi::{Frame, Wires};

/// The pins by their number in the bank of functions (§2.19.2), and the pads by theirs (§2.19.6.4).
const CLOCK: usize = 0;
pub(super) const SELECT: usize = 1;
const DATA: usize = 2;
const PINS: usize = 6;
pub(super) const PAD: [usize; PINS] = [0, 5, 1, 2, 3, 4];

/// The lines, as the interface uses them.
pub struct Lines<'a> {
    bank: &'a mut Bank,
    pads: &'a mut Pads,
    wiring: &'a mut Wiring,
    wires: &'a mut dyn Wires,
    silent: &'a mut u64,
}

impl Lines<'_> {
    /// The interface does this at its lines, and a program at those that it has taken. The levels of the six follow.
    fn drive(&mut self, does: impl Fn(usize) -> Drive) {
        let [levels, enabled] = self.wiring.flash_by_hand();
        self.bank.drive(|pin, signal| match signal {
            Signal::Flash => does(pin),
            Signal::Sio => Drive {
                level: levels >> pin & 1 != 0,
                is_enabled: enabled >> pin & 1 != 0,
            },
            _ => Drive::default(),
        });
        for (pin, pad) in PAD.into_iter().enumerate() {
            self.pads.drive(pad, self.bank.output(pin));
        }
    }

    fn level(&self, pin: usize) -> bool {
        self.pads.level(PAD[pin])
    }

    /// Whether the line `pin` has at both levels what the interface gives it, and nothing if it gives nothing.
    fn is_plain(&mut self, pin: usize) -> bool {
        [Some(false), Some(true), None].into_iter().all(|level| {
            let wants = Drive {
                level: level.unwrap_or(false),
                is_enabled: level.is_some(),
            };
            self.drive(|_| wants);
            let is_read = self.pads.input(PAD[pin]) == self.level(pin);
            self.pads.driven(PAD[pin]) == level && is_read
        })
    }

    /// The select pin has the level that the interface, its function and its pad make. The memory hears of a change.
    fn settle(&mut self) {
        let level = self.level(SELECT);
        if self.wiring.is_deselected != Some(level) {
            self.wiring.is_deselected = Some(level);
            self.wires.select(u32::from(level));
        }
    }

    /// A register of the functions or of the pads may have changed, or what a program does at the lines by hand.
    pub(super) fn look(&mut self) {
        self.wiring.is_plain = (0..PINS)
            .filter(|pin| *pin != SELECT)
            .all(|pin| self.is_plain(pin));
        self.rest();
    }

    /// What the interface does while it sends nothing.
    fn rest(&mut self) {
        let level = self.wiring.deselects;
        self.drive(|pin| Drive {
            level: pin == SELECT && level,
            is_enabled: pin < DATA,
        });
        for (pin, pad) in PAD.into_iter().enumerate() {
            self.bank.set_pad(pin, self.pads.input(pad));
        }
        self.settle();
    }

    /// A frame over lines that are not what the interface thinks.
    fn detour(&mut self, frame: Frame) -> u8 {
        let deselects = self.wiring.deselects;
        let mut levels = [false; 2];
        for level in [false, true] {
            self.drive(|pin| Drive {
                level: if pin == SELECT { deselects } else { level },
                is_enabled: pin < DATA,
            });
            levels[usize::from(level)] = self.level(CLOCK);
        }
        let is_clocked = levels == [false, true];
        let lanes = frame.lanes as usize;
        let mut sent = 0_u8;
        let clocks = frame.bits.div_ceil(frame.lanes);
        for clock in 1..=clocks {
            let bits = frame
                .sent
                .map(|bits| u32::from(bits) << (clock * frame.lanes) >> 8);
            self.drive(|pin| Drive {
                level: match pin {
                    SELECT => deselects,
                    CLOCK => false,
                    _ => bits.is_some_and(|bits| bits >> (pin - DATA) & 1 != 0),
                },
                is_enabled: pin < DATA || pin - DATA < lanes && bits.is_some(),
            });
            for lane in (0..lanes).rev() {
                sent = sent << 1 | u8::from(self.level(DATA + lane));
            }
        }
        sent <<= 8 - (clocks * frame.lanes).min(8);
        self.settle();
        if !is_clocked {
            *self.silent += 1;
            return 0;
        }
        let answer = self.wires.transfer(Frame {
            sent: frame.sent.map(|_| sent),
            ..frame
        });
        // With one lane the answer comes over the second line.
        let mut heard = 0;
        for at in (0..8).rev() {
            let pin = DATA + if lanes == 1 { 1 } else { at % lanes };
            let level = answer >> at & 1 != 0;
            self.pads.connect(PAD[pin], Outside::Driven(level));
            self.bank.set_pad(pin, self.pads.input(PAD[pin]));
            // A pin with another function brings the interface nothing (§2.19.2).
            let is_ours = self.bank.signal(pin) == Some(Signal::Flash);
            heard |= u8::from(is_ours && self.bank.inputs() >> pin & 1 != 0) << at;
            self.pads.connect(PAD[pin], Outside::Open);
        }
        heard
    }
}

impl Wires for Lines<'_> {
    fn select(&mut self, levels: u32) {
        self.wiring.deselects = levels & 1 != 0;
        self.rest();
    }

    fn transfer(&mut self, frame: Frame) -> u8 {
        if self.wiring.is_plain {
            self.wires.transfer(frame)
        } else {
            self.detour(frame)
        }
    }
}

impl Rest {
    /// The cache, the interface, and its lines to the memory outside.
    pub(super) fn flash_lines<'a>(
        &'a mut self,
        wires: &'a mut dyn Wires,
    ) -> (&'a mut Cache, &'a mut Ssi, Lines<'a>) {
        let ([_, bank], [_, pads]) = (&mut self.banks, &mut self.pads);
        let lines = Lines {
            bank,
            pads,
            wiring: &mut self.wiring,
            wires,
            silent: &mut self.notes.silent,
        };
        (&mut self.cache, &mut self.ssi, lines)
    }
}

/// The interface as the cache reads through it.
pub struct Behind<'a, 'b> {
    ssi: &'a mut Ssi,
    lines: &'a mut Lines<'b>,
}

impl<'a, 'b> Behind<'a, 'b> {
    pub(super) fn new(ssi: &'a mut Ssi, lines: &'a mut Lines<'b>) -> Self {
        Self { ssi, lines }
    }
}

impl Memory for Behind<'_, '_> {
    fn word(&mut self, address: u32) -> Option<(u32, u64)> {
        self.ssi.fetch(address, self.lines)
    }
}

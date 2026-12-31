//! What stands behind the 42 pins of the chip: who decides for each of them, and what the outside does.
//!
//! A pin has the number that the devices give it: those of the second port follow 31.

use super::Around;
use crate::nrf52833_gpio::{Drive, Port, Taken};
use crate::nrf52833_gpiote::PinEvents;

/// How many pins there are.
pub const PINS: u32 = 42;
/// The pins that the converter can listen to, from `AIN0` on (§7.1).
pub const ANALOG: [u32; 8] = [2, 3, 4, 5, 28, 29, 30, 31];
/// The two pins that can be the antenna of the NFC tag.
const ANTENNA: u64 = 1 << 9 | 1 << 10;

/// The levels at the pins, a bit for each, and who makes them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Levels {
    /// The pins that are driven.
    pub driven: u64,
    /// The pins that are pulled to a level, and take it if nobody drives them.
    pub pulled: u64,
    /// The level of each of them.
    pub high: u64,
}

/// The two pins that a device drives, with their levels: RTS and TXD of a serial port, SCL and SDA of a two-wire master.
pub(super) type Outputs = [Option<(u32, bool)>; 2];
/// The same for a device with four pins.
pub(super) type Four = [Option<(u32, bool)>; 4];

/// What the wires had when they were looked at last.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Wiring {
    ours: Levels,
    outside: Levels,
    levels: u64,
    fights: bool,
    /// Another device may want a pin.
    is_retaken: bool,
    /// A register of the pins may have changed.
    is_rewired: bool,
    /// The pin that resets the chip, if the user's settings name one.
    reset: Option<u32>,
    /// The pins that belong to the antenna.
    antenna: u64,
}

impl Wiring {
    pub(super) fn new() -> Self {
        Self {
            ours: Levels::default(),
            outside: Levels::default(),
            levels: 0,
            fights: false,
            is_retaken: true,
            is_rewired: false,
            reset: None,
            antenna: 0,
        }
    }

    /// What the chip does with the pins.
    pub(super) fn ours(&self) -> Levels {
        self.ours
    }

    /// The levels of the wires.
    pub(super) fn inputs(&self) -> u64 {
        self.levels
    }

    /// The level of a pin that somebody drives or pulls, if there is one.
    pub(super) fn level(&self, pin: u32) -> Option<bool> {
        let [ours, outside] = [&self.ours, &self.outside];
        let held = ours.driven | ours.pulled | outside.driven | outside.pulled;
        (held >> pin & 1 != 0).then_some(self.levels >> pin & 1 != 0)
    }

    /// Whether both sides drive a pin, to different levels.
    pub(super) fn fights(&self) -> bool {
        self.fights
    }

    /// Whether the pin for the reset is low. It counts as low until its level has been looked at for the first time.
    pub(super) fn is_held(&self) -> bool {
        self.reset.is_some_and(|pin| self.levels >> pin & 1 == 0)
    }

    /// Another device may want a pin, or give it back.
    pub(super) fn retake(&mut self) {
        self.is_retaken = true;
    }

    /// A program has written a register of the pins.
    pub(super) fn rewire(&mut self) {
        self.is_rewired = true;
    }

    /// The user's settings count from now on: those for the reset and for the antenna (§4.5.1.4, §4.5.1.6).
    pub(super) fn settings_count(&mut self, settings: &[u8]) {
        let word = |at: usize| {
            u32::from_le_bytes([
                settings[at],
                settings[at + 1],
                settings[at + 2],
                settings[at + 3],
            ])
        };
        let [first, second] = [word(super::bus::PSELRESET), word(super::bus::PSELRESET + 4)];
        let pin = first & 0x3F;
        // Both have to say the same, or no pin resets the chip.
        self.reset = (first == second && first >> 31 == 0 && pin < PINS).then_some(pin);
        self.antenna = if word(super::bus::NFCPINS) & 1 != 0 {
            ANTENNA
        } else {
            0
        };
        self.is_retaken = true;
    }

    /// The chip and the outside agree on every level. The answer is whether one has changed, or who sees it.
    pub(super) fn settle<A: Around>(
        &mut self,
        ports: &mut [Port; 2],
        events: &PinEvents,
        serials: &[Outputs; 3],
        masters: &[Outputs; 2],
        fours: impl Iterator<Item = Four>,
        around: &mut A,
    ) -> bool {
        if std::mem::take(&mut self.is_retaken) {
            take(ports, events, serials, masters, fours);
            self.is_rewired = true;
        }
        let is_rewired = std::mem::take(&mut self.is_rewired);
        if is_rewired {
            self.ours = self.drives(ports);
        }
        let outside = around.passes(self.ours);
        if !is_rewired && outside == self.outside {
            return false;
        }
        self.outside = outside;
        let (ours, both) = (self.ours, self.ours.driven & outside.driven);
        self.fights = both & (ours.high ^ outside.high) != 0;
        // A pin that is driven low is low whoever else drives it, and the pull of the outside is the stronger one.
        let low = ours.driven & !ours.high | outside.driven & !outside.high;
        let driven = ours.driven | outside.driven;
        let pulled = outside.pulled & outside.high | !outside.pulled & ours.pulled & ours.high;
        let levels = (driven & !low | !driven & pulled) & !self.antenna;
        self.levels = levels;
        ports[0].see(levels as u32);
        ports[1].see((levels >> 32) as u32);
        true
    }

    /// What the two ports do with the wires.
    fn drives(&self, ports: &[Port; 2]) -> Levels {
        let mut ours = Levels::default();
        for pin in (0..PINS).filter(|pin| self.antenna >> pin & 1 == 0) {
            let bit = 1 << pin;
            match ports[pin as usize / 32].drive(pin % 32) {
                Drive::Low => ours.driven |= bit,
                Drive::High => (ours.driven, ours.high) = (ours.driven | bit, ours.high | bit),
                Drive::PullsDown => ours.pulled |= bit,
                Drive::PullsUp => (ours.pulled, ours.high) = (ours.pulled | bit, ours.high | bit),
                Drive::Nothing => {}
            }
        }
        if let Some(pin) = self.reset {
            // The pin for the reset is an input with a resistor to the supply, whatever a program writes.
            let bit = 1 << pin;
            ours.driven &= !bit;
            (ours.pulled, ours.high) = (ours.pulled | bit, ours.high | bit);
        }
        ours
    }
}

/// The serial ports, the two-wire masters, the pulse units and the channels for events take their pins, and every other pin goes back to its registers.
fn take(
    ports: &mut [Port; 2],
    events: &PinEvents,
    serials: &[Outputs; 3],
    masters: &[Outputs; 2],
    fours: impl Iterator<Item = Four>,
) {
    let mut taken = [Taken::default(); PINS as usize];
    for (pin, taken) in (0..).zip(&mut taken) {
        *taken = events.taken(pin as usize / 32, pin % 32);
    }
    let pushed = serials.iter().flatten().copied().chain(fours.flatten());
    for (pin, level) in pushed.flatten() {
        if let Some(taken) = taken.get_mut(pin as usize) {
            (taken.is_output, taken.level) = (Some(true), Some(level));
        }
    }
    for (pin, level) in masters.iter().flatten().flatten().copied() {
        if let Some(taken) = taken.get_mut(pin as usize) {
            // It makes a line 0 or lets it go, and never makes it 1.
            (taken.is_output, taken.level) = (Some(!level), Some(false));
        }
    }
    for (pin, taken) in (0..).zip(taken) {
        ports[pin as usize / 32].take(pin % 32, taken);
    }
}

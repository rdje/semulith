//! What stands at which pin (§14.3): the levels that the devices see, and what they decide in place of the port's registers.
//!
//! All pins are in one number: port B in the bits 0 to 7, port C in the bits 8 to 14, and port D in the bits 16 to 23.
use super::Rest;
use crate::atmega328p_clock::Source;
use crate::atmega328p_port::{Outside, Override, Overrides};
use crate::atmega328p_spi::Drive;

// Where the pins of each port begin.
/// Port B.
pub const B: u32 = 0;
/// Port C.
pub const C: u32 = 8;
/// Port D.
pub const D: u32 = 16;
/// The pin RESET.
pub const RESET: u32 = 1 << 14;

/// Which pins somebody drives, and which are high.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Levels {
    /// The pins that are driven.
    pub driven: u32,
    /// The pins that are high.
    pub high: u32,
}

/// SDA and SCL at port C.
const WIRES: u8 = 1 << 4 | 1 << 5;

/// Something decides for these pins as well: all of them get this level, or this direction.
fn set(all: &mut Override, pins: u8, is: bool) {
    all.pins |= pins;
    if is {
        all.to |= pins;
    }
}

/// The same with a bit for each pin.
fn copy(all: &mut Override, pins: u8, from: u8) {
    all.pins |= pins;
    all.to |= from & pins;
}

fn when(is: bool, bit: u8) -> u8 {
    u8::from(is) << bit
}

impl Rest {
    /// How the pins stand, and which of them the chip drives.
    pub(super) fn levels(&self) -> Levels {
        let all = |of: fn(&crate::atmega328p_port::Port) -> u8| {
            [B, C, D]
                .iter()
                .zip(&self.ports)
                .fold(0, |all, (first, port)| all | u32::from(of(port)) << first)
        };
        // The pin RESET is not the port's, as long as it has that task.
        let reset = if self.is_reset_high { RESET } else { 0 };
        Levels {
            driven: all(crate::atmega328p_port::Port::driven),
            high: all(crate::atmega328p_port::Port::levels) | reset,
        }
    }

    /// The outside drives these pins from now on. Whether that resets the chip.
    pub(super) fn connect(&mut self, outside: Levels) -> bool {
        let [driven, high] = [outside.driven, outside.high].map(u32::to_le_bytes);
        for (port, (driven, high)) in self.ports.iter_mut().zip(driven.into_iter().zip(high)) {
            port.connect(Outside { driven, high });
        }
        // The chip has a resistor to the supply at this pin (Table 14-7).
        let is_high = outside.driven & RESET == 0 || outside.high & RESET != 0;
        self.is_reset_high = is_high && self.has_reset_pin();
        self.reset.set_pin(is_high)
    }

    /// The ports get what the devices decide (Tables 14-4, 14-5, 14-7, 14-8, 14-10 and 14-11).
    pub(super) fn follow(&mut self) {
        self.take_the_pins();
        let is_off = self.clock.turns_pull_ups_off();
        let pulls = |port: usize| if is_off { 0 } else { self.ports[port].values() };
        let [mut b, mut c, mut d] = [Overrides::default(); 3];

        let outputs = [
            self.timer0.outputs(),
            self.timer1.outputs(),
            self.timer2.outputs(),
        ];
        let give = |port: &mut Override, timer: usize, output: u8, bit: u8| {
            let one = outputs[timer];
            set(
                port,
                (one.pins >> output & 1) << bit,
                one.to >> output & 1 != 0,
            );
        };
        for (timer, output, bit) in [(1, 0, 1), (1, 1, 2), (2, 0, 3)] {
            give(&mut b.values, timer, output, bit);
        }
        for (timer, output, bit) in [(0, 0, 6), (0, 1, 5), (2, 1, 3)] {
            give(&mut d.values, timer, output, bit);
        }

        let port = self.spi.pins();
        for (bit, drive) in [
            (2, port.select),
            (3, port.to_slave),
            (4, port.to_master),
            (5, port.clock),
        ] {
            match drive {
                Drive::Free => {}
                Drive::Input => {
                    set(&mut b.directions, 1 << bit, false);
                    copy(&mut b.pull_ups, 1 << bit, pulls(0));
                }
                Drive::Level(level) => set(&mut b.values, 1 << bit, level),
            }
        }
        if self.clock.fuses().give_the_clock() {
            // The clock itself is faster than any level of this model.
            set(&mut b.directions, 1, true);
            set(&mut b.values, 1, false);
        }

        if self.twi.has_the_pins() {
            let low = self.twi.pulls();
            copy(&mut c.pull_ups, WIRES, pulls(1));
            copy(
                &mut c.directions,
                WIRES,
                when(low.data, 4) | when(low.clock, 5),
            );
            set(&mut c.values, WIRES, false);
        }

        let serial = self.usart.pins();
        if serial.receives {
            set(&mut d.directions, 1, false);
            copy(&mut d.pull_ups, 1, pulls(2));
        }
        if let Some(level) = serial.transmit {
            set(&mut d.directions, 1 << 1, true);
            set(&mut d.values, 1 << 1, level);
        }
        if let Some(level) = serial.clock {
            set(&mut d.values, 1 << 4, level);
        }

        // A pin that can interrupt keeps its input beside the converter and the comparator. A deep sleep switches the others off as well,
        // which nothing in the chip can tell: no program runs then, and only the pins that can interrupt count.
        let groups = self.peek(0x68);
        let compared = self.comparator.cuts_off();
        for (port, group, cut) in [
            (&mut c, 1, self.converter.cuts_off()),
            (&mut d, 2, when(compared[0], 6) | when(compared[1], 7)),
        ] {
            let interrupts = if groups >> group & 1 != 0 {
                self.peek(0x6B + group)
            } else {
                0
            };
            copy(&mut port.inputs, cut, interrupts);
        }

        for (port, overrides) in self.ports.iter_mut().zip([b, c, d]) {
            port.switch_pull_ups_off(is_off);
            port.set_overrides(overrides);
        }
    }

    /// RSTDISBL is 1: the pin RESET has that task.
    fn has_reset_pin(&self) -> bool {
        self.clock.fuses().high & 0x80 != 0
    }

    /// The pins that the chip has for its clock and its reset, whatever a program says (Tables 14-4 and 14-7).
    pub(super) fn take_the_pins(&mut self) {
        let crystal = match self.clock.fuses().source() {
            Some(Source::Calibrated | Source::Slow) if !self.is_timer2_apart() => 0,
            Some(Source::External) => 1 << 6,
            _ => 1 << 6 | 1 << 7,
        };
        self.ports[0].take(crystal);
        self.ports[1].take(when(self.has_reset_pin(), 6));
    }
}

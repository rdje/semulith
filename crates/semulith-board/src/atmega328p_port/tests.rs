//! A port against its dossier's expected reads, against its table of registers, and against a second account of its
//! rules.
//!
//! The values come from the expectation files, which were derived from the data sheet by hand. Only the stimulus,
//! prose there, is written here.
use super::*;
use crate::atmega328p_bus::tests::every_place;
use crate::atmega328p_bus::ALL;
use crate::expectations::{pins, steps};

const EXAMPLE: &str =
    include_str!("../../../../profiles/atmega328p-port-lab-v0/expectations/example.expected.sexp");
const TOGGLE: &str =
    include_str!("../../../../profiles/atmega328p-port-lab-v0/expectations/toggle.expected.sexp");
const OUTSIDE: &str =
    include_str!("../../../../profiles/atmega328p-port-lab-v0/expectations/outside.expected.sexp");
const SEVEN: &str =
    include_str!("../../../../profiles/atmega328p-port-lab-v0/expectations/seven.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/atmega328p-port-lab-v0/registers.sexp");

/// Replay `file`: each step does its own thing, and then everything that it names is looked at.
fn hold(file: &str, mut port: Port, stimulus: &[&dyn Fn(&mut Port)]) {
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        act(&mut port);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            let at = match *name {
                "pinx" => PIN,
                "ddrx" => DDR,
                "portx" => PORT,
                _ => panic!("{name}"),
            };
            let found = u32::from(port.read(at).unwrap());
            let (mask, bits) = pins(value);
            assert_eq!(
                found & mask,
                bits,
                "step {}: {name} is {found:#x}",
                index + 1
            );
        }
    }
}

/// OUT, with its cycle.
fn out(port: &mut Port, at: u16, data: u8) {
    port.write(at, data, ALL).unwrap();
    port.advance(1);
}

/// SBI or CBI: two cycles, and the store is in the second one.
fn bit(port: &mut Port, at: u16, bit: u8, value: bool) {
    port.advance(1);
    port.write(at, u8::from(value) << bit, 1 << bit).unwrap();
    port.advance(1);
}

fn nop(port: &mut Port) {
    port.advance(1);
}

#[test]
fn the_example_of_the_data_sheet() {
    let mut port = Port::new(ALL);
    port.connect(Outside {
        driven: 0x30,
        high: 0,
    });
    hold(
        EXAMPLE,
        port,
        &[
            &|port| out(port, PORT, 0xC3),
            &|port| out(port, DDR, 0x0F),
            &nop,
        ],
    );
}

#[test]
fn a_lamp() {
    hold(
        TOGGLE,
        Port::new(ALL),
        &[
            &|port| bit(port, DDR, 5, true),
            &|port| bit(port, PIN, 5, true),
            &nop,
            &|port| bit(port, PIN, 5, false),
            &|port| out(port, PIN, 0x21),
            &nop,
        ],
    );
}

#[test]
fn what_is_connected_outside() {
    let connect = |port: &mut Port, driven, high| port.connect(Outside { driven, high });
    hold(
        OUTSIDE,
        Port::new(ALL),
        &[
            &|port| {
                out(port, PORT, ALL);
                nop(port);
            },
            &|port| {
                connect(port, ALL, 0xA5);
                nop(port);
            },
            &|port| {
                connect(port, 0xF0, 0xA0);
                out(port, DDR, 0x0F);
                nop(port);
            },
            &|port| {
                out(port, PORT, 0);
                nop(port);
            },
        ],
    );
}

#[test]
fn a_port_with_seven_pins() {
    hold(
        SEVEN,
        Port::new(0x7F),
        &[
            &|port| out(port, DDR, ALL),
            &|port| {
                out(port, PORT, ALL);
                nop(port);
            },
            &|port| out(port, PIN, ALL),
        ],
    );
}

/// What a single pin depends on.
#[derive(Clone, Copy, Debug)]
struct Pin {
    direction: bool,
    value: bool,
    pud: bool,
    sleeps: bool,
    is_taken: bool,
    /// For each: whether somebody else decides, and what.
    pull_up: (bool, bool),
    output: (bool, bool),
    level: (bool, bool),
    input: (bool, bool),
    outside: (bool, bool),
}

/// What it comes to: driven, pulled, high, seen by the devices, floating, driven twice.
type Result = [bool; 6];

impl Pin {
    fn of(number: u32) -> Self {
        let bit = |place: u32| number >> place & 1 != 0;
        Self {
            direction: bit(0),
            value: bit(1),
            pud: bit(2),
            sleeps: bit(3),
            is_taken: bit(4),
            pull_up: (bit(5), bit(6)),
            output: (bit(7), bit(8)),
            level: (bit(9), bit(10)),
            input: (bit(11), bit(12)),
            outside: (bit(13), bit(14)),
        }
    }

    /// The rules told another way, for one pin.
    fn told(self) -> Result {
        let choice = |(is_decided, to): (bool, bool), own: bool| if is_decided { to } else { own };
        if self.is_taken {
            return [
                false,
                false,
                self.outside.0 && self.outside.1,
                false,
                false,
                false,
            ];
        }
        let is_output = choice(self.output, self.direction);
        let has_pull_up = choice(self.pull_up, !self.direction && self.value && !self.pud);
        let is_high = if is_output {
            choice(self.level, self.value)
        } else if self.outside.0 {
            self.outside.1
        } else {
            has_pull_up
        };
        let is_seen = is_high && choice(self.input, !self.sleeps);
        let is_free = !is_output && !self.outside.0 && !has_pull_up;
        let is_fought = is_output && self.outside.0 && self.outside.1 != is_high;
        [is_output, has_pull_up, is_high, is_seen, is_free, is_fought]
    }
}

/// Every combination, at each pin in turn, with a different one at its neighbours.
#[test]
fn every_combination_beside_a_second_account() {
    for number in 0..1 << 15 {
        let pins: [Pin; 8] =
            std::array::from_fn(|pin| Pin::of((number + pin as u32 * 0x1357) & 0x7FFF));
        let all = |of: &dyn Fn(&Pin) -> bool| {
            (0..8).fold(0, |bits, pin| bits | u8::from(of(&pins[pin])) << pin)
        };
        let decided = |of: &dyn Fn(&Pin) -> (bool, bool)| Override {
            pins: all(&|pin| of(pin).0),
            to: all(&|pin| of(pin).1),
        };
        // PUD and sleep are the same for all pins of a port.
        let (pud, sleeps) = (pins[0].pud, pins[0].sleeps);
        let wanted = pins.map(|pin| Pin { pud, sleeps, ..pin }.told());
        let mut port = Port::new(ALL);
        port.switch_pull_ups_off(pud);
        port.clamp(sleeps);
        port.take(all(&|pin| pin.is_taken));
        port.set_overrides(Overrides {
            pull_ups: decided(&|pin| pin.pull_up),
            directions: decided(&|pin| pin.output),
            values: decided(&|pin| pin.level),
            inputs: decided(&|pin| pin.input),
        });
        port.connect(Outside {
            driven: all(&|pin| pin.outside.0),
            high: all(&|pin| pin.outside.1),
        });
        out(&mut port, DDR, all(&|pin| pin.direction));
        out(&mut port, PORT, all(&|pin| pin.value));
        port.advance(2);
        let found = [
            port.driven(),
            port.pulled(),
            port.levels(),
            port.inputs(),
            port.floating(),
            port.fights(),
        ];
        for (which, bits) in found.into_iter().enumerate() {
            let wanted = (0..8).fold(0, |all, pin| all | u8::from(wanted[pin][which]) << pin);
            assert_eq!(bits, wanted, "{which} of {number:#x}");
        }
        assert_eq!(port.read(PIN), Some(port.inputs()));
        assert_eq!(port.values(), all(&|pin| pin.value));
    }
}

/// Many cycles at once end where one after another do.
#[test]
fn cycles_at_once_and_one_by_one() {
    for (before, cycles) in [(0, 0), (0, 1), (0, 2), (0, 3), (1, 1), (0, u64::MAX)] {
        let mut port = Port::new(ALL);
        port.connect(Outside {
            driven: 0xF0,
            high: 0x50,
        });
        port.advance(before);
        port.write(DDR, 0x0F, ALL).unwrap();
        port.write(PORT, 0x03, ALL).unwrap();
        let mut slow = port.clone();
        port.advance(cycles);
        (0..cycles.min(5)).for_each(|_| slow.advance(1));
        assert_eq!(port, slow, "{cycles} cycles");
        let (seen, shown) = match cycles {
            0 => (0, 0),
            1 => (0x50, 0x0F),
            _ => (0x53, 0x0F),
        };
        assert_eq!(
            (port.read(PIN), port.driven()),
            (Some(seen), shown),
            "{cycles} cycles"
        );
    }
}

/// After a reset only that is left which the owner has said.
#[test]
fn a_reset() {
    let mut port = Port::new(0x7F);
    port.take(0x40);
    port.connect(Outside { driven: 1, high: 1 });
    port.switch_pull_ups_off(true);
    let before = port.clone();
    out(&mut port, DDR, 0x0C);
    out(&mut port, PORT, 0x0F);
    port.advance(2);
    assert_ne!(port, before);
    port.reset();
    assert_eq!(port, before);
}

#[test]
fn the_registers_are_where_the_table_has_them() {
    every_place(REGISTERS, || Port::new(ALL));
}

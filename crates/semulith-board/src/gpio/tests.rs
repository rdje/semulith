//! The pins against their dossier's expected reads, then against the circuit of a single pin.
//!
//! The values come from the expectation files, which were derived from the manual by hand.
//! Only the stimulus, prose there, is written here.
use super::*;
use crate::expectations::{steps, Pinned};
use crate::registers::tests::{every_place_of, of_part};
use crate::registers::Access;
use AccessWidth::W;

const LEVELS: &str =
    include_str!("../../../../profiles/sifive-gpio-lab-v0/expectations/levels.expected.sexp");
const INTERRUPTS: &str =
    include_str!("../../../../profiles/sifive-gpio-lab-v0/expectations/interrupts.expected.sexp");
const FUNCTIONS: &str =
    include_str!("../../../../profiles/sifive-gpio-lab-v0/expectations/functions.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/sifive-gpio-lab-v0/registers.sexp");

const HIGH_IE: u64 = 0x28;
const FALL_IE: u64 = 0x20;

/// What a step does before its reads.
enum Act {
    Reset,
    Store(u64, u32),
    Outside(u32, u32),
}
use Act::{Outside, Reset, Store};

/// Hold everything a step names to its value: a register of the dossier's table by a load.
fn observe(gpio: &mut Gpio, number: usize, pinned: &[Pinned<'_>]) {
    assert!(!pinned.is_empty(), "step {number} pins nothing");
    for (name, value) in pinned {
        let wanted = u32::from_str_radix(value.strip_prefix("0x").unwrap(), 16).unwrap();
        let found = match *name {
            "driven" => gpio.pins().pins,
            "pins" => gpio.pins().value,
            "interrupts" => gpio.interrupts(),
            register => {
                let table = of_part(REGISTERS);
                let register = table.iter().find(|row| row.name == register).unwrap();
                gpio.load(register.at, W).unwrap() as u32
            }
        };
        assert_eq!(found, wanted, "step {number}: {name}");
    }
}

fn hold(file: &str, mut gpio: Gpio, stimulus: &[&[Act]]) {
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, acts) in stimulus.iter().enumerate() {
        for act in *acts {
            match *act {
                Reset => gpio.reset(),
                Store(offset, data) => gpio.store(offset, W, data.into()).unwrap(),
                Outside(pins, value) => gpio.outside(Control { pins, value }),
            }
        }
        observe(&mut gpio, index + 1, &steps[index]);
    }
}

#[test]
fn an_output_an_input_a_pull_up_and_an_inverted_pin() {
    hold(
        LEVELS,
        Gpio::new(),
        &[
            &[Reset],
            &[Store(OUTPUT_VAL, 0x0028_0000)],
            &[Store(OUTPUT_EN, 0x0068_0000)],
            &[Store(OUT_XOR, 0x0020_0000)],
            &[Store(INPUT_EN, 0x0008_0001)],
            &[Store(PUE, 1)],
        ],
    );
}

#[test]
fn a_button_that_pulls_its_pin_down() {
    hold(
        INTERRUPTS,
        Gpio::new(),
        &[
            &[Reset, Store(PUE, 0x20), Store(INPUT_EN, 0x20)],
            &[Store(FALL_IE, 0x20)],
            &[Outside(0x20, 0)],
            &[Store(FALL_IE + 4, 0)],
            &[Outside(0, 0)],
            &[Store(FALL_IE + 4, 0x20)],
            &[Store(HIGH_IE, 0x20), Store(HIGH_IE + 4, 0x20)],
            &[Store(HIGH_IE, 0)],
        ],
    );
}

#[test]
fn lights_that_belong_to_a_device_of_the_chip() {
    let mut gpio = Gpio::new();
    let output = |pins, value| Function {
        output: Control { pins, value },
        output_en: Control { pins, value: pins },
        ..Function::default()
    };
    gpio.function(0, output(1 << 17, 1 << 17));
    gpio.function(1, output(0x0068_0000, 0x0048_0000));
    hold(
        FUNCTIONS,
        gpio,
        &[
            &[Reset, Store(IOF_SEL, 0), Store(IOF_EN, 0x0002_0000)],
            &[Store(IOF_SEL, 0x0068_0000), Store(IOF_EN, 0x006A_0000)],
            &[Store(OUT_XOR, 0x0068_0000)],
            &[Store(IOF_SEL, 0x0002_0000)],
        ],
    );
}

#[test]
fn a_new_block_is_one_after_a_reset() {
    let mut gpio = Gpio::new();
    gpio.reset();
    assert_eq!(gpio, Gpio::new());
}

/// What is outside and what the devices want is not the block's to forget.
#[test]
fn a_reset_leaves_what_is_connected() {
    let mut gpio = Gpio::new();
    let output = Control {
        pins: 1 << 17,
        value: 1 << 17,
    };
    let output_en = output;
    gpio.function(
        0,
        Function {
            output,
            output_en,
            ..Function::default()
        },
    );
    gpio.outside(Control { pins: 1, value: 1 });
    gpio.load(0x44, W).unwrap();
    gpio.reset();
    assert_eq!(gpio.off_map(), 1);
    gpio.store(IOF_EN, W, 1 << 17).unwrap();
    assert_eq!(gpio.pins(), output);
    gpio.store(INPUT_EN, W, 1).unwrap();
    assert_eq!(gpio.value(), 1);
}

#[test]
fn the_block_answers_where_its_registers_are() {
    every_place_of(&of_part(REGISTERS), 0x1000, |access, offset, width| {
        let mut gpio = Gpio::new();
        let answer = match access {
            Access::Write => gpio.store(offset, width, 0),
            _ => gpio.load(offset, width).map(|_| ()),
        };
        answer.map(|()| gpio.off_map() == 0)
    });
}

/// One pin, gate by gate as Figure 9 draws it. The names are the figure's.
#[derive(Clone, Copy, Default)]
struct Circuit {
    ds: bool,
    pue: bool,
    oval: bool,
    oe: bool,
    ie: bool,
    iof_sel: bool,
    iof_en: bool,
    out_xor: bool,
    value: bool,
    /// HIGH, LOW, RISE and FALL: pending, then enabled.
    ip: [bool; 4],
    enabled: [bool; 4],
    /// What drives the pad from outside.
    pad: Option<bool>,
    /// What each function does with OVAL, OE, IE and PUE, if it does anything with them.
    iof: [[Option<bool>; 4]; 2],
    exists: [bool; 2],
}

impl Circuit {
    /// The gates from the registers to the pad: OVAL, OE, IE and PUE.
    fn wires(&self) -> [bool; 4] {
        let mut wires = [self.oval, self.oe, self.ie, self.pue];
        let which = usize::from(self.iof_sel);
        if self.iof_en && self.exists[which] {
            for (wire, iof) in wires.iter_mut().zip(self.iof[which]) {
                *wire = iof.unwrap_or(*wire);
            }
        }
        wires[0] ^= self.out_xor;
        wires
    }

    /// Clock the flip-flops until nothing changes any more.
    fn clock(&mut self) {
        for _ in 0..2 {
            let [oval, oe, ie, pue] = self.wires();
            let pad = if oe { oval } else { self.pad.unwrap_or(pue) };
            let next = pad && ie;
            self.ip[2] |= next && !self.value;
            self.ip[3] |= !next && self.value;
            self.value = next;
            self.ip[0] |= self.value;
            self.ip[1] |= !self.value;
        }
    }

    fn register(&mut self, offset: u64) -> Option<&mut bool> {
        Some(match offset {
            0x04 => &mut self.ie,
            0x08 => &mut self.oe,
            0x0C => &mut self.oval,
            0x10 => &mut self.pue,
            0x14 => &mut self.ds,
            0x18 => &mut self.enabled[2],
            0x20 => &mut self.enabled[3],
            0x28 => &mut self.enabled[0],
            0x30 => &mut self.enabled[1],
            0x38 => &mut self.iof_en,
            0x3C => &mut self.iof_sel,
            0x40 => &mut self.out_xor,
            _ => return None,
        })
    }

    fn pending(offset: u64) -> usize {
        [2, 3, 0, 1][(offset as usize - 0x1C) / 8]
    }
}

#[test]
fn random_uses_agree_with_the_circuit_of_each_pin() {
    let mut seed = 0x2545_F491_4F6C_DD1D_u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 16) as u32
    };
    let mut gpio = Gpio::new();
    let mut circuits = [Circuit::default(); 32];
    for (pin, circuit) in circuits.iter_mut().enumerate() {
        circuit.exists = HAS_FUNCTION.map(|has| has >> pin & 1 != 0);
        circuit.clock();
    }
    let (mut fell, mut interrupted) = (0, 0);
    for round in 0..40_000 {
        let bits = |word: u32| move |pin: usize| word >> pin & 1 != 0;
        match next() % 8 {
            0 => {
                let (pins, value) = (next(), next());
                gpio.outside(Control { pins, value });
                for (pin, circuit) in circuits.iter_mut().enumerate() {
                    circuit.pad = bits(pins)(pin).then_some(bits(value)(pin));
                }
            }
            1 => {
                let which = next() as usize % 2;
                let controls: [Control; 4] = std::array::from_fn(|_| Control {
                    pins: next(),
                    value: next(),
                });
                let [output, output_en, input_en, pue] = controls;
                gpio.function(
                    which,
                    Function {
                        output,
                        output_en,
                        input_en,
                        pue,
                    },
                );
                for (pin, circuit) in circuits.iter_mut().enumerate() {
                    circuit.iof[which] = controls
                        .map(|control| bits(control.pins)(pin).then_some(bits(control.value)(pin)));
                }
            }
            2 if next() % 50 == 0 => {
                gpio.reset();
                for circuit in &mut circuits {
                    let Circuit {
                        pad, iof, exists, ..
                    } = *circuit;
                    *circuit = Circuit {
                        pad,
                        iof,
                        exists,
                        ..Circuit::default()
                    };
                }
            }
            _ => {
                let offset = u64::from(next() % 16) * 4 + 4;
                let data = next() & next();
                gpio.store(offset, W, data.into()).unwrap();
                for (pin, circuit) in circuits.iter_mut().enumerate() {
                    match circuit.register(offset) {
                        Some(register) => *register = bits(data)(pin),
                        None => circuit.ip[Circuit::pending(offset)] &= !bits(data)(pin),
                    }
                }
            }
        }
        let mut wanted = [0_u32; 17];
        let (mut interrupts, mut pins, mut levels, mut fights) = (0, 0, 0, 0);
        for (pin, circuit) in circuits.iter_mut().enumerate() {
            circuit.clock();
            let bit = |is_set: bool| u32::from(is_set) << pin;
            wanted[0] |= bit(circuit.value);
            for offset in (4..=0x40).step_by(4) {
                let is_set = match circuit.register(offset) {
                    Some(register) => *register,
                    None => circuit.ip[Circuit::pending(offset)],
                };
                wanted[offset as usize / 4] |= bit(is_set);
            }
            interrupts |= bit((0..4).any(|kind| circuit.ip[kind] && circuit.enabled[kind]));
            let [oval, oe, ..] = circuit.wires();
            pins |= bit(oe);
            levels |= bit(oe && oval);
            fights |= bit(oe && circuit.pad == Some(!oval));
        }
        for (word, wanted) in wanted.into_iter().enumerate() {
            let found = gpio.load(4 * word as u64, W).unwrap();
            assert_eq!(found, u64::from(wanted), "round {round}: {:#x}", 4 * word);
        }
        assert_eq!(gpio.interrupts(), interrupts, "round {round}");
        assert_eq!(
            gpio.pins(),
            Control {
                pins,
                value: levels
            },
            "round {round}"
        );
        assert_eq!(gpio.fights(), fights, "round {round}");
        fell += u32::from(wanted[9] != 0);
        interrupted += u32::from(interrupts != 0);
    }
    assert!(fell > 1000 && interrupted > 1000, "{fell}, {interrupted}");
}

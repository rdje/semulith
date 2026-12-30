//! The arbiters of the bus against their dossier's expected reads, against its table of registers, and against a
//! second account of the rules.
//!
//! The values come from the expectation files, which were derived from the data sheet by hand. Only the stimulus,
//! prose there, is written here.
use super::*;
use crate::expectations::{pins, steps};
use crate::rp2040_bus::tests::{every_place, single_bits_of_each};
use semulith_core::env::AccessWidth::W;

const TURNS: &str =
    include_str!("../../../../profiles/rp2040-busctrl-lab-v0/expectations/turns.expected.sexp");
const COUNTERS: &str =
    include_str!("../../../../profiles/rp2040-busctrl-lab-v0/expectations/counters.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/rp2040-busctrl-lab-v0/registers.sexp");

const ALL: u32 = 0xF;
const PORTS: [Target; 10] = [
    Target::Apb,
    Target::Fastperi,
    Target::Sram5,
    Target::Sram4,
    Target::Sram3,
    Target::Sram2,
    Target::Sram1,
    Target::Sram0,
    Target::XipMain,
    Target::Rom,
];

fn at(name: &str) -> u64 {
    let row = REGISTERS
        .lines()
        .find(|row| row.contains(&format!("(id \"{name}\")")));
    let digits = row
        .unwrap()
        .split_once("(at 0x")
        .unwrap()
        .1
        .split_once(')')
        .unwrap()
        .0;
    u64::from_str_radix(digits, 16).unwrap()
}

fn load(fabric: &mut Fabric, offset: u64) -> u32 {
    fabric.load(offset, W).unwrap() as u32
}

fn store(fabric: &mut Fabric, offset: u64, data: u32) {
    fabric.store(offset, W, data.into()).unwrap();
}

type Act<'a> = &'a dyn Fn(&mut Fabric) -> u32;

/// Replay `file`: each step does its own thing, and then everything that it names is looked at.
fn hold(file: &str, stimulus: &[Act<'_>]) {
    let mut fabric = Fabric::new();
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        let granted = act(&mut fabric);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            if *name == "granted" {
                assert_eq!(granted.to_string(), *value, "step {}: {name}", index + 1);
                continue;
            }
            let found = load(&mut fabric, at(name));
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

#[test]
fn turns_and_priorities() {
    let both: Act<'_> = &|fabric| fabric.grant(Target::Sram0, PROC0 | PROC1);
    hold(
        TURNS,
        &[
            both,
            both,
            both,
            &|fabric| {
                store(fabric, BUS_PRIORITY, 0x1000);
                fabric.grant(Target::Sram0, ALL)
            },
            &|fabric| fabric.grant(Target::Sram0, ALL),
            &|fabric| fabric.grant(Target::Sram0, PROC0 | PROC1 | DMA_R),
        ],
    );
}

#[test]
fn what_is_counted() {
    hold(
        COUNTERS,
        &[
            &|fabric| {
                store(fabric, at("perfsel0"), 9);
                store(fabric, at("perfsel1"), 8);
                (0..3).map(|_| fabric.grant(Target::Sram3, PROC0)).sum()
            },
            &|fabric| {
                let first = fabric.grant(Target::Sram3, PROC0 | PROC1);
                fabric.grant(Target::Sram3, (PROC0 | PROC1) & !first)
            },
            &|fabric| fabric.grant(Target::Sram2, PROC0),
            &|fabric| {
                store(fabric, at("perfctr0"), 0);
                0
            },
        ],
    );
}

/// The events of the table, as they are printed there.
#[test]
fn twenty_events() {
    let names = [
        "APB", "FASTPERI", "SRAM5", "SRAM4", "SRAM3", "SRAM2", "SRAM1", "SRAM0", "XIP_MAIN", "ROM",
    ];
    for (number, (port, name)) in PORTS.into_iter().zip(names).enumerate() {
        let mut fabric = Fabric::new();
        store(&mut fabric, PERFSEL0, 2 * number as u32);
        store(&mut fabric, PERFSEL3, 2 * number as u32 + 1);
        for other in PORTS {
            let waits = ALL & !fabric.grant(other, ALL);
            assert_eq!(fabric.grant(other, waits).count_ones(), 1);
        }
        let counts = [PERFCTR0, PERFSEL3 - 4].map(|counter| load(&mut fabric, counter));
        assert_eq!(counts, [1, 2], "{name}, {port:?}");
    }
}

/// A generator of numbers that look random, always the same ones.
struct Dice(u64);

impl Dice {
    fn below(&mut self, end: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 20) % u64::from(end)) as u32
    }
}

/// The rules told another way: each port has a queue of turns, and whoever had the port goes to its end.
#[test]
fn random_wishes_beside_a_second_account() {
    let mut dice = Dice(0x5EED_0B05_0A4B);
    let mut fabric = Fabric::new();
    let mut queues = vec![vec![0_u32, 1, 2, 3]; 10];
    let mut wants = [0_u32; 10];
    let mut delayed = [0_u32; 10];
    let (mut priority, mut selected, mut counted) = (0, [31; 4], [0_u32; 4]);
    for step in 0..100_000 {
        match dice.below(200) {
            0 => {
                priority = dice.below(16);
                let bits = (0..4).fold(0, |bits, master| {
                    bits | (priority >> master & 1) << (4 * master)
                });
                store(&mut fabric, BUS_PRIORITY, bits | !0x1111 & 0x5555_AAAA);
                assert_eq!(load(&mut fabric, BUS_PRIORITY_ACK), 0);
                fabric.advance();
                assert_eq!(
                    (
                        load(&mut fabric, BUS_PRIORITY),
                        load(&mut fabric, BUS_PRIORITY_ACK)
                    ),
                    (bits, 1)
                );
            }
            1 => {
                let counter = dice.below(4) as usize;
                selected[counter] = dice.below(32);
                store(
                    &mut fabric,
                    PERFSEL0 + 8 * counter as u64,
                    selected[counter],
                );
            }
            2 => {
                let counter = dice.below(4) as usize;
                counted[counter] = 0;
                store(
                    &mut fabric,
                    PERFCTR0 + 8 * counter as u64,
                    dice.below(1 << 30),
                );
            }
            _ => {}
        }
        // whoever waits goes on waiting, and others join
        let port = dice.below(10) as usize;
        wants[port] |= dice.below(16) & dice.below(16);
        let is_first = |master: u32| wants[port] & priority == 0 || priority >> master & 1 != 0;
        let turn = queues[port]
            .iter()
            .position(|master| wants[port] >> master & 1 != 0 && is_first(*master));
        let granted = fabric.grant(PORTS[port], wants[port]);
        let wanted = turn.map_or(0, |turn| {
            // the turns go on from the one that had the port: all before it go to the end with it
            let master = queues[port][turn];
            queues[port].rotate_left(turn + 1);
            1 << master
        });
        assert_eq!(
            granted, wanted,
            "step {step}: {:?} with {:#x}",
            PORTS[port], wants[port]
        );
        for (counter, event) in selected.iter().enumerate() {
            let is_counted = *event == 2 * port as u32 + 1
                || *event == 2 * port as u32 && delayed[port] & granted != 0;
            counted[counter] += u32::from(is_counted && granted != 0);
        }
        wants[port] &= !granted;
        delayed[port] = wants[port];
        let read = [0, 1, 2, 3].map(|counter| load(&mut fabric, PERFCTR0 + 8 * counter));
        assert_eq!(read, counted, "step {step}");
    }
}

/// A master that gives up has not been delayed when it comes back.
#[test]
fn a_wish_that_is_given_up() {
    let mut fabric = Fabric::new();
    store(&mut fabric, PERFSEL0, 18);
    assert_eq!(fabric.grant(Target::Rom, PROC0 | PROC1), PROC0);
    assert_eq!(fabric.grant(Target::Rom, 0), 0);
    assert_eq!(fabric.grant(Target::Rom, PROC1), PROC1);
    assert_eq!(load(&mut fabric, PERFCTR0), 0);
}

#[test]
fn a_reset_of_the_arbiters() {
    let mut fabric = Fabric::new();
    store(&mut fabric, BUS_PRIORITY, 0x1111);
    store(&mut fabric, PERFSEL0, 1);
    store(&mut fabric, 0x28, 1);
    fabric.advance();
    fabric.grant(Target::Apb, ALL);
    fabric.reset();
    assert_eq!(
        fabric,
        Fabric {
            off_map: 1,
            ..Fabric::new()
        }
    );
    assert_eq!(fabric.off_map(), 1);
    assert_eq!(load(&mut fabric, BUS_PRIORITY_ACK), 0);
}

/// A counter has 24 bits, and stays at its highest number.
#[test]
fn the_end_of_a_counter() {
    let mut fabric = Fabric::new();
    store(&mut fabric, PERFSEL0, 19);
    fabric.counters[0] = 0xFF_FFFD;
    let counts = [(); 4].map(|()| {
        fabric.grant(Target::Rom, PROC0);
        load(&mut fabric, PERFCTR0)
    });
    assert_eq!(counts, [0xFF_FFFE, 0xFF_FFFF, 0xFF_FFFF, 0xFF_FFFF]);
}

#[test]
fn single_bits_of_every_register() {
    let selections = [0xC, 0x14, 0x1C, 0x24].map(|offset| (offset, 0x1F));
    single_bits_of_each(Fabric::new, &selections);
    single_bits_of_each(Fabric::new, &[(BUS_PRIORITY, 0x1111)]);
}

#[test]
fn the_registers_are_where_the_table_has_them() {
    every_place(REGISTERS, Fabric::new);
}

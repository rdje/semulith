//! The external interrupts against their dossier's expected reads, against their table of registers, and against flags
//! that are worked out from the whole history of the pins.
//!
//! The values come from the expectation files, which were derived from the data sheet by hand. Only the stimulus,
//! prose there, is written here.
use super::*;
use crate::atmega328p_bus::tests::every_place;
use crate::atmega328p_bus::ALL;
use crate::expectations::{pins, steps};

const FIGURE: &str =
    include_str!("../../../../profiles/atmega328p-exint-lab-v0/expectations/figure.expected.sexp");
const BOTH: &str =
    include_str!("../../../../profiles/atmega328p-exint-lab-v0/expectations/lines.expected.sexp");
const REMEMBERED: &str = include_str!(
    "../../../../profiles/atmega328p-exint-lab-v0/expectations/remembered.expected.sexp"
);
const ASLEEP: &str =
    include_str!("../../../../profiles/atmega328p-exint-lab-v0/expectations/asleep.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/atmega328p-exint-lab-v0/registers.sexp");

type Block = ExternalInterrupts;

/// Replay `file`: each step does its own thing, and then everything that it names is looked at.
fn hold(file: &str, mut block: Block, stimulus: &[&dyn Fn(&mut Block)]) {
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        act(&mut block);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            let mut register = |at| block.read(at).unwrap();
            let found = u32::from(match *name {
                "pcifr" => register(PCIFR),
                "eifr" => register(EIFR),
                "eimsk" => register(EIMSK),
                "pcicr" => register(PCICR),
                "eicra" => register(EICRA),
                "pcmsk0" => register(PCMSK0),
                "pcmsk1" => register(PCMSK0 + 1),
                "pcmsk2" => register(PCMSK2),
                "requests" => block.requests(),
                "wakes" => block.wakes(),
                _ => panic!("{name}"),
            });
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

fn store(block: &mut Block, at: u16, data: u8) {
    block.write(at, data, ALL).unwrap();
}

/// The pins stand like this, and so many cycles pass.
fn stand(block: &mut Block, lines: u8, groups: [u8; 3], cycles: u64) {
    block.connect(Pins { lines, groups });
    block.advance(cycles);
}

/// A block whose pins have been like this for a while.
fn at_rest(lines: u8) -> Block {
    let mut block = Block::new();
    stand(&mut block, lines, [0; 3], 5);
    block
}

#[test]
fn the_figure_of_the_data_sheet() {
    hold(
        FIGURE,
        at_rest(0),
        &[
            &|block| {
                store(block, PCMSK0, 1);
                store(block, PCICR, 1);
                block.advance(4);
            },
            &|block| stand(block, 0, [1, 0, 0], 1),
            &|block| block.advance(1),
            &|block| block.advance(1),
            &|block| {
                store(block, PCIFR, 1);
                block.advance(1);
            },
        ],
    );
}

#[test]
fn both_lines() {
    hold(
        BOTH,
        at_rest(0b11),
        &[
            &|block| {
                store(block, EICRA, 0x0E);
                store(block, EIMSK, 0x03);
            },
            &|block| stand(block, 0, [0; 3], 2),
            &|block| {
                block.taken(0b01);
                stand(block, 0b11, [0; 3], 2);
            },
            &|block| store(block, EICRA, 0x01),
            &|block| stand(block, 0, [0; 3], 2),
            &|block| block.taken(0b11),
            &|block| stand(block, 0b10, [0; 3], 0),
        ],
    );
}

#[test]
fn an_event_while_the_interrupt_is_off() {
    let mut block = at_rest(0);
    store(&mut block, EICRA, 0x03);
    store(&mut block, PCMSK0 + 1, 0x7F);
    hold(
        REMEMBERED,
        block,
        &[
            &|block| stand(block, 1, [0, 0x40, 0], 4),
            &|block| store(block, EIMSK, 1),
            &|block| store(block, PCICR, 7),
            &|block| {
                store(block, EIFR, 0);
                store(block, PCIFR, 0);
            },
            &|block| block.taken(0b1000),
            &Block::reset,
        ],
    );
}

#[test]
fn a_chip_that_sleeps() {
    let mut block = at_rest(0b11);
    store(&mut block, EIMSK, 1);
    store(&mut block, PCICR, 4);
    store(&mut block, PCMSK2, 0x80);
    block.advance(4);
    hold(
        ASLEEP,
        block,
        &[
            &|_| {},
            &|block| stand(block, 0b11, [0, 0, 0x80], 0),
            &|block| block.advance(3),
            &|block| {
                store(block, PCIFR, 4);
                block.advance(1);
                stand(block, 0b10, [0, 0, 0x80], 0);
            },
            &|block| stand(block, 0b11, [0, 0, 0x80], 3),
        ],
    );
}

/// Numbers without a pattern, the same in every run.
struct Dice(u32);

impl Dice {
    fn throw(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }

    fn byte(&mut self) -> u8 {
        (self.throw() >> 11) as u8
    }

    /// Pins that often stand as they did.
    fn pins(&mut self, before: Pins) -> Pins {
        let mut change = |old: u8| old ^ self.byte() & self.byte() & self.byte();
        Pins {
            lines: change(before.lines) & 0b11,
            groups: before.groups.map(&mut change),
        }
    }
}

/// The flags after a whole history of the pins, one entry for each edge of the clock, told without any stage: a line
/// has its flag if two neighbours differ in the right way, and a group if two neighbours differ that are two cycles
/// old.
fn told(history: &[Pins], sense: u8, masks: [u8; 3]) -> (u8, u8) {
    let edges = history.windows(2);
    let line = |line: u8| {
        edges.clone().any(|pair| {
            let (before, now) = (pair[0].lines >> line & 1, pair[1].lines >> line & 1);
            matches!(
                (sense >> (2 * line) & 3, before, now),
                (1 | 3, 0, 1) | (1 | 2, 1, 0)
            )
        })
    };
    let group = |group: usize| {
        edges
            .clone()
            .take(history.len().saturating_sub(3))
            .any(|pair| {
                let differ = pair[0].groups[group] ^ pair[1].groups[group];
                differ & masks[group] != 0
            })
    };
    let bits = |all: &[bool]| {
        all.iter()
            .rev()
            .fold(0, |bits, is| bits << 1 | u8::from(*is))
    };
    (
        bits(&[line(0), line(1)]),
        bits(&[group(0), group(1), group(2)]),
    )
}

#[test]
fn flags_worked_out_from_the_whole_history() {
    let mut dice = Dice(0x1234_5678);
    let mut seen = [0_u32; 2];
    for round in 0..2000 {
        let (sense, lines_on, groups_on) =
            (round as u8 & 0xF, dice.byte() & 0b11, dice.byte() & 0b111);
        let masks = [dice.byte(), dice.byte() & 0x7F, dice.byte()];
        let mut block = Block::new();
        let mut history = vec![dice.pins(Pins::default())];
        stand(&mut block, history[0].lines, history[0].groups, 3);
        store(&mut block, EICRA, sense);
        store(&mut block, EIMSK, lines_on);
        store(&mut block, PCICR, groups_on);
        (0..3).for_each(|group| store(&mut block, PCMSK0 + group, masks[usize::from(group)]));
        for _ in 0..8 {
            let pins = dice.pins(history[history.len() - 1]);
            stand(&mut block, pins.lines, pins.groups, 1);
            history.push(pins);
            let (lines, groups) = told(&history, sense, masks);
            assert_eq!(
                (block.read(EIFR), block.read(PCIFR)),
                (Some(lines), Some(groups)),
                "round {round}"
            );
            let is_low = |line: u8| sense >> (2 * line) & 3 == 0 && pins.lines >> line & 1 == 0;
            let low = u8::from(is_low(0)) | u8::from(is_low(1)) << 1;
            let wanted = (lines | low) & lines_on | (groups & groups_on) << 2;
            assert_eq!(block.requests(), wanted, "round {round}");
            seen[0] += u32::from(lines != 0);
            seen[1] += u32::from(groups != 0);
        }
    }
    assert!(seen.iter().all(|count| *count > 1000), "{seen:?}");
}

/// What wakes the chip is what asks once the clock has run, if the pins stay as they are.
#[test]
fn what_wakes_the_chip_asks_later() {
    let mut dice = Dice(0x0BAD_CAFE);
    let mut woken = 0;
    for round in 0..2000 {
        let mut block = Block::new();
        store(&mut block, EICRA, round as u8 & 0xF);
        for at in [EIMSK, PCICR, PCMSK0, PCMSK0 + 1, PCMSK2] {
            store(&mut block, at, dice.byte());
        }
        let mut pins = Pins::default();
        for _ in 0..3 {
            pins = dice.pins(pins);
            stand(&mut block, pins.lines, pins.groups, 1);
        }
        pins = dice.pins(pins);
        stand(&mut block, pins.lines, pins.groups, 0);
        let wakes = block.wakes();
        block.advance(3);
        assert_eq!(wakes, block.requests(), "round {round}");
        woken += u32::from(wakes != 0);
    }
    assert!((200..1900).contains(&woken), "{woken}");
}

/// Many cycles at once end where one after another do.
#[test]
fn cycles_at_once_and_one_by_one() {
    for cycles in [0, 1, 2, 3, 4, u64::MAX] {
        let mut block = at_rest(0);
        store(&mut block, EICRA, 0b0101);
        store(&mut block, PCMSK0, ALL);
        stand(&mut block, 0b11, [1, 0, 0], 0);
        let mut slow = block.clone();
        block.advance(cycles);
        (0..cycles.min(6)).for_each(|_| slow.advance(1));
        assert_eq!(block, slow, "{cycles} cycles");
        let flags = (block.read(EIFR), block.read(PCIFR));
        assert_eq!(
            flags,
            (
                Some(if cycles == 0 { 0 } else { 0b11 }),
                Some(u8::from(cycles > 2))
            ),
            "{cycles} cycles"
        );
    }
}

/// After a reset the pins stand as they did, and nothing of what was before comes through.
#[test]
fn a_reset() {
    let mut block = at_rest(0);
    for at in [EICRA, EIMSK, PCICR, PCMSK0] {
        store(&mut block, at, ALL);
    }
    stand(&mut block, 0b11, [1, 0, 0], 1);
    stand(&mut block, 0b01, [3, 0, 0], 0);
    block.reset();
    let mut fresh = Block::new();
    stand(&mut fresh, 0b01, [3, 0, 0], 3);
    assert_eq!(block, fresh);
}

#[test]
fn the_registers_are_where_the_table_has_them() {
    every_place(REGISTERS, Block::new);
}

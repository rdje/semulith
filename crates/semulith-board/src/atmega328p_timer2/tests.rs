//! Timer 2 against its dossier's expected counts, against its table of registers, against timer 0 on the clock of the
//! chip, and on the crystal against a list of when each store and each flag is due.
//!
//! The values of the expectation files were derived from the data sheet by hand. Only the stimulus, prose there, is
//! written here.
use super::*;
use crate::atmega328p_bus::tests::every_place;
use crate::atmega328p_timer0::TIMER_0;
use crate::expectations::{pins, steps};

const RATES: &str =
    include_str!("../../../../profiles/atmega328p-timer2-lab-v0/expectations/rates.expected.sexp");
const CRYSTAL: &str = include_str!(
    "../../../../profiles/atmega328p-timer2-lab-v0/expectations/crystal.expected.sexp"
);
const SLEEP: &str =
    include_str!("../../../../profiles/atmega328p-timer2-lab-v0/expectations/sleep.expected.sexp");
const REGISTERS: &str =
    include_str!("../../../../profiles/atmega328p-timer2-lab-v0/registers.sexp");

/// A store and its cycle.
fn store(block: &mut Timer, at: u16, data: u8) {
    block.write(at, data, ALL).unwrap();
    block.cycle(false);
}

fn cycles(block: &mut Timer, count: u32) {
    (0..count).for_each(|_| block.cycle(false));
}

/// Edges of the crystal, with so many cycles of the chip after each. Without any it sleeps.
fn edges(block: &mut Timer, count: u32, after: u32) {
    for _ in 0..count {
        block.edge(after != 0);
        cycles(block, after);
    }
}

/// Replay `file`: `begin` comes before the first step. Each step does its own thing, and then everything that it names
/// is looked at.
fn hold(file: &str, begin: impl Fn(&mut Timer), stimulus: &[&dyn Fn(&mut Timer)]) {
    let mut block = Timer::new();
    begin(&mut block);
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        act(&mut block);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            let found = match *name {
                "tcnt2" => block.read(TCNT2).unwrap(),
                "tifr2" => block.read(TIFR2).unwrap(),
                "tccr2b" => block.read(TCCR2B).unwrap(),
                "assr" => block.read(ASSR).unwrap(),
                "wakes" => block.wakes().into(),
                _ => panic!("{name}"),
            };
            let (mask, bits) = pins(value);
            assert_eq!(
                u32::from(found) & mask,
                bits,
                "step {}: {name} is {found:#x}",
                index + 1
            );
        }
    }
}

#[test]
fn six_rates_and_two_more() {
    let rate = |rate: u8, count: u32| {
        move |block: &mut Timer| {
            store(block, TCCR2B, rate);
            cycles(block, count);
        }
    };
    hold(
        RATES,
        |_| {},
        &[
            &rate(2, 64),
            &rate(3, 64),
            &rate(4, 128),
            &rate(5, 256),
            &rate(6, 512),
            &rate(7, 2048),
            &rate(1, 10),
            &rate(0, 5000),
        ],
    );
}

#[test]
fn a_clock_that_counts_seconds() {
    hold(
        CRYSTAL,
        |block| store(block, ASSR, 0x20),
        &[
            &|block| store(block, TCCR2B, 5),
            &|block| edges(block, 1, 10),
            &|block| edges(block, 1, 10),
            &|block| store(block, TCNT2, 0xFE),
            &|block| edges(block, 2, 10),
            &|block| edges(block, 256, 10),
            &|block| edges(block, 128, 10),
            &|block| edges(block, 128, 10),
        ],
    );
}

#[test]
fn the_timer_wakes_the_chip() {
    hold(
        SLEEP,
        |block| {
            store(block, ASSR, 0x20);
            store(block, TIMSK2, 1);
            store(block, TCCR2B, 1);
            edges(block, 2, 1);
        },
        &[
            &|block| {
                store(block, TCNT2, 0xFD);
                edges(block, 2, 1);
            },
            &|block| edges(block, 2, 0),
            &|block| edges(block, 1, 1),
            &|block| edges(block, 1, 0),
            &|block| cycles(block, 3),
            &|block| {
                store(block, TIFR2, 1);
                block.sleep();
                cycles(block, 3);
            },
            &|block| edges(block, 1, 1),
        ],
    );
}

/// Numbers that look random, and are the same in each run.
struct Random(u32);

impl Random {
    fn below(&mut self, end: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 4) % end
    }

    /// Small, or as large as it can be.
    fn value(&mut self) -> u8 {
        let small = self.below(12) as u8;
        if self.below(8) == 0 {
            255 - small
        } else {
            small
        }
    }
}

/// On the clock of the chip timer 2 is timer 0 with other addresses. Both run the same random programs, and count with
/// every cycle.
#[test]
fn as_timer_0_on_the_clock_of_the_chip() {
    let mut random = Random(0x1357_9BDF);
    let mut asked = 0;
    for _ in 0..400 {
        let (mut two, mut zero) = (Timer::new(), timer0::Timer::new(TIMER_0));
        store(&mut two, TCCR2B, 1);
        zero.write(TIMER_0.control + 1, 1, ALL).unwrap();
        zero.cycle(false);
        for _ in 0..300 {
            let register = random.below(24) as u16;
            let data = random.value();
            let (at, of_zero, data) = match register {
                0 => (TCCR2A, 0x44, data << 4 | data >> 1),
                1 => (TCCR2B, 0x45, data << 4 | data & 0b1000 | 1),
                2..=4 => (TCNT2 + register - 2, 0x46 + register - 2, data),
                5 => (TIFR2, 0x35, data),
                6 => (TIMSK2, 0x6E, data),
                _ => (0, 0, 0),
            };
            if at != 0 {
                two.write(at, data, ALL).unwrap();
                zero.write(of_zero, data, ALL).unwrap();
            }
            two.cycle(false);
            zero.cycle(true);
            for (at, of_zero) in (TCCR2A..=OCR2B)
                .zip(0x44..)
                .chain([(TIFR2, 0x35), (TIMSK2, 0x6E)])
            {
                assert_eq!(two.read(at), zero.read(of_zero), "{at:#x}");
            }
            assert_eq!(
                (two.outputs(), two.requests()),
                (zero.outputs(), zero.requests())
            );
            if random.below(40) == 0 {
                asked += u32::from(two.requests() != 0);
                two.taken(two.requests());
                zero.taken(zero.requests());
            }
        }
    }
    assert!(asked > 500, "{asked}");
}

/// What is due when, for a timer on the crystal.
struct Lists {
    counter: timer0::Timer,
    /// Edges of the crystal and cycles of the chip since the beginning, and the edge from which the prescaler counts.
    edges: u32,
    cycles: u32,
    origin: u32,
    /// The edge with which a store takes effect.
    stores: Vec<(u32, u16, u8)>,
    /// The cycle with which a flag is set. Those of the last clock of the timer wait for the next one.
    flags: Vec<(u32, u8)>,
    last: u8,
    /// The edge before which an event wakes the chip.
    waking: (u32, u8),
}

/// Random programs on the crystal, with sleep between them.
#[test]
fn what_is_due_when_on_the_crystal() {
    let mut random = Random(0x0246_8ACE);
    let mut waked = 0;
    for _ in 0..300 {
        let mut block = Timer::new();
        store(&mut block, ASSR, 0x20);
        store(&mut block, TIMSK2, 0b101);
        let mut lists = Lists {
            counter: timer0::Timer::new(TIMER_2),
            edges: 0,
            cycles: 0,
            // One cycle has passed on the clock of the chip.
            origin: u32::MAX,
            stores: Vec::new(),
            flags: Vec::new(),
            last: 0,
            waking: (0, 0),
        };
        let (mut is_asleep, mut sets_back, mut shown, mut flags) = (false, false, 0, 0);
        for _ in 0..500 {
            match random.below(16) {
                0..=1 if !is_asleep => {
                    let register = random.below(5) as u16;
                    let data = match register {
                        0 => random.value() << 4 | random.below(4) as u8,
                        1 => random.below(4) as u8 | (random.below(2) << 3) as u8,
                        _ => random.value(),
                    };
                    block.write(TCCR2A + register, data, ALL).unwrap();
                    lists.stores.retain(|(_, at, _)| *at != TCCR2A + register);
                    lists
                        .stores
                        .push((lists.edges + 2, TCCR2A + register, data));
                    flags |= cycle(&mut block, &mut lists, false);
                }
                2 if !is_asleep => {
                    sets_back = true;
                    flags |= cycle(&mut block, &mut lists, true);
                }
                3 if !is_asleep => {
                    // The interrupts are taken, and the chip goes to sleep.
                    block.taken(ALL);
                    block.sleep();
                    if lists.edges < lists.waking.0 {
                        lists.flags.push((lists.cycles + 3, lists.waking.1));
                    }
                    (is_asleep, flags) = (true, 0);
                }
                4 => is_asleep = false,
                5..=10 if !is_asleep => flags |= cycle(&mut block, &mut lists, false),
                _ => {
                    lists.edges += 1;
                    let rate = lists.counter.select();
                    let every = [0, 1, 8, 32][usize::from(rate)];
                    let position = lists.edges.wrapping_sub(lists.origin);
                    let waits = |at| lists.stores.iter().any(|(_, register, _)| *register == at);
                    let held = u8::from(waits(TCNT2) || waits(OCR2A))
                        | u8::from(waits(TCNT2) || waits(OCR2B)) << 1;
                    if every != 0 && position.is_multiple_of(every) {
                        let events = lists.counter.tick(held);
                        let ripe = std::mem::replace(&mut lists.last, events);
                        lists.flags.push((lists.cycles + 3, ripe));
                        lists.waking = (lists.edges + 1, ripe);
                    }
                    let now = lists.edges;
                    for (_, at, data) in lists.stores.iter().filter(|(due, ..)| *due == now) {
                        lists.counter.land(*at, *data, ALL);
                    }
                    lists.stores.retain(|(due, ..)| *due > now);
                    assert_eq!(block.edge(!is_asleep), sets_back);
                    if std::mem::take(&mut sets_back) {
                        lists.origin = now;
                    }
                    if !is_asleep {
                        shown = lists.counter.count();
                    }
                }
            }
            assert_eq!(block.read(TIFR2), Some(flags));
            assert_eq!(block.read(TCNT2), Some(shown));
            assert_eq!(block.outputs(), lists.counter.outputs());
            let busy = lists.stores.iter().fold(0x20, |all, (_, at, _)| {
                all | [2, 1, 16, 8, 4][usize::from(at - TCCR2A)]
            });
            assert_eq!(block.read(ASSR), Some(busy));
            let wakes = lists.edges < lists.waking.0 && lists.waking.1 & 0b101 != 0;
            assert_eq!(block.wakes(), wakes);
            waked += u32::from(wakes && is_asleep);
        }
    }
    assert!(waked > 200, "{waked}");
}

/// One cycle of the chip for both, and the flags that are set with it.
fn cycle(block: &mut Timer, lists: &mut Lists, sets_back: bool) -> u8 {
    block.cycle(sets_back);
    lists.cycles += 1;
    let now = lists.cycles;
    lists
        .flags
        .iter()
        .filter(|(due, _)| *due == now)
        .fold(0, |all, (_, flags)| all | flags)
}

/// A store that names some bits of a register leaves the others alone.
#[test]
fn some_bits_of_a_register() {
    let there = [
        (TIFR2, 0),
        (TIMSK2, 0b111),
        (TCCR2A, 0xF3),
        (TCCR2B, 0x0F),
        (TCNT2, 0xFF),
        (OCR2A, 0xFF),
        (OCR2B, 0xFF),
    ];
    for (at, all) in there.into_iter().chain([(ASSR, 0x60)]) {
        for bit in 0..8 {
            let mut block = Timer::new();
            block.write(at, 0xFF, ALL).unwrap();
            block.cycle(false);
            block.write(at, 0, 1 << bit).unwrap();
            block.cycle(false);
            assert_eq!(
                block.read(at),
                Some(all & !(1 << bit)),
                "bit {bit} of {at:#x}"
            );
        }
    }
}

#[test]
fn every_register_is_where_the_table_says() {
    every_place(REGISTERS, Timer::new);
}

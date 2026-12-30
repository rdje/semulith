//! The converter against its dossier's expected steps, against its table of registers, and against the times of Table
//! 24-1, worked out as numbers of cycles beside random programs.
//!
//! The values of the expectation files were derived from the data sheet by hand. Only the stimulus, prose there, is
//! written here.
use super::*;
use crate::atmega328p_bus::tests::every_place;
use crate::atmega328p_bus::ALL;
use crate::expectations::{pins, steps};

const KNOB: &str = include_str!(
    "../../../../profiles/atmega328p-converter-lab-v0/expectations/knob.expected.sexp"
);
const TIMES: &str = include_str!(
    "../../../../profiles/atmega328p-converter-lab-v0/expectations/times.expected.sexp"
);
const TIMER: &str = include_str!(
    "../../../../profiles/atmega328p-converter-lab-v0/expectations/timer.expected.sexp"
);
const REGISTERS: &str =
    include_str!("../../../../profiles/atmega328p-converter-lab-v0/registers.sexp");

/// The converter and what its cycles bring.
struct Wired {
    converter: Converter,
    now: Inputs,
    /// The cycles so far.
    time: u32,
}

impl Wired {
    fn new() -> Self {
        let mut pins = [0; 8];
        (pins[0], pins[3]) = (2_000_000, 1_250_000);
        let now = Inputs {
            pins,
            supply: 5_000_000,
            external: 3_300_000,
            reference: 1_100_000,
            sensor: 314_000,
            flags: 0,
        };
        Self {
            converter: Converter::new(),
            now,
            time: 0,
        }
    }

    fn cycles(&mut self, count: u32) {
        (0..count).for_each(|_| self.converter.cycle(self.now));
        self.time += count;
    }

    fn store(&mut self, at: u16, data: u8) {
        self.converter.write(at, data, ALL).unwrap();
        self.cycles(1);
    }

    fn status(&mut self) -> u8 {
        self.converter.read(ADCSRA).unwrap()
    }

    fn until_complete(&mut self) {
        let end = self.time + 10_000;
        while self.status() & 0x10 == 0 {
            assert!(self.time < end);
            self.cycles(1);
        }
    }

    fn result(&mut self) -> u16 {
        let low = self.converter.read(ADCL).unwrap();
        u16::from_le_bytes([low, self.converter.read(ADCH).unwrap()])
    }
}

/// Replay `file`: each step does its own thing, and then everything that it names is looked at.
fn hold(file: &str, stimulus: &[&dyn Fn(&mut Wired)]) {
    let mut wired = Wired::new();
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        act(&mut wired);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            let at = match *name {
                "adcl" => ADCL,
                "adch" => ADCH,
                "adcsra" => ADCSRA,
                "admux" => ADMUX,
                _ => panic!("{name}"),
            };
            let found = u32::from(wired.converter.read(at).unwrap());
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
fn a_knob_at_a_pin() {
    hold(
        KNOB,
        &[
            &|wired| {
                wired.store(ADMUX, 0x40);
                wired.store(ADCSRA, 0x83);
            },
            &|wired| wired.store(ADCSRA, 0xC3),
            &|wired| {
                wired.cycles(10);
                wired.store(ADMUX, 0x43);
            },
            &|wired| wired.until_complete(),
            &|wired| {
                wired.store(ADMUX, 0x63);
                wired.store(ADCSRA, 0xD3);
            },
            &|wired| wired.until_complete(),
        ],
    );
}

#[test]
fn how_long_it_takes() {
    hold(
        TIMES,
        &[
            &|wired| {
                wired.store(ADCSRA, 0xC0);
                wired.cycles(50);
            },
            &|wired| wired.cycles(1),
            &|wired| {
                wired.store(ADCSRA, 0xD0);
                wired.cycles(26);
            },
            &|wired| wired.cycles(1),
        ],
    );
}

#[test]
fn a_timer_sets_the_pace() {
    hold(
        TIMER,
        &[
            &|wired| {
                wired.store(ADCSRA, 0xC0);
                wired.until_complete();
                wired.store(ADCSRB, 4);
                wired.store(ADCSRA, 0xB0);
            },
            &|wired| {
                wired.now.flags = 1 << 4;
                wired.cycles(29);
            },
            &|wired| wired.cycles(1),
            &|wired| {
                wired.store(ADCSRA, 0xB0);
                wired.cycles(100);
            },
            &|wired| {
                wired.now.flags = 0;
                wired.cycles(1);
                wired.now.flags = 1 << 4;
                wired.cycles(1);
            },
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

    /// Voltages for every wire.
    fn voltages(&mut self) -> Inputs {
        Inputs {
            pins: [(); 8].map(|()| self.below(5_500_000)),
            supply: 4_500_000 + self.below(1_000_000),
            external: 1_000_000 + self.below(4_000_000),
            reference: 1_000_000 + self.below(200_000),
            sensor: 242_000 + self.below(138_000),
            flags: 0,
        }
    }
}

/// The formula of §24.7, told the other way round: the largest number whose part of the reference is not above the
/// voltage. Tables 24-3 and 24-4 are the lists.
fn wanted(select: u8, now: &Inputs) -> u16 {
    let mut channels = now.pins.to_vec();
    channels.extend([now.sensor, 0, 0, 0, 0, 0, now.reference, 0]);
    let references = [now.external, now.supply, now.external, now.reference];
    let voltage = u64::from(channels[usize::from(select & 0xF)]);
    let reference = u64::from(references[usize::from(select >> 6)]);
    (0..1024_u16)
        .rev()
        .find(|number| u64::from(*number) * reference <= voltage * 1024)
        .unwrap()
}

/// The cycles of a period (Table 24-5).
const PERIODS: [u32; 8] = [2, 2, 4, 8, 16, 32, 64, 128];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Begin {
    Store,
    Flag,
    Sleep,
}

/// Random programs. When a conversion starts, which voltage counts and when it is complete are worked out as times
/// before it runs: the first rising edge comes half a period after the prescaler has started, and the others follow.
#[test]
fn any_program() {
    let mut random = Random(0x0BAD_CAFE);
    let mut wired = Wired::new();
    let (mut is_on, mut is_first, mut started, mut result) = (false, true, 0, 0);
    let mut seen = [[0; 2]; 3];
    for _ in 0..1500 {
        if random.below(8) == 0 {
            wired.store(ADCSRA, 0x10);
            assert_eq!(wired.status(), 0);
            (is_on, is_first) = (false, true);
            wired.cycles(random.below(20));
        }
        // Slow rates are rarer, since they take long.
        let rate = random.below(8).min(random.below(8)) as u8;
        let source = 1 + random.below(7) as u8;
        // The flag of the source before must not become 1 now.
        wired.now.flags = 0;
        wired.store(ADCSRB, source);
        wired.now.flags = !(1 << source);
        wired.store(ADCSRA, 0xB0 | rate);
        if !is_on {
            (is_on, started) = (true, wired.time);
        }
        let mut select = random.below(256) as u8 & 0xEF;
        wired.store(ADMUX, select);
        wired.cycles(random.below(150));
        assert_eq!(wired.status(), 0xA0 | rate, "at rest");
        let begin = [Begin::Store, Begin::Flag, Begin::Sleep][random.below(3) as usize];
        match begin {
            Begin::Store => wired.store(ADCSRA, 0xE0 | rate),
            Begin::Flag => started = wired.time + 3,
            Begin::Sleep => wired.converter.sleep(),
        }
        let period = PERIODS[usize::from(rate)];
        let mut start = started + period / 2;
        while start <= wired.time {
            start += period;
        }
        let half_periods = if is_first { [27, 50] } else { [3, 26] };
        let [sample, end] = half_periods.map(|half_periods| start + half_periods * period / 2);
        seen[begin as usize][usize::from(is_first)] += 1;
        is_first = false;
        let is_blocked = random.below(4) == 0;
        if is_blocked {
            wired.converter.read(ADCL).unwrap();
        }
        let change = wired.time + 1 + random.below(end - wired.time - 1);
        let (mut locked, mut value) = (select, 0);
        while wired.time < end {
            let flags = if begin == Begin::Flag {
                0xFF
            } else {
                wired.now.flags
            };
            wired.now = Inputs {
                flags,
                ..random.voltages()
            };
            let now = wired.now;
            // The choice that counts is the one that is there when the cycle of the start begins.
            if wired.time + 1 == start {
                locked = select;
            }
            if wired.time + 1 == change {
                select = random.below(256) as u8 & 0xEF;
                wired.store(ADMUX, select);
            } else {
                wired.cycles(1);
            }
            if wired.time == sample {
                value = wanted(locked, &now);
            }
            let status = if wired.time < end { 0xE0 } else { 0xB0 } | rate;
            assert_eq!(
                wired.status(),
                status,
                "{begin:?}, {} cycles before the end",
                end - wired.time
            );
        }
        assert_eq!(wired.converter.read(ADMUX), Some(select));
        if !is_blocked {
            result = value;
        }
        let shown = if select & 0x20 == 0 {
            result
        } else {
            result << 6
        };
        assert_eq!(
            wired.result(),
            shown,
            "{begin:?} with {locked:#04x} and {select:#04x}"
        );
        assert!(!wired.converter.requests());
    }
    assert!(seen.iter().flatten().all(|count| *count > 20), "{seen:?}");
}

/// Conversions that start each other, at every rate: one each 13 periods, with the voltage of 1.5 periods after the
/// end of the one before.
#[test]
fn one_starts_the_next() {
    let mut random = Random(0xFEED_F00D);
    for rate in 0..8 {
        let mut wired = Wired::new();
        let period = PERIODS[usize::from(rate)];
        wired.store(ADMUX, 0x40);
        wired.store(ADCSRA, 0xE8 | rate);
        wired.until_complete();
        for round in 0..6 {
            let start = wired.time;
            let mut value = 0;
            // A program that is slow leaves the flag at 1.
            if round % 2 == 0 {
                wired.converter.taken();
            }
            while wired.time < start + 13 * period {
                assert_eq!(wired.converter.requests(), round % 2 != 0);
                wired.now = random.voltages();
                let now = wired.now;
                wired.cycles(1);
                if wired.time == start + 3 * period / 2 {
                    value = wanted(0x40, &now);
                }
            }
            assert!(wired.converter.requests());
            assert_eq!(wired.status(), 0xF8 | rate);
            assert_eq!(wired.result(), value, "round {round} with ADPS at {rate}");
        }
    }
}

/// A reset forgets a store that has not landed.
#[test]
fn a_reset_before_a_store_lands() {
    let mut wired = Wired::new();
    wired.converter.write(DIDR0, 3, ALL).unwrap();
    wired.converter.reset();
    wired.cycles(2);
    assert_eq!(wired.converter.read(DIDR0), Some(0));
}

#[test]
fn every_register_is_where_the_table_says() {
    every_place(REGISTERS, Converter::new);
}

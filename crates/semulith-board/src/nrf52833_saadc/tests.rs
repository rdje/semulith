//! The converter against the dossier's expected values, against its table of registers, and against a second account of
//! its rules.
//!
//! The values come from the expectation files, which were derived from the product specification by hand. Only the
//! stimulus, prose there, is written here.
use super::*;
use crate::nrf52_bus::tests::{every_place, offset_of, replay};
use semulith_core::env::AccessWidth::W;
use std::collections::BTreeMap;

macro_rules! expected {
    ($name:literal) => {
        include_str!(concat!(
            "../../../../profiles/nrf52833-saadc-lab-v0/expectations/",
            $name,
            ".expected.sexp"
        ))
    };
}
const REGISTERS: &str = include_str!("../../../../profiles/nrf52833-saadc-lab-v0/registers.sexp");

const BASE: u32 = 0x2000_0000;

/// A small memory.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Small([u8; 64]);

impl Ram for Small {
    fn get(&mut self, _address: u32) -> Option<u8> {
        unreachable!("a converter reads nothing")
    }

    fn put(&mut self, address: u32, byte: u8) -> Option<()> {
        let at = address.checked_sub(BASE)?;
        self.0.get_mut(at as usize).map(|place| *place = byte)
    }
}

/// The converter with its memory.
struct Bench(Converter, Small);

impl Block for Bench {
    fn kind(&self) -> &'static Kind {
        self.0.kind()
    }
    fn signals(&mut self) -> &mut Signals {
        self.0.signals()
    }
    fn start(&mut self, task: u32) {
        self.0.start(task);
    }
    fn read(&mut self, offset: u64) -> Option<u32> {
        self.0.read(offset)
    }
    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        self.0.write(offset, data)
    }
}

/// What a program and the outside do, and how the time goes on. A register goes by its name in the dossier.
enum Act {
    Set(&'static str, u32),
    Cycles(u64),
    /// Millivolts at a pin.
    Volts(usize, i32),
    /// A look at a result in the memory.
    Result(&'static str, usize),
}
use Act::{Cycles, Result as Look, Set, Volts};

fn hold(file: &str, stimulus: &[&[Act]]) {
    let mut bench = Bench(Converter::new(), Small([0; 64]));
    replay(REGISTERS, file, &mut bench, stimulus, |bench, act| {
        match *act {
            Set(name, data) => {
                let offset = offset_of(REGISTERS, name);
                bench.store(offset, W, data.into()).unwrap();
            }
            Cycles(count) => bench.0.advance(count, &mut bench.1),
            Volts(pin, millivolts) => bench.0.set_pin(pin, Some(1000 * millivolts)),
            Look(name, place) => {
                let bytes = [bench.1 .0[2 * place], bench.1 .0[2 * place + 1]];
                return Some((name, u16::from_le_bytes(bytes).into()));
            }
        }
        None
    });
}

/// Eight pins of the chip can be measured (§6.21).
#[test]
fn eight_pins() {
    assert_eq!(PINS, 8);
}

#[test]
fn one_channel_is_converted() {
    hold(
        expected!("single"),
        &[
            &[],
            &[
                Volts(0, 1500),
                Set("pselp0", 1),
                Set("ptr", BASE),
                Set("maxcnt", 1),
                Set("intenset", 2),
                Set("enable", 1),
                Set("start", 1),
            ],
            &[Set("sample", 1), Cycles(191)],
            &[Cycles(1), Look("result0", 0)],
        ],
    );
}

#[test]
fn three_channels_in_turn() {
    hold(
        expected!("channels"),
        &[
            &[
                Set("pselp1", 2),
                Set("pselp2", 3),
                Set("pselp5", 6),
                Set("config1", 0x1200),
                Set("config2", 0x1200),
                Set("config5", 0x1200),
                Set("resolution", 2),
                Set("ptr", BASE),
                Set("maxcnt", 4),
                Set("enable", 1),
                Set("start", 1),
                Volts(1, 750),
                Volts(2, 1500),
                Volts(5, 2250),
                Set("sample", 1),
                Cycles(240),
                Look("result0", 0),
                Look("result1", 1),
                Look("result2", 2),
            ],
            &[
                Set("done", 0),
                Volts(1, 3000),
                Set("sample", 1),
                Cycles(80),
                Look("result0", 0),
                Look("result3", 3),
            ],
        ],
    );
}

#[test]
fn a_difference_and_its_bytes() {
    hold(
        expected!("difference"),
        &[
            &[
                Set("pselp3", 7),
                Set("pseln3", 8),
                Set("config3", 0x0010_0500),
                Set("ptr", BASE),
                Set("maxcnt", 2),
                Set("enable", 1),
                Set("start", 1),
                Volts(6, 1000),
                Volts(7, 1300),
                Set("sample", 1),
                Cycles(80),
                Look("result0", 0),
            ],
            &[
                Volts(6, 1600),
                Set("sample", 1),
                Cycles(80),
                Look("result0", 0),
                Look("result1", 1),
            ],
        ],
    );
}

#[test]
fn the_average_of_four() {
    hold(
        expected!("average"),
        &[
            &[
                Set("pselp0", 1),
                Set("config0", 0x0100_0000),
                Set("resolution", 0),
                Set("oversample", 2),
                Set("ptr", BASE),
                Set("maxcnt", 1),
                Set("enable", 1),
                Set("start", 1),
                Volts(0, 1800),
                Set("sample", 1),
                Cycles(160),
            ],
            &[Volts(0, 900), Cycles(160), Look("result0", 0)],
        ],
    );
}

#[test]
fn the_timer_and_the_limits() {
    hold(
        expected!("timer"),
        &[
            &[
                Set("pselp0", 1),
                Set("config0", 0),
                Set("limit0", 0x0258_012C),
                Set("samplerate", 0x10A0),
                Set("ptr", BASE),
                Set("maxcnt", 8),
                Set("enable", 1),
                Set("start", 1),
                Volts(0, 1800),
                Cycles(240),
            ],
            &[Set("done", 0), Volts(0, 2400), Cycles(159)],
            &[Cycles(1)],
            &[Set("limith0", 0), Volts(0, 900), Cycles(160)],
            &[Set("done", 0), Set("stop", 1), Cycles(1000)],
        ],
    );
}

#[test]
fn a_calibration() {
    hold(
        expected!("calibration"),
        &[&[
            Set("intenset", 0x10),
            Set("enable", 1),
            Set("calibrateoffset", 1),
            Cycles(16_000),
        ]],
    );
}

/// A chip without a supply does not run, but whoever asks the converter gets an answer.
#[test]
fn a_supply_of_nothing() {
    for (volts, wanted) in [(Some(0), 0), (Some(2), 1023), (None, 0)] {
        let (mut converter, mut memory) = (Converter::new(), Small([0; 64]));
        converter.set_supply(0, 0);
        converter.set_pin(0, volts);
        for (name, data) in [
            ("pselp0", 1),
            ("config0", 0x1000),
            ("ptr", BASE),
            ("maxcnt", 1),
            ("enable", 1),
            ("start", 1),
            ("sample", 1),
        ] {
            converter
                .store(offset_of(REGISTERS, name), W, data.into())
                .unwrap();
        }
        converter.advance(80, &mut memory);
        assert_eq!(i16::from_le_bytes([memory.0[0], memory.0[1]]), wanted);
    }
}

#[test]
fn every_place_of_the_block() {
    every_place(REGISTERS, Converter::new);
}

/// What a second account is doing: a channel, when it looks at its voltage, and when it is done.
#[derive(Clone, Copy, Debug)]
enum Work {
    Converts {
        channel: usize,
        looks: u64,
        ends: u64,
        found: i64,
    },
    Calibrates {
        ends: u64,
    },
}

/// A second account of the rules, by times and by names. It finds a result as the circuit does: bit by bit, from the highest one on.
struct Second {
    now: u64,
    kept: BTreeMap<String, u32>,
    offsets: BTreeMap<String, u64>,
    raised: u32,
    work: Option<Work>,
    /// The conversions for the next result.
    parts: Vec<i64>,
    /// The buffer in use: its address, its size, and what is in it.
    buffer: Option<(u32, usize, usize)>,
    beat: Option<u64>,
    pins: [Option<i32>; 8],
    supply: [i32; 2],
    memory: [u8; 64],
    lost: u64,
}

const EVENTS: [&str; 6] = [
    "started",
    "end",
    "done",
    "resultdone",
    "calibratedone",
    "stopped",
];

impl Second {
    fn get(&self, name: &str) -> u32 {
        self.kept[name]
    }

    fn put(&mut self, name: &str, data: u32) {
        *self.kept.get_mut(name).unwrap() = data;
    }

    fn event(&mut self, name: &str) {
        self.put(name, 1);
        self.raised |= 1 << ((self.offsets[name] - 0x100) / 4);
    }

    fn volts(&self, input: u32, pull: u32) -> i64 {
        let known = match input {
            1..=8 => self.pins[input as usize - 1],
            9 => Some(self.supply[0]),
            13 => Some(self.supply[1] / 5),
            _ => None,
        };
        i64::from(known.unwrap_or([0, 0, self.supply[0], self.supply[0] / 2][pull as usize]))
    }

    fn found(&self, channel: usize) -> i64 {
        let config = self.get(&format!("config{channel}"));
        let has_sign = config & 0x0010_0000 != 0;
        let mut volts = self.volts(self.get(&format!("pselp{channel}")), config % 4);
        if has_sign {
            volts -= self.volts(self.get(&format!("pseln{channel}")), config / 16 % 4);
        }
        // The voltage of the whole scale, in sixtieths of a microvolt.
        let reference = if config & 0x1000 == 0 {
            600_000 * 4
        } else {
            i64::from(self.supply[0])
        };
        let gain = [10, 12, 15, 20, 30, 60, 120, 240][(config / 256 % 8) as usize];
        let bits =
            [8, 10, 12, 14, 14, 14, 14, 14][self.get("resolution") as usize] - i64::from(has_sign);
        let mut found = -(1_i64 << bits);
        for bit in (0..=bits).rev() {
            let next = found + (1 << bit);
            if next < 1 << bits && next * reference * 60 <= (volts * gain * 4) << bits {
                found = next;
            }
        }
        found
    }

    fn channel(&mut self, from: usize) {
        self.work = (from..8)
            .find(|n| self.get(&format!("pselp{n}")) > 0)
            .map(|channel| {
                let time = self.get(&format!("config{channel}")) / 0x1_0000 % 8;
                let looks = self.now + 16 * [3, 5, 10, 15, 20, 40, 40, 40][time as usize];
                Work::Converts {
                    channel,
                    looks,
                    ends: looks + 32,
                    found: 0,
                }
            });
    }

    fn task(&mut self, task: &str) {
        if self.get("enable") == 0 {
            return;
        }
        match task {
            "start" => {
                self.work = None;
                self.parts.clear();
                self.event("started");
                self.buffer = Some((self.get("ptr"), self.get("maxcnt") as usize, 0));
                if self.get("samplerate") >= 0x1000 && self.beat.is_none() {
                    self.beat = Some(self.now + self.period());
                }
                self.is_it_full();
            }
            "sample" => {
                if self.work.is_none() && self.buffer.is_some() {
                    self.channel(0);
                }
            }
            "stop" => {
                self.work = None;
                self.parts.clear();
                self.beat = None;
                if let Some((_, _, count)) = self.buffer.take() {
                    self.put("amount", count as u32);
                }
                self.event("stopped");
            }
            _ => {
                if self.work.is_none() {
                    self.work = Some(Work::Calibrates {
                        ends: self.now + 672,
                    });
                }
            }
        }
    }

    fn period(&self) -> u64 {
        u64::from(self.get("samplerate") % 0x800).max(80)
    }

    fn is_it_full(&mut self) {
        if let Some((_, size, count)) = self.buffer {
            if size == count {
                self.buffer = None;
                self.put("amount", count as u32);
                self.event("end");
            }
        }
    }

    /// So many cycles pass, from one moment at which something happens to the next.
    fn pass(&mut self, cycles: u64) {
        let end = self.now + cycles;
        while self.now < end {
            let work = match self.work {
                Some(Work::Converts { looks, ends, .. }) => {
                    Some(if self.now < looks { looks } else { ends })
                }
                Some(Work::Calibrates { ends }) => Some(ends),
                None => None,
            };
            self.now = [work, self.beat].into_iter().flatten().fold(end, u64::min);
            self.happens();
        }
    }

    fn happens(&mut self) {
        match self.work {
            Some(Work::Converts {
                channel,
                looks,
                ends,
                ..
            }) if looks == self.now => {
                let found = self.found(channel);
                self.work = Some(Work::Converts {
                    channel,
                    looks,
                    ends,
                    found,
                });
            }
            Some(Work::Converts {
                channel,
                ends,
                found,
                ..
            }) if ends == self.now => {
                self.work = None;
                self.event("done");
                self.parts.push(found);
                let is_enough = self.parts.len() >= 1 << self.get("oversample").min(8);
                if is_enough {
                    self.result(channel);
                }
                if self.buffer.is_some() {
                    let is_burst = self.get(&format!("config{channel}")) & 0x0100_0000 != 0;
                    self.channel(channel + usize::from(is_enough || !is_burst));
                }
            }
            Some(Work::Calibrates { ends }) if ends == self.now => {
                self.work = None;
                self.event("calibratedone");
            }
            _ => {}
        }
        if self.beat == Some(self.now) {
            self.beat = Some(self.now + self.period());
            if self.work.is_none() && self.buffer.is_some() {
                self.channel(0);
            }
        }
    }

    fn result(&mut self, channel: usize) {
        let (sum, count) = (self.parts.iter().sum::<i64>(), self.parts.len() as i64);
        self.parts.clear();
        // The largest number that is not above the average.
        let mut result = sum / count;
        while result * count > sum {
            result -= 1;
        }
        self.event("resultdone");
        let (address, _, count) = self.buffer.as_mut().expect("a buffer");
        let at = address.wrapping_add(2 * *count as u32).wrapping_sub(BASE);
        *count += 1;
        for (n, byte) in (0..).zip([result & 0xFF, result >> 8 & 0xFF]) {
            match self.memory.get_mut(at.wrapping_add(n) as usize) {
                Some(place) => *place = byte as u8,
                None => self.lost += 1,
            }
        }
        let limit = self.get(&format!("limit{channel}")).to_le_bytes();
        let [low, high] = [[limit[0], limit[1]], [limit[2], limit[3]]].map(i16::from_le_bytes);
        if result >= high.into() {
            self.event(&format!("limith{channel}"));
        }
        if result <= low.into() {
            self.event(&format!("limitl{channel}"));
        }
        self.is_it_full();
    }
}

#[test]
fn forty_thousand_steps_beside_a_second_account() {
    let mut seed = 0x5283_3007_u64;
    let mut next = move |below: u32| {
        seed = seed
            .wrapping_mul(0x5851_F42D_4C95_7F2D)
            .wrapping_add(0x1405_7B7E_F767_814F);
        (seed >> 33) as u32 % below
    };
    // Every register of its own with its value after a reset and the bits that can be written, and every event.
    let mut kept = BTreeMap::new();
    let mut masks = BTreeMap::new();
    let mut own = |name: String, reset: u32, mask: u32| {
        kept.insert(name.clone(), reset);
        masks.insert(name, mask);
    };
    for n in 0..8 {
        own(format!("pselp{n}"), 0, 0x1F);
        own(format!("pseln{n}"), 0, 0x1F);
        own(format!("config{n}"), 0x2_0000, 0x0117_1733);
        own(format!("limit{n}"), 0x7FFF_8000, u32::MAX);
        own(format!("limith{n}"), 0, 1);
        own(format!("limitl{n}"), 0, 1);
    }
    for (name, reset, mask) in [
        ("enable", 0, 1),
        ("resolution", 1, 7),
        ("oversample", 0, 15),
        ("samplerate", 0, 0x17FF),
        ("ptr", 0, u32::MAX),
        ("maxcnt", 0, 0x7FFF),
        ("amount", 0, 0),
        ("inten", 0, 0x3F_FFFF),
    ] {
        own(name.into(), reset, mask);
    }
    EVENTS.iter().for_each(|event| own((*event).into(), 0, 1));
    let (mut converter, mut memory) = (Converter::new(), Small([0; 64]));
    let mut second = Second {
        now: 0,
        offsets: kept
            .keys()
            .map(|name| (name.clone(), offset_of(REGISTERS, name)))
            .collect(),
        kept,
        raised: 0,
        work: None,
        parts: Vec::new(),
        buffer: None,
        beat: None,
        pins: [None; 8],
        supply: [3_000_000; 2],
        memory: [0; 64],
        lost: 0,
    };
    let mut seen = [0_u32; 22];
    for step in 0..40_000 {
        match next(16) {
            0..=4 => {
                let cycles =
                    [next(4), 47 + next(100), next(3000), next(3000)][next(4) as usize].into();
                converter.advance(cycles, &mut memory);
                second.pass(cycles);
            }
            5 | 6 => {
                let pin = next(8) as usize;
                let volts = (next(8) > 0).then(|| next(3_300_000) as i32);
                converter.set_pin(pin, volts);
                second.pins[pin] = volts;
            }
            7 => {
                let supply = [
                    1_700_000 + next(1_900_000) as i32,
                    1_700_000 + next(3_800_000) as i32,
                ];
                converter.set_supply(supply[0], supply[1]);
                second.supply = supply;
            }
            8..=11 => {
                let task = [
                    "sample",
                    "sample",
                    "sample",
                    "start",
                    "calibrateoffset",
                    "stop",
                ][next(16).saturating_sub(10) as usize];
                converter.store(offset_of(REGISTERS, task), W, 1).unwrap();
                second.task(task);
            }
            _ => {
                let n = next(8);
                let (name, data) = match next(16) {
                    0 | 1 => (format!("pselp{n}"), u32::from(next(4) > 0) * next(16)),
                    2 | 3 => (format!("pseln{n}"), next(16)),
                    4..=6 => (format!("config{n}"), next(2) << 24 | next(1 << 21)),
                    7 => (format!("limit{n}"), next(1000) << 16 | next(1000)),
                    8 => ("resolution".into(), next(8)),
                    9 => ("oversample".into(), [0, 0, 0, 0, 1, 2, 3, 15][n as usize]),
                    10 => ("samplerate".into(), next(2) << 12 | next(600)),
                    11 => (
                        "ptr".into(),
                        [BASE, BASE, BASE, BASE - 3][next(4) as usize] + next(64),
                    ),
                    12 => ("maxcnt".into(), next(8)),
                    13 => ("inten".into(), 1 << next(22)),
                    14 => ("enable".into(), u32::from(next(24) > 0)),
                    _ => {
                        let events = [
                            format!("limith{n}"),
                            format!("limitl{n}"),
                            EVENTS[n as usize % 6].into(),
                        ];
                        (events[next(3) as usize].clone(), 0)
                    }
                };
                converter
                    .store(second.offsets[&name], W, data.into())
                    .unwrap();
                second.put(&name, data & masks[&name]);
                if name == "enable" && data == 0 {
                    (second.work, second.beat, second.buffer) = (None, None, None);
                    second.parts.clear();
                }
            }
        }
        for (name, data) in &second.kept {
            let found = converter.load(second.offsets[name], W);
            assert_eq!(found, Ok((*data).into()), "step {step}: {name}");
        }
        let status = converter.load(STATUS, W);
        assert_eq!(status, Ok(second.work.is_some().into()), "step {step}");
        let works = second.work.is_some() || second.beat.is_some();
        assert_eq!(converter.is_working(), works, "step {step}");
        let looks =
            matches!(second.work, Some(Work::Converts { looks, .. }) if looks == second.now + 1);
        assert_eq!(converter.is_about_to_look(), looks, "step {step}");
        let raised = std::mem::take(&mut second.raised);
        assert_eq!(converter.signals().take_raised(), raised, "step {step}");
        assert_eq!(memory.0, second.memory, "step {step}");
        assert_eq!(converter.strays(), second.lost, "step {step}");
        for (event, count) in seen.iter_mut().enumerate() {
            *count += raised >> event & 1;
        }
    }
    assert!(
        seen.iter().all(|count| *count > 20) && second.lost > 50,
        "{seen:?} {}",
        second.lost
    );
}

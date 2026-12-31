//! The watch unit against the dossier's expected values, against its table of registers, and against a second account of
//! its rules.
//!
//! The values come from the expectation files, which were derived from the product specification by hand. Only the
//! stimulus, prose there, is written here.
use super::*;
use crate::nrf52_bus::tests::{every_place, offset_of, replay};
use semulith_core::env::AccessWidth::W;
use std::collections::BTreeMap;

const MEMORY_FILE: &str =
    include_str!("../../../../profiles/nrf52833-mwu-lab-v0/expectations/memory.expected.sexp");
const DEVICES_FILE: &str =
    include_str!("../../../../profiles/nrf52833-mwu-lab-v0/expectations/devices.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/nrf52833-mwu-lab-v0/registers.sexp");

/// What a program does, and how the time goes on. A register goes by its name in the dossier.
enum Act {
    Set(&'static str, u32),
    Cycles(u64),
    /// The processor stores or loads so many bytes.
    Stores(u32, u32),
    Loads(u32, u32),
    /// The interrupt that no program can mask is looked at.
    Nmi,
}
use Act::{Cycles, Loads, Nmi, Set, Stores};

fn hold(file: &str, stimulus: &[&[Act]]) {
    replay(
        REGISTERS,
        file,
        &mut Watch::new(),
        stimulus,
        |watch, act| {
            match *act {
                Set(name, data) => {
                    let offset = offset_of(REGISTERS, name);
                    watch.store(offset, W, data.into()).unwrap();
                }
                Cycles(count) => watch.advance(count),
                Stores(address, bytes) => {
                    watch.sees(Asker::Processor, Access::Write, address, bytes);
                }
                Loads(address, bytes) => watch.sees(Asker::Processor, Access::Read, address, bytes),
                Nmi => return Some(("nmi", watch.is_urgent().into())),
            }
            None
        },
    );
}

#[test]
fn a_region_of_the_memory_is_watched() {
    hold(
        MEMORY_FILE,
        &[
            &[],
            &[
                Set("start1", 0x2000_1000),
                Set("end1", 0x2000_10FF),
                Set("regionenset", 4),
                Set("intenset", 4),
                Stores(0x2000_10FC, 4),
                Cycles(1),
            ],
            &[Cycles(1)],
            &[Set("region_wa1", 0), Loads(0x2000_1000, 4), Cycles(2)],
            &[
                Set("regionenset", 8),
                Set("regionenclr", 4),
                Loads(0x2000_10FF, 1),
                Stores(0x2000_1000, 4),
                Cycles(2),
            ],
            &[Set("region_ra1", 0), Loads(0x2000_1100, 4), Cycles(2)],
        ],
    );
}

#[test]
fn a_device_is_watched() {
    hold(
        DEVICES_FILE,
        &[
            &[
                Set("subs0", 4),
                Set("regionen", 0x0300_0000),
                Set("nmienset", 0x0200_0000),
                Stores(0x4000_2544, 4),
                Loads(0x4000_3000, 4),
                Cycles(2),
                Nmi,
            ],
            &[Loads(0x4000_2108, 4), Cycles(2), Nmi],
            &[Set("substatra0", 4), Set("pregion_ra0", 0), Nmi],
            &[
                Set("subs1", 1),
                Set("regionenset", 0x0400_0000),
                Stores(0x4002_0510, 4),
                Cycles(2),
                Nmi,
            ],
        ],
    );
}

#[test]
fn every_place_of_the_block() {
    every_place(REGISTERS, Watch::new);
}

/// A second account: each access is kept until its time has come, and is judged byte by byte.
#[derive(Default)]
struct Second {
    now: u64,
    /// The registers by their names, as a program has written them.
    kept: BTreeMap<String, u32>,
    /// When something is seen, and what then: a register and a bit.
    due: Vec<(u64, String, u32)>,
    raised: u32,
}

impl Second {
    fn get(&self, name: &str) -> u32 {
        self.kept.get(name).copied().unwrap_or(0)
    }

    fn put(&mut self, name: &str, data: u32) {
        self.kept.insert(name.to_owned(), data);
    }

    fn access(&mut self, is_read: bool, address: u32, bytes: u32) {
        // The segments of the address map have 512 MiB: the second one is memory, and the third one has the devices.
        if !matches!(address >> 29, 1 | 2) {
            return;
        }
        let (way, watched) = (if is_read { "ra" } else { "wa" }, self.get("regionen"));
        let is_watched = |event: usize| watched >> (event + usize::from(is_read)) & 1 == 1;
        for n in 0..4 {
            let ends = self.get(&format!("start{n}"))..=self.get(&format!("end{n}"));
            if is_watched(2 * n) && (address..address + bytes).any(|byte| ends.contains(&byte)) {
                self.due.push((self.now + 2, format!("region_{way}{n}"), 0));
            }
        }
        for n in 0..2 {
            let (page, first) = (address >> 12, 0x4_0000 + 32 * n as u32);
            let part = page.wrapping_sub(first);
            if part < 32 && is_watched(24 + 2 * n) && self.get(&format!("subs{n}")) & 1 << part != 0
            {
                self.due
                    .push((self.now + 2, format!("pregion_{way}{n}"), 0));
                self.due
                    .push((self.now + 2, format!("substat{way}{n}"), part));
            }
        }
    }

    fn pass(&mut self, cycles: u64) {
        self.now += cycles;
        for (time, name, bit) in std::mem::take(&mut self.due) {
            if time > self.now {
                self.due.push((time, name, bit));
                continue;
            }
            self.put(&name, self.get(&name) | 1 << bit);
            if let Some(event) = number_of(&name) {
                self.raised |= 1 << event;
            }
        }
    }

    /// The events that are kept, as bits.
    fn events(&self) -> u32 {
        let kept = self.kept.iter().filter(|(_, data)| **data != 0);
        kept.filter_map(|(name, _)| number_of(name))
            .fold(0, |bits, event| bits | 1 << event)
    }
}

/// The number of an event by the name of its register.
fn number_of(name: &str) -> Option<u64> {
    let is_event = name.starts_with("region_") || name.starts_with("pregion_");
    is_event.then(|| (offset_of(REGISTERS, name) - 0x100) / 4)
}

#[test]
fn thirty_thousand_steps_beside_a_second_account() {
    let mut seed = 0x5283_3330_u64;
    let mut next = move |below: u32| {
        seed = seed
            .wrapping_mul(0x5851_F42D_4C95_7F2D)
            .wrapping_add(0x1405_7B7E_F767_814F);
        (seed >> 33) as u32 % below
    };
    const BITS: u32 = 0x0F00_00FF;
    let (mut watch, mut second) = (Watch::new(), Second::default());
    let mut seen = [0_u32; 32];
    let mut lines = [0_u32; 4];
    for step in 0..30_000 {
        let near = |next: &mut dyn FnMut(u32) -> u32| {
            let base = [
                0x2000_0000,
                0x4000_0000,
                0x4002_0000,
                0x1FFF_FFF0,
                0x5FFF_FFF0,
            ];
            let base = base[next(5) as usize];
            base + if base == 0x4000_0000 || base == 0x4002_0000 {
                next(5) << 12
            } else {
                0
            } + next(32)
        };
        match next(20) {
            0..=6 => {
                let (bytes, is_read) = (1 << next(3), next(2) == 1);
                let address = near(&mut next) & !(bytes - 1);
                let access = match (is_read, next(2)) {
                    (false, _) => Access::Write,
                    (true, 0) => Access::Read,
                    (true, _) => Access::Fetch,
                };
                watch.sees(Asker::Processor, access, address, bytes);
                second.access(is_read, address, bytes);
            }
            7..=11 => {
                let cycles = next(4).into();
                watch.advance(cycles);
                second.pass(cycles);
            }
            _ => {
                let (name, data) = match next(16) {
                    0..=2 => (format!("start{}", next(4)), near(&mut next)),
                    3..=5 => (format!("end{}", next(4)), near(&mut next)),
                    6 => (format!("subs{}", next(2)), next(64)),
                    7 => (
                        format!("substat{}{}", ["wa", "ra"][next(2) as usize], next(2)),
                        next(64),
                    ),
                    8..=12 => (
                        [["region_wa", "region_ra"], ["pregion_wa", "pregion_ra"]]
                            [next(2) as usize][next(2) as usize]
                            .to_owned()
                            + &next(2).to_string(),
                        next(2),
                    ),
                    n => {
                        let register = ["inten", "nmien", "regionen"][n as usize - 13];
                        let way = ["", "set", "clr"][next(3) as usize];
                        // Few events interrupt, so that one of the two interrupts is often alone.
                        let bits = match (register, way) {
                            ("regionen", _) => next(256) | next(256) << 21,
                            (_, "clr") => u32::MAX,
                            _ => 1 << next(28),
                        };
                        (format!("{register}{way}"), bits)
                    }
                };
                watch
                    .store(offset_of(REGISTERS, &name), W, data.into())
                    .unwrap();
                if let Some(name) = name.strip_suffix("set") {
                    second.put(name, second.get(name) | data & BITS);
                } else if let Some(name) = name.strip_suffix("clr") {
                    second.put(name, second.get(name) & !data);
                } else if name.starts_with("substat") {
                    second.put(&name, second.get(&name) & !data);
                } else if number_of(&name).is_some() {
                    if data == 0 {
                        second.put(&name, 0);
                    }
                } else {
                    let mask = if name.ends_with("en") { BITS } else { u32::MAX };
                    second.put(&name, data & mask);
                }
            }
        }
        for (name, data) in &second.kept {
            let found = watch.load(offset_of(REGISTERS, name), W);
            assert_eq!(found, Ok((*data).into()), "step {step}: {name}");
        }
        let events = second.events();
        let both = [
            events & second.get("inten") != 0,
            events & second.get("nmien") != 0,
        ];
        assert_eq!(
            [watch.signals.is_requested(), watch.is_urgent()],
            both,
            "step {step}"
        );
        let raised = std::mem::take(&mut second.raised);
        assert_eq!(watch.signals.take_raised(), raised, "step {step}");
        assert_eq!(watch.is_busy(), !second.due.is_empty(), "step {step}");
        for (event, count) in seen.iter_mut().enumerate() {
            *count += raised >> event & 1;
        }
        lines[usize::from(both[0]) + 2 * usize::from(both[1])] += 1;
    }
    let least = (0..32)
        .filter(|event| BITS >> event & 1 == 1)
        .map(|event| seen[event])
        .min();
    assert!(
        least > Some(20) && lines.iter().all(|count| *count > 1000),
        "{seen:?} {lines:?}"
    );
}

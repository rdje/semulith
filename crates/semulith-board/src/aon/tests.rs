//! The always-on domain against its dossier's expected reads, then against an account that keeps a calendar.
//!
//! The values come from the expectation files, which were derived from the manual by hand.
//! Only the stimulus, prose there, is written here.
use super::checks::sources;
use super::*;
use crate::expectations::{steps, Pinned};
use crate::registers::tests::{every_place_of, of_part};
use crate::registers::Access;
use std::collections::VecDeque;
use AccessWidth::W;

const WATCHDOG: &str =
    include_str!("../../../../profiles/sifive-aon-lab-v0/expectations/watchdog.expected.sexp");
const RTC: &str =
    include_str!("../../../../profiles/sifive-aon-lab-v0/expectations/rtc.expected.sexp");
const SLEEP: &str =
    include_str!("../../../../profiles/sifive-aon-lab-v0/expectations/sleep.expected.sexp");
const SLOW_CLOCK: &str =
    include_str!("../../../../profiles/sifive-aon-lab-v0/expectations/slow-clock.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/sifive-aon-lab-v0/registers.sexp");

/// What a step does before its reads.
enum Act {
    Power,
    Store(u64, u32),
    /// Cycles in which the watchdog does not bite.
    Cycles(u32),
    Bitten,
    ResetPin,
}
use Act::{Bitten, Cycles, Power, ResetPin, Store};

/// Hold everything a step names to its value: a register of the dossier's table by a load.
fn observe(aon: &mut Aon, number: usize, pinned: &[Pinned<'_>]) {
    assert!(!pinned.is_empty(), "step {number} pins nothing");
    for (name, value) in pinned {
        let wanted = match value.strip_prefix("0x") {
            Some(digits) => u64::from_str_radix(digits, 16).unwrap(),
            None => value.parse().unwrap(),
        };
        let found = match *name {
            "outputs" => aon.outputs().into(),
            "corerst" => (aon.outputs() & CORERST != 0).into(),
            "lfclk" => aon.lfclk().unwrap(),
            "wakeupcause" => aon.load(PMUCAUSE, W).unwrap() & 3,
            "resetcause" => aon.load(PMUCAUSE, W).unwrap() >> 8 & 3,
            "backup_3" => aon.load(BACKUP + 12, W).unwrap(),
            register => {
                let table = of_part(REGISTERS);
                let register = table.iter().find(|row| row.name == register).unwrap();
                aon.load(register.at, W).unwrap()
            }
        };
        assert_eq!(found, wanted, "step {number}: {name}");
    }
}

fn hold(file: &str, stimulus: &[&[Act]]) {
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    let mut aon = Aon::new(sources());
    for (index, acts) in stimulus.iter().enumerate() {
        for act in *acts {
            match *act {
                Power => aon.reset(Cause::PowerOn),
                Store(offset, data) => aon.store(offset, W, data.into()).unwrap(),
                Cycles(count) => assert!((0..count).all(|_| !aon.tick())),
                Bitten => assert!(aon.tick()),
                ResetPin => aon.reset(Cause::External),
            }
        }
        observe(&mut aon, index + 1, &steps[index]);
    }
}

#[test]
fn a_watchdog_that_is_fed_and_bites() {
    let key = || Store(WDOGKEY, KEY);
    hold(
        WATCHDOG,
        &[
            &[Power],
            &[Store(WDOGCMP0, 0x100)],
            &[key(), Store(WDOGCMP0, 0xA), Store(WDOGCMP0, 0xB)],
            &[key(), Store(WDOGCFG, 0x1200), Cycles(10)],
            &[Cycles(1)],
            &[key(), Store(WDOGCFG, 0x1200)],
            &[Cycles(5), key(), Store(WDOGFEED, FOOD)],
            &[Cycles(3), Store(WDOGFEED, FOOD)],
            &[key(), Store(WDOGCFG, 0x1100), Cycles(7)],
            &[Bitten],
        ],
    );
}

#[test]
fn a_carry_between_the_halves_of_the_count() {
    hold(
        RTC,
        &[
            &[
                Power,
                Store(RTCCOUNTLO, 0xFFFF_FFFE),
                Store(RTCCOUNTHI, 0x0001_2345),
                Store(RTCCMP0, 0xFFFF_FFFF),
                Cycles(5),
            ],
            &[Store(RTCCFG, 0x1000), Cycles(2)],
            &[
                Store(RTCCFG, 0x100F),
                Store(RTCCMP0, 0x468C_0001),
                Cycles(32_767),
            ],
            &[Cycles(1)],
            &[Store(RTCCMP0, 0x468C_0002)],
        ],
    );
}

#[test]
fn a_night_of_sleep() {
    let key = || Store(PMUKEY, KEY);
    hold(
        SLEEP,
        &[
            &[Power, Cycles(1)],
            &[Cycles(255)],
            &[Cycles(1)],
            &[Cycles(1)],
            &[
                Cycles(5),
                Store(BACKUP + 12, 0x1234_5678),
                Store(RTCCMP0, 100),
                Store(RTCCFG, 0x1000),
                key(),
                Store(PMUIE, 2),
            ],
            &[Store(PMUSLEEP, 1), Cycles(20)],
            &[key()],
            &[Store(PMUSLEEP, 0), Cycles(20)],
            &[Cycles(60)],
            &[Cycles(300)],
            &[ResetPin],
        ],
    );
}

#[test]
fn the_slow_clock_after_a_start() {
    hold(SLOW_CLOCK, &[&[Power], &[Store(LFROSCCFG, 0x4010_0000)]]);
}

/// The board says with 0 that it has no such clock.
#[test]
fn a_clock_that_is_not_there_stands_still() {
    let selects_external = true;
    let by_the_pad = Aon::new(Sources {
        selects_external,
        ..sources()
    });
    let mut by_a_program = Aon::new(sources());
    by_a_program.store(LFCLKMUX, W, 1).unwrap();
    assert_eq!((by_the_pad.lfclk(), by_a_program.lfclk()), (None, None));
}

#[test]
fn power_on_forgets_everything() {
    let mut aon = Aon::new(sources());
    aon.dwakeup(true);
    assert!(!aon.tick());
    aon.dwakeup(false);
    for register in of_part(REGISTERS) {
        for (offset, data) in [(WDOGKEY, KEY), (PMUKEY, KEY), (register.at, u32::MAX)] {
            aon.store(offset, W, data.into()).unwrap();
        }
    }
    // The count of stray accesses is the laboratory's, not the domain's.
    aon.off_map = 0;
    assert_ne!(aon, Aon::new(sources()));
    aon.reset(Cause::PowerOn);
    assert_eq!(aon, Aon::new(sources()));
}

#[test]
fn the_domain_answers_where_its_registers_are() {
    every_place_of(&of_part(REGISTERS), 0x1000, |access, offset, width| {
        let mut aon = Aon::new(sources());
        let answer = match access {
            Access::Write => aon.store(offset, width, 0),
            _ => aon.load(offset, width).map(|_| ()),
        };
        answer.map(|()| aon.off_map() == 0)
    });
}

/// What a program of the power unit leads to.
#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Awake,
    Asleep,
}

/// The domain as a calendar: when the real-time counter was last set, and when each output will change. The
/// watchdog is counted, with a flag for each of its bits.
struct Account {
    now: u64,
    outputs: u32,
    calendar: VecDeque<(u64, u32)>,
    state: State,
    asked: bool,
    looks: [bool; 2],
    pin: bool,
    programs: [[u32; 8]; 2],
    wakers: u32,
    causes: (u32, u32),
    keys: [bool; 2],
    rtc: u64,
    rtc_since: Option<u64>,
    rtc_scale: u32,
    rtc_compare: u32,
    dog: u32,
    dog_compare: u32,
    dog_scale: u32,
    resets: bool,
    zeroes: bool,
    always: bool,
    awake: bool,
    pending: bool,
    backup: [u32; 16],
}

impl Account {
    fn new() -> Self {
        let mut account = Self {
            now: 0,
            outputs: 0,
            calendar: VecDeque::new(),
            state: State::Awake,
            asked: false,
            looks: [false; 2],
            pin: false,
            programs: [[0; 8]; 2],
            wakers: 0,
            causes: (0, 0),
            keys: [false; 2],
            rtc: 0,
            rtc_since: None,
            rtc_scale: 0,
            rtc_compare: 0,
            dog: 0,
            dog_compare: 0,
            dog_scale: 0,
            resets: false,
            zeroes: false,
            always: false,
            awake: false,
            pending: false,
            backup: [0; 16],
        };
        account.reset(0);
        account
    }

    fn reset(&mut self, cause: u32) {
        self.set_rtc(self.count());
        self.rtc_since = None;
        if cause == 0 {
            (self.rtc, self.rtc_scale, self.rtc_compare) = (0, 0, 0);
            (self.dog, self.dog_compare, self.dog_scale) = (0, 0, 0);
            (self.zeroes, self.pending) = (false, false);
            self.backup = [0; 16];
        }
        (self.resets, self.always, self.awake) = (false, false, false);
        self.programs = [
            [0x3F0, 0x2F8, 0x30, 0x30, 0x30, 0x30, 0x30, 0x30],
            [0x2F0, 0x3F0, 0x3D0, 0x3C0, 0x3C0, 0x3C0, 0x3C0, 0x3C0],
        ];
        (self.wakers, self.causes, self.keys) = (1, (0, cause), [false; 2]);
        (self.asked, self.looks, self.outputs) = (false, [false; 2], 0x3F0);
        self.starts(State::Awake);
    }

    /// Write a program into the calendar.
    fn starts(&mut self, state: State) {
        self.state = state;
        self.calendar.clear();
        let mut time = self.now;
        for instruction in self.programs[usize::from(state == State::Asleep)] {
            time += 2_u64.pow(instruction % 16);
            self.calendar.push_back((time, instruction / 16 * 16));
        }
    }

    fn count(&self) -> u64 {
        let since = self.rtc_since.unwrap_or(self.now);
        (self.rtc + self.now - since) % 2_u64.pow(48)
    }

    fn set_rtc(&mut self, count: u64) {
        self.rtc = count;
        self.rtc_since = self.rtc_since.map(|_| self.now);
    }

    fn scaled(&self) -> u32 {
        (self.count() / 2_u64.pow(self.rtc_scale) % 2_u64.pow(32)) as u32
    }

    fn dog_scaled(&self) -> u32 {
        self.dog / 2_u32.pow(self.dog_scale) % 65_536
    }

    fn tick(&mut self) -> bool {
        let counter = self.scaled() >= self.rtc_compare && self.wakers & 2 != 0;
        let pin = self.looks == [true; 2] && self.wakers & 4 != 0;
        let runs = self.outputs & 0x80 == 0;
        self.now += 1;
        if let Some((time, outputs)) = self.calendar.front().copied() {
            if time == self.now {
                self.outputs = outputs;
                self.calendar.pop_front();
            }
        } else if self.state == State::Awake && self.asked {
            self.asked = false;
            self.starts(State::Asleep);
        } else if self.state == State::Asleep && (counter || pin) {
            self.causes.0 = if counter { 1 } else { 2 };
            self.starts(State::Awake);
        }
        self.looks = [self.looks[1], self.pin];
        let matches = self.dog_scaled() >= self.dog_compare;
        self.pending |= matches;
        if matches && self.zeroes {
            self.dog = 0;
        } else if self.always || self.awake && runs {
            self.dog = (self.dog + 1) % 2_u32.pow(31);
        }
        if matches && self.resets {
            self.reset(2);
            return true;
        }
        false
    }

    fn store(&mut self, offset: u64, data: u32) {
        let bit = |bit: u32| data >> bit & 1 != 0;
        let lock = usize::from(offset >= 0x100);
        let locked = matches!(offset, 0 | 0x08 | 0x10 | 0x18 | 0x1C | 0x20 | 0x100..);
        let was_open = !locked || std::mem::take(&mut self.keys[lock]);
        match offset {
            0x01C | 0x14C => self.keys[lock] = data == 0x51F15E,
            _ if !was_open => {}
            0x000 => {
                self.dog_scale = data % 16;
                (self.resets, self.zeroes) = (bit(8), bit(9));
                (self.always, self.awake, self.pending) = (bit(12), bit(13), bit(28));
            }
            0x008 => self.dog = data % 2_u32.pow(31),
            0x018 if data == 0xD09F00D => self.dog = 0,
            0x020 => self.dog_compare = data % 65_536,
            0x040 => {
                self.set_rtc(self.count());
                self.rtc_since = bit(12).then_some(self.now);
                self.rtc_scale = data % 16;
            }
            0x048 => self.set_rtc(self.count() / 2_u64.pow(32) * 2_u64.pow(32) + u64::from(data)),
            0x04C => {
                let low = self.count() % 2_u64.pow(32);
                self.set_rtc(u64::from(data % 65_536) * 2_u64.pow(32) + low);
            }
            0x060 => self.rtc_compare = data,
            0x080..=0x0BC => self.backup[(offset as usize - 0x80) / 4] = data,
            0x100..=0x13C => {
                let place = (offset as usize - 0x100) / 4;
                self.programs[place / 8][place % 8] = data % 0x400;
            }
            0x140 => self.wakers = data % 16,
            0x148 => self.asked = true,
            _ => {}
        }
    }

    fn load(&self, offset: u64) -> u32 {
        let bits = |bits: &[(bool, u32)]| {
            bits.iter()
                .map(|(is_set, bit)| u32::from(*is_set) << bit)
                .sum::<u32>()
        };
        match offset {
            0x000 => {
                let flags = [
                    (self.resets, 8),
                    (self.zeroes, 9),
                    (self.always, 12),
                    (self.awake, 13),
                    (self.pending, 28),
                ];
                self.dog_scale + bits(&flags)
            }
            0x008 => self.dog,
            0x010 => self.dog_scaled(),
            0x01C => self.keys[0].into(),
            0x020 => self.dog_compare,
            0x040 => {
                let pending = self.scaled() >= self.rtc_compare;
                self.rtc_scale + bits(&[(self.rtc_since.is_some(), 12), (pending, 28)])
            }
            0x048 => (self.count() % 2_u64.pow(32)) as u32,
            0x04C => (self.count() / 2_u64.pow(32)) as u32,
            0x050 => self.scaled(),
            0x060 => self.rtc_compare,
            0x070 => 0xC010_0004,
            0x07C => 0x8000_0000,
            0x080..=0x0BC => self.backup[(offset as usize - 0x80) / 4],
            0x100..=0x13C => {
                let place = (offset as usize - 0x100) / 4;
                self.programs[place / 8][place % 8]
            }
            0x140 => self.wakers,
            0x144 => self.causes.0 + 256 * self.causes.1,
            0x14C => self.keys[1].into(),
            _ => 0,
        }
    }
}

#[test]
fn random_uses_agree_with_a_calendar() {
    let mut seed = 0xD1B5_4A32_D192_ED03_u64;
    let mut next = |limit: u32| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 16) as u32 % limit
    };
    let places: Vec<u64> = (0..0x150)
        .step_by(4)
        .filter(|at| !matches!(at, 0x70 | 0x7C))
        .collect();
    let mut aon = Aon::new(sources());
    let mut account = Account::new();
    let (mut bites, mut sleeps, mut wakes) = (0, 0, [0; 3]);
    for round in 0..40_000 {
        match next(16) {
            0 => {
                let is_low = next(2) == 0;
                aon.dwakeup(is_low);
                account.pin = is_low;
            }
            1 if next(20) == 0 => {
                let (cause, number) = [(Cause::PowerOn, 0), (Cause::External, 1)][next(2) as usize];
                aon.reset(cause);
                account.reset(number);
            }
            2..=8 => {
                let count = [1, 2, 9, 40, 300][next(5) as usize];
                for _ in 0..count {
                    let was_awake = account.state == State::Awake;
                    let bitten = account.tick();
                    assert_eq!(aon.tick(), bitten, "round {round}");
                    bites += u32::from(bitten);
                    sleeps += u32::from(was_awake && account.state == State::Asleep);
                    let has_woken = !was_awake && account.state == State::Awake && !bitten;
                    wakes[account.causes.0 as usize] += u32::from(has_woken);
                }
            }
            _ => {
                let offset = match next(8) {
                    0 => 0x148,
                    1 => 0x140,
                    2 => 0x060,
                    3 => [0x000, 0x018, 0x020, 0x040][next(4) as usize],
                    _ => places[next(places.len() as u32) as usize],
                };
                // A program that is changed while it runs is a case that nobody described.
                if (0x100..0x140).contains(&offset) && !account.calendar.is_empty() {
                    continue;
                }
                let data = match offset {
                    0x000 | 0x040 => [
                        next(4),
                        next(4) | 0x1000,
                        next(4) | 0x3300,
                        next(1 << 29) | 0x1000,
                    ][next(4) as usize],
                    0x018 => FOOD - next(4) / 3,
                    0x020 | 0x060 => next(800),
                    0x048 if next(2) == 0 => u32::MAX - next(300),
                    0x048 => next(600),
                    // No delay above 2^7, so that the programs end.
                    0x100..=0x13C => next(u32::MAX) & !8,
                    _ => next(u32::MAX),
                };
                if next(8) != 0 {
                    let key = if offset < 0x100 { WDOGKEY } else { PMUKEY };
                    let word = if next(16) == 0 { KEY ^ 1 } else { KEY };
                    aon.store(key, W, word.into()).unwrap();
                    account.store(key, word);
                }
                aon.store(offset, W, data.into()).unwrap();
                account.store(offset, data);
            }
        }
        for &offset in &places {
            let (found, wanted) = (aon.load(offset, W).unwrap(), account.load(offset));
            assert_eq!(found, u64::from(wanted), "round {round}: {offset:#x}");
        }
        assert_eq!(aon.outputs(), account.outputs, "round {round}");
        assert_eq!(aon.watchdog_interrupt(), account.pending, "round {round}");
        assert_eq!(
            aon.rtc_interrupt(),
            account.scaled() >= account.rtc_compare,
            "round {round}"
        );
    }
    let [_, counter, pin] = wakes;
    assert!(
        bites > 100 && sleeps > 100 && counter > 50 && pin > 50,
        "{bites}, {sleeps}, {wakes:?}"
    );
}

//! The modulator against its dossier's expected reads, against the waveforms that the manual draws, and against
//! the chapter's text in plain arithmetic.
//!
//! The values come from the expectation files, which were derived from the manual by hand.
//! Only the stimulus, prose there, is written here.
use super::*;
use crate::expectations::{steps, Pinned};
use crate::registers::tests::{every_place_of, of_part};
use crate::registers::Access;
use AccessWidth::W;

const RIGHT_ALIGNED: &str =
    include_str!("../../../../profiles/sifive-pwm-lab-v0/expectations/right-aligned.expected.sexp");
const CENTRED: &str =
    include_str!("../../../../profiles/sifive-pwm-lab-v0/expectations/centred.expected.sexp");
const ONE_SHOT: &str =
    include_str!("../../../../profiles/sifive-pwm-lab-v0/expectations/one-shot.expected.sexp");
const STICKY_FILE: &str =
    include_str!("../../../../profiles/sifive-pwm-lab-v0/expectations/sticky.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/sifive-pwm-lab-v0/registers.sexp");

/// Hold everything a step names to its value: a register by a load.
fn observe(pwm: &mut Pwm, number: usize, pinned: &[Pinned<'_>]) {
    assert!(!pinned.is_empty(), "step {number} pins nothing");
    for (name, value) in pinned {
        let wanted = match value.strip_prefix("0x") {
            Some(digits) => u64::from_str_radix(digits, 16).unwrap(),
            None => value.parse().unwrap(),
        };
        let found = match *name {
            "pwmcfg" => pwm.load(PWMCFG, W).unwrap(),
            "pwmcount" => pwm.load(PWMCOUNT, W).unwrap(),
            "pwms" => pwm.load(PWMS, W).unwrap(),
            "pending" => pwm.pending().into(),
            "outputs" => pwm.outputs().into(),
            other => panic!("no such name: {other}"),
        };
        assert_eq!(found, wanted, "step {number}: {name}");
    }
}

/// Replay `file` on a block with these compare values: each step writes `pwmcfg` if it has a value for it, and
/// then lets cycles pass.
fn hold(file: &str, width: u32, compare: [u64; 4], stimulus: &[(Option<u64>, u64)]) {
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    let mut pwm = Pwm::new(width);
    for (at, value) in (PWMCMP..).step_by(4).zip(compare) {
        pwm.store(at, W, value).unwrap();
    }
    for (index, (pwmcfg, cycles)) in stimulus.iter().enumerate() {
        if let Some(pwmcfg) = pwmcfg {
            pwm.store(PWMCFG, W, *pwmcfg).unwrap();
        }
        pwm.advance(*cycles);
        observe(&mut pwm, index + 1, &steps[index]);
    }
}

#[test]
fn a_cycle_of_seven_steps() {
    let stimulus = [
        (Some(0x1200), 0),
        (None, 1),
        (None, 2),
        (None, 1),
        (None, 2),
        (None, 1),
        (None, 1),
    ];
    hold(RIGHT_ALIGNED, 16, [6, 0, 3, 7], &stimulus);
}

#[test]
fn a_centred_cycle_of_256_steps() {
    let stimulus = [
        (Some(0x0002_1000), 100),
        (None, 1),
        (None, 55),
        (None, 1),
        (None, 99),
    ];
    hold(CENTRED, 8, [255, 100, 255, 255], &stimulus);
}

#[test]
fn one_pulse_between_two_compare_values() {
    let stimulus = [
        (Some(0x0200_2201), 0),
        (None, 3),
        (None, 1),
        (None, 1),
        (None, 2),
        (None, 5),
    ];
    hold(ONE_SHOT, 16, [3, 1, 2, 65_535], &stimulus);
}

#[test]
fn an_interrupt_that_waits() {
    let stimulus = [
        (Some(0x1300), 3),
        (None, 1),
        (Some(0x1300), 0),
        (None, 1),
        (None, 1),
    ];
    hold(STICKY_FILE, 16, [2, 65_535, 65_535, 65_535], &stimulus);
}

/// Draw the second pending bit over the steps from the second one on, `#` for high.
fn draw(width: u32, pwmcfg: u64, first: u64, second: u64, steps: usize) -> String {
    let mut pwm = Pwm::new(width);
    pwm.store(PWMCMP, W, first).unwrap();
    pwm.store(PWMCMP + 4, W, second).unwrap();
    pwm.store(PWMCFG, W, pwmcfg).unwrap();
    let mut step = || {
        pwm.tick();
        if pwm.pending() & 2 != 0 {
            '#'
        } else {
            '_'
        }
    };
    (0..steps).map(|_| step()).collect()
}

/// Figure 11: the steps 1 to 6 and 0, and again.
#[test]
fn the_waveforms_of_figure_11() {
    for (second, wave) in [
        (0, "##############"),
        (1, "_######_######"),
        (2, "__#####__#####"),
        (3, "___####___####"),
        (4, "____###____###"),
        (5, "_____##_____##"),
        (6, "______#______#"),
        (7, "______________"),
    ] {
        assert_eq!(draw(16, 0x1200, 6, second, 14), wave, "pwmcmpX = {second}");
        assert_eq!(
            draw(16, 0x1600, 6, second, 14),
            wave,
            "deglitched, pwmcmpX = {second}"
        );
    }
}

/// Figure 12: the steps 1 to 7 and 0 with a precision of 3 bits.
#[test]
fn the_waveforms_of_figure_12() {
    for (second, wave) in [
        (0, "########"),
        (1, "_######_"),
        (2, "__####__"),
        (3, "___##___"),
        (4, "________"),
    ] {
        let twice = wave.repeat(2);
        assert_eq!(
            draw(3, 0x0002_1000, 7, second, 16),
            twice,
            "pwmcmpX = {second}"
        );
    }
}

#[test]
fn many_cycles_at_once_are_as_many_single_ones() {
    for pwmcfg in [0x1200, 0x2200, 0x0000, 0x0100, 0xF000_0000] {
        let mut one = Pwm::new(16);
        one.store(PWMCMP, W, 9).unwrap();
        one.store(PWMCFG, W, pwmcfg).unwrap();
        let mut many = one.clone();
        (0..1000).for_each(|_| one.tick());
        many.advance(1000);
        assert_eq!(one, many, "pwmcfg {pwmcfg:#x}");
    }
}

#[test]
#[should_panic(expected = "the comparators have 1 to 16 bits")]
fn there_is_no_block_with_17_bits() {
    let _ = Pwm::new(17);
}

/// The count of stray accesses is the laboratory's, not the block's, so a reset leaves it.
#[test]
fn a_reset_leaves_the_width_and_the_count_of_stray_accesses() {
    let mut pwm = Pwm::new(8);
    pwm.load(0x04, W).unwrap();
    pwm.reset();
    assert_eq!(pwm.off_map(), 1);
    pwm.store(PWMCMP, W, 0xFFFF).unwrap();
    assert_eq!(pwm.load(PWMCMP, W), Ok(0xFF));
}

#[test]
fn the_block_answers_where_its_registers_are() {
    every_place_of(&of_part(REGISTERS), 0x1000, |access, offset, width| {
        let mut pwm = Pwm::new(16);
        let answer = match access {
            Access::Write => pwm.store(offset, width, 0),
            _ => pwm.load(offset, width).map(|_| ()),
        };
        answer.map(|()| pwm.off_map() == 0)
    });
}

/// The chapter's text as a story: a waveform has cycles, and each comparator an edge in them.
struct Account {
    steps: u64,
    count: u64,
    scale: u32,
    flags: [bool; 5],
    center: [bool; 4],
    gang: [bool; 4],
    compare: [u64; 4],
    high: [bool; 4],
    /// The step before was not the last of a cycle, and bits that were set may not fall.
    keeps: bool,
}

const STICKY_FLAG: usize = 0;
const ZERO_FLAG: usize = 1;
const DEGLITCH_FLAG: usize = 2;
const ALWAYS_FLAG: usize = 3;
const ONCE_FLAG: usize = 4;

impl Account {
    fn writes(&mut self, pwmcfg: u64) {
        let bit = |bit: usize| pwmcfg / 2_u64.pow(bit as u32) % 2 == 1;
        self.scale = (pwmcfg % 16) as u32;
        self.flags = [8, 9, 10, 12, 13].map(bit);
        self.center = std::array::from_fn(|which| bit(16 + which));
        self.gang = std::array::from_fn(|which| bit(24 + which));
        self.high = std::array::from_fn(|which| bit(28 + which));
    }

    fn position(&self) -> u64 {
        self.count / 2_u64.pow(self.scale) % self.steps
    }

    fn step(&mut self) {
        let position = self.position();
        let mirror = self.steps - 1 - position;
        let reached = std::array::from_fn::<bool, 4, _>(|which| {
            let seen = if self.center[which] {
                position.min(mirror)
            } else {
                position
            };
            seen >= self.compare[which]
        });
        for (which, reached) in reached.into_iter().enumerate() {
            let falls_freely = self.center[which] && position > mirror;
            let is_kept = self.high[which] && self.keeps && !falls_freely;
            self.high[which] = reached || is_kept;
        }
        let counts = self.flags[ALWAYS_FLAG] || self.flags[ONCE_FLAG];
        let length = self.steps * 2_u64.pow(self.scale);
        let was_last = counts && (self.count + 1).is_multiple_of(length);
        if was_last || self.flags[ZERO_FLAG] && reached[0] {
            (self.count, self.flags[ONCE_FLAG]) = (0, false);
            self.keeps = self.flags[STICKY_FLAG];
        } else {
            self.count += u64::from(counts);
            self.keeps = self.flags[STICKY_FLAG] || self.flags[DEGLITCH_FLAG];
        }
    }

    fn pwmcfg(&self) -> u64 {
        let mut pwmcfg = u64::from(self.scale);
        let kinds = [
            (&self.flags[..3], 8),
            (&self.flags[3..], 12),
            (&self.center[..], 16),
            (&self.gang[..], 24),
            (&self.high[..], 28),
        ];
        for (bits, first) in kinds {
            for (at, is_set) in bits.iter().enumerate() {
                pwmcfg += u64::from(*is_set) * 2_u64.pow(first + at as u32);
            }
        }
        pwmcfg
    }

    fn outputs(&self) -> [bool; 4] {
        std::array::from_fn(|which| {
            self.high[which] && !(self.gang[which] && self.high[(which + 1) % 4])
        })
    }
}

#[test]
fn random_settings_agree_with_the_text() {
    let mut seed = 0xA076_1D64_78BD_642F_u64;
    let mut next = |limit: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 16) % limit
    };
    let (mut ended, mut kept) = (0, 0);
    for round in 0..4_000 {
        let width = [4, 8, 16][next(3) as usize];
        let steps = 2_u64.pow(width);
        let mut pwm = Pwm::new(width);
        let mut account = Account {
            steps,
            count: 0,
            scale: 0,
            flags: [false; 5],
            center: [false; 4],
            gang: [false; 4],
            compare: [0; 4],
            high: [false; 4],
            keeps: false,
        };
        let settings = |next: &mut dyn FnMut(u64) -> u64| {
            let scale = [0, 0, 1, 3][next(4) as usize];
            next(16) << 28 | next(16) << 24 | next(16) << 16 | next(4) << 12 | next(8) << 8 | scale
        };
        let near = |next: &mut dyn FnMut(u64) -> u64| match next(3) {
            0 => next(40) % steps,
            1 => steps - 1 - next(40) % steps,
            _ => steps / 2 - 5 + next(10),
        };
        for cycle in 0..400 {
            if cycle == 0 || next(100) == 0 {
                let pwmcfg = settings(&mut next);
                pwm.store(PWMCFG, W, pwmcfg).unwrap();
                account.writes(pwmcfg);
            }
            if cycle < 4 || next(30) == 0 {
                let which = if cycle < 4 { cycle } else { next(4) as usize };
                let value = near(&mut next);
                pwm.store(PWMCMP + 4 * which as u64, W, value).unwrap();
                account.compare[which] = value;
            }
            if next(60) == 0 {
                let count = near(&mut next) * 2_u64.pow(account.scale);
                let count = if next(8) == 0 {
                    count + steps * 1024
                } else {
                    count
                };
                pwm.store(PWMCOUNT, W, count).unwrap();
                account.count = count;
            }
            let before = account.count;
            pwm.tick();
            account.step();
            ended += u32::from(account.count < before);
            kept += u32::from(account.keeps);
            let place = format!("round {round}, cycle {cycle}");
            assert_eq!(pwm.load(PWMCOUNT, W), Ok(account.count), "{place}");
            assert_eq!(pwm.load(PWMS, W), Ok(account.position()), "{place}");
            assert_eq!(pwm.load(PWMCFG, W), Ok(account.pwmcfg()), "{place}");
            let outputs = account.outputs();
            let outputs = (0..4).fold(0, |all, which| all | u32::from(outputs[which]) << which);
            assert_eq!(pwm.outputs(), outputs, "{place}");
        }
    }
    assert!(ended > 10_000 && kept > 100_000, "{ended}, {kept}");
}

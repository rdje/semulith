//! The random number generator against its dossier's expected reads and against its table of registers, and what its
//! numbers are like.
//!
//! The values come from the expectation files, which were derived from the product specification by hand. Only the
//! stimulus, prose there, is written here.
use super::*;
use crate::nrf52_bus::tests::{every_place, offset_of, replay};
use semulith_core::env::AccessWidth::W;

const TWO: &str =
    include_str!("../../../../profiles/nrf52833-rng-lab-v0/expectations/two.expected.sexp");
const SINGLE: &str =
    include_str!("../../../../profiles/nrf52833-rng-lab-v0/expectations/single.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/nrf52833-rng-lab-v0/registers.sexp");

/// What a program or the time does. A register goes by its name in the dossier.
enum Act {
    Store(&'static str, u32),
    Wait(u32),
}
use Act::{Store, Wait};

fn hold(file: &str, stimulus: &[&[Act]]) {
    let mut generator = RandomNumbers::new(1_234_567);
    replay(
        REGISTERS,
        file,
        &mut generator,
        stimulus,
        |generator, act| {
            match act {
                Store(name, data) => generator
                    .store(offset_of(REGISTERS, name), W, (*data).into())
                    .unwrap(),
                Wait(microseconds) => (0..*microseconds).for_each(|_| generator.step()),
            }
            None
        },
    );
}

#[test]
fn two_numbers_and_a_stop() {
    hold(
        TWO,
        &[
            &[],
            &[Store("intenset", 1), Store("start", 1), Wait(157)],
            &[Wait(1)],
            &[Store("valrdy", 0), Wait(29)],
            &[Wait(1)],
            &[Store("valrdy", 0), Store("stop", 1), Wait(1000)],
        ],
    );
}

#[test]
fn one_corrected_number() {
    hold(
        SINGLE,
        &[
            &[
                Store("config", 1),
                Store("shorts", 1),
                Store("start", 1),
                Wait(247),
            ],
            &[Wait(1)],
            &[Store("valrdy", 0), Wait(1000)],
        ],
    );
}

#[test]
fn every_place_of_the_block() {
    every_place(REGISTERS, || RandomNumbers::new(1));
}

#[test]
fn the_numbers_lean_to_no_side() {
    for seed in [0, 1, u64::MAX] {
        let mut generator = RandomNumbers::new(seed);
        let (mut each, mut bits, mut after) = ([0_u32; 256], [0_u32; 8], 0);
        let mut last = 0;
        for _ in 0..0x1_0000 {
            let number = generator.number();
            each[usize::from(number)] += 1;
            for (bit, ones) in bits.iter_mut().enumerate() {
                *ones += u32::from(number >> bit & 1);
            }
            after += (number ^ last).count_ones();
            last = number;
        }
        // 256 of each are expected, 16 more or less are usual; and of 32,768 ones 128.
        assert!(
            each.iter().all(|count| (176..336).contains(count)),
            "{each:?}"
        );
        assert!(
            bits.iter().all(|ones| (32_128..33_408).contains(ones)),
            "{bits:?}"
        );
        // Half of the bits differ from those of the number before: 262,144, and 362 more or less are usual.
        assert!((260_334..263_954).contains(&after), "{after}");
    }
}

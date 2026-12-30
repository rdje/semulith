//! The event generator against its dossier's expected reads, against its table of registers, and against a second
//! account of its rules.
//!
//! The values come from the expectation file, which was derived from the product specification by hand. Only the
//! stimulus, prose there, is written here.
use super::*;
use crate::nrf52_bus::tests::{every_place, replay};
use crate::nrf52_bus::{INTEN, INTENCLR, INTENSET};
use semulith_core::env::AccessWidth::W;

const TRIGGER: &str =
    include_str!("../../../../profiles/nrf52833-egu-lab-v0/expectations/trigger.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/nrf52833-egu-lab-v0/registers.sexp");
/// Offset of the register of event 0.
const FIRST: u64 = crate::nrf52_bus::EVENTS;

#[test]
fn two_events_and_one_interrupt() {
    let stimulus: [&[(u64, u64)]; 6] = [
        &[],
        &[(INTENSET, 8)],
        &[(0x010, 1)],
        &[(0x00C, 1)],
        &[(0x10C, 0)],
        &[(INTENSET, 0x18), (INTENCLR, 8)],
    ];
    replay(
        REGISTERS,
        TRIGGER,
        &mut EventGenerator::new(),
        &stimulus,
        |generator, (offset, data)| {
            generator.store(*offset, W, *data).unwrap();
            None
        },
    );
}

#[test]
fn every_place_of_the_block() {
    every_place(REGISTERS, EventGenerator::new);
}

/// The rules once more in another way: a list of flags for each event.
#[derive(Default)]
struct Second {
    kept: [bool; 16],
    enabled: [bool; 16],
}

#[test]
fn ten_thousand_steps_beside_a_second_account() {
    let (mut generator, mut second) = (EventGenerator::default(), Second::default());
    let (mut seed, mut interrupts) = (0x5283_3001_u64, 0);
    for step in 0..10_000 {
        seed = seed
            .wrapping_mul(0x5851_F42D_4C95_7F2D)
            .wrapping_add(0x1405_7B7E_F767_814F);
        let (what, event, bits) = (seed >> 61, (seed >> 56 & 15) as usize, seed >> 24 & 0xFFFF);
        // Few are enabled at once, so that not every event interrupts.
        let bits = if what == 7 {
            bits
        } else {
            bits & seed >> 40 & seed >> 8
        };
        let of = |event: usize| bits >> event & 1 != 0;
        let (offset, data) = match what {
            0 | 1 => {
                second.kept[event] = true;
                (4 * event as u64, 1)
            }
            2..=4 => {
                second.kept[event] = false;
                (FIRST + 4 * event as u64, 0)
            }
            5 => {
                second.enabled = std::array::from_fn(of);
                (INTEN, bits)
            }
            6 => {
                (0..16)
                    .filter(|event| of(*event))
                    .for_each(|event| second.enabled[event] = true);
                (INTENSET, bits)
            }
            _ => {
                (0..16)
                    .filter(|event| of(*event))
                    .for_each(|event| second.enabled[event] = false);
                (INTENCLR, bits)
            }
        };
        generator.store(offset, W, data).unwrap();
        for (event, kept) in second.kept.iter().enumerate() {
            let found = generator.load(FIRST + 4 * event as u64, W);
            assert_eq!(found, Ok(u64::from(*kept)), "step {step}, event {event}");
        }
        let wanted = second
            .kept
            .iter()
            .zip(&second.enabled)
            .any(|(kept, enabled)| *kept && *enabled);
        assert_eq!(generator.signals().is_requested(), wanted, "step {step}");
        interrupts += u32::from(wanted);
    }
    assert!(
        (1000..9000).contains(&interrupts),
        "{interrupts} steps with an interrupt"
    );
}

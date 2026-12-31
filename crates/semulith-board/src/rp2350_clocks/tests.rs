//! The clock generators against their dossier's expected reads and frequencies, and against their table of
//! registers.
//!
//! The values come from the expectation files, which were derived from the data sheet by hand.
//! Only the stimulus, prose there, is written here.
use super::checks::{of, SOURCES};
use super::*;
use crate::expectations::{pins, steps};
use crate::rp2040_bus::tests::{every_place, single_bits_of_each};
use semulith_core::env::AccessWidth::W;
use Clock::{Adc, Gpout0, Hstx, Peri, Ref, Sys, Usb};

const SYSTEM: &str =
    include_str!("../../../../profiles/rp2350-clocks-lab-v0/expectations/system.expected.sexp");
const REVIVED: &str =
    include_str!("../../../../profiles/rp2350-clocks-lab-v0/expectations/resus.expected.sexp");
const COUNTED: &str =
    include_str!("../../../../profiles/rp2350-clocks-lab-v0/expectations/count.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/rp2350-clocks-lab-v0/registers.sexp");

/// Replay `file`: each step first does its own thing, and then everything that it names is looked at.
fn hold(file: &str, clocks: &mut Clocks, stimulus: &[&dyn Fn(&mut Clocks)]) {
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        act(clocks);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            let clock = match *name {
                "clk_gpout0" => Some(Gpout0),
                "clk_ref" => Some(Ref),
                "clk_sys" => Some(Sys),
                "clk_peri" => Some(Peri),
                "clk_usb" => Some(Usb),
                "clk_adc" => Some(Adc),
                "clk_hstx" => Some(Hstx),
                _ => None,
            };
            if let Some(clock) = clock {
                let wanted: u64 = value.parse().unwrap();
                let found = clocks.output(clock).unwrap_or(0);
                assert_eq!(found, wanted, "step {}: {name}", index + 1);
                continue;
            }
            let offset = match *name {
                "clk_peri_ctrl" => of(Peri, CTRL),
                "clk_ref_selected" => of(Ref, SELECTED),
                "clk_sys_selected" => of(Sys, SELECTED),
                "clk_sys_resus_ctrl" => RESUS_CTRL,
                "clk_sys_resus_status" => RESUS_STATUS,
                "fc0_status" => FC0_STATUS,
                "fc0_result" => FC0_RESULT,
                "ints" => INTS,
                other => panic!("no such name: {other}"),
            };
            let (mask, bits) = pins(value);
            let found = clocks.load(offset, W).unwrap() as u32;
            assert_eq!(found & mask, bits, "step {}: {name}", index + 1);
        }
    }
}

fn store(offset: u64, data: u64) -> impl Fn(&mut Clocks) {
    move |clocks| clocks.store(offset, W, data).unwrap()
}

fn after(cycles: u64) -> impl Fn(&mut Clocks) {
    move |clocks| clocks.advance(cycles)
}

fn started() -> Clocks {
    let mut clocks = Clocks::new();
    clocks.set_sources(SOURCES);
    clocks
}

fn without_its_pll(clocks: &mut Clocks) {
    clocks.set_sources(Sources {
        pll_sys: None,
        ..SOURCES
    });
}

#[test]
fn the_clocks_that_the_makers_library_sets() {
    hold(
        SYSTEM,
        &mut started(),
        &[
            &|_| {},
            &store(0x30, 2),
            &after(2),
            &store(0x303C, 1),
            &after(2),
            &store(0x303C, 0xE0),
            &store(0x203C, 1),
            &after(2),
            &|clocks| {
                store(0x60, 0x800)(clocks);
                store(0x6C, 0x800)(clocks);
            },
            &store(0x48, 0x800),
            &|clocks| {
                store(0x58, 0x2_0000)(clocks);
                store(0x54, 0x800)(clocks);
            },
            &|clocks| {
                store(0x04, 0xA_0000)(clocks);
                store(0x00, 0x900)(clocks);
            },
            &store(0x04, 0x1_8000),
        ],
    );
}

#[test]
fn a_system_clock_that_stops_and_is_revived() {
    let mut clocks = started();
    store(0x30, 2)(&mut clocks);
    after(2)(&mut clocks);
    store(0x3C, 1)(&mut clocks);
    after(2)(&mut clocks);
    store(0xC8, 1)(&mut clocks);
    hold(
        REVIVED,
        &mut clocks,
        &[
            &store(0x84, 0x106),
            &without_its_pll,
            &after(5),
            &after(1),
            &|clocks| {
                store(0x303C, 1)(clocks);
                clocks.advance(2);
            },
            &store(0x2084, 0x1_0000),
            &store(0x3084, 0x1_0000),
        ],
    );
}

#[test]
fn a_clock_is_measured() {
    let mut clocks = started();
    store(0x30, 2)(&mut clocks);
    after(2)(&mut clocks);
    hold(
        COUNTED,
        &mut clocks,
        &[
            &|clocks| {
                store(0x8C, 12_000)(clocks);
                store(0x9C, 10)(clocks);
                store(0xA0, 1)(clocks);
            },
            &after(1),
            &after(11_999),
            &after(1),
            &|clocks| {
                store(0x90, 160_000)(clocks);
                store(0xA0, 1)(clocks);
                clocks.advance(12_001);
            },
            &|clocks| {
                store(0x90, 0)(clocks);
                store(0x94, 47_999)(clocks);
                store(0x9C, 8)(clocks);
                store(0xA0, 2)(clocks);
                clocks.advance(3_001);
            },
            &|clocks| {
                without_its_pll(clocks);
                store(0xA0, 1)(clocks);
                clocks.advance(3_001);
            },
        ],
    );
}

/// Time comes in portions of any size, and what has happened afterwards does not depend on them.
#[test]
fn time_in_portions() {
    let begin = || {
        let mut clocks = started();
        for (offset, data) in [
            (0x30, 2),
            (0x3C, 1),
            (RESUS_CTRL, 0x130),
            (FC0_REF_KHZ, 12_000),
            (FC0_DELAY, 5),
            (FC0_INTERVAL, 3),
            (FC0_SRC, 9),
        ] {
            store(offset, data)(&mut clocks);
        }
        clocks
    };
    for stops_at in [0, 1, 2, 40, 300] {
        let mut ends = Vec::new();
        for portion in [1, 2, 3, 7, 50, 1_000] {
            let mut clocks = begin();
            let mut left = 1_000;
            let mut runs = stops_at;
            while left > 0 {
                if runs == 0 {
                    without_its_pll(&mut clocks);
                }
                let step = portion.min(left).min(if runs > 0 { runs } else { left });
                clocks.advance(step);
                left -= step;
                runs -= step.min(runs);
            }
            ends.push(clocks);
        }
        assert_eq!(ends[0].counting.status & DONE, DONE);
        assert!(
            ends[0].is_revived,
            "the PLL stopped after {stops_at} cycles"
        );
        assert!(ends.iter().all(|clocks| *clocks == ends[0]), "{stops_at}");
    }
}

/// `next_event` names a cycle in which something changes, and nothing changes before it.
#[test]
fn nothing_changes_before_the_next_event() {
    let mut clocks = started();
    store(0x3C, 0)(&mut clocks);
    clocks.advance(2);
    assert_eq!(clocks.next_event(), None);
    for (offset, data) in [
        (0x30, 2),
        (RESUS_CTRL, 0x140),
        (FC0_REF_KHZ, 12_000),
        (FC0_SRC, 5),
    ] {
        store(offset, data)(&mut clocks);
    }
    let seen = |clocks: &Clocks| {
        (
            clocks.ref_switch.now,
            clocks.is_revived,
            clocks.counting.status,
        )
    };
    let mut events = Vec::new();
    while let Some(cycles) = clocks.next_event() {
        let before = seen(&clocks);
        clocks.advance(cycles - 1);
        assert_eq!(seen(&clocks), before);
        clocks.advance(1);
        assert_ne!(seen(&clocks), before);
        events.push(cycles);
        if events.len() == 3 {
            clocks.set_sources(Sources {
                pll_sys: None,
                ..SOURCES
            });
            store(0x3C, 1)(&mut clocks);
            clocks.advance(2);
        }
    }
    // The delay, the switch, the end of the count, and the revival of a clock that stood for two cycles.
    assert_eq!(events, [1, 1, 2_999, 64]);
    store(0x3C, 0)(&mut clocks);
    assert_eq!(clocks.next_event(), Some(2));
}

/// Two silences that are each too short do not add up.
#[test]
fn a_silence_that_ends() {
    let mut clocks = started();
    store(0x3C, 1)(&mut clocks);
    clocks.advance(2);
    store(RESUS_CTRL, 0x130)(&mut clocks);
    for _ in 0..3 {
        without_its_pll(&mut clocks);
        clocks.advance(47);
        clocks.set_sources(SOURCES);
        clocks.advance(1);
        assert_eq!(clocks.load(RESUS_STATUS, W), Ok(0));
    }
}

#[test]
fn a_new_measurement_forgets_the_last_one() {
    let mut clocks = started();
    store(FC0_MIN_KHZ, 1)(&mut clocks);
    store(FC0_SRC, 0)(&mut clocks);
    clocks.advance(2);
    let failed = u64::from(DONE | DIED | FAIL);
    assert_eq!(clocks.load(FC0_STATUS, W), Ok(failed));
    store(FC0_SRC, 5)(&mut clocks);
    let runs = u64::from(RUNNING | WAITING);
    assert_eq!(clocks.load(FC0_STATUS, W), Ok(runs));
}

/// The counts for the laboratory, the sources and the sleep are not the block's own, so a reset leaves them.
#[test]
fn what_a_reset_leaves() {
    let mut clocks = started();
    clocks.set_asleep(true);
    clocks.load(0xD4, W).unwrap();
    clocks.store(of(Ref, SELECTED), W, 0).unwrap();
    store(0x60, 0x800)(&mut clocks);
    store(0x60, 0x820)(&mut clocks);
    clocks.reset();
    let mut other = started();
    other.set_asleep(true);
    (other.off_map, other.glitches) = (2, 1);
    assert_eq!(clocks, other);
    assert_eq!((clocks.off_map(), clocks.glitches()), (2, 1));
}

#[test]
fn single_bits_of_the_registers_that_hold_what_is_written() {
    let mut registers = vec![
        (FC0_REF_KHZ, 0xF_FFFF),
        (FC0_MIN_KHZ, 0x1FF_FFFF),
        (FC0_MAX_KHZ, 0x1FF_FFFF),
        (FC0_DELAY, 7),
        (FC0_INTERVAL, 0xF),
        (FC0_SRC, 0xFF),
        (RESUS_CTRL, 0x1_11FF),
        (WAKE_EN0, u32::MAX),
        (WAKE_EN1, 0x7FFF_FFFF),
        (SLEEP_EN0, u32::MAX),
        (SLEEP_EN1, 0x7FFF_FFFF),
        (INTE, 1),
        (INTF, 1),
        (0x78, 3),
        (0x7C, 3),
        (0x80, 3),
    ];
    for clock in ALL {
        let (ctrl, div, _) = Clocks::masks(clock);
        registers.push((of(clock, DIV), div));
        if ctrl & ENABLE == 0 {
            registers.push((of(clock, CTRL), ctrl));
            continue;
        }
        // The same, for registers in which ENABLED follows ENABLE.
        let mut clocks = started();
        for (place, data, wanted) in [
            (0, u32::MAX, u32::MAX),
            (0, 0x3355_330F, 0x3355_330F),
            (2, 0x0F0F_0FF0, 0x3F5F_3FFF),
            (1, 0x5A3C_5A3C, 0x6563_65C3),
            (3, 0x4141_4181, 0x2422_2442),
        ] {
            store(of(clock, CTRL) + place * 0x1000, data.into())(&mut clocks);
            let wanted = wanted & ctrl;
            let shown = wanted | if wanted & ENABLE != 0 { ENABLED } else { 0 };
            let found = clocks.load(of(clock, CTRL), W);
            assert_eq!(found, Ok(shown.into()), "{clock:?}, place {place}");
        }
    }
    single_bits_of_each(started, &registers);
}

#[test]
fn the_block_answers_where_its_registers_are() {
    every_place(REGISTERS, started);
}

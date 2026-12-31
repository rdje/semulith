//! The PLL against its dossier's expected reads and frequencies, and against its table of registers.
//!
//! The values come from the expectation files, which were derived from the data sheet by hand.
//! Only the stimulus, prose there, is written here.
use super::*;
use crate::expectations::{pins, steps};
use crate::rp2040_bus::tests::{every_place, single_bits_of_each};
use semulith_core::env::AccessWidth::W;

const SYSTEM: &str =
    include_str!("../../../../profiles/rp2350-pll-lab-v0/expectations/system.expected.sexp");
const LOST: &str =
    include_str!("../../../../profiles/rp2350-pll-lab-v0/expectations/lost.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/rp2350-pll-lab-v0/registers.sexp");

/// Replay `file`: each step first does its own thing, and then everything that it names is looked at.
fn hold(file: &str, stimulus: &[&dyn Fn(&mut Pll)]) {
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    let mut pll = Pll::new();
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        act(&mut pll);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            if *name == "output" {
                let wanted: u64 = value.parse().unwrap();
                assert_eq!(pll.output().unwrap_or(0), wanted, "step {}", index + 1);
                continue;
            }
            let offset = match *name {
                "cs" => CS,
                "pwr" => PWR,
                "fbdiv_int" => FBDIV_INT,
                "prim" => PRIM,
                "intr" => INTR,
                "inte" => INTE,
                "intf" => INTF,
                "ints" => INTS,
                other => panic!("no such name: {other}"),
            };
            let (mask, bits) = pins(value);
            let found = pll.load(offset, W).unwrap() as u32;
            assert_eq!(found & mask, bits, "step {}: {name}", index + 1);
        }
        let ints = pll.load(INTS, W).unwrap();
        assert_eq!(ints == 1, pll.interrupt(), "step {}: the line", index + 1);
    }
}

fn store(offset: u64, data: u64) -> impl Fn(&mut Pll) {
    move |pll| pll.store(offset, W, data).unwrap()
}

#[test]
fn the_clock_of_the_system_as_the_makers_library_makes_it() {
    hold(
        SYSTEM,
        &[
            &|pll| pll.set_reference(Some(12_000_000)),
            &store(0x0, 1),
            &store(0x8, 125),
            &store(0x3004, 0x21),
            &store(0xC, 0x0005_2000),
            &store(0x3004, 0x08),
            &store(0x2000, 0x100),
            &store(0x3000, 0x100),
            &store(0x8, 0xFFFF_F064),
            &store(0x8, 134),
            &Pll::reset,
        ],
    );
}

#[test]
fn a_lost_lock_and_its_interrupt() {
    hold(
        LOST,
        &[
            &|pll| {
                pll.set_reference(Some(12_000_000));
                store(0x8, 100)(pll);
                store(0xC, 0x0005_5000)(pll);
                store(0x4, 0)(pll);
            },
            &store(0x14, 1),
            &|pll| pll.set_reference(None),
            &|pll| pll.set_reference(Some(12_000_000)),
            &store(0x0, 1),
            &store(0x10, 1),
            &store(0x18, 1),
            &store(0x14, 0),
            &store(0x18, 0),
            &store(0x2004, 1),
            &store(0x2000, 0x4000_0000),
            &Pll::reset,
        ],
    );
}

/// Every setting that is allowed for 12 MHz gives the frequency that a second way of reckoning gives.
#[test]
fn every_allowed_setting_of_a_12_mhz_reference() {
    let mut settings = 0;
    for divide in 0..64_u32 {
        for multiply in 0..400_u32 {
            let mut pll = Pll::new();
            pll.set_reference(Some(12_000_000));
            store(CS, divide.into())(&mut pll);
            store(FBDIV_INT, multiply.into())(&mut pll);
            store(PWR, 0)(&mut pll);
            let input = 12.0 / f64::from(divide);
            let mhz = input * f64::from(multiply);
            let is_allowed = divide > 0
                && input >= 5.0
                && (16..=320).contains(&multiply)
                && (750.0..=1600.0).contains(&mhz);
            assert_eq!(pll.is_locked(), is_allowed, "{divide} {multiply}");
            store(PWR, 1)(&mut pll);
            assert_eq!(pll.load(INTR, W), Ok(is_allowed.into()));
            store(PWR, 0)(&mut pll);
            for last in 1..8_u32 {
                store(PRIM, u64::from(last << 16 | (8 - last) << 12))(&mut pll);
                let hz = (mhz * 1e6 / f64::from(last * (8 - last)) + 1e-3).floor() as u64;
                assert_eq!(
                    pll.output(),
                    is_allowed.then_some(hz),
                    "{divide} {multiply}"
                );
                settings += u32::from(is_allowed);
            }
        }
    }
    assert_eq!(settings, 7 * (71 + 142));
}

/// The count of stray accesses is the laboratory's and the reference a wire, so a reset leaves both.
#[test]
fn what_a_reset_leaves() {
    let mut pll = Pll::default();
    pll.set_reference(Some(5));
    pll.load(0x20, W).unwrap();
    pll.store(0x1C, W, 0).unwrap();
    pll.reset();
    assert_eq!((pll.off_map(), pll.reference), (2, Some(5)));
}

#[test]
fn single_bits_of_every_register() {
    let registers = [
        (CS, 0x13F),
        (PWR, 0x2D),
        (FBDIV_INT, 0xFFF),
        (PRIM, 0x7_7000),
        (INTE, 1),
        (INTF, 1),
    ];
    single_bits_of_each(Pll::new, &registers);
}

/// A crystal that stands is a reference of 0 Hz, and 0 by 0 is no frequency.
#[test]
fn a_reference_of_0_hz() {
    for divide in [0, 1] {
        let mut pll = Pll::new();
        pll.set_reference(Some(0));
        store(CS, divide)(&mut pll);
        store(FBDIV_INT, 125)(&mut pll);
        store(PWR, 0)(&mut pll);
        assert_eq!((pll.is_locked(), pll.output()), (false, None));
    }
}

#[test]
fn the_block_answers_where_its_registers_are() {
    every_place(REGISTERS, Pll::new);
}

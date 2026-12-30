//! The temperature sensor against its dossier's expected reads and against its table of registers.
//!
//! The values come from the expectation file, which was derived from the product specification by hand. Only the
//! stimulus, prose there, is written here.
use super::*;
use crate::nrf52_bus::tests::{every_place, offset_of, replay};
use semulith_core::env::AccessWidth::W;

const MEASURE: &str =
    include_str!("../../../../profiles/nrf52833-temp-lab-v0/expectations/measure.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/nrf52833-temp-lab-v0/registers.sexp");

/// What a program, the time or the world does. A register goes by its name in the dossier.
enum Act {
    Store(&'static str, u32),
    Wait(u32),
    Cool,
}
use Act::{Cool, Store, Wait};

#[test]
fn a_warm_chip_and_then_a_frosty_one() {
    let stimulus: [&[Act]; 5] = [
        &[],
        &[Store("intenset", 1), Store("start", 1), Wait(35)],
        &[Wait(1)],
        &[Store("datardy", 0), Cool, Wait(1000)],
        &[Store("start", 1), Wait(36)],
    ];
    // 23.5 °C, and then -7.25 °C.
    let mut sensor = Thermometer::new(94);
    replay(REGISTERS, MEASURE, &mut sensor, &stimulus, |sensor, act| {
        match act {
            Store(name, data) => sensor
                .store(offset_of(REGISTERS, name), W, (*data).into())
                .unwrap(),
            Wait(microseconds) => (0..*microseconds).for_each(|_| sensor.step()),
            Cool => sensor.warm_to(-29),
        }
        None
    });
}

#[test]
fn every_place_of_the_block() {
    every_place(REGISTERS, || Thermometer::new(80));
}

#[test]
fn every_temperature() {
    let mut sensor = Thermometer::new(0);
    for quarters in -240..=500 {
        sensor.warm_to(quarters);
        assert_eq!(sensor.quarters(), quarters);
        sensor.start(START);
        (0..36).for_each(|_| sensor.step());
        assert!(!sensor.is_measuring());
        let read = sensor.load(offset_of(REGISTERS, "temp"), W).unwrap();
        assert_eq!(
            f64::from(read as u32 as i32) * 0.25,
            f64::from(quarters) / 4.0
        );
    }
}

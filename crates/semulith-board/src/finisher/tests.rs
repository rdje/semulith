//! The device against its dossier's expected accesses, then every status and every offset.
//!
//! The values come from the expectation file, which was derived from the sources before this model
//! existed. Only the stimulus, prose there, is written here.
use super::*;
use crate::expectations::steps;
use AccessWidth::{B, D, H, W};

const REQUESTS: &str =
    include_str!("../../../../profiles/sifive-test-lab-v0/expectations/requests.expected.sexp");

#[test]
fn each_request_and_the_writes_that_make_none() {
    let writes = [
        None,
        Some((0, W, 0x5555)),
        Some((0, W, 0x2_3333)),
        Some((0, W, 0x3_5555)),
        Some((0, W, 0x5555_3333)),
        Some((0, W, 0x7777)),
        Some((0, H, 0x5555)),
        Some((0, W, 0x5555_0000)),
        Some((4, W, 0x5555)),
    ];
    let steps = steps(REQUESTS);
    assert_eq!(steps.len(), writes.len());
    for (number, (step, write)) in (1..).zip(steps.iter().zip(writes)) {
        let mut device = Finisher::new();
        if let Some((offset, width, data)) = write {
            device.store(offset, width, data).unwrap();
        }
        assert!(!step.is_empty(), "step {number} pins nothing");
        for (name, value) in step {
            let (asks, status) = match device.asked() {
                None => ("nothing", None),
                Some(Ask::Pass(code)) => ("pass", Some(code)),
                Some(Ask::Fail(code)) => ("fail", Some(code)),
                Some(Ask::Reset) => ("reset", None),
            };
            let found = match *name {
                "finisher" => format!("{:#x}", device.load(0, W).unwrap()),
                "asks" => asks.to_owned(),
                "status" => format!("{:#x}", status.expect("an end has a status")),
                other => panic!("no such name: {other}"),
            };
            assert_eq!(found, *value, "step {number}: {name}");
        }
    }
}

/// Of the 65,536 statuses three ask for something, and each of the others is counted.
#[test]
fn every_status() {
    let mut device = Finisher::new();
    let mut asking = Vec::new();
    for status in 0..=u16::MAX {
        device.reset();
        device.store(0, W, u64::from(status) | 7 << 16).unwrap();
        if let Some(ask) = device.asked() {
            asking.push((status, ask));
        }
    }
    let wanted = [
        (FAIL, Ask::Fail(7)),
        (PASS, Ask::Pass(7)),
        (RESET, Ask::Reset),
    ];
    assert_eq!(asking, wanted);
    assert_eq!(device.ignored(), 65_533);
}

/// Every offset of the region, at every width: taken or refused, and asking at offset 0 alone.
#[test]
fn every_offset() {
    for offset in 0..0x1000_u64 {
        for width in [B, H, W, D] {
            let mut device = Finisher::new();
            let wanted = match width {
                _ if !offset.is_multiple_of(width.bytes()) => Err(Failure::Misaligned),
                H | W => Ok(()),
                B | D => Err(Failure::AccessFault),
            };
            let why = format!("{offset:#x}, {width:?}");
            assert_eq!(device.load(offset, width), wanted.map(|()| 0), "{why}");
            assert_eq!(device.store(offset, width, 0x5555), wanted, "{why}");
            let asks = wanted.is_ok() && offset == 0;
            assert_eq!(device.asked(), asks.then_some(Ask::Pass(0)), "{why}");
            assert_eq!(
                device.ignored(),
                u64::from(wanted.is_ok() && !asks),
                "{why}"
            );
        }
    }
}

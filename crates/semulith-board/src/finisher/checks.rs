//! The test device's contract checks, realized (`P5-BOARD.15` slice d).
//!
//! [`crate::contract`] says what a check is, and [`wrong`] has the devices that each break one of the
//! contract's 13 obligations.
//!
//! Three obligations record what the sources leave open. Their examinations hold the model to its own
//! choice, which is not a fact about the device: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use AccessWidth::{B, D, H, W};

mod wrong;
use wrong::{Port, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-FINISH-MAP-POS",
        obligation: "OB-FINISH-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-FINISH-MAP-NEG",
        obligation: "OB-FINISH-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegisterAtFour),
    },
    ContractCheck {
        id: "CHK-FINISH-FIELDS-POS",
        obligation: "OB-FINISH-FIELDS",
        evidence: Evidence::Keeps(fields),
    },
    ContractCheck {
        id: "CHK-FINISH-FIELDS-NEG",
        obligation: "OB-FINISH-FIELDS",
        evidence: Evidence::Refuses(fields, Wrong::HalvesSwapped),
    },
    ContractCheck {
        id: "CHK-FINISH-PASS-POS",
        obligation: "OB-FINISH-PASS",
        evidence: Evidence::Keeps(pass),
    },
    ContractCheck {
        id: "CHK-FINISH-PASS-NEG",
        obligation: "OB-FINISH-PASS",
        evidence: Evidence::Refuses(pass, Wrong::PassFails),
    },
    ContractCheck {
        id: "CHK-FINISH-FAIL-POS",
        obligation: "OB-FINISH-FAIL",
        evidence: Evidence::Keeps(fail),
    },
    ContractCheck {
        id: "CHK-FINISH-FAIL-NEG",
        obligation: "OB-FINISH-FAIL",
        evidence: Evidence::Refuses(fail, Wrong::FailureHasNoCode),
    },
    ContractCheck {
        id: "CHK-FINISH-RESET-POS",
        obligation: "OB-FINISH-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-FINISH-RESET-NEG",
        obligation: "OB-FINISH-RESET",
        evidence: Evidence::Refuses(reset, Wrong::ResetEnds),
    },
    ContractCheck {
        id: "CHK-FINISH-RESET-REACH-POS",
        obligation: "OB-FINISH-RESET-REACH",
        evidence: Evidence::Keeps(reset_reach),
    },
    ContractCheck {
        id: "CHK-FINISH-RESET-REACH-NEG",
        obligation: "OB-FINISH-RESET-REACH",
        evidence: Evidence::Refuses(reset_reach, Wrong::KeepsItsRequest),
    },
    ContractCheck {
        id: "CHK-FINISH-STATUS-OTHER-POS",
        obligation: "OB-FINISH-STATUS-OTHER",
        evidence: Evidence::Keeps(status_other),
    },
    ContractCheck {
        id: "CHK-FINISH-STATUS-OTHER-NEG",
        obligation: "OB-FINISH-STATUS-OTHER",
        evidence: Evidence::Refuses(status_other, Wrong::AnyStatusEnds),
    },
    ContractCheck {
        id: "CHK-FINISH-READ-POS",
        obligation: "OB-FINISH-READ",
        evidence: Evidence::Keeps(read),
    },
    ContractCheck {
        id: "CHK-FINISH-READ-NEG",
        obligation: "OB-FINISH-READ",
        evidence: Evidence::Refuses(read, Wrong::ReadsBack),
    },
    ContractCheck {
        id: "CHK-FINISH-OFFSET-OTHER-POS",
        obligation: "OB-FINISH-OFFSET-OTHER",
        evidence: Evidence::Keeps(offset_other),
    },
    ContractCheck {
        id: "CHK-FINISH-OFFSET-OTHER-NEG",
        obligation: "OB-FINISH-OFFSET-OTHER",
        evidence: Evidence::Refuses(offset_other, Wrong::EveryOffsetEnds),
    },
    ContractCheck {
        id: "CHK-FINISH-WIDTH-POS",
        obligation: "OB-FINISH-WIDTH",
        evidence: Evidence::Keeps(width),
    },
    ContractCheck {
        id: "CHK-FINISH-WIDTH-NEG",
        obligation: "OB-FINISH-WIDTH",
        evidence: Evidence::Refuses(width, Wrong::RefusesHalfwords),
    },
    ContractCheck {
        id: "CHK-FINISH-HALFWORD-POS",
        obligation: "OB-FINISH-HALFWORD",
        evidence: Evidence::Keeps(halfword),
    },
    ContractCheck {
        id: "CHK-FINISH-HALFWORD-NEG",
        obligation: "OB-FINISH-HALFWORD",
        evidence: Evidence::Refuses(halfword, Wrong::HalfwordHasACode),
    },
    ContractCheck {
        id: "CHK-FINISH-WIDTH-OTHER-POS",
        obligation: "OB-FINISH-WIDTH-OTHER",
        evidence: Evidence::Keeps(width_other),
    },
    ContractCheck {
        id: "CHK-FINISH-WIDTH-OTHER-NEG",
        obligation: "OB-FINISH-WIDTH-OTHER",
        evidence: Evidence::Refuses(width_other, Wrong::TakesBytes),
    },
    ContractCheck {
        id: "CHK-FINISH-STOP-POS",
        obligation: "OB-FINISH-STOP",
        evidence: Evidence::Keeps(stop),
    },
    ContractCheck {
        id: "CHK-FINISH-STOP-NEG",
        obligation: "OB-FINISH-STOP",
        evidence: Evidence::Refuses(stop, Wrong::LastCounts),
    },
];

impl Port {
    fn writes(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), String> {
        self.store(offset, width, data)
            .map_err(|failure| format!("{width:?} at {offset:#x} is refused: {failure:?}"))
    }

    fn asks(&self, wanted: Option<Ask>, why: &str) -> Result<(), String> {
        let asked = self.asked();
        held(asked == wanted, || {
            format!("{why}: it asks for {asked:?}, not {wanted:?}")
        })
    }
}

/// What a device asks for after one 32-bit write of the register.
fn after(wrong: Option<Wrong>, data: u64) -> Result<Option<Ask>, String> {
    let mut port = Port::new(wrong);
    port.writes(0, W, data)?;
    Ok(port.asked())
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.writes(0xFFC, W, 0x5555)?;
    port.asks(None, "the last word of the region")?;
    port.writes(0, W, 0x5555)?;
    port.asks(Some(Ask::Pass(0)), "the register")
}

fn fields(wrong: Option<Wrong>) -> Result<(), String> {
    for (data, wanted) in [
        (0x3333_5555, Ask::Pass(0x3333)),
        (0x5555_3333, Ask::Fail(0x5555)),
    ] {
        let asked = after(wrong, data)?;
        held(asked == Some(wanted), || {
            format!("{data:#x} asks for {asked:?}")
        })?;
    }
    Ok(())
}

fn pass(wrong: Option<Wrong>) -> Result<(), String> {
    for code in [0, 1, 0xFFFF] {
        let asked = after(wrong, u64::from(code) << 16 | 0x5555)?;
        held(asked == Some(Ask::Pass(code)), || {
            format!("code {code}: it asks for {asked:?}")
        })?;
    }
    Ok(())
}

fn fail(wrong: Option<Wrong>) -> Result<(), String> {
    for code in [0, 2, 0xFFFF] {
        let asked = after(wrong, u64::from(code) << 16 | 0x3333)?;
        held(asked == Some(Ask::Fail(code)), || {
            format!("code {code}: it asks for {asked:?}")
        })?;
    }
    Ok(())
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    for data in [0x7777, 0x9_7777] {
        let asked = after(wrong, data)?;
        held(asked == Some(Ask::Reset), || {
            format!("{data:#x} asks for {asked:?}")
        })?;
    }
    Ok(())
}

/// The choice: the machine's reset reaches the device, or it would ask for the next one at once.
fn reset_reach(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.writes(0, W, 0x7777)?;
    port.asks(Some(Ask::Reset), "before the reset")?;
    port.reset();
    port.asks(None, "after it")
}

fn status_other(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    for data in [0, 1, 0x5554, 0x3332, 0x7776, 0xFFFF_FFFF] {
        port.writes(0, W, data)?;
        port.asks(None, "no such status")?;
    }
    let noted = port.part.ignored();
    held(noted == 6, || format!("6 writes, {noted} noted"))
}

fn read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    for data in [0x1234, 0x5555] {
        port.writes(0, W, data)?;
        for (offset, width) in [(0, W), (0, H), (2, H), (0xFFC, W)] {
            let value = port.load(offset, width);
            held(value == Ok(0), || {
                format!("{width:?} at {offset:#x} reads {value:?}")
            })?;
        }
    }
    Ok(())
}

fn offset_other(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    for (offset, width) in [(2, H), (4, W), (8, W), (0xFFC, W)] {
        for data in [0x5555, 0x3333, 0x7777] {
            port.writes(offset, width, data)?;
            port.asks(None, "not the register")?;
        }
    }
    Ok(())
}

fn width(wrong: Option<Wrong>) -> Result<(), String> {
    for width in [H, W] {
        let mut port = Port::new(wrong);
        let value = port.load(0, width);
        held(value == Ok(0), || format!("a read of {width:?}: {value:?}"))?;
        port.writes(0, width, 0x5555)?;
        port.asks(Some(Ask::Pass(0)), "both sizes are taken")?;
    }
    Ok(())
}

fn halfword(wrong: Option<Wrong>) -> Result<(), String> {
    for (data, wanted) in [
        (0x5555, Ask::Pass(0)),
        (0x3333, Ask::Fail(0)),
        (0x7777, Ask::Reset),
    ] {
        let mut port = Port::new(wrong);
        // A store takes the low half of the source register, whatever the rest holds.
        port.writes(0, H, 0xABCD_0000 | data)?;
        port.asks(Some(wanted), "two bytes hold no code")?;
    }
    Ok(())
}

/// The choice: such an access is refused, and asks for nothing.
fn width_other(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    for (offset, width, failure) in [
        (0, B, Failure::AccessFault),
        (0, D, Failure::AccessFault),
        (1, H, Failure::Misaligned),
        (2, W, Failure::Misaligned),
    ] {
        let (load, store) = (
            port.load(offset, width),
            port.store(offset, width, 0x5555_5555),
        );
        held(load == Err(failure) && store == Err(failure), || {
            format!("{width:?} at {offset:#x}: {load:?}, {store:?}")
        })?;
    }
    port.asks(None, "a refused store")
}

/// The choice: the first request counts, since a machine that stops at once sees no other.
fn stop(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.writes(0, W, 0x2_3333)?;
    port.writes(0, W, 0x5555)?;
    port.asks(Some(Ask::Fail(2)), "a failure, then a success")
}

#[test]
fn every_declared_check_holds() {
    run(CHECKS);
}

/// The registry is the contract's list: every declared check, under its own obligation, and no other.
#[test]
fn the_registry_is_what_the_contract_declares() {
    let contract =
        include_str!("../../../../profiles/sifive-test-lab-v0/contract-obligations.sexp");
    assert_eq!(declared(contract), realized(CHECKS));
    assert_eq!(CHECKS.len(), 26);
}

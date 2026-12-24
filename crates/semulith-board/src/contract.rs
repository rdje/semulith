//! What the devices' contract checks share (`P5-BOARD.17`).
//!
//! A device's dossier declares two checks for each obligation. The positive one examines the
//! model and finds the obligation kept. The negative one gives the same examination a device that
//! breaks that obligation and is the model in everything else, and the examination has to refuse
//! it. An examination that cannot tell the two apart proves nothing, so its check fails.
//!
//! `profiles/netboard-lab-v0/board-gate.sexp` names each device's registry, and the `BOARD`
//! report counts its entries against the contract.
use std::collections::HashSet;
use std::fmt::Debug;
use std::hash::Hash;

/// One declared check of an obligation, with what realizes it. `W` names the wrong devices.
pub struct ContractCheck<W> {
    pub id: &'static str,
    pub obligation: &'static str,
    pub evidence: Evidence<W>,
}

/// An examination of the model, or of a wrong device: the reason it is refused, or nothing.
pub type Examination<W> = fn(Option<W>) -> Result<(), String>;

/// How a check is realized.
pub enum Evidence<W> {
    /// The model passes the examination.
    Keeps(Examination<W>),
    /// The same examination refuses this wrong device.
    Refuses(Examination<W>, W),
}

/// Refuse with the reason `why` unless `holds`.
pub fn held(holds: bool, why: impl FnOnce() -> String) -> Result<(), String> {
    if holds {
        Ok(())
    } else {
        Err(why())
    }
}

/// Run every check: the model passes each examination, and no wrong device passes its own. Each
/// wrong device serves one check.
pub fn run<W: Copy + Debug + Eq + Hash>(checks: &[ContractCheck<W>]) {
    let mut wrongs = HashSet::new();
    for check in checks {
        let id = check.id;
        let examination = match check.evidence {
            Evidence::Keeps(examination) => examination,
            Evidence::Refuses(examination, wrong) => {
                let reason = examination(Some(wrong));
                assert!(reason.is_err(), "{id}: a device with {wrong:?} passes");
                println!("{id} {wrong:?}: {}", reason.unwrap_err());
                assert!(wrongs.insert(wrong), "{id}: {wrong:?} is used twice");
                examination
            }
        };
        assert_eq!(examination(None), Ok(()), "{id}: the model fails");
    }
}

/// The checks a dossier's `contract-obligations.sexp` declares, each after its obligation, in order.
pub fn declared(contract: &str) -> Vec<(&str, &str)> {
    let mut pairs = Vec::new();
    for record in contract.split("(obligation (id \"").skip(1) {
        let obligation = record.split('"').next().unwrap();
        for check in record.split("(required_checks \"").skip(1) {
            pairs.push((obligation, check.split('"').next().unwrap()));
        }
    }
    pairs
}

/// The checks a registry realizes, in the form of [`declared`].
pub fn realized<W>(checks: &[ContractCheck<W>]) -> Vec<(&str, &str)> {
    checks.iter().map(|c| (c.obligation, c.id)).collect()
}

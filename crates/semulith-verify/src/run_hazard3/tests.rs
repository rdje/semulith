//! Every guest of the unit against its record, twice from reset, and the control that the comparison can fail.

use super::run_guest;
use crate::guests_hazard3::GUESTS;
use crate::run_e31::{run_over, tests::exchanged};
use crate::run_rv64gc::assert_observations;
use semulith_core::hart::Hart;
use semulith_core::state_hazard3::ArchitecturalState;

#[test]
fn every_guest_does_what_the_specifications_and_the_data_sheet_say() {
    assert!(GUESTS.len() >= 30, "{} guests", GUESTS.len());
    for guest in GUESTS {
        assert_observations(guest, &run_guest(guest));
    }
}

#[test]
fn every_guest_runs_the_same_again_from_reset() {
    for guest in GUESTS {
        assert_eq!(run_guest(guest), run_guest(guest), "{}", guest.name);
    }
}

/// Exchange what two instructions do, for each of these pairs: at least one guest must notice each exchange.
#[test]
fn an_instruction_that_does_what_another_one_does_is_noticed() {
    for (one, other) in [
        ("sh1add", "sh2add"),
        ("sh2add", "sh3add"),
        ("andn", "orn"),
        ("xnor", "andn"),
        ("min", "minu"),
        ("max", "maxu"),
        ("rol", "ror"),
        ("clz", "ctz"),
        ("cpop", "ctz"),
        ("sext.b", "sext.h"),
        ("orc.b", "rev8"),
        ("brev8", "rev8"),
        ("zip", "unzip"),
        ("pack", "packh"),
        ("bclr", "bset"),
        ("binv", "bset"),
        ("bext", "bclr"),
        ("bclri", "bseti"),
        ("binvi", "bseti"),
        ("bexti", "rori"),
        ("c.lh", "c.lhu"),
        ("c.zext.b", "c.sext.b"),
        ("c.zext.h", "c.sext.h"),
        ("c.not", "c.zext.b"),
        ("cm.push", "cm.pop"),
        ("cm.mvsa01", "cm.mva01s"),
        ("csrrs", "csrrc"),
        ("csrrsi", "csrrci"),
        ("fence", "ecall"),
    ] {
        let table = exchanged(ArchitecturalState::insns(), one, other);
        let noticed = GUESTS.iter().any(|guest| {
            let hart = ArchitecturalState::zeroed_at(guest.entry);
            run_over(guest, hart, &table) != run_guest(guest)
        });
        assert!(noticed, "no guest tells {one} from {other}");
    }
}

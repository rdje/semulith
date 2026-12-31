//! Every guest of the unit against its record, twice from reset, and the control that the comparison can fail.

use super::{run_guest, run_over};
use crate::guests_e31::GUESTS;
use crate::run_rv64gc::assert_observations;
use semulith_core::definition_rv64gc::InsnDef;
use semulith_core::hart::Hart;
use semulith_core::state_e31::ArchitecturalState;

#[test]
fn every_guest_does_what_the_specification_says() {
    assert!(GUESTS.len() >= 20, "{} guests", GUESTS.len());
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

/// The table in which two instructions do what the other one does.
pub(crate) fn exchanged(rows: &[InsnDef], one: &str, other: &str) -> Vec<InsnDef> {
    let of = |name: &str| rows.iter().find(|r| r.name == name).unwrap().effect;
    let given = |name| match name {
        name if name == one => other,
        name if name == other => one,
        name => name,
    };
    let change = |row: &InsnDef| InsnDef {
        effect: of(given(row.name)),
        ..*row
    };
    rows.iter().map(change).collect()
}

/// Exchange what two instructions do, for each of these pairs: at least one guest must notice each exchange.
#[test]
fn an_instruction_that_does_what_another_one_does_is_noticed() {
    let rows = ArchitecturalState::insns();
    for (one, other) in [
        ("add", "sub"),
        ("slt", "sltu"),
        ("srl", "sra"),
        ("lb", "lbu"),
        ("lh", "lhu"),
        ("blt", "bltu"),
        ("bge", "bgeu"),
        ("mulh", "mulhsu"),
        ("div", "divu"),
        ("rem", "remu"),
        ("amomin.w", "amominu.w"),
        ("amomax.w", "amomaxu.w"),
        ("csrrs", "csrrc"),
        ("csrrsi", "csrrci"),
        ("fence", "ecall"),
    ] {
        let table = exchanged(rows, one, other);
        let noticed = GUESTS.iter().any(|guest| {
            let hart = ArchitecturalState::zeroed_at(guest.entry);
            run_over(guest, hart, &table) != run_guest(guest)
        });
        assert!(noticed, "no guest tells {one} from {other}");
    }
}

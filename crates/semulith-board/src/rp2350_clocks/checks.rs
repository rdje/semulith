//! The clock generators' contract checks, realized (`MCU-RP2350.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::rp2040_bus`] has the rules that all devices of the chip
//! share, and [`wrong`] has the generators that each break one of the contract's obligations.
//!
//! Where the data sheet leaves a point open, the examination holds the model to its own choice, which is not a
//! fact about the chip: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::rp2040_bus::tests::Fault;
use semulith_core::env::AccessWidth::W;
use Clock::{Adc, Gpout0, Gpout1, Gpout2, Gpout3, Hstx, Peri, Ref, Sys, Usb};

mod wrong;
use wrong::{Port, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-CLOCKS2-MAP-POS",
        obligation: "OB-CLOCKS2-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-MAP-NEG",
        obligation: "OB-CLOCKS2-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-ALIAS-POS",
        obligation: "OB-CLOCKS2-ALIAS",
        evidence: Evidence::Keeps(alias),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-ALIAS-NEG",
        obligation: "OB-CLOCKS2-ALIAS",
        evidence: Evidence::Refuses(alias, Wrong::Bus(Fault::PlacesExchanged)),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-ALIAS-READ-POS",
        obligation: "OB-CLOCKS2-ALIAS-READ",
        evidence: Evidence::Keeps(alias_read),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-ALIAS-READ-NEG",
        obligation: "OB-CLOCKS2-ALIAS-READ",
        evidence: Evidence::Refuses(alias_read, Wrong::Bus(Fault::OtherPlacesReadZero)),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-NARROW-WRITE-POS",
        obligation: "OB-CLOCKS2-NARROW-WRITE",
        evidence: Evidence::Keeps(narrow_write),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-NARROW-WRITE-NEG",
        obligation: "OB-CLOCKS2-NARROW-WRITE",
        evidence: Evidence::Refuses(narrow_write, Wrong::Bus(Fault::NarrowWritesItsBytes)),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-NARROW-READ-POS",
        obligation: "OB-CLOCKS2-NARROW-READ",
        evidence: Evidence::Keeps(narrow_read),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-NARROW-READ-NEG",
        obligation: "OB-CLOCKS2-NARROW-READ",
        evidence: Evidence::Refuses(narrow_read, Wrong::Bus(Fault::NarrowReadsTheLowest)),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-ACCESS-OTHER-POS",
        obligation: "OB-CLOCKS2-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-ACCESS-OTHER-NEG",
        obligation: "OB-CLOCKS2-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-RESERVED-POS",
        obligation: "OB-CLOCKS2-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-RESERVED-NEG",
        obligation: "OB-CLOCKS2-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-RESERVED-BITS-POS",
        obligation: "OB-CLOCKS2-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-RESERVED-BITS-NEG",
        obligation: "OB-CLOCKS2-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-READ-ONLY-POS",
        obligation: "OB-CLOCKS2-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-READ-ONLY-NEG",
        obligation: "OB-CLOCKS2-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-AUX-POS",
        obligation: "OB-CLOCKS2-AUX",
        evidence: Evidence::Keeps(aux),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-AUX-NEG",
        obligation: "OB-CLOCKS2-AUX",
        evidence: Evidence::Refuses(aux, Wrong::PllsExchanged),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-SOURCE-UNNAMED-POS",
        obligation: "OB-CLOCKS2-SOURCE-UNNAMED",
        evidence: Evidence::Keeps(source_unnamed),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-SOURCE-UNNAMED-NEG",
        obligation: "OB-CLOCKS2-SOURCE-UNNAMED",
        evidence: Evidence::Refuses(source_unnamed, Wrong::UnnamedIsTheFirst),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-SOURCE-TEST-POS",
        obligation: "OB-CLOCKS2-SOURCE-TEST",
        evidence: Evidence::Keeps(source_test),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-SOURCE-TEST-NEG",
        obligation: "OB-CLOCKS2-SOURCE-TEST",
        evidence: Evidence::Refuses(source_test, Wrong::TestSourceIsAPll),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-TEST-CLOCKS-POS",
        obligation: "OB-CLOCKS2-TEST-CLOCKS",
        evidence: Evidence::Keeps(test_clocks),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-TEST-CLOCKS-NEG",
        obligation: "OB-CLOCKS2-TEST-CLOCKS",
        evidence: Evidence::Refuses(test_clocks, Wrong::TestClockCounts),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-SRC-POS",
        obligation: "OB-CLOCKS2-SRC",
        evidence: Evidence::Keeps(src),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-SRC-NEG",
        obligation: "OB-CLOCKS2-SRC",
        evidence: Evidence::Refuses(src, Wrong::CrystalIsOne),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-SELECTED-POS",
        obligation: "OB-CLOCKS2-SELECTED",
        evidence: Evidence::Keeps(selected),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-SELECTED-NEG",
        obligation: "OB-CLOCKS2-SELECTED",
        evidence: Evidence::Refuses(selected, Wrong::SelectedIsANumber),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-SWITCH-DELAY-POS",
        obligation: "OB-CLOCKS2-SWITCH-DELAY",
        evidence: Evidence::Keeps(switch_delay),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-SWITCH-DELAY-NEG",
        obligation: "OB-CLOCKS2-SWITCH-DELAY",
        evidence: Evidence::Refuses(switch_delay, Wrong::SwitchesAtOnce),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-SWITCH-AGAIN-POS",
        obligation: "OB-CLOCKS2-SWITCH-AGAIN",
        evidence: Evidence::Keeps(switch_again),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-SWITCH-AGAIN-NEG",
        obligation: "OB-CLOCKS2-SWITCH-AGAIN",
        evidence: Evidence::Refuses(switch_again, Wrong::SwitchGoesOn),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-SWITCH-STOPPED-POS",
        obligation: "OB-CLOCKS2-SWITCH-STOPPED",
        evidence: Evidence::Keeps(switch_stopped),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-SWITCH-STOPPED-NEG",
        obligation: "OB-CLOCKS2-SWITCH-STOPPED",
        evidence: Evidence::Refuses(switch_stopped, Wrong::WaitsForTheSource),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-GLITCH-POS",
        obligation: "OB-CLOCKS2-GLITCH",
        evidence: Evidence::Keeps(glitch),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-GLITCH-NEG",
        obligation: "OB-CLOCKS2-GLITCH",
        evidence: Evidence::Refuses(glitch, Wrong::GlitchUncounted),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-ENABLE-POS",
        obligation: "OB-CLOCKS2-ENABLE",
        evidence: Evidence::Keeps(enable),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-ENABLE-NEG",
        obligation: "OB-CLOCKS2-ENABLE",
        evidence: Evidence::Refuses(enable, Wrong::AlwaysEnabled),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-KILL-POS",
        obligation: "OB-CLOCKS2-KILL",
        evidence: Evidence::Keeps(kill),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-KILL-NEG",
        obligation: "OB-CLOCKS2-KILL",
        evidence: Evidence::Refuses(kill, Wrong::KillIgnored),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-KILL-AFTER-POS",
        obligation: "OB-CLOCKS2-KILL-AFTER",
        evidence: Evidence::Keeps(kill_after),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-KILL-AFTER-NEG",
        obligation: "OB-CLOCKS2-KILL-AFTER",
        evidence: Evidence::Refuses(kill_after, Wrong::StaysKilled),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-ENABLED-BIT-POS",
        obligation: "OB-CLOCKS2-ENABLED-BIT",
        evidence: Evidence::Keeps(enabled_bit),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-ENABLED-BIT-NEG",
        obligation: "OB-CLOCKS2-ENABLED-BIT",
        evidence: Evidence::Refuses(enabled_bit, Wrong::GeneratorNotShown),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-ENABLED-STANDS-POS",
        obligation: "OB-CLOCKS2-ENABLED-STANDS",
        evidence: Evidence::Keeps(enabled_stands),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-ENABLED-STANDS-NEG",
        obligation: "OB-CLOCKS2-ENABLED-STANDS",
        evidence: Evidence::Refuses(enabled_stands, Wrong::EnabledMeansAClock),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-DIVIDER-POS",
        obligation: "OB-CLOCKS2-DIVIDER",
        evidence: Evidence::Keeps(divider),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-DIVIDER-NEG",
        obligation: "OB-CLOCKS2-DIVIDER",
        evidence: Evidence::Refuses(divider, Wrong::FractionIgnored),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-DIV-0-POS",
        obligation: "OB-CLOCKS2-DIV-0",
        evidence: Evidence::Keeps(div_0),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-DIV-0-NEG",
        obligation: "OB-CLOCKS2-DIV-0",
        evidence: Evidence::Refuses(div_0, Wrong::ZeroIsTheSameForAll),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-DIV-LOW-POS",
        obligation: "OB-CLOCKS2-DIV-LOW",
        evidence: Evidence::Keeps(div_low),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-DIV-LOW-NEG",
        obligation: "OB-CLOCKS2-DIV-LOW",
        evidence: Evidence::Refuses(div_low, Wrong::NothingBelowTwo),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-SHAPE-POS",
        obligation: "OB-CLOCKS2-SHAPE",
        evidence: Evidence::Keeps(shape),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-SHAPE-NEG",
        obligation: "OB-CLOCKS2-SHAPE",
        evidence: Evidence::Refuses(shape, Wrong::CorrectionHalves),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-ENABLED-POS",
        obligation: "OB-CLOCKS2-ENABLED",
        evidence: Evidence::Keeps(enabled),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-ENABLED-NEG",
        obligation: "OB-CLOCKS2-ENABLED",
        evidence: Evidence::Refuses(enabled, Wrong::EnabledReadsZero),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-ALWAYS-POS",
        obligation: "OB-CLOCKS2-ALWAYS",
        evidence: Evidence::Keeps(always),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-ALWAYS-NEG",
        obligation: "OB-CLOCKS2-ALWAYS",
        evidence: Evidence::Refuses(always, Wrong::BusCanBeStopped),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-ALWAYS-READ-POS",
        obligation: "OB-CLOCKS2-ALWAYS-READ",
        evidence: Evidence::Keeps(always_read),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-ALWAYS-READ-NEG",
        obligation: "OB-CLOCKS2-ALWAYS-READ",
        evidence: Evidence::Refuses(always_read, Wrong::AlwaysReadsOne),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-SLEEP-POS",
        obligation: "OB-CLOCKS2-SLEEP",
        evidence: Evidence::Keeps(sleep),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-SLEEP-NEG",
        obligation: "OB-CLOCKS2-SLEEP",
        evidence: Evidence::Refuses(sleep, Wrong::SleepIgnored),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-RESUS-POS",
        obligation: "OB-CLOCKS2-RESUS",
        evidence: Evidence::Keeps(resus),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-RESUS-NEG",
        obligation: "OB-CLOCKS2-RESUS",
        evidence: Evidence::Refuses(resus, Wrong::NeverRevives),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-RESUS-OFF-POS",
        obligation: "OB-CLOCKS2-RESUS-OFF",
        evidence: Evidence::Keeps(resus_off),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-RESUS-OFF-NEG",
        obligation: "OB-CLOCKS2-RESUS-OFF",
        evidence: Evidence::Refuses(resus_off, Wrong::RevivesUnasked),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-RESUS-SLOW-POS",
        obligation: "OB-CLOCKS2-RESUS-SLOW",
        evidence: Evidence::Keeps(resus_slow),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-RESUS-SLOW-NEG",
        obligation: "OB-CLOCKS2-RESUS-SLOW",
        evidence: Evidence::Refuses(resus_slow, Wrong::SlowIsFine),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-RESUS-DIVIDER-POS",
        obligation: "OB-CLOCKS2-RESUS-DIVIDER",
        evidence: Evidence::Keeps(resus_divider),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-RESUS-DIVIDER-NEG",
        obligation: "OB-CLOCKS2-RESUS-DIVIDER",
        evidence: Evidence::Refuses(resus_divider, Wrong::RevivedIsDivided),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-RESUS-SELECTED-POS",
        obligation: "OB-CLOCKS2-RESUS-SELECTED",
        evidence: Evidence::Keeps(resus_selected),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-RESUS-SELECTED-NEG",
        obligation: "OB-CLOCKS2-RESUS-SELECTED",
        evidence: Evidence::Refuses(resus_selected, Wrong::SelectedShowsTheReference),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-RESUS-FORCE-POS",
        obligation: "OB-CLOCKS2-RESUS-FORCE",
        evidence: Evidence::Keeps(resus_force),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-RESUS-FORCE-NEG",
        obligation: "OB-CLOCKS2-RESUS-FORCE",
        evidence: Evidence::Refuses(resus_force, Wrong::ForceIgnored),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-RESUS-CLEAR-POS",
        obligation: "OB-CLOCKS2-RESUS-CLEAR",
        evidence: Evidence::Keeps(resus_clear),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-RESUS-CLEAR-NEG",
        obligation: "OB-CLOCKS2-RESUS-CLEAR",
        evidence: Evidence::Refuses(resus_clear, Wrong::NeverCleared),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-CLEAR-STAYS-POS",
        obligation: "OB-CLOCKS2-CLEAR-STAYS",
        evidence: Evidence::Keeps(clear_stays),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-CLEAR-STAYS-NEG",
        obligation: "OB-CLOCKS2-CLEAR-STAYS",
        evidence: Evidence::Refuses(clear_stays, Wrong::ClearWorksOnce),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-INTERRUPT-POS",
        obligation: "OB-CLOCKS2-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-INTERRUPT-NEG",
        obligation: "OB-CLOCKS2-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::ForceIsMasked),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-COUNT-POS",
        obligation: "OB-CLOCKS2-COUNT",
        evidence: Evidence::Keeps(count),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-COUNT-NEG",
        obligation: "OB-CLOCKS2-COUNT",
        evidence: Evidence::Refuses(count, Wrong::ResultInKilohertz),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-COUNT-TIME-POS",
        obligation: "OB-CLOCKS2-COUNT-TIME",
        evidence: Evidence::Keeps(count_time),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-COUNT-TIME-NEG",
        obligation: "OB-CLOCKS2-COUNT-TIME",
        evidence: Evidence::Refuses(count_time, Wrong::IntervalIsLinear),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-COUNT-REFERENCE-POS",
        obligation: "OB-CLOCKS2-COUNT-REFERENCE",
        evidence: Evidence::Keeps(count_reference),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-COUNT-REFERENCE-NEG",
        obligation: "OB-CLOCKS2-COUNT-REFERENCE",
        evidence: Evidence::Refuses(count_reference, Wrong::KnowsTheReference),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-COUNT-ROUND-POS",
        obligation: "OB-CLOCKS2-COUNT-ROUND",
        evidence: Evidence::Keeps(count_round),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-COUNT-ROUND-NEG",
        obligation: "OB-CLOCKS2-COUNT-ROUND",
        evidence: Evidence::Refuses(count_round, Wrong::ResultIsExact),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-COUNT-NO-REFERENCE-POS",
        obligation: "OB-CLOCKS2-COUNT-NO-REFERENCE",
        evidence: Evidence::Keeps(count_no_reference),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-COUNT-NO-REFERENCE-NEG",
        obligation: "OB-CLOCKS2-COUNT-NO-REFERENCE",
        evidence: Evidence::Refuses(count_no_reference, Wrong::NeverEndsWithoutReference),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-COUNT-RANGE-POS",
        obligation: "OB-CLOCKS2-COUNT-RANGE",
        evidence: Evidence::Keeps(count_range),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-COUNT-RANGE-NEG",
        obligation: "OB-CLOCKS2-COUNT-RANGE",
        evidence: Evidence::Refuses(count_range, Wrong::FastAndSlowExchanged),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-COUNT-FRACTION-POS",
        obligation: "OB-CLOCKS2-COUNT-FRACTION",
        evidence: Evidence::Keeps(count_fraction),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-COUNT-FRACTION-NEG",
        obligation: "OB-CLOCKS2-COUNT-FRACTION",
        evidence: Evidence::Refuses(count_fraction, Wrong::FractionDoesNotCount),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-COUNT-EARLY-POS",
        obligation: "OB-CLOCKS2-COUNT-EARLY",
        evidence: Evidence::Keeps(count_early),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-COUNT-EARLY-NEG",
        obligation: "OB-CLOCKS2-COUNT-EARLY",
        evidence: Evidence::Refuses(count_early, Wrong::KeepsTheLastResult),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-COUNT-STOPPED-POS",
        obligation: "OB-CLOCKS2-COUNT-STOPPED",
        evidence: Evidence::Keeps(count_stopped),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-COUNT-STOPPED-NEG",
        obligation: "OB-CLOCKS2-COUNT-STOPPED",
        evidence: Evidence::Refuses(count_stopped, Wrong::StoppedClockPasses),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-COUNT-DIED-POS",
        obligation: "OB-CLOCKS2-COUNT-DIED",
        evidence: Evidence::Keeps(count_died),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-COUNT-DIED-NEG",
        obligation: "OB-CLOCKS2-COUNT-DIED",
        evidence: Evidence::Refuses(count_died, Wrong::DiesAtOnce),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-COUNT-NULL-POS",
        obligation: "OB-CLOCKS2-COUNT-NULL",
        evidence: Evidence::Keeps(count_null),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-COUNT-NULL-NEG",
        obligation: "OB-CLOCKS2-COUNT-NULL",
        evidence: Evidence::Refuses(count_null, Wrong::NullDoesNotCount),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-COUNT-WAITING-POS",
        obligation: "OB-CLOCKS2-COUNT-WAITING",
        evidence: Evidence::Keeps(count_waiting),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-COUNT-WAITING-NEG",
        obligation: "OB-CLOCKS2-COUNT-WAITING",
        evidence: Evidence::Refuses(count_waiting, Wrong::NeverWaits),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-COUNT-AGAIN-POS",
        obligation: "OB-CLOCKS2-COUNT-AGAIN",
        evidence: Evidence::Keeps(count_again),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-COUNT-AGAIN-NEG",
        obligation: "OB-CLOCKS2-COUNT-AGAIN",
        evidence: Evidence::Refuses(count_again, Wrong::SecondStartIgnored),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-RESET-POS",
        obligation: "OB-CLOCKS2-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-RESET-NEG",
        obligation: "OB-CLOCKS2-RESET",
        evidence: Evidence::Refuses(reset, Wrong::StartsFromThePll),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-RESET-SELECTED-POS",
        obligation: "OB-CLOCKS2-RESET-SELECTED",
        evidence: Evidence::Keeps(reset_selected),
    },
    ContractCheck {
        id: "CHK-CLOCKS2-RESET-SELECTED-NEG",
        obligation: "OB-CLOCKS2-RESET-SELECTED",
        evidence: Evidence::Refuses(reset_selected, Wrong::SelectedAsTheTableSays),
    },
];

const MHZ: u64 = 1_000_000;

/// Eight sources, no two of them alike.
pub(super) const SOURCES: Sources = Sources {
    pll_sys: Some(150 * MHZ),
    pll_usb: Some(48 * MHZ),
    rosc: Some(6_500_000),
    rosc_ph: Some(6_400_000),
    xosc: Some(12 * MHZ),
    lposc: Some(32_768),
    gpin0: Some(10 * MHZ),
    gpin1: Some(20 * MHZ),
};

/// Offset of `CTRL`, `DIV` or `SELECTED` of a clock.
pub(super) const fn of(clock: Clock, register: u64) -> u64 {
    clock as u64 * CLOCK + register
}

/// The clocks that can be switched off.
const SWITCHED: [Clock; 8] = [Gpout0, Gpout1, Gpout2, Gpout3, Peri, Hstx, Usb, Adc];

impl Port {
    fn gives(&self, clock: Clock, wanted: Option<u64>, why: &str) -> Result<(), String> {
        let found = self.block.output(clock);
        held(found == wanted, || {
            format!("{why}: {clock:?} has {found:?} Hz, not {wanted:?}")
        })
    }

    /// Choose `aux` for `clock`, whatever else it needs to run from it.
    fn runs_from(&mut self, clock: Clock, aux: u32) -> Result<(), String> {
        match clock {
            Ref | Sys => {
                // First away from the auxiliary source, as the data sheet asks for.
                self.writes(of(clock, CTRL) + 0x3000, 3)?;
                self.block.advance(2);
                self.writes(of(clock, CTRL), aux << 5)?;
                self.writes(of(clock, CTRL), aux << 5 | 1)?;
                self.block.advance(2);
                Ok(())
            }
            _ => self.writes(of(clock, CTRL), aux << 5 | ENABLE),
        }
    }

    /// The reference clock runs from the crystal, with 12 MHz.
    fn with_crystal(wrong: Option<Wrong>) -> Result<Self, String> {
        let mut port = Self::started(wrong);
        port.writes(of(Ref, CTRL), 2)?;
        port.block.advance(2);
        Ok(port)
    }

    /// The same, and the system clock runs from its PLL, with 150 MHz.
    fn at_full_speed(wrong: Option<Wrong>) -> Result<Self, String> {
        let mut port = Self::with_crystal(wrong)?;
        port.runs_from(Sys, 0)?;
        Ok(port)
    }

    fn sources(&mut self, sources: Sources) {
        self.block.set_sources(sources);
    }

    /// The PLL of the system stands.
    fn loses_its_pll(&mut self) {
        self.sources(Sources {
            pll_sys: None,
            ..SOURCES
        });
    }

    /// A count of the clock `src` in 2^`interval` / 1024 ms without a delay, to its end.
    fn measures(&mut self, src: u32, interval: u32) -> Result<(), String> {
        for (offset, value) in [
            (FC0_REF_KHZ, 12_000),
            (FC0_DELAY, 0),
            (FC0_INTERVAL, interval),
            (FC0_SRC, src),
        ] {
            self.writes(offset, value)?;
        }
        self.block.advance((12_000 << interval) / 1024 + 1);
        Ok(())
    }
}

fn alias(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).changes_single_bits()
}

/// The choice: an ordinary load.
fn alias_read(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).reads_at_every_place()
}

fn narrow_write(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).takes_a_narrow_store_whole()
}

fn narrow_read(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).gives_a_narrow_load_its_part()
}

/// The choice: refused, by the reason.
fn access_other(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).refuses_the_rest()
}

/// The choice: 0, nothing kept, and counted.
fn reserved(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).has_nothing_in_the_gaps()
}

/// The choice: they read 0 and keep nothing.
fn reserved_bits(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).has_no_reserved_bits()
}

fn read_only(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).ignores_a_store_to_what_is_read_only()
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (at, value) in [
        (0x00, 0x0010_0000),
        (0x04, 0x0002_0001),
        (0x0C, 0x0002_0000),
        (0x10, 0x0003_0002),
        (0x18, 0x0001_1000),
        (0x1C, 0x0004_0003),
        (0x24, 0x0000_01A0),
        (0x28, 0x0005_0004),
        (0x30, 0x0000_0040),
        (0x34, 0x0042_0000),
        (0x3C, 0x0000_0080),
        (0x40, 0x0007_0005),
        (0x48, 0x0000_00C0),
        (0x4C, 0x0002_0000),
        (0x54, 0x0001_0080),
        (0x58, 0x0003_0000),
        (0x60, 0x0003_0000),
        (0x64, 0x000E_0000),
        (0x6C, 0x0000_0020),
        (0x70, 0x0009_0000),
        (0x78, 0x0000_0001),
        (0x7C, 0x0000_0002),
        (0x80, 0x0000_0003),
        (0x84, 0x0000_0042),
        (0x8C, 0x0000_2EE0),
        (0x90, 0x0000_0064),
        (0x94, 0x0000_00C8),
        (0x98, 0x0000_0005),
        (0x9C, 0x0000_000A),
        (0xAC, 0x7FFF_FFFF),
        (0xB0, 0x0000_3FFF),
        (0xB4, 0x0020_0000),
        (0xB8, 0x0000_0001),
        (0xC8, 0x0000_0001),
    ] {
        port.writes(at, value)?;
        port.reads(at, value, &format!("the register at {at:#x}"))?;
    }
    port.block.advance(2);
    for at in [0x08, 0x14, 0x20, 0x2C, 0x38, 0x44, 0x50, 0x5C, 0x68, 0x74] {
        port.reads(at, 1, &format!("SELECTED at {at:#x}"))?;
    }
    port.reads(0xBC, 0x7FFF_FFFF, "ENABLED0")?;
    port.reads(0xC0, 0x3FFF, "ENABLED1")?;
    for at in [0x88, 0xA0, 0xA4, 0xA8, 0xC4, 0xCC, 0xD0] {
        port.reads(at, 0, &format!("nothing has happened at {at:#x}"))?;
    }
    port.writes(0xCC, 1)?;
    port.reads(0xCC, 1, "INTF")?;
    port.reads(0xD0, 1, "INTS")?;
    port.writes(0xA0, 0x5A)?;
    port.reads(0xA0, 0x5A, "FC0_SRC")?;
    port.reads(0xA4, 0x1100, "FC0_STATUS")?;
    // Registers that are alike to a reader: each switches its own clock on, and no other.
    for (clock, at) in SWITCHED
        .into_iter()
        .zip([0x00, 0x0C, 0x18, 0x24, 0x48, 0x54, 0x60, 0x6C])
    {
        let mut port = Port::started(wrong);
        port.writes(at, 0x800)?;
        for other in SWITCHED {
            let is_on = port.block.output(other).is_some();
            held(is_on == (other == clock), || {
                format!("CTRL at {at:#x}: {other:?} is {is_on}")
            })?;
        }
    }
    Ok(())
}

fn aux(wrong: Option<Wrong>) -> Result<(), String> {
    let from = &SOURCES;
    let mut port = Port::started(wrong);
    let shared = [
        from.pll_usb,
        from.pll_sys,
        from.rosc_ph,
        from.xosc,
        from.gpin0,
        from.gpin1,
    ];
    for (clock, sources) in [
        (Usb, &shared[..]),
        (Adc, &shared),
        (Ref, &[from.pll_usb, from.gpin0, from.gpin1]),
        (
            Sys,
            &[
                from.pll_sys,
                from.pll_usb,
                from.rosc,
                from.xosc,
                from.gpin0,
                from.gpin1,
            ],
        ),
    ] {
        for (aux, wanted) in (0..).zip(sources) {
            port.runs_from(clock, aux)?;
            port.gives(clock, *wanted, &format!("AUXSRC is {aux}"))?;
        }
    }
    // Clocks that are made from other clocks of this block, which run from sources that differ.
    port.runs_from(Sys, 5)?;
    port.runs_from(Usb, 0)?;
    port.runs_from(Adc, 3)?;
    port.runs_from(Ref, 0)?;
    port.writes(of(Ref, DIV), 0x3_0000)?;
    port.runs_from(Peri, 5)?;
    port.runs_from(Hstx, 1)?;
    for clock in [Gpout0, Gpout1, Gpout2, Gpout3] {
        let sources = [from.pll_sys, from.gpin0, from.gpin1, from.pll_usb];
        let ring = [from.rosc, from.xosc, from.lposc];
        let clocks = [20, 48, 12, 16, 10, 150].map(|mhz| Some(mhz * MHZ));
        for (aux, wanted) in (0..)
            .zip(sources)
            .chain((5..).zip(ring))
            .chain((8..).zip(clocks))
        {
            port.runs_from(clock, aux)?;
            port.gives(clock, wanted, &format!("AUXSRC is {aux}"))?;
        }
    }
    let others = [
        from.pll_sys,
        from.pll_usb,
        from.rosc_ph,
        from.xosc,
        from.gpin0,
        from.gpin1,
    ];
    for (aux, wanted) in (0..).zip([Some(20 * MHZ)].into_iter().chain(others)) {
        port.runs_from(Peri, aux)?;
        port.gives(Peri, wanted, &format!("AUXSRC is {aux}"))?;
    }
    let others = [from.pll_sys, from.pll_usb, from.gpin0, from.gpin1];
    for (aux, wanted) in (0..).zip([Some(20 * MHZ)].into_iter().chain(others)) {
        port.runs_from(Hstx, aux)?;
        port.gives(Hstx, wanted, &format!("AUXSRC is {aux}"))?;
    }
    Ok(())
}

/// The choice: no clock.
fn source_unnamed(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (clock, aux) in [
        (Gpout0, 15),
        (Gpout3, 15),
        (Peri, 7),
        (Hstx, 5),
        (Hstx, 7),
        (Usb, 6),
        (Adc, 7),
        (Sys, 6),
        (Sys, 7),
    ] {
        port.runs_from(clock, aux)?;
        port.gives(clock, None, &format!("AUXSRC is {aux}"))?;
    }
    port.measures(0x11, 8)?;
    port.reads(FC0_STATUS, DONE | DIED | FAIL, "FC0_SRC is 0x11")
}

/// The choice: no clock.
fn source_test(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    // The names beside these two in the list are clocks that run.
    port.runs_from(Hstx, 0)?;
    for clock in [Gpout0, Gpout1, Gpout2, Gpout3] {
        for aux in [4, 14] {
            port.runs_from(clock, aux)?;
            port.gives(clock, None, &format!("AUXSRC is {aux}"))?;
        }
    }
    for src in [0xF, 0x10] {
        port.measures(src, 8)?;
        port.reads(
            FC0_STATUS,
            DONE | DIED | FAIL,
            &format!("FC0_SRC is {src:#x}"),
        )?;
    }
    port.runs_from(Ref, 3)?;
    port.gives(Ref, None, "AUXSRC is 3")
}

/// The choice: they hold what was written, and no clock changes.
fn test_clocks(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with_crystal(wrong)?;
    let before = ALL.map(|clock| port.block.output(clock));
    for at in [0x78, 0x7C, 0x80] {
        for source in [1, 2] {
            port.writes(at, source)?;
            port.reads(at, source, "what was written")?;
            let now = ALL.map(|clock| port.block.output(clock));
            held(now == before, || {
                format!("{at:#x} is {source}: {now:?}, not {before:?}")
            })?;
        }
    }
    Ok(())
}

fn src(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let from = &SOURCES;
    port.writes(of(Sys, CTRL), 0)?;
    port.block.advance(2);
    port.gives(Sys, from.rosc_ph, "SRC is 0")?;
    for (src, wanted) in [
        (2, from.xosc),
        (3, from.lposc),
        (1, from.pll_usb),
        (0, from.rosc_ph),
    ] {
        port.writes(of(Ref, CTRL), src)?;
        port.block.advance(2);
        port.gives(Ref, wanted, &format!("SRC is {src}"))?;
        port.gives(Sys, wanted, "it runs from the reference clock")?;
    }
    port.writes(of(Sys, CTRL), 1)?;
    port.block.advance(2);
    port.gives(Sys, from.pll_sys, "SRC is 1")?;
    port.writes(of(Sys, CTRL), 0)?;
    port.block.advance(2);
    port.gives(Sys, from.rosc_ph, "SRC is 0")
}

fn selected(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (clock, src) in [(Ref, 2), (Ref, 1), (Ref, 3), (Ref, 0), (Sys, 0), (Sys, 1)] {
        port.writes(of(clock, CTRL), src)?;
        port.block.advance(2);
        port.reads(
            of(clock, SELECTED),
            1 << src,
            &format!("{clock:?} from {src}"),
        )?;
    }
    for clock in SWITCHED {
        port.runs_from(clock, 2)?;
        port.reads(of(clock, SELECTED), 1, "it has no such switch")?;
    }
    Ok(())
}

/// The choice: two cycles of the reference clock, with the old source and without a bit in `SELECTED`.
fn switch_delay(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs_from(Sys, 0)?;
    for (clock, src, old, new) in [
        (Ref, 2, 6_400_000, 12 * MHZ),
        (Sys, 0, 150 * MHZ, 12 * MHZ),
        (Sys, 1, 12 * MHZ, 150 * MHZ),
    ] {
        port.writes(of(clock, CTRL), src)?;
        for _ in 0..2 {
            port.reads(of(clock, SELECTED), 0, "it is switching")?;
            port.gives(clock, Some(old), "the old source")?;
            port.block.advance(1);
        }
        port.reads(of(clock, SELECTED), 1 << src, "two cycles later")?;
        port.gives(clock, Some(new), "the new source")?;
    }
    port.writes(of(Ref, CTRL), 1 << 5 | 2)?;
    port.reads(
        of(Ref, SELECTED),
        1 << 2,
        "SRC is the same, so nothing switches",
    )
}

/// The choice: the two cycles begin anew.
fn switch_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(of(Ref, CTRL), 1)?;
    port.block.advance(1);
    port.writes(of(Ref, CTRL), 2)?;
    port.block.advance(1);
    port.reads(of(Ref, SELECTED), 0, "one cycle after the second choice")?;
    port.block.advance(1);
    port.reads(of(Ref, SELECTED), 4, "two cycles after it")
}

/// The choice: it is done like any other, and no switch ends while the reference clock stands.
fn switch_stopped(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.loses_its_pll();
    port.runs_from(Sys, 0)?;
    port.gives(Sys, None, "the PLL stands")?;
    port.reads(of(Sys, SELECTED), 2, "it is chosen")?;
    port.sources(Sources::default());
    port.writes(of(Ref, CTRL), 2)?;
    port.block.advance(100);
    port.reads(of(Ref, SELECTED), 0, "without a reference clock")
}

/// The choice: it works at once, and is counted.
fn glitch(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::at_full_speed(wrong)?;
    port.runs_from(Usb, 0)?;
    port.runs_from(Adc, 3)?;
    let counted = |port: &Port, wanted, why| {
        let found = port.block.glitches();
        held(found == wanted, || format!("{why}: {found}, not {wanted}"))
    };
    counted(&port, 0, "each clock was started as the data sheet says")?;
    port.writes(of(Usb, CTRL), 3 << 5 | ENABLE)?;
    port.gives(Usb, Some(12 * MHZ), "another source")?;
    counted(&port, 1, "a clock that runs")?;
    port.writes(of(Sys, CTRL), 1 << 5 | 1)?;
    port.gives(Sys, Some(48 * MHZ), "another source")?;
    counted(&port, 2, "the system clock")?;
    port.writes(of(Sys, CTRL), 1 << 5)?;
    port.writes(of(Sys, CTRL), 0)?;
    counted(&port, 3, "without waiting for the switch away")?;
    port.block.advance(2);
    port.writes(of(Sys, CTRL), 1)?;
    port.writes(of(Sys, CTRL), 1 << 5 | 1)?;
    counted(&port, 4, "without waiting for the switch back")?;
    port.runs_from(Ref, 0)?;
    port.writes(of(Ref, CTRL), 1 << 5 | 1)?;
    counted(&port, 5, "the reference clock")
}

fn enable(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::at_full_speed(wrong)?;
    for clock in SWITCHED {
        port.gives(clock, None, "after a power-up")?;
        port.writes(of(clock, CTRL), 0x800)?;
        let hz = port.block.output(clock);
        held(hz.is_some(), || format!("{clock:?} is switched on"))?;
        port.writes(of(clock, CTRL), 0)?;
        port.gives(clock, None, "switched off")?;
    }
    Ok(())
}

fn kill(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::at_full_speed(wrong)?;
    for clock in SWITCHED {
        port.writes(of(clock, CTRL), 0xC00)?;
        port.gives(clock, None, "killed")?;
    }
    Ok(())
}

/// The choice: the clock is back.
fn kill_after(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(of(Usb, CTRL), 0xC00)?;
    port.writes(of(Usb, CTRL), 0x800)?;
    port.gives(Usb, Some(48 * MHZ), "KILL is cleared")
}

fn divider(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::at_full_speed(wrong)?;
    for (clock, aux, div, hz) in [
        (Gpout0, 3, 0x0400_0000, 46_875),
        (Gpout1, 3, 0x0002_0000, 24_000_000),
        (Gpout2, 3, 0x0002_6666, 20_000_050),
        (Gpout3, 3, 0x0002_8000, 19_200_000),
        (Gpout0, 3, 0xFFFF_FFFF, 732),
        (Gpout3, 0, 0x01E0_0000, 312_500),
        (Usb, 0, 0x0002_0000, 24_000_000),
        (Usb, 0, 0x000F_0000, 3_200_000),
        (Adc, 0, 0x0003_0000, 16_000_000),
        (Peri, 2, 0x0003_0000, 16_000_000),
        (Hstx, 2, 0x0002_0000, 24_000_000),
    ] {
        port.runs_from(clock, aux)?;
        port.writes(of(clock, DIV), div)?;
        port.gives(clock, Some(hz), &format!("DIV is {div:#x}"))?;
    }
    port.writes(of(Sys, DIV), 0x2_8000)?;
    port.gives(Sys, Some(60 * MHZ), "by 2.5")?;
    port.writes(of(Ref, DIV), 0x80_0000)?;
    port.gives(Ref, Some(93_750), "by 128")
}

fn div_0(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.sources(Sources {
        pll_usb: Some(65_536_000),
        ..SOURCES
    });
    for (clock, aux, div, hz) in [
        (Gpout0, 3, 0, 1_000),
        (Gpout0, 3, 0xFFFF, 999),
        (Sys, 1, 0, 1_000),
        (Usb, 0, 0, 4_096_000),
        (Adc, 0, 0, 4_096_000),
        (Peri, 2, 0, 16_384_000),
        (Hstx, 2, 0, 16_384_000),
        (Ref, 0, 0, 256_000),
    ] {
        port.runs_from(clock, aux)?;
        port.writes(of(clock, DIV), div)?;
        port.gives(clock, Some(hz), &format!("65.536 MHz, DIV is {div:#x}"))?;
    }
    Ok(())
}

fn div_low(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs_from(Gpout0, 3)?;
    for (div, hz) in [
        (0x1_8000, 32 * MHZ),
        (0x1_4000, 38_400_000),
        (0x1_0001, 47_999_267),
    ] {
        port.writes(of(Gpout0, DIV), div)?;
        port.gives(Gpout0, Some(hz), &format!("DIV is {div:#x}"))?;
    }
    Ok(())
}

fn enabled_bit(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::at_full_speed(wrong)?;
    for clock in SWITCHED {
        for (ctrl, shown) in [(0, 0), (0x800, 0x1000_0800), (0, 0)] {
            port.writes(of(clock, CTRL), ctrl)?;
            port.reads(of(clock, CTRL), shown, &format!("{clock:?}"))?;
        }
    }
    port.reads(of(Sys, CTRL), 1, "it has no such bit")
}

/// The choice: it shows `ENABLE` alone.
fn enabled_stands(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(of(Usb, CTRL), 0xC00)?;
    port.reads(of(Usb, CTRL), 0x1000_0C00, "a killed clock")?;
    port.sources(Sources::default());
    port.writes(of(Usb, CTRL), 0x800)?;
    port.reads(of(Usb, CTRL), 0x1000_0800, "a source that stands")
}

fn shape(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(of(Gpout1, DIV), 0x3_0000)?;
    for bits in [0, 0x1000, 0x1_0000, 0x3_0000, 0x10_0000, 0x13_1000] {
        port.writes(of(Gpout1, CTRL), bits | ENABLE | 3 << 5)?;
        port.gives(Gpout1, Some(16 * MHZ), &format!("with {bits:#x}"))?;
    }
    Ok(())
}

fn enabled(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads(ENABLED0, u32::MAX, "every part has its clock")?;
    port.reads(ENABLED1, 0x7FFF_FFFF, "every part has its clock")?;
    port.writes(WAKE_EN0, 0x1234_5641)?;
    port.writes(WAKE_EN1, 0x7654_4321)?;
    port.writes(SLEEP_EN0, 0)?;
    port.writes(SLEEP_EN1, 0)?;
    port.reads(ENABLED0, 0x1234_5641, "awake")?;
    port.reads(ENABLED1, 0x7654_4321, "awake")?;
    let found = port.block.enabled();
    held(found == [0x1234_5641, 0x7654_4321], || {
        format!("{found:x?}")
    })
}

fn always(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(WAKE_EN0, 0)?;
    port.reads(ENABLED0, 0x41, "the bus, and this block")
}

/// The choice: what was written.
fn always_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(WAKE_EN0, 0x100)?;
    port.reads(WAKE_EN0, 0x100, "bits 0 and 6 were written with 0")
}

fn sleep(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(SLEEP_EN0, 0x0020_0000)?;
    port.writes(SLEEP_EN1, 0x0002)?;
    port.block.set_asleep(true);
    let found = port.block.enabled();
    held(found == [0x0020_0000, 2], || format!("asleep: {found:x?}"))?;
    port.block.set_asleep(false);
    let found = port.block.enabled();
    held(found == [u32::MAX, 0x7FFF_FFFF], || {
        format!("awake: {found:x?}")
    })
}

fn resus(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::at_full_speed(wrong)?;
    port.writes(RESUS_CTRL, 0x106)?;
    port.block.advance(1_000);
    port.reads(RESUS_STATUS, 0, "the system clock runs")?;
    port.loses_its_pll();
    port.gives(Sys, None, "its PLL stands")?;
    port.block.advance(5);
    port.reads(RESUS_STATUS, 0, "one cycle before the time is over")?;
    port.block.advance(1);
    port.reads(RESUS_STATUS, 1, "revived")?;
    port.gives(Sys, Some(12 * MHZ), "it runs from the reference clock")
}

fn resus_off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::at_full_speed(wrong)?;
    port.loses_its_pll();
    port.block.advance(10_000);
    port.reads(RESUS_STATUS, 0, "it is switched off")?;
    port.gives(Sys, None, "the PLL stands")
}

/// The choice: less than one cycle in the time.
fn resus_slow(wrong: Option<Wrong>) -> Result<(), String> {
    for (div, is_revived) in [(0x3E8_0000, false), (0x3E9_0000, true)] {
        let mut port = Port::at_full_speed(wrong)?;
        // The time is 80 cycles of 12 MHz. 150 MHz by 1,000 is 150 kHz, one cycle in 80.
        port.writes(RESUS_CTRL, 0x150)?;
        port.writes(of(Sys, DIV), div)?;
        port.block.advance(200);
        port.reads(
            RESUS_STATUS,
            u32::from(is_revived),
            &format!("DIV is {div:#x}"),
        )?;
    }
    Ok(())
}

/// The choice: the reference clock undivided.
fn resus_divider(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::at_full_speed(wrong)?;
    port.writes(of(Sys, DIV), 0x4_0000)?;
    port.writes(RESUS_CTRL, 0x1000)?;
    port.gives(Sys, Some(12 * MHZ), "revived")
}

/// The choice: the one that `SRC` chose.
fn resus_selected(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::at_full_speed(wrong)?;
    port.writes(RESUS_CTRL, 0x1000)?;
    port.reads(of(Sys, SELECTED), 2, "SRC is 1")
}

fn resus_force(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::at_full_speed(wrong)?;
    port.writes(RESUS_CTRL, 0x1000)?;
    port.reads(RESUS_STATUS, 1, "forced")?;
    port.writes(RESUS_CTRL, 0)?;
    port.reads(RESUS_STATUS, 1, "until it is cleared")
}

fn resus_clear(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::at_full_speed(wrong)?;
    port.writes(RESUS_CTRL, 0x1000)?;
    port.writes(RESUS_CTRL, 0x1_0000)?;
    port.reads(RESUS_STATUS, 0, "cleared")?;
    port.gives(Sys, Some(150 * MHZ), "it runs from its own source again")
}

/// The choice: nothing is revived while it is set.
fn clear_stays(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::at_full_speed(wrong)?;
    port.writes(RESUS_CTRL, 0x1_0106)?;
    port.loses_its_pll();
    port.block.advance(100);
    port.reads(RESUS_STATUS, 0, "CLEAR is set")?;
    port.writes(RESUS_CTRL, 0x1_1000)?;
    port.reads(RESUS_STATUS, 0, "with FRCE too")
}

fn interrupt(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::at_full_speed(wrong)?;
    for (resus, enable, force, wanted) in [
        (0x1_0000, 0, 0, 0),
        (0x1_0000, 1, 0, 0),
        (0x0_1000, 0, 0, 0),
        (0x0_1000, 1, 0, 1),
        (0x1_0000, 0, 1, 1),
        (0x1_0000, 1, 1, 1),
    ] {
        port.writes(RESUS_CTRL, resus)?;
        port.writes(INTE, enable)?;
        port.writes(INTF, force)?;
        let why = format!("CTRL {resus:#x}, INTE {enable}, INTF {force}");
        port.reads(INTR, u32::from(resus == 0x1000), &why)?;
        port.reads(INTS, wanted, &why)?;
        let line = port.block.interrupt();
        held(line == (wanted == 1), || {
            format!("{why}: the line is {line}")
        })?;
    }
    Ok(())
}

fn count(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::at_full_speed(wrong)?;
    for (clock, aux) in [(Peri, 3), (Usb, 5), (Adc, 4), (Hstx, 2)] {
        port.runs_from(clock, aux)?;
    }
    for (src, khz) in [
        (1, 150_000),
        (2, 48_000),
        (3, 6_500),
        (4, 6_400),
        (5, 12_000),
        (6, 10_000),
        (7, 20_000),
        (8, 12_000),
        (9, 150_000),
        (10, 6_400),
        (11, 20_000),
        (12, 10_000),
        (13, 48_000),
    ] {
        port.measures(src, 10)?;
        port.reads(FC0_STATUS, DONE | PASS, &format!("the clock {src}"))?;
        port.reads(FC0_RESULT, khz << 5, &format!("the clock {src}"))?;
    }
    // 1,048 of its cycles in 32 ms, which is 32.75 kHz.
    port.measures(14, 15)?;
    port.reads(FC0_RESULT, 32 << 5 | 24, "the low-power oscillator")
}

fn count_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with_crystal(wrong)?;
    port.writes(FC0_REF_KHZ, 12_000)?;
    for (interval, delay, cycles) in [(0, 0, 12), (1, 0, 24), (8, 7, 3_007), (10, 3, 12_003)] {
        port.writes(FC0_INTERVAL, interval)?;
        port.writes(FC0_DELAY, delay)?;
        port.writes(FC0_SRC, 5)?;
        port.block.advance(cycles - 1);
        port.finished(false, "one cycle before the end")?;
        port.block.advance(1);
        port.finished(true, "at the end")?;
    }
    Ok(())
}

fn count_reference(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with_crystal(wrong)?;
    port.writes(FC0_REF_KHZ, 6_000)?;
    port.writes(FC0_INTERVAL, 10)?;
    port.writes(FC0_SRC, 2)?;
    port.block.advance(6_001);
    port.reads(
        FC0_RESULT,
        24_000 << 5,
        "48 MHz, with a reference stated half as fast",
    )
}

/// The choice: the whole cycles in the time.
fn count_round(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with_crystal(wrong)?;
    // 46,875 Hz: 0.73 cycles in 1/64 ms, 11.7 in a quarter of a millisecond, and 1,500 in 32 ms.
    port.writes(of(Sys, DIV), 0x400_0000)?;
    port.runs_from(Sys, 1)?;
    for (interval, result) in [(4, 0), (8, 11 << 7), (15, 1_500)] {
        port.measures(9, interval)?;
        port.reads(FC0_RESULT, result, &format!("FC0_INTERVAL is {interval}"))?;
    }
    Ok(())
}

/// The choice: over at once, and nothing counted.
fn count_no_reference(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with_crystal(wrong)?;
    port.writes(FC0_SRC, 5)?;
    port.block.advance(1);
    port.reads(FC0_STATUS, DONE | PASS, "after the delay of one cycle")?;
    port.reads(FC0_RESULT, 0, "0 kHz")
}

fn count_range(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with_crystal(wrong)?;
    for (min, max, status) in [
        (0, 0x1FF_FFFF, DONE | PASS),
        (12_000, 12_000, DONE | PASS),
        (12_001, 0x1FF_FFFF, DONE | SLOW | FAIL),
        (0, 11_999, DONE | FAST | FAIL),
    ] {
        port.writes(FC0_MIN_KHZ, min)?;
        port.writes(FC0_MAX_KHZ, max)?;
        port.measures(5, 10)?;
        port.reads(FC0_STATUS, status, &format!("12,000 kHz in {min} to {max}"))?;
    }
    Ok(())
}

/// The choice: 46.875 is more than 46.
fn count_fraction(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with_crystal(wrong)?;
    port.writes(of(Sys, DIV), 0x400_0000)?;
    port.runs_from(Sys, 1)?;
    port.writes(FC0_MAX_KHZ, 46)?;
    port.measures(9, 15)?;
    port.reads(FC0_STATUS, DONE | FAST | FAIL, "46.875 kHz, and at most 46")
}

/// The choice: 0.
fn count_early(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with_crystal(wrong)?;
    port.measures(5, 10)?;
    port.reads(FC0_RESULT, 12_000 << 5, "at the end")?;
    port.writes(FC0_SRC, 5)?;
    port.block.advance(5_000);
    port.reads(FC0_RESULT, 0, "during the next one")
}

fn count_stopped(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with_crystal(wrong)?;
    for is_late in [false, true] {
        port.sources(SOURCES);
        port.writes(FC0_REF_KHZ, 12_000)?;
        port.writes(FC0_SRC, 1)?;
        if is_late {
            port.block.advance(100);
        }
        port.loses_its_pll();
        port.block.advance(5_000);
        let status = port.load(FC0_STATUS, W).unwrap_or(0) as u32;
        held(status & (DIED | FAIL | PASS) == DIED | FAIL, || {
            format!("a clock that stands: {status:#x}")
        })?;
    }
    Ok(())
}

/// The choice: at the end of its time.
fn count_died(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with_crystal(wrong)?;
    port.loses_its_pll();
    port.writes(FC0_REF_KHZ, 12_000)?;
    port.writes(FC0_DELAY, 0)?;
    port.writes(FC0_SRC, 1)?;
    port.block.advance(2_999);
    port.reads(FC0_STATUS, RUNNING | DIED, "one cycle before the end")?;
    port.block.advance(1);
    port.reads(FC0_STATUS, DONE | DIED | FAIL, "at the end")
}

fn count_null(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with_crystal(wrong)?;
    port.writes(FC0_REF_KHZ, 12_000)?;
    port.writes(FC0_SRC, 0)?;
    port.finished(false, "it runs")?;
    let status = port.load(FC0_STATUS, W).unwrap_or(0) as u32;
    held(status & RUNNING != 0, || format!("STATUS is {status:#x}"))
}

/// The choice: during the delay, and `RUNNING` from the start.
fn count_waiting(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with_crystal(wrong)?;
    port.writes(FC0_REF_KHZ, 12_000)?;
    port.writes(FC0_DELAY, 2)?;
    port.writes(FC0_SRC, 5)?;
    for status in [RUNNING | WAITING, RUNNING | WAITING, RUNNING] {
        port.reads(FC0_STATUS, status, "after 0, 1 and 2 cycles")?;
        port.block.advance(1);
    }
    Ok(())
}

/// The choice: a new count, with the new time, and the limits as they stand at the end.
fn count_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with_crystal(wrong)?;
    for (offset, value) in [(FC0_REF_KHZ, 12_000), (FC0_DELAY, 0), (FC0_SRC, 5)] {
        port.writes(offset, value)?;
    }
    port.block.advance(2_000);
    port.writes(FC0_INTERVAL, 0)?;
    port.writes(FC0_SRC, 2)?;
    port.block.advance(11);
    port.finished(false, "the new count")?;
    port.writes(FC0_MIN_KHZ, 50_000)?;
    port.writes(FC0_INTERVAL, 15)?;
    port.block.advance(1);
    port.reads(FC0_STATUS, DONE | SLOW | FAIL, "after its 12 cycles")
}

/// The choice: the auxiliary source, as `SRC` says.
fn reset_selected(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads(of(Sys, SELECTED), 2, "after a power-up")?;
    port.block.reset();
    port.reads(of(Sys, SELECTED), 2, "after a reset")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for why in ["after a power-up", "after a reset"] {
        port.gives(Ref, Some(6_400_000), why)?;
        port.gives(Sys, Some(6_500_000), why)?;
        for clock in ALL {
            let ctrl = if clock == Sys { 2 << 5 | 1 } else { 0 };
            port.reads(of(clock, CTRL), ctrl, why)?;
            if clock != Sys {
                port.reads(of(clock, SELECTED), 1, why)?;
            }
            port.reads(of(clock, DIV), 0x1_0000, why)?;
        }
        for at in [0x78, 0x7C, 0x80] {
            port.reads(at, 0, why)?;
        }
        for (offset, value) in [
            (RESUS_CTRL, 0xFF),
            (RESUS_STATUS, 0),
            (FC0_REF_KHZ, 0),
            (FC0_MIN_KHZ, 0),
            (FC0_MAX_KHZ, 0x1FF_FFFF),
            (FC0_DELAY, 1),
            (FC0_INTERVAL, 8),
            (FC0_SRC, 0),
            (FC0_STATUS, 0),
            (FC0_RESULT, 0),
            (WAKE_EN0, u32::MAX),
            (WAKE_EN1, 0x7FFF_FFFF),
            (SLEEP_EN0, u32::MAX),
            (SLEEP_EN1, 0x7FFF_FFFF),
            (INTR, 0),
            (INTE, 0),
            (INTF, 0),
            (INTS, 0),
        ] {
            port.reads(offset, value, why)?;
        }
        for clock in ALL {
            port.writes(of(clock, CTRL), 0x801)?;
            port.writes(of(clock, DIV), 0x2_0000)?;
        }
        for at in [0x78, 0x7C, 0x80] {
            port.writes(at, 1)?;
        }
        port.block.advance(2);
        port.measures(5, 0)?;
        for (offset, value) in [
            (RESUS_CTRL, 0x1101),
            (FC0_MIN_KHZ, 1),
            (FC0_MAX_KHZ, 1),
            (WAKE_EN0, 0),
            (WAKE_EN1, 0),
            (SLEEP_EN0, 0),
            (SLEEP_EN1, 0),
            (INTE, 1),
            (INTF, 1),
        ] {
            port.writes(offset, value)?;
        }
        port.block.reset();
    }
    Ok(())
}

impl Port {
    fn finished(&mut self, wanted: bool, why: &str) -> Result<(), String> {
        let status = self.load(FC0_STATUS, W).unwrap_or(0) as u32;
        held((status & DONE != 0) == wanted, || {
            format!("{why}: STATUS is {status:#x}")
        })
    }
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/rp2350-clocks-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}

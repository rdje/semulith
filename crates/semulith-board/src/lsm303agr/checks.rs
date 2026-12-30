//! The contract checks of the motion sensor, realized (`MCU-NRF52833.4`).
//!
//! [`crate::contract`] says what a check is, and [`wrong`] has the sensors that each break one of the contract's obligations. Every
//! examination talks to the sensor as a program does: over the two wires, bit by bit.
//!
//! Where the data sheet leaves a point open, the examination holds the model to its own choice, which is not a fact about the sensor: the
//! first line of each says so.
use super::accelerometer::*;
use super::magnetometer as field;
use super::tests::{read, write, LIES};
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::two_wire::tests::{receive, send, start, stop};

mod wrong;
use wrong::{Odd, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-LSM-ADDRESS-POS",
        obligation: "OB-LSM-ADDRESS",
        evidence: Evidence::Keeps(address),
    },
    ContractCheck {
        id: "CHK-LSM-ADDRESS-NEG",
        obligation: "OB-LSM-ADDRESS",
        evidence: Evidence::Refuses(address, Wrong::HalvesExchanged),
    },
    ContractCheck {
        id: "CHK-LSM-ADDRESS-OTHER-POS",
        obligation: "OB-LSM-ADDRESS-OTHER",
        evidence: Evidence::Keeps(address_other),
    },
    ContractCheck {
        id: "CHK-LSM-ADDRESS-OTHER-NEG",
        obligation: "OB-LSM-ADDRESS-OTHER",
        evidence: Evidence::Refuses(address_other, Wrong::AnswersEverybody),
    },
    ContractCheck {
        id: "CHK-LSM-ANSWER-POS",
        obligation: "OB-LSM-ANSWER",
        evidence: Evidence::Keeps(answer),
    },
    ContractCheck {
        id: "CHK-LSM-ANSWER-NEG",
        obligation: "OB-LSM-ANSWER",
        evidence: Evidence::Refuses(answer, Wrong::AnswersTheFirstByteOnly),
    },
    ContractCheck {
        id: "CHK-LSM-PLACE-POS",
        obligation: "OB-LSM-PLACE",
        evidence: Evidence::Keeps(place),
    },
    ContractCheck {
        id: "CHK-LSM-PLACE-NEG",
        obligation: "OB-LSM-PLACE",
        evidence: Evidence::Refuses(place, Wrong::PlaceHasEightBits),
    },
    ContractCheck {
        id: "CHK-LSM-PLACE-GOES-ON-POS",
        obligation: "OB-LSM-PLACE-GOES-ON",
        evidence: Evidence::Keeps(place_goes_on),
    },
    ContractCheck {
        id: "CHK-LSM-PLACE-GOES-ON-NEG",
        obligation: "OB-LSM-PLACE-GOES-ON",
        evidence: Evidence::Refuses(place_goes_on, Wrong::PlaceNeverGoesOn),
    },
    ContractCheck {
        id: "CHK-LSM-PLACE-STAYS-POS",
        obligation: "OB-LSM-PLACE-STAYS",
        evidence: Evidence::Keeps(place_stays),
    },
    ContractCheck {
        id: "CHK-LSM-PLACE-STAYS-NEG",
        obligation: "OB-LSM-PLACE-STAYS",
        evidence: Evidence::Refuses(place_stays, Wrong::PlaceAlwaysGoesOn),
    },
    ContractCheck {
        id: "CHK-LSM-READ-POS",
        obligation: "OB-LSM-READ",
        evidence: Evidence::Keeps(read_),
    },
    ContractCheck {
        id: "CHK-LSM-READ-NEG",
        obligation: "OB-LSM-READ",
        evidence: Evidence::Refuses(read_, Wrong::ReadsFromTheStart),
    },
    ContractCheck {
        id: "CHK-LSM-READ-ALONE-POS",
        obligation: "OB-LSM-READ-ALONE",
        evidence: Evidence::Keeps(read_alone),
    },
    ContractCheck {
        id: "CHK-LSM-READ-ALONE-NEG",
        obligation: "OB-LSM-READ-ALONE",
        evidence: Evidence::Refuses(read_alone, Wrong::ReadAloneGivesNothing),
    },
    ContractCheck {
        id: "CHK-LSM-OTHER-HALF-POS",
        obligation: "OB-LSM-OTHER-HALF",
        evidence: Evidence::Keeps(other_half),
    },
    ContractCheck {
        id: "CHK-LSM-OTHER-HALF-NEG",
        obligation: "OB-LSM-OTHER-HALF",
        evidence: Evidence::Refuses(other_half, Wrong::BothAddressesReachAll),
    },
    ContractCheck {
        id: "CHK-LSM-RESERVED-POS",
        obligation: "OB-LSM-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-LSM-RESERVED-NEG",
        obligation: "OB-LSM-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::ReservedKeepsAByte),
    },
    ContractCheck {
        id: "CHK-LSM-READ-ONLY-POS",
        obligation: "OB-LSM-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-LSM-READ-ONLY-NEG",
        obligation: "OB-LSM-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::IdentityCanBeWritten),
    },
    ContractCheck {
        id: "CHK-LSM-ABSENT-BITS-POS",
        obligation: "OB-LSM-ABSENT-BITS",
        evidence: Evidence::Keeps(absent_bits),
    },
    ContractCheck {
        id: "CHK-LSM-ABSENT-BITS-NEG",
        obligation: "OB-LSM-ABSENT-BITS",
        evidence: Evidence::Refuses(absent_bits, Wrong::KeepsAbsentBits),
    },
    ContractCheck {
        id: "CHK-LSM-DEFAULTS-POS",
        obligation: "OB-LSM-DEFAULTS",
        evidence: Evidence::Keeps(defaults),
    },
    ContractCheck {
        id: "CHK-LSM-DEFAULTS-NEG",
        obligation: "OB-LSM-DEFAULTS",
        evidence: Evidence::Refuses(defaults, Wrong::BeginsAtOnce),
    },
    ContractCheck {
        id: "CHK-LSM-IDENTITY-POS",
        obligation: "OB-LSM-IDENTITY",
        evidence: Evidence::Keeps(identity),
    },
    ContractCheck {
        id: "CHK-LSM-IDENTITY-NEG",
        obligation: "OB-LSM-IDENTITY",
        evidence: Evidence::Refuses(identity, Wrong::IdentitiesExchanged),
    },
    ContractCheck {
        id: "CHK-LSM-RATE-POS",
        obligation: "OB-LSM-RATE",
        evidence: Evidence::Keeps(rate),
    },
    ContractCheck {
        id: "CHK-LSM-RATE-NEG",
        obligation: "OB-LSM-RATE",
        evidence: Evidence::Refuses(rate, Wrong::RatesAreDoubled),
    },
    ContractCheck {
        id: "CHK-LSM-RATE-FAST-POS",
        obligation: "OB-LSM-RATE-FAST",
        evidence: Evidence::Keeps(rate_fast),
    },
    ContractCheck {
        id: "CHK-LSM-RATE-FAST-NEG",
        obligation: "OB-LSM-RATE-FAST",
        evidence: Evidence::Refuses(rate_fast, Wrong::FastRatesAreEqual),
    },
    ContractCheck {
        id: "CHK-LSM-RATE-OTHER-POS",
        obligation: "OB-LSM-RATE-OTHER",
        evidence: Evidence::Keeps(rate_other),
    },
    ContractCheck {
        id: "CHK-LSM-RATE-OTHER-NEG",
        obligation: "OB-LSM-RATE-OTHER",
        evidence: Evidence::Refuses(rate_other, Wrong::OtherRatesWork),
    },
    ContractCheck {
        id: "CHK-LSM-OFF-POS",
        obligation: "OB-LSM-OFF",
        evidence: Evidence::Keeps(off),
    },
    ContractCheck {
        id: "CHK-LSM-OFF-NEG",
        obligation: "OB-LSM-OFF",
        evidence: Evidence::Refuses(off, Wrong::NeverRests),
    },
    ContractCheck {
        id: "CHK-LSM-MODE-POS",
        obligation: "OB-LSM-MODE",
        evidence: Evidence::Keeps(mode),
    },
    ContractCheck {
        id: "CHK-LSM-MODE-NEG",
        obligation: "OB-LSM-MODE",
        evidence: Evidence::Refuses(mode, Wrong::AlwaysTwelveBits),
    },
    ContractCheck {
        id: "CHK-LSM-MODE-BOTH-POS",
        obligation: "OB-LSM-MODE-BOTH",
        evidence: Evidence::Keeps(mode_both),
    },
    ContractCheck {
        id: "CHK-LSM-MODE-BOTH-NEG",
        obligation: "OB-LSM-MODE-BOTH",
        evidence: Evidence::Refuses(mode_both, Wrong::BothBitsMeanTwelve),
    },
    ContractCheck {
        id: "CHK-LSM-START-POS",
        obligation: "OB-LSM-START",
        evidence: Evidence::Keeps(start_),
    },
    ContractCheck {
        id: "CHK-LSM-START-NEG",
        obligation: "OB-LSM-START",
        evidence: Evidence::Refuses(start_, Wrong::StartsAtOnce),
    },
    ContractCheck {
        id: "CHK-LSM-CHANGE-POS",
        obligation: "OB-LSM-CHANGE",
        evidence: Evidence::Keeps(change),
    },
    ContractCheck {
        id: "CHK-LSM-CHANGE-NEG",
        obligation: "OB-LSM-CHANGE",
        evidence: Evidence::Refuses(change, Wrong::ChangesAtOnce),
    },
    ContractCheck {
        id: "CHK-LSM-FIRST-SET-POS",
        obligation: "OB-LSM-FIRST-SET",
        evidence: Evidence::Keeps(first_set),
    },
    ContractCheck {
        id: "CHK-LSM-FIRST-SET-NEG",
        obligation: "OB-LSM-FIRST-SET",
        evidence: Evidence::Refuses(first_set, Wrong::FirstSetAPeriodLater),
    },
    ContractCheck {
        id: "CHK-LSM-CHANGE-RATE-POS",
        obligation: "OB-LSM-CHANGE-RATE",
        evidence: Evidence::Keeps(change_rate),
    },
    ContractCheck {
        id: "CHK-LSM-CHANGE-RATE-NEG",
        obligation: "OB-LSM-CHANGE-RATE",
        evidence: Evidence::Refuses(change_rate, Wrong::OldPeriodEndsFirst),
    },
    ContractCheck {
        id: "CHK-LSM-SCALE-POS",
        obligation: "OB-LSM-SCALE",
        evidence: Evidence::Keeps(scale),
    },
    ContractCheck {
        id: "CHK-LSM-SCALE-NEG",
        obligation: "OB-LSM-SCALE",
        evidence: Evidence::Refuses(scale, Wrong::WidestIsSixteen),
    },
    ContractCheck {
        id: "CHK-LSM-ROUNDING-POS",
        obligation: "OB-LSM-ROUNDING",
        evidence: Evidence::Keeps(rounding),
    },
    ContractCheck {
        id: "CHK-LSM-ROUNDING-NEG",
        obligation: "OB-LSM-ROUNDING",
        evidence: Evidence::Refuses(rounding, Wrong::RoundsToTheNearest),
    },
    ContractCheck {
        id: "CHK-LSM-OVERLOAD-POS",
        obligation: "OB-LSM-OVERLOAD",
        evidence: Evidence::Keeps(overload),
    },
    ContractCheck {
        id: "CHK-LSM-OVERLOAD-NEG",
        obligation: "OB-LSM-OVERLOAD",
        evidence: Evidence::Refuses(overload, Wrong::WrapsAround),
    },
    ContractCheck {
        id: "CHK-LSM-AXIS-OFF-POS",
        obligation: "OB-LSM-AXIS-OFF",
        evidence: Evidence::Keeps(axis_off),
    },
    ContractCheck {
        id: "CHK-LSM-AXIS-OFF-NEG",
        obligation: "OB-LSM-AXIS-OFF",
        evidence: Evidence::Refuses(axis_off, Wrong::OffDirectionsGoOn),
    },
    ContractCheck {
        id: "CHK-LSM-BYTES-POS",
        obligation: "OB-LSM-BYTES",
        evidence: Evidence::Keeps(bytes),
    },
    ContractCheck {
        id: "CHK-LSM-BYTES-NEG",
        obligation: "OB-LSM-BYTES",
        evidence: Evidence::Refuses(bytes, Wrong::UpperByteFirst),
    },
    ContractCheck {
        id: "CHK-LSM-BYTES-TURNED-POS",
        obligation: "OB-LSM-BYTES-TURNED",
        evidence: Evidence::Keeps(bytes_turned),
    },
    ContractCheck {
        id: "CHK-LSM-BYTES-TURNED-NEG",
        obligation: "OB-LSM-BYTES-TURNED",
        evidence: Evidence::Refuses(bytes_turned, Wrong::TurnsWithFewerBits),
    },
    ContractCheck {
        id: "CHK-LSM-STATUS-POS",
        obligation: "OB-LSM-STATUS",
        evidence: Evidence::Keeps(status),
    },
    ContractCheck {
        id: "CHK-LSM-STATUS-NEG",
        obligation: "OB-LSM-STATUS",
        evidence: Evidence::Refuses(status, Wrong::NewsForAllOnly),
    },
    ContractCheck {
        id: "CHK-LSM-STATUS-LOST-POS",
        obligation: "OB-LSM-STATUS-LOST",
        evidence: Evidence::Keeps(status_lost),
    },
    ContractCheck {
        id: "CHK-LSM-STATUS-LOST-NEG",
        obligation: "OB-LSM-STATUS-LOST",
        evidence: Evidence::Refuses(status_lost, Wrong::NothingIsLost),
    },
    ContractCheck {
        id: "CHK-LSM-STATUS-READ-POS",
        obligation: "OB-LSM-STATUS-READ",
        evidence: Evidence::Keeps(status_read),
    },
    ContractCheck {
        id: "CHK-LSM-STATUS-READ-NEG",
        obligation: "OB-LSM-STATUS-READ",
        evidence: Evidence::Refuses(status_read, Wrong::StatusClearsItself),
    },
    ContractCheck {
        id: "CHK-LSM-WHOLE-POS",
        obligation: "OB-LSM-WHOLE",
        evidence: Evidence::Keeps(whole),
    },
    ContractCheck {
        id: "CHK-LSM-WHOLE-NEG",
        obligation: "OB-LSM-WHOLE",
        evidence: Evidence::Refuses(whole, Wrong::BlockIsIgnored),
    },
    ContractCheck {
        id: "CHK-LSM-WHOLE-NOT-POS",
        obligation: "OB-LSM-WHOLE-NOT",
        evidence: Evidence::Keeps(whole_not),
    },
    ContractCheck {
        id: "CHK-LSM-WHOLE-NOT-NEG",
        obligation: "OB-LSM-WHOLE-NOT",
        evidence: Evidence::Refuses(whole_not, Wrong::AlwaysWaits),
    },
    ContractCheck {
        id: "CHK-LSM-SELF-TEST-POS",
        obligation: "OB-LSM-SELF-TEST",
        evidence: Evidence::Keeps(self_test),
    },
    ContractCheck {
        id: "CHK-LSM-SELF-TEST-NEG",
        obligation: "OB-LSM-SELF-TEST",
        evidence: Evidence::Refuses(self_test, Wrong::SelfTestDoesNothing),
    },
    ContractCheck {
        id: "CHK-LSM-TEMPERATURE-POS",
        obligation: "OB-LSM-TEMPERATURE",
        evidence: Evidence::Keeps(temperature),
    },
    ContractCheck {
        id: "CHK-LSM-TEMPERATURE-NEG",
        obligation: "OB-LSM-TEMPERATURE",
        evidence: Evidence::Refuses(temperature, Wrong::TemperatureInHalves),
    },
    ContractCheck {
        id: "CHK-LSM-TEMPERATURE-ZERO-POS",
        obligation: "OB-LSM-TEMPERATURE-ZERO",
        evidence: Evidence::Keeps(temperature_zero),
    },
    ContractCheck {
        id: "CHK-LSM-TEMPERATURE-ZERO-NEG",
        obligation: "OB-LSM-TEMPERATURE-ZERO",
        evidence: Evidence::Refuses(temperature_zero, Wrong::ZeroIsFreezing),
    },
    ContractCheck {
        id: "CHK-LSM-TEMPERATURE-STATUS-POS",
        obligation: "OB-LSM-TEMPERATURE-STATUS",
        evidence: Evidence::Keeps(temperature_status),
    },
    ContractCheck {
        id: "CHK-LSM-TEMPERATURE-STATUS-NEG",
        obligation: "OB-LSM-TEMPERATURE-STATUS",
        evidence: Evidence::Refuses(temperature_status, Wrong::TemperatureIsNoNews),
    },
    ContractCheck {
        id: "CHK-LSM-COUNTER-POS",
        obligation: "OB-LSM-COUNTER",
        evidence: Evidence::Keeps(counter),
    },
    ContractCheck {
        id: "CHK-LSM-COUNTER-NEG",
        obligation: "OB-LSM-COUNTER",
        evidence: Evidence::Refuses(counter, Wrong::CounterCountsSets),
    },
    ContractCheck {
        id: "CHK-LSM-BOOT-POS",
        obligation: "OB-LSM-BOOT",
        evidence: Evidence::Keeps(boot),
    },
    ContractCheck {
        id: "CHK-LSM-BOOT-NEG",
        obligation: "OB-LSM-BOOT",
        evidence: Evidence::Refuses(boot, Wrong::BootStays),
    },
    ContractCheck {
        id: "CHK-LSM-FILTER-POS",
        obligation: "OB-LSM-FILTER",
        evidence: Evidence::Keeps(filter),
    },
    ContractCheck {
        id: "CHK-LSM-FILTER-NEG",
        obligation: "OB-LSM-FILTER",
        evidence: Evidence::Refuses(filter, Wrong::FilterTakesAll),
    },
    ContractCheck {
        id: "CHK-LSM-CLICK-POS",
        obligation: "OB-LSM-CLICK",
        evidence: Evidence::Keeps(click),
    },
    ContractCheck {
        id: "CHK-LSM-CLICK-NEG",
        obligation: "OB-LSM-CLICK",
        evidence: Evidence::Refuses(click, Wrong::EverySetClicks),
    },
    ContractCheck {
        id: "CHK-LSM-SLEEP-POS",
        obligation: "OB-LSM-SLEEP",
        evidence: Evidence::Keeps(sleep),
    },
    ContractCheck {
        id: "CHK-LSM-SLEEP-NEG",
        obligation: "OB-LSM-SLEEP",
        evidence: Evidence::Refuses(sleep, Wrong::SleepsWhenStill),
    },
    ContractCheck {
        id: "CHK-LSM-BUFFER-POS",
        obligation: "OB-LSM-BUFFER",
        evidence: Evidence::Keeps(buffer),
    },
    ContractCheck {
        id: "CHK-LSM-BUFFER-NEG",
        obligation: "OB-LSM-BUFFER",
        evidence: Evidence::Refuses(buffer, Wrong::FullBufferGoesOn),
    },
    ContractCheck {
        id: "CHK-LSM-BUFFER-OFF-POS",
        obligation: "OB-LSM-BUFFER-OFF",
        evidence: Evidence::Keeps(buffer_off),
    },
    ContractCheck {
        id: "CHK-LSM-BUFFER-OFF-NEG",
        obligation: "OB-LSM-BUFFER-OFF",
        evidence: Evidence::Refuses(buffer_off, Wrong::BufferIsNeverEmptied),
    },
    ContractCheck {
        id: "CHK-LSM-BUFFER-STREAM-POS",
        obligation: "OB-LSM-BUFFER-STREAM",
        evidence: Evidence::Keeps(buffer_stream),
    },
    ContractCheck {
        id: "CHK-LSM-BUFFER-STREAM-NEG",
        obligation: "OB-LSM-BUFFER-STREAM",
        evidence: Evidence::Refuses(buffer_stream, Wrong::FullStreamStops),
    },
    ContractCheck {
        id: "CHK-LSM-BUFFER-TRIGGER-POS",
        obligation: "OB-LSM-BUFFER-TRIGGER",
        evidence: Evidence::Keeps(buffer_trigger),
    },
    ContractCheck {
        id: "CHK-LSM-BUFFER-TRIGGER-NEG",
        obligation: "OB-LSM-BUFFER-TRIGGER",
        evidence: Evidence::Refuses(buffer_trigger, Wrong::TriggerIsIgnored),
    },
    ContractCheck {
        id: "CHK-LSM-BUFFER-READ-POS",
        obligation: "OB-LSM-BUFFER-READ",
        evidence: Evidence::Keeps(buffer_read),
    },
    ContractCheck {
        id: "CHK-LSM-BUFFER-READ-NEG",
        obligation: "OB-LSM-BUFFER-READ",
        evidence: Evidence::Refuses(buffer_read, Wrong::NewestSetFirst),
    },
    ContractCheck {
        id: "CHK-LSM-BUFFER-NEXT-POS",
        obligation: "OB-LSM-BUFFER-NEXT",
        evidence: Evidence::Keeps(buffer_next),
    },
    ContractCheck {
        id: "CHK-LSM-BUFFER-NEXT-NEG",
        obligation: "OB-LSM-BUFFER-NEXT",
        evidence: Evidence::Refuses(buffer_next, Wrong::SetEndsWithItsFirstByte),
    },
    ContractCheck {
        id: "CHK-LSM-BUFFER-ROUND-POS",
        obligation: "OB-LSM-BUFFER-ROUND",
        evidence: Evidence::Keeps(buffer_round),
    },
    ContractCheck {
        id: "CHK-LSM-BUFFER-ROUND-NEG",
        obligation: "OB-LSM-BUFFER-ROUND",
        evidence: Evidence::Refuses(buffer_round, Wrong::TransferRunsOut),
    },
    ContractCheck {
        id: "CHK-LSM-BUFFER-COUNT-POS",
        obligation: "OB-LSM-BUFFER-COUNT",
        evidence: Evidence::Keeps(buffer_count),
    },
    ContractCheck {
        id: "CHK-LSM-BUFFER-COUNT-NEG",
        obligation: "OB-LSM-BUFFER-COUNT",
        evidence: Evidence::Refuses(buffer_count, Wrong::CountsFromZero),
    },
    ContractCheck {
        id: "CHK-LSM-BUFFER-COUNT-FULL-POS",
        obligation: "OB-LSM-BUFFER-COUNT-FULL",
        evidence: Evidence::Keeps(buffer_count_full),
    },
    ContractCheck {
        id: "CHK-LSM-BUFFER-COUNT-FULL-NEG",
        obligation: "OB-LSM-BUFFER-COUNT-FULL",
        evidence: Evidence::Refuses(buffer_count_full, Wrong::FullCountIsZero),
    },
    ContractCheck {
        id: "CHK-LSM-WATERMARK-POS",
        obligation: "OB-LSM-WATERMARK",
        evidence: Evidence::Keeps(watermark),
    },
    ContractCheck {
        id: "CHK-LSM-WATERMARK-NEG",
        obligation: "OB-LSM-WATERMARK",
        evidence: Evidence::Refuses(watermark, Wrong::WatermarkIsReached),
    },
    ContractCheck {
        id: "CHK-LSM-BUFFER-EMPTY-POS",
        obligation: "OB-LSM-BUFFER-EMPTY",
        evidence: Evidence::Keeps(buffer_empty),
    },
    ContractCheck {
        id: "CHK-LSM-BUFFER-EMPTY-NEG",
        obligation: "OB-LSM-BUFFER-EMPTY",
        evidence: Evidence::Refuses(buffer_empty, Wrong::EmptyBufferGivesZeros),
    },
    ContractCheck {
        id: "CHK-LSM-WATCH-POS",
        obligation: "OB-LSM-WATCH",
        evidence: Evidence::Keeps(watch),
    },
    ContractCheck {
        id: "CHK-LSM-WATCH-NEG",
        obligation: "OB-LSM-WATCH",
        evidence: Evidence::Refuses(watch, Wrong::EventsAreExchanged),
    },
    ContractCheck {
        id: "CHK-LSM-WATCH-SIGN-POS",
        obligation: "OB-LSM-WATCH-SIGN",
        evidence: Evidence::Keeps(watch_sign),
    },
    ContractCheck {
        id: "CHK-LSM-WATCH-SIGN-NEG",
        obligation: "OB-LSM-WATCH-SIGN",
        evidence: Evidence::Refuses(watch_sign, Wrong::NegativeIsNeverAbove),
    },
    ContractCheck {
        id: "CHK-LSM-WATCH-ALL-POS",
        obligation: "OB-LSM-WATCH-ALL",
        evidence: Evidence::Keeps(watch_all),
    },
    ContractCheck {
        id: "CHK-LSM-WATCH-ALL-NEG",
        obligation: "OB-LSM-WATCH-ALL",
        evidence: Evidence::Refuses(watch_all, Wrong::OneIsEnough),
    },
    ContractCheck {
        id: "CHK-LSM-WATCH-STEP-POS",
        obligation: "OB-LSM-WATCH-STEP",
        evidence: Evidence::Keeps(watch_step),
    },
    ContractCheck {
        id: "CHK-LSM-WATCH-STEP-NEG",
        obligation: "OB-LSM-WATCH-STEP",
        evidence: Evidence::Refuses(watch_step, Wrong::ThresholdHasOneStep),
    },
    ContractCheck {
        id: "CHK-LSM-WATCH-DURATION-POS",
        obligation: "OB-LSM-WATCH-DURATION",
        evidence: Evidence::Keeps(watch_duration),
    },
    ContractCheck {
        id: "CHK-LSM-WATCH-DURATION-NEG",
        obligation: "OB-LSM-WATCH-DURATION",
        evidence: Evidence::Refuses(watch_duration, Wrong::DurationIsIgnored),
    },
    ContractCheck {
        id: "CHK-LSM-WATCH-POSITION-POS",
        obligation: "OB-LSM-WATCH-POSITION",
        evidence: Evidence::Keeps(watch_position),
    },
    ContractCheck {
        id: "CHK-LSM-WATCH-POSITION-NEG",
        obligation: "OB-LSM-WATCH-POSITION",
        evidence: Evidence::Refuses(watch_position, Wrong::PositionHasNoSign),
    },
    ContractCheck {
        id: "CHK-LSM-WATCH-MOVEMENT-POS",
        obligation: "OB-LSM-WATCH-MOVEMENT",
        evidence: Evidence::Keeps(watch_movement),
    },
    ContractCheck {
        id: "CHK-LSM-WATCH-MOVEMENT-NEG",
        obligation: "OB-LSM-WATCH-MOVEMENT",
        evidence: Evidence::Refuses(watch_movement, Wrong::MovementLasts),
    },
    ContractCheck {
        id: "CHK-LSM-WATCH-FLAT-POS",
        obligation: "OB-LSM-WATCH-FLAT",
        evidence: Evidence::Keeps(watch_flat),
    },
    ContractCheck {
        id: "CHK-LSM-WATCH-FLAT-NEG",
        obligation: "OB-LSM-WATCH-FLAT",
        evidence: Evidence::Refuses(watch_flat, Wrong::FlatHasSixDirections),
    },
    ContractCheck {
        id: "CHK-LSM-WATCH-KEPT-POS",
        obligation: "OB-LSM-WATCH-KEPT",
        evidence: Evidence::Keeps(watch_kept),
    },
    ContractCheck {
        id: "CHK-LSM-WATCH-KEPT-NEG",
        obligation: "OB-LSM-WATCH-KEPT",
        evidence: Evidence::Refuses(watch_kept, Wrong::NothingIsKept),
    },
    ContractCheck {
        id: "CHK-LSM-WATCH-SOURCE-POS",
        obligation: "OB-LSM-WATCH-SOURCE",
        evidence: Evidence::Keeps(watch_source),
    },
    ContractCheck {
        id: "CHK-LSM-WATCH-SOURCE-NEG",
        obligation: "OB-LSM-WATCH-SOURCE",
        evidence: Evidence::Refuses(watch_source, Wrong::SourceShowsAll),
    },
    ContractCheck {
        id: "CHK-LSM-PIN-1-POS",
        obligation: "OB-LSM-PIN-1",
        evidence: Evidence::Keeps(pin_1),
    },
    ContractCheck {
        id: "CHK-LSM-PIN-1-NEG",
        obligation: "OB-LSM-PIN-1",
        evidence: Evidence::Refuses(pin_1, Wrong::FirstPinIsSilent),
    },
    ContractCheck {
        id: "CHK-LSM-PIN-2-POS",
        obligation: "OB-LSM-PIN-2",
        evidence: Evidence::Keeps(pin_2),
    },
    ContractCheck {
        id: "CHK-LSM-PIN-2-NEG",
        obligation: "OB-LSM-PIN-2",
        evidence: Evidence::Refuses(pin_2, Wrong::SecondPinFollowsTheFirst),
    },
    ContractCheck {
        id: "CHK-LSM-PIN-SENSE-POS",
        obligation: "OB-LSM-PIN-SENSE",
        evidence: Evidence::Keeps(pin_sense),
    },
    ContractCheck {
        id: "CHK-LSM-PIN-SENSE-NEG",
        obligation: "OB-LSM-PIN-SENSE",
        evidence: Evidence::Refuses(pin_sense, Wrong::PinsAreAlwaysHighActive),
    },
    ContractCheck {
        id: "CHK-LSM-PIN-READY-POS",
        obligation: "OB-LSM-PIN-READY",
        evidence: Evidence::Keeps(pin_ready),
    },
    ContractCheck {
        id: "CHK-LSM-PIN-READY-NEG",
        obligation: "OB-LSM-PIN-READY",
        evidence: Evidence::Refuses(pin_ready, Wrong::SecondReadyIsNothing),
    },
    ContractCheck {
        id: "CHK-LSM-FIELD-MODE-POS",
        obligation: "OB-LSM-FIELD-MODE",
        evidence: Evidence::Keeps(field_mode),
    },
    ContractCheck {
        id: "CHK-LSM-FIELD-MODE-NEG",
        obligation: "OB-LSM-FIELD-MODE",
        evidence: Evidence::Refuses(field_mode, Wrong::SingleGoesOn),
    },
    ContractCheck {
        id: "CHK-LSM-FIELD-RATE-POS",
        obligation: "OB-LSM-FIELD-RATE",
        evidence: Evidence::Keeps(field_rate),
    },
    ContractCheck {
        id: "CHK-LSM-FIELD-RATE-NEG",
        obligation: "OB-LSM-FIELD-RATE",
        evidence: Evidence::Refuses(field_rate, Wrong::FieldRatesReversed),
    },
    ContractCheck {
        id: "CHK-LSM-FIELD-START-POS",
        obligation: "OB-LSM-FIELD-START",
        evidence: Evidence::Keeps(field_start),
    },
    ContractCheck {
        id: "CHK-LSM-FIELD-START-NEG",
        obligation: "OB-LSM-FIELD-START",
        evidence: Evidence::Refuses(field_start, Wrong::FieldStartsAtOnce),
    },
    ContractCheck {
        id: "CHK-LSM-FIELD-SCALE-POS",
        obligation: "OB-LSM-FIELD-SCALE",
        evidence: Evidence::Keeps(field_scale),
    },
    ContractCheck {
        id: "CHK-LSM-FIELD-SCALE-NEG",
        obligation: "OB-LSM-FIELD-SCALE",
        evidence: Evidence::Refuses(field_scale, Wrong::FieldInThousandths),
    },
    ContractCheck {
        id: "CHK-LSM-FIELD-OFFSET-POS",
        obligation: "OB-LSM-FIELD-OFFSET",
        evidence: Evidence::Keeps(field_offset),
    },
    ContractCheck {
        id: "CHK-LSM-FIELD-OFFSET-NEG",
        obligation: "OB-LSM-FIELD-OFFSET",
        evidence: Evidence::Refuses(field_offset, Wrong::OffsetIsAdded),
    },
    ContractCheck {
        id: "CHK-LSM-FIELD-BYTES-POS",
        obligation: "OB-LSM-FIELD-BYTES",
        evidence: Evidence::Keeps(field_bytes),
    },
    ContractCheck {
        id: "CHK-LSM-FIELD-BYTES-NEG",
        obligation: "OB-LSM-FIELD-BYTES",
        evidence: Evidence::Refuses(field_bytes, Wrong::FieldNeverTurns),
    },
    ContractCheck {
        id: "CHK-LSM-FIELD-FORGET-POS",
        obligation: "OB-LSM-FIELD-FORGET",
        evidence: Evidence::Keeps(field_forget),
    },
    ContractCheck {
        id: "CHK-LSM-FIELD-FORGET-NEG",
        obligation: "OB-LSM-FIELD-FORGET",
        evidence: Evidence::Refuses(field_forget, Wrong::ForgetsNothing),
    },
    ContractCheck {
        id: "CHK-LSM-FIELD-DEAF-POS",
        obligation: "OB-LSM-FIELD-DEAF",
        evidence: Evidence::Keeps(field_deaf),
    },
    ContractCheck {
        id: "CHK-LSM-FIELD-DEAF-NEG",
        obligation: "OB-LSM-FIELD-DEAF",
        evidence: Evidence::Refuses(field_deaf, Wrong::NeverDeaf),
    },
    ContractCheck {
        id: "CHK-LSM-FIELD-WATCH-POS",
        obligation: "OB-LSM-FIELD-WATCH",
        evidence: Evidence::Keeps(field_watch),
    },
    ContractCheck {
        id: "CHK-LSM-FIELD-WATCH-NEG",
        obligation: "OB-LSM-FIELD-WATCH",
        evidence: Evidence::Refuses(field_watch, Wrong::FieldSignsExchanged),
    },
    ContractCheck {
        id: "CHK-LSM-FIELD-WATCH-OFFSET-POS",
        obligation: "OB-LSM-FIELD-WATCH-OFFSET",
        evidence: Evidence::Keeps(field_watch_offset),
    },
    ContractCheck {
        id: "CHK-LSM-FIELD-WATCH-OFFSET-NEG",
        obligation: "OB-LSM-FIELD-WATCH-OFFSET",
        evidence: Evidence::Refuses(field_watch_offset, Wrong::ComparesTheRest),
    },
    ContractCheck {
        id: "CHK-LSM-FIELD-WATCH-KEPT-POS",
        obligation: "OB-LSM-FIELD-WATCH-KEPT",
        evidence: Evidence::Keeps(field_watch_kept),
    },
    ContractCheck {
        id: "CHK-LSM-FIELD-WATCH-KEPT-NEG",
        obligation: "OB-LSM-FIELD-WATCH-KEPT",
        evidence: Evidence::Refuses(field_watch_kept, Wrong::FieldKeepsNothing),
    },
    ContractCheck {
        id: "CHK-LSM-FIELD-WATCH-SENSE-POS",
        obligation: "OB-LSM-FIELD-WATCH-SENSE",
        evidence: Evidence::Keeps(field_watch_sense),
    },
    ContractCheck {
        id: "CHK-LSM-FIELD-WATCH-SENSE-NEG",
        obligation: "OB-LSM-FIELD-WATCH-SENSE",
        evidence: Evidence::Refuses(field_watch_sense, Wrong::FieldSenseIsFixed),
    },
    ContractCheck {
        id: "CHK-LSM-FIELD-OVERFLOW-POS",
        obligation: "OB-LSM-FIELD-OVERFLOW",
        evidence: Evidence::Keeps(field_overflow),
    },
    ContractCheck {
        id: "CHK-LSM-FIELD-OVERFLOW-NEG",
        obligation: "OB-LSM-FIELD-OVERFLOW",
        evidence: Evidence::Refuses(field_overflow, Wrong::OverflowIsSilent),
    },
    ContractCheck {
        id: "CHK-LSM-FIELD-PIN-POS",
        obligation: "OB-LSM-FIELD-PIN",
        evidence: Evidence::Keeps(field_pin),
    },
    ContractCheck {
        id: "CHK-LSM-FIELD-PIN-NEG",
        obligation: "OB-LSM-FIELD-PIN",
        evidence: Evidence::Refuses(field_pin, Wrong::FieldPinIsSilent),
    },
    ContractCheck {
        id: "CHK-LSM-FIELD-PIN-OFF-POS",
        obligation: "OB-LSM-FIELD-PIN-OFF",
        evidence: Evidence::Keeps(field_pin_off),
    },
    ContractCheck {
        id: "CHK-LSM-FIELD-PIN-OFF-NEG",
        obligation: "OB-LSM-FIELD-PIN-OFF",
        evidence: Evidence::Refuses(field_pin_off, Wrong::FieldPinIsZero),
    },
    ContractCheck {
        id: "CHK-LSM-FIELD-QUALITY-POS",
        obligation: "OB-LSM-FIELD-QUALITY",
        evidence: Evidence::Keeps(field_quality),
    },
    ContractCheck {
        id: "CHK-LSM-FIELD-QUALITY-NEG",
        obligation: "OB-LSM-FIELD-QUALITY",
        evidence: Evidence::Refuses(field_quality, Wrong::FilterHalvesTheField),
    },
];

/// Picoseconds in a microsecond and in a millisecond.
const US: u64 = 1_000_000;
const MS: u64 = 1000 * US;

/// A hundred sets in a second, with all three directions.
const HUNDRED: u8 = 0x57;

impl Odd {
    /// One byte of a register.
    fn get(&mut self, place: u8) -> u8 {
        let address = if place < 0x40 { ACCELERATION } else { FIELD };
        read(self, address, place, 1)[0]
    }

    fn set(&mut self, place: u8, byte: u8) {
        let address = if place < 0x40 { ACCELERATION } else { FIELD };
        write(self, address, place, &[byte]);
    }

    fn sets(&mut self, pairs: &[(u8, u8)]) {
        pairs
            .iter()
            .for_each(|(place, byte)| self.set(*place, *byte));
    }

    /// A register has this value.
    fn has(&mut self, place: u8, wanted: u8, why: &str) -> Result<(), String> {
        let found = self.get(place);
        held(found == wanted, || {
            format!("{why}: {place:#04x} is {found:#04x}, not {wanted:#04x}")
        })
    }

    /// The three values of a half, in one transfer.
    fn values(&mut self, place: u8) -> [i16; 3] {
        let address = if place < 0x40 { ACCELERATION } else { FIELD };
        let bytes = read(self, address, place | 0x80, 6);
        [0, 2, 4].map(|n| i16::from_le_bytes([bytes[n], bytes[n + 1]]))
    }

    fn gives(&mut self, place: u8, wanted: [i16; 3], why: &str) -> Result<(), String> {
        let found = self.values(place);
        held(found == wanted, || {
            format!("{why}: {found:x?}, not {wanted:x?}")
        })
    }

    fn feels(&mut self, acceleration: [i32; 3]) {
        self.around.acceleration = acceleration;
    }

    /// Whether a set comes within this time, with the time of the first one in microseconds.
    fn waits(&mut self, status: u8, microseconds: u64) -> Option<u64> {
        for n in 0..microseconds {
            if self.get(status) & 8 != 0 {
                return Some(n);
            }
            self.passes(US);
        }
        None
    }

    /// The next set comes after exactly this time, and not before.
    fn comes(&mut self, status: u8, microseconds: u64, why: &str) -> Result<(), String> {
        self.passes(US * microseconds - 1);
        let is_early = self.get(status) & 8 != 0;
        self.passes(1);
        let is_there = self.get(status) & 8 != 0;
        held(!is_early && is_there, || {
            format!("{why}: not after {microseconds} us, {is_early} {is_there}")
        })?;
        self.values(if status == STATUS { OUT } else { field::OUT });
        Ok(())
    }

    /// The pins have these levels.
    fn shows(&mut self, wanted: ([bool; 2], Option<bool>), why: &str) -> Result<(), String> {
        let found = self.pins();
        held(found == wanted, || {
            format!("{why}: the pins are {found:?}, not {wanted:?}")
        })
    }

    /// The first pin is active or not.
    fn calls(&mut self, wanted: bool, why: &str) -> Result<(), String> {
        let found = self.pins().0[0];
        held(found == wanted, || {
            format!("{why}: the first pin is {found}")
        })
    }
}

/// A sensor that lies still, with a hundred sets of 10 bits in a second, just after its first one.
fn runs(wrong: Option<Wrong>) -> Odd {
    let mut odd = Odd::new(wrong, LIES);
    odd.set(CONTROL1, HUNDRED);
    odd.passes(1600 * US);
    odd
}

fn address(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = Odd::new(wrong, LIES);
    let own = read(&mut odd, 0x19, CONTROL1, 1)[0];
    let field = read(&mut odd, 0x1E, field::CONFIG_A, 1)[0];
    held((own, field) == (7, 3), || {
        format!("the halves give {own} and {field}")
    })
}

fn address_other(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = Odd::new(wrong, LIES);
    for address in (0..0x80).filter(|address| ![ACCELERATION, FIELD].contains(address)) {
        start(&mut odd);
        let answers = send(&mut odd, address << 1);
        stop(&mut odd);
        held(!answers, || format!("it answers to {address:#x}"))?;
    }
    Ok(())
}

fn answer(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = Odd::new(wrong, LIES);
    for (address, place) in [(ACCELERATION, CONTROL3), (FIELD, field::OFFSET)] {
        start(&mut odd);
        let answers = [address << 1, 0x80 | place, 1, 2].map(|byte| send(&mut odd, byte));
        stop(&mut odd);
        held(answers == [true; 4], || {
            format!("{address:#x}: {answers:?}")
        })?;
    }
    Ok(())
}

fn place(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = Odd::new(wrong, LIES);
    for place in [WHO, 0x80 | WHO] {
        start(&mut odd);
        send(&mut odd, ACCELERATION << 1);
        send(&mut odd, place);
        start(&mut odd);
        send(&mut odd, ACCELERATION << 1 | 1);
        let byte = receive(&mut odd, false);
        stop(&mut odd);
        held(byte == 0x33, || format!("{place:#x} names {byte:#x}"))?;
    }
    Ok(())
}

fn place_goes_on(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = Odd::new(wrong, LIES);
    for (address, place) in [(ACCELERATION, CONTROL3), (FIELD, field::THRESHOLD)] {
        write(&mut odd, address, 0x80 | place, &[0x42, 0x04]);
        let found = read(&mut odd, address, 0x80 | place, 2);
        held(found == [0x42, 0x04], || {
            format!("{address:#x}: {found:x?}")
        })?;
    }
    Ok(())
}

fn place_stays(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = Odd::new(wrong, LIES);
    let address = ACCELERATION;
    start(&mut odd);
    for byte in [address << 1, CONTROL3, 0x10, 0x20, 0x40] {
        send(&mut odd, byte);
    }
    stop(&mut odd);
    odd.has(CONTROL3, 0x40, "the last byte counts")?;
    odd.has(CONTROL4, 0, "the next register")?;
    for (address, place, name) in [(ACCELERATION, WHO, 0x33), (FIELD, field::WHO, 0x40)] {
        let bytes = read(&mut odd, address, place, 3);
        held(bytes == [name; 3], || {
            format!("{address:#x}: the bytes are {bytes:x?}")
        })?;
    }
    Ok(())
}

fn read_(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = Odd::new(wrong, LIES);
    odd.sets(&[(0x3C, 0x91), (0x3D, 0x2C)]);
    let found = read(&mut odd, ACCELERATION, 0x80 | 0x3C, 2);
    held(found == [0x91, 0x2C], || format!("{found:x?}"))
}

/// The choice: a read goes on where the last transfer stopped.
fn read_alone(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = Odd::new(wrong, LIES);
    odd.sets(&[(0x3C, 0x91), (0x3D, 0x2C)]);
    read(&mut odd, ACCELERATION, 0x80 | 0x3C, 1);
    start(&mut odd);
    send(&mut odd, ACCELERATION << 1 | 1);
    let byte = receive(&mut odd, false);
    stop(&mut odd);
    held(byte == 0x2C, || format!("the next byte is {byte:#x}"))
}

/// The choice: such a register reads 0 and ignores the write, which is counted.
fn other_half(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = Odd::new(wrong, LIES);
    write(&mut odd, ACCELERATION, field::OFFSET, &[0x55]);
    write(&mut odd, FIELD, 0x3C, &[0x55]);
    let bytes = [(ACCELERATION, field::WHO), (FIELD, WHO)]
        .map(|(address, place)| read(&mut odd, address, place, 1)[0]);
    held(bytes == [0, 0], || format!("they read {bytes:x?}"))?;
    odd.has(field::OFFSET, 0, "through the other address")?;
    odd.has(0x3C, 0, "through the other address")?;
    let strays = odd.inner.halves.strays;
    held(strays == 2, || format!("{strays} strays"))
}

/// The choice: such a register reads 0 and ignores the write, which is counted.
fn reserved(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = Odd::new(wrong, LIES);
    let places = [
        0, 6, 8, 0x0B, 0x10, 0x1E, 0x40, 0x44, 0x4B, 0x4E, 0x50, 0x5F, 0x6E, 0x6F,
    ];
    for place in places {
        odd.set(place, 0x55);
        odd.has(place, 0, "a reserved register")?;
    }
    let strays = odd.inner.halves.strays;
    held(strays == places.len() as u64, || format!("{strays} strays"))
}

/// The choice: the write is ignored, and counted.
fn read_only(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = runs(wrong);
    odd.sets(&[
        (WHO, 0x55),
        (field::WHO, 0x55),
        (STATUS, 0),
        (OUT + 5, 0),
        (BUFFER_STATE, 0),
    ]);
    odd.has(WHO, 0x33, "the name")?;
    odd.has(field::WHO, 0x40, "the other name")?;
    odd.has(STATUS, 0x0F, "the status")?;
    odd.has(OUT + 5, 0x40, "a value")?;
    let strays = odd.inner.halves.strays;
    held(strays == 5, || format!("{strays} strays"))
}

/// The choice: they read 0 and keep nothing.
fn absent_bits(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = Odd::new(wrong, LIES);
    for (place, bits) in [
        (TEMPERATURE_CONTROL, 0xC0),
        (CONTROL3, 0xFE),
        (CONTROL5, 0x4F),
        (CONTROL6, 0xFA),
        (0x32, 0x7F),
        (0x33, 0x7F),
        (0x38, 0x3F),
        (0x3A, 0x7F),
        (0x3B, 0x7F),
        (0x3E, 0x7F),
        (field::CONFIG_B, 0x1F),
        (field::CONFIG_C, 0x5B),
        (field::INTERRUPT_CONTROL, 0xE7),
    ] {
        // The bit that switches the address off is left alone.
        odd.set(place, if place == field::CONFIG_C { 0xDF } else { 0xFF });
        odd.has(place, bits, "every bit was written")?;
    }
    Ok(())
}

fn defaults(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = Odd::new(wrong, LIES);
    for place in (0x1F..=0x26)
        .chain(0x2E..=0x3F)
        .chain(0x45..=0x4A)
        .chain(0x60..=0x67)
    {
        let wanted = match place {
            CONTROL1 => 7,
            BUFFER_STATE => 0x20,
            field::CONFIG_A => 3,
            field::INTERRUPT_CONTROL => 0xE0,
            // INT is 0 for an interrupt after a reset, and there is none.
            field::INTERRUPT_SOURCE => 1,
            _ => 0,
        };
        odd.has(place, wanted, "with power")?;
    }
    Ok(())
}

fn identity(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = Odd::new(wrong, LIES);
    odd.has(WHO, 0x33, "acceleration")?;
    odd.has(field::WHO, 0x40, "field")
}

fn rate(wrong: Option<Wrong>) -> Result<(), String> {
    for (code, period) in [
        (1, 1_000_000),
        (2, 100_000),
        (3, 40_000),
        (4, 20_000),
        (5, 10_000),
        (6, 5000),
        (7, 2500),
    ] {
        let mut odd = Odd::new(wrong, LIES);
        odd.set(CONTROL1, code << 4 | 7);
        odd.comes(STATUS, 1600, "the first set")?;
        odd.comes(STATUS, period, &format!("rate {code}"))?;
        odd.comes(STATUS, period, &format!("rate {code} once more"))?;
    }
    Ok(())
}

fn rate_fast(wrong: Option<Wrong>) -> Result<(), String> {
    for (control, begins, wanted) in [(0x8F, 1000, 1620), (0x9F, 1000, 5376), (0x97, 1600, 1344)] {
        let mut odd = Odd::new(wrong, LIES);
        odd.sets(&[
            (CONTROL5, 0x40),
            (BUFFER_CONTROL, 0x80),
            (CONTROL1, control),
        ]);
        // The first set is there, and a second begins.
        odd.passes(begins * US);
        let mut found = 0;
        for _ in 0..200 {
            // Fewer sets than the buffer has places for.
            odd.set(BUFFER_CONTROL, 0);
            odd.set(BUFFER_CONTROL, 0x80);
            odd.passes(5 * MS);
            found += u32::from(odd.get(BUFFER_STATE) & 0x1F);
        }
        held(found == wanted, || {
            format!("{control:#x}: {found} sets in a second, not {wanted}")
        })?;
    }
    Ok(())
}

/// The choice: the sensor is off.
fn rate_other(wrong: Option<Wrong>) -> Result<(), String> {
    for control in [0x87, 0xA7, 0xBF, 0xC7, 0xD7, 0xE7, 0xFF] {
        let mut odd = Odd::new(wrong, LIES);
        odd.set(CONTROL1, control);
        odd.passes(2000 * MS);
        odd.has(STATUS, 0, "no set")?;
        odd.has(CONTROL1, control, "the register keeps the rate")?;
    }
    Ok(())
}

fn off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = runs(wrong);
    odd.values(OUT);
    odd.set(CONTROL1, 7);
    odd.passes(2000 * MS);
    odd.has(STATUS, 0, "it was switched off")
}

fn mode(wrong: Option<Wrong>) -> Result<(), String> {
    for (one, four, wanted) in [
        (HUNDRED | 8, 0, [0x1500, -0x1600, 0x4000]),
        (HUNDRED, 0, [0x1540, -0x1580, 0x4000]),
        (HUNDRED, 8, [0x1570, -0x1580, 0x4000]),
    ] {
        let mut odd = Odd::new(wrong, LIES);
        odd.feels([335, -335, 1000]);
        odd.sets(&[(CONTROL4, four), (CONTROL1, one)]);
        odd.passes(100 * MS);
        odd.gives(OUT, wanted, &format!("{one:#x} {four:#x}"))?;
    }
    Ok(())
}

/// The choice: 8 bits.
fn mode_both(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = Odd::new(wrong, LIES);
    odd.feels([335, 0, 0]);
    odd.sets(&[(CONTROL4, 8), (CONTROL1, HUNDRED | 8)]);
    odd.passes(100 * MS);
    odd.gives(OUT, [0x1500, 0, 0], "both bits")
}

fn start_(wrong: Option<Wrong>) -> Result<(), String> {
    for (one, four, time) in [
        (0x5F, 0, 1000),
        (0x57, 0, 1600),
        (0x57, 8, 70_000),
        (0x67, 8, 35_000),
    ] {
        let mut odd = Odd::new(wrong, LIES);
        odd.sets(&[(CONTROL4, four), (CONTROL1, one)]);
        let first = odd.waits(STATUS, time + 20_000);
        held(first.is_some_and(|first| first >= time), || {
            format!("{one:#x} {four:#x}: the first set after {first:?} us, not {time}")
        })?;
    }
    Ok(())
}

fn change(wrong: Option<Wrong>) -> Result<(), String> {
    let modes = [(0x5F, 0), (0x57, 0), (0x57, 8)];
    for (from, to) in [(0, 1), (0, 2), (1, 0), (1, 2), (2, 0), (2, 1)] {
        let mut odd = Odd::new(wrong, LIES);
        odd.sets(&[(CONTROL4, modes[from].1), (CONTROL1, modes[from].0)]);
        odd.passes(83 * MS);
        // Both registers in the order that never has the two bits at once.
        let (one, four) = modes[to];
        let mut order = [(CONTROL1, one), (CONTROL4, four)];
        if to == 0 {
            order.reverse();
        }
        odd.sets(&order);
        odd.values(OUT);
        odd.comes(
            STATUS,
            if to == 2 { 70_000 } else { 10_000 },
            &format!("{from} to {to}"),
        )?;
        odd.comes(STATUS, 10_000, "the next one")?;
    }
    Ok(())
}

/// The choice: the first set comes at the end of the turn-on time.
fn first_set(wrong: Option<Wrong>) -> Result<(), String> {
    for (one, four, time) in [(0x5F, 0, 1000), (0x57, 0, 1600), (0x57, 8, 70_000)] {
        let mut odd = Odd::new(wrong, LIES);
        odd.sets(&[(CONTROL4, four), (CONTROL1, one)]);
        odd.comes(STATUS, time, "the first set")?;
        odd.comes(STATUS, 10_000, "the second set")?;
    }
    Ok(())
}

/// The choice: one new period after the write.
fn change_rate(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = runs(wrong);
    odd.values(OUT);
    odd.passes(3 * MS);
    odd.set(CONTROL1, 0x47);
    odd.comes(STATUS, 20_000, "from 100 to 50 sets")?;
    odd.passes(3 * MS);
    // The same value once more changes nothing.
    odd.set(CONTROL1, 0x47);
    odd.comes(STATUS, 17_000, "the same rate")
}

fn scale(wrong: Option<Wrong>) -> Result<(), String> {
    // Table 3: a step of 12 bits in hundredths of a thousandth of g.
    for (code, step) in [(0, 98), (1, 195), (2, 390), (3, 1172)] {
        for (one, four, bits) in [(HUNDRED, 8, 12), (HUNDRED, 0, 10), (HUNDRED | 8, 0, 8)] {
            let mut odd = Odd::new(wrong, LIES);
            odd.feels([1900, -1900, 0]);
            odd.sets(&[(CONTROL4, four | code << 4), (CONTROL1, one)]);
            odd.passes(100 * MS);
            let [x, y, z] = odd.values(OUT).map(|value| i32::from(value) >> (16 - bits));
            let step = step << (12 - bits);
            let is_near = |steps: i32| (steps.abs() * step - 190_000).abs() <= step + 1900;
            held(is_near(x) && is_near(y) && z == 0 && x > 0 && y < 0, || {
                format!("range {code}, {bits} bits: {x} and {y} steps of {step}")
            })?;
        }
    }
    // Fifteen sixteenths of each range are a whole number of steps.
    for (code, feels) in [(0, 1875), (1, 3750), (2, 7500), (3, 22_500)] {
        let mut odd = Odd::new(wrong, LIES);
        odd.feels([feels, -feels, 0]);
        odd.sets(&[(CONTROL4, 8 | code << 4), (CONTROL1, HUNDRED)]);
        odd.passes(100 * MS);
        odd.gives(OUT, [0x7800, -0x7800, 0], &format!("range {code}, {feels}"))?;
    }
    Ok(())
}

/// The choice: the lower one of the two steps.
fn rounding(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = Odd::new(wrong, LIES);
    // 4 steps of 12 bits are 3.9 thousandths of g: 3 of them are three steps and a bit.
    for (feels, wanted) in [
        ([3, -3, 1], [0x30, -0x40, 0x10]),
        ([999, -999, -1], [0x3FE0, -0x3FF0, -0x20]),
    ] {
        odd.feels(feels);
        odd.sets(&[(CONTROL4, 8), (CONTROL1, 0)]);
        odd.set(CONTROL1, HUNDRED);
        odd.passes(70 * MS);
        odd.gives(OUT, wanted, &format!("{feels:?}"))?;
    }
    odd.around.field = [1, -1, 2];
    odd.set(field::CONFIG_A, 0);
    odd.passes(10 * MS);
    odd.gives(field::OUT, [0, -1, 1], "the field")
}

/// The choice: the end of the range.
fn overload(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = Odd::new(wrong, LIES);
    odd.feels([2000, -2001, 5000]);
    odd.around.field = [49_152, -49_153, 60_000];
    odd.sets(&[(CONTROL4, 8), (CONTROL1, HUNDRED), (field::CONFIG_A, 0)]);
    odd.passes(70 * MS);
    odd.gives(OUT, [0x7FF0, -0x8000, 0x7FF0], "acceleration")?;
    odd.gives(field::OUT, [0x7FFF, -0x8000, 0x7FFF], "the field")
}

/// The choice: its registers keep their last value, and it is never new.
fn axis_off(wrong: Option<Wrong>) -> Result<(), String> {
    for axis in 0..3 {
        let mut odd = runs(wrong);
        odd.feels([1000, 1000, 1000]);
        odd.passes(10 * MS);
        odd.values(OUT);
        odd.set(CONTROL1, HUNDRED & !(1 << axis));
        odd.feels([500, 500, 500]);
        odd.passes(10 * MS);
        odd.has(STATUS, 0x0F & !(1 << axis), &format!("{axis} is off"))?;
        let mut wanted = [0x2000; 3];
        wanted[axis] = 0x4000;
        odd.gives(OUT, wanted, &format!("{axis} is off"))?;
        odd.has(STATUS, 0, "the others were read")?;
    }
    Ok(())
}

fn bytes(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = Odd::new(wrong, LIES);
    odd.feels([335, 1000, -335]);
    odd.set(CONTROL1, HUNDRED);
    odd.passes(2 * MS);
    let found = read(&mut odd, ACCELERATION, OUT | 0x80, 6);
    held(found == [0x40, 0x15, 0, 0x40, 0x80, 0xEA], || {
        format!("{found:x?}")
    })
}

fn bytes_turned(wrong: Option<Wrong>) -> Result<(), String> {
    for (four, wanted) in [(0x48, [0x15, 0x70]), (0x40, [0x40, 0x15])] {
        let mut odd = Odd::new(wrong, LIES);
        odd.feels([335, 0, 0]);
        odd.sets(&[(CONTROL4, four), (CONTROL1, HUNDRED)]);
        odd.passes(70 * MS);
        let found = read(&mut odd, ACCELERATION, OUT | 0x80, 2);
        held(found == wanted, || format!("{four:#x}: {found:x?}"))?;
    }
    Ok(())
}

/// Both halves with a set that nobody has read, by the registers of the status and of the values.
fn both(wrong: Option<Wrong>) -> (Odd, [(u8, u8); 2]) {
    let mut odd = runs(wrong);
    odd.set(field::CONFIG_A, 0);
    odd.passes(9400 * US);
    (odd, [(STATUS, OUT), (field::STATUS, field::OUT)])
}

fn status(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = Odd::new(wrong, LIES);
    odd.has(STATUS, 0, "nothing was measured")?;
    odd.has(field::STATUS, 0, "nothing was measured")?;
    let (mut odd, halves) = both(wrong);
    for (status, out) in halves {
        odd.has(status, 0x0F, "a new set")?;
        odd.has(status, 0x0F, "it is still new")?;
        odd.values(out);
        odd.has(status, 0, "it was read")?;
    }
    Ok(())
}

fn status_lost(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut odd, halves) = both(wrong);
    odd.passes(100 * MS);
    for (status, out) in halves {
        odd.has(status, 0xFF, "two sets")?;
        odd.values(out);
        odd.has(status, 0, "it was read")?;
    }
    Ok(())
}

/// The choice: the read of the upper register of a direction, and the bits for all with the last one.
fn status_read(wrong: Option<Wrong>) -> Result<(), String> {
    for order in [
        [
            (0, 0xFF),
            (1, 0xEE),
            (4, 0xEE),
            (5, 0xAA),
            (2, 0xAA),
            (3, 0),
        ],
        [
            (3, 0xDD),
            (2, 0xDD),
            (5, 0x99),
            (4, 0x99),
            (0, 0x99),
            (1, 0),
        ],
    ] {
        let (mut odd, halves) = both(wrong);
        odd.passes(100 * MS);
        for (status, out) in halves {
            for (place, wanted) in order {
                odd.get(out + place);
                odd.has(status, wanted, &format!("byte {place} was read"))?;
            }
        }
    }
    Ok(())
}

fn whole(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut odd, halves) = both(wrong);
    odd.sets(&[(CONTROL4, 0x80), (field::CONFIG_C, 0x10)]);
    for (_, out) in halves {
        for first in [0, 1] {
            odd.around = LIES;
            odd.passes(100 * MS);
            let old = odd.values(out);
            let half = odd.get(out + 4 + first);
            odd.around = Surroundings {
                acceleration: [100, 100, -900],
                field: [100, 100, -900],
                ..LIES
            };
            odd.passes(300 * MS);
            let other = odd.get(out + 5 - first);
            let seen = if first == 0 {
                [half, other]
            } else {
                [other, half]
            };
            held(i16::from_le_bytes(seen) == old[2], || {
                format!("{out:#x}: {seen:x?} of {old:x?}")
            })?;
            let new = odd.values(out);
            held(new[2] < 0 && new[0] > 0, || {
                format!("{out:#x}: the next one is {new:x?}")
            })?;
        }
    }
    Ok(())
}

fn whole_not(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = runs(wrong);
    odd.get(OUT + 4);
    odd.feels([0, 0, -1000]);
    odd.passes(10 * MS);
    odd.has(OUT + 5, 0xC0, "the upper byte of the new value")
}

/// The choice: 400 thousandths of g up or down, and 200 thousandths of a gauss.
fn self_test(wrong: Option<Wrong>) -> Result<(), String> {
    for (four, wanted) in [(2, 0x1980), (4, -0x19C0), (6, 0)] {
        let mut odd = Odd::new(wrong, LIES);
        odd.feels([0; 3]);
        odd.sets(&[(CONTROL4, four), (CONTROL1, HUNDRED)]);
        odd.passes(2 * MS);
        odd.gives(OUT, [wanted; 3], &format!("{four:#x}"))?;
        // The steps are 3.9 thousandths of g. The table allows 17 to 360 of them.
        held(
            four == 6 || (17..=360).contains(&(wanted.abs() >> 6)),
            || "too much".to_owned(),
        )?;
    }
    let mut odd = Odd::new(wrong, LIES);
    odd.around.field = [0; 3];
    odd.sets(&[(field::CONFIG_C, 2), (field::CONFIG_A, 0)]);
    odd.passes(10 * MS);
    odd.gives(field::OUT, [133; 3], "the field")
}

/// The temperatures of a sensor whose thermometer is on, in quarters of a degree.
fn temperatures(odd: &mut Odd, quarters: &[i32]) -> Vec<i8> {
    odd.sets(&[
        (TEMPERATURE_CONTROL, 0xC0),
        (CONTROL4, 0x80),
        (CONTROL1, HUNDRED),
    ]);
    let mut all = Vec::new();
    for quarter in quarters {
        odd.around.temperature = *quarter;
        odd.passes(10 * MS);
        all.push(odd.get(TEMPERATURE) as i8);
    }
    all
}

fn temperature(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = Odd::new(wrong, LIES);
    let found = temperatures(&mut odd, &[100, 180, 20, 104]);
    let [zero, warm, cold, one] = found[..] else {
        return Err("four".to_owned());
    };
    held(
        (warm - zero, zero - cold, one - zero) == (20, 20, 1),
        || format!("{found:?}"),
    )?;
    odd.has(TEMPERATURE - 1, 0, "the lower byte")?;
    let mut odd = runs(wrong);
    odd.has(TEMPERATURE, 0, "the thermometer is off")
}

/// The choice: 25 degrees.
fn temperature_zero(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = Odd::new(wrong, LIES);
    let found = temperatures(&mut odd, &[100, 99, 104, 2000, -2000]);
    held(found == [0, -1, 1, 127, -128], || format!("{found:?}"))
}

fn temperature_status(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = Odd::new(wrong, LIES);
    temperatures(&mut odd, &[100]);
    odd.has(STATUS_AUX, 0, "it was read")?;
    odd.passes(10 * MS);
    odd.has(STATUS_AUX, 4, "a new one")?;
    odd.passes(10 * MS);
    odd.has(STATUS_AUX, 0x44, "one was lost")?;
    odd.get(TEMPERATURE);
    odd.has(STATUS_AUX, 0, "it was read")
}

/// The choice: it reads 0.
fn counter(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = runs(wrong);
    odd.passes(50 * MS);
    odd.has(0x0E, 0, "the counter")
}

/// The choice: the bit reads 0 at once, and nothing else changes.
fn boot(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = runs(wrong);
    odd.sets(&[
        (CONTROL5, 0x8A),
        (0x32, 5),
        (field::OFFSET, 7),
        (field::CONFIG_A, 0x4C),
    ]);
    odd.has(CONTROL5, 0x0A, "BOOT")?;
    odd.has(CONTROL1, HUNDRED, "the rate")?;
    odd.has(0x32, 5, "a threshold")?;
    odd.has(field::CONFIG_A, 0x0C, "REBOOT")?;
    odd.has(field::OFFSET, 7, "an offset")
}

/// The choice: the filter lets everything through.
fn filter(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = runs(wrong);
    odd.sets(&[(0x21, 0xFF), (0x26, 0x11)]);
    odd.passes(100 * MS);
    odd.gives(OUT, [0, 0, 0x4000], "a sensor that lies still")
}

/// The choice: a click is never found.
fn click(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = runs(wrong);
    odd.sets(&[(0x38, 0x3F), (0x3A, 1), (0x3B, 0x7F), (CONTROL3, 0x80)]);
    for n in 0..20 {
        odd.feels([1900 * (n % 2), 0, 1000]);
        odd.passes(10 * MS);
    }
    odd.has(0x39, 0, "after ten knocks")?;
    odd.calls(false, "after ten knocks")
}

/// The choice: the sensor never sleeps.
fn sleep(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = runs(wrong);
    odd.sets(&[(0x3E, 0x7F), (0x3F, 1)]);
    odd.passes(450 * MS);
    odd.values(OUT);
    let first = odd.waits(STATUS, 20_000);
    held(first.is_some_and(|first| first <= 10_000), || {
        format!("the next set after {first:?} us")
    })
}

/// A sensor with its buffer on, and the values 100, 200 … along X in its sets. It is just after the first one.
fn buffered(wrong: Option<Wrong>, control: u8, sets: i32) -> Odd {
    let mut odd = Odd::new(wrong, LIES);
    odd.sets(&[
        (CONTROL5, 0x40),
        (BUFFER_CONTROL, control),
        (CONTROL1, HUNDRED),
    ]);
    odd.feels([16, 0, 0]);
    odd.passes(1600 * US);
    more(&mut odd, 2..=sets);
    odd
}

/// Some sets more, by their numbers. The value along X is that number, in steps of 16 thousandths of g: of 262 and a bit.
fn more(odd: &mut Odd, numbers: std::ops::RangeInclusive<i32>) {
    for n in numbers {
        odd.feels([16 * n, 0, 0]);
        odd.passes(10 * MS);
    }
}

/// Which set stands in the output registers now.
fn number(odd: &mut Odd) -> i16 {
    let [x, ..] = odd.values(OUT);
    (x + 131) / 262
}

fn buffer(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = buffered(wrong, 0x40, 40);
    let found: Vec<_> = (0..32).map(|_| number(&mut odd)).collect();
    held(found.iter().copied().eq(1..=32), || format!("{found:?}"))?;
    // It has stopped, until the mode is another one.
    more(&mut odd, 50..=52);
    odd.has(BUFFER_STATE, 0x20, "it has stopped")?;
    odd.set(BUFFER_CONTROL, 0);
    odd.set(BUFFER_CONTROL, 0x40);
    more(&mut odd, 53..=54);
    let found = [number(&mut odd), number(&mut odd)];
    held(found == [53, 54], || format!("{found:?} after the mode 0"))
}

fn buffer_off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = buffered(wrong, 0x40, 5);
    odd.set(BUFFER_CONTROL, 0);
    odd.has(BUFFER_STATE, 0x20, "it was emptied")?;
    more(&mut odd, 7..=8);
    odd.has(BUFFER_STATE, 0x20, "it is not in use")?;
    let found = number(&mut odd);
    held(found == 8, || format!("the last set is {found}"))
}

fn buffer_stream(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = buffered(wrong, 0x80, 40);
    let found: Vec<_> = (0..32).map(|_| number(&mut odd)).collect();
    held(found.iter().copied().eq(9..=40), || format!("{found:?}"))
}

fn buffer_trigger(wrong: Option<Wrong>) -> Result<(), String> {
    for (control, pin) in [(0xC0, (CONTROL3, 0x40)), (0xE0, (CONTROL6, 0x40))] {
        let mut odd = Odd::new(wrong, LIES);
        // The first generator is active with more than 640 thousandths of g along X, and keeps it.
        odd.sets(&[
            (WATCH, 2),
            (WATCH + 2, 40),
            pin,
            (CONTROL5, 0x48),
            (BUFFER_CONTROL, control),
        ]);
        odd.set(CONTROL1, HUNDRED);
        more(&mut odd, 1..=36);
        odd.has(BUFFER_STATE, 0xDF, "it is full")?;
        more(&mut odd, 41..=60);
        let first = number(&mut odd);
        held((5..=10).contains(&first), || {
            format!("{control:#x}: the oldest set is {first}")
        })?;
        // Without the interrupt it goes on.
        odd.set(WATCH, 0);
        odd.get(WATCH + 1);
        more(&mut odd, 10..=20);
        let next = number(&mut odd);
        held(next > first + 5, || {
            format!("{control:#x}: the oldest set is still {next}")
        })?;
    }
    Ok(())
}

fn buffer_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = buffered(wrong, 0x80, 3);
    let found = [number(&mut odd), number(&mut odd), number(&mut odd)];
    held(found == [1, 2, 3], || format!("{found:?}"))
}

/// The choice: the read of the last register, 0x2d.
fn buffer_next(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = buffered(wrong, 0x5F, 3);
    for (place, wanted) in [(0, 3), (1, 3), (2, 3), (3, 3), (4, 3), (5, 2)] {
        odd.get(OUT + place);
        odd.has(BUFFER_STATE, wanted, &format!("byte {place} was read"))?;
    }
    Ok(())
}

fn buffer_round(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = buffered(wrong, 0x40, 4);
    let bytes = read(&mut odd, ACCELERATION, OUT | 0x80, 24);
    let found: Vec<_> = bytes.chunks(6).map(|set| set[1] + (set[0] >> 7)).collect();
    held(found == [1, 2, 3, 4], || format!("{bytes:x?}"))?;
    // Without the buffer, the next register follows.
    let mut odd = runs(wrong);
    odd.set(BUFFER_CONTROL, 0x15);
    let bytes = read(&mut odd, ACCELERATION, OUT_LAST | 0x80, 2);
    held(bytes[1] == 0x15, || format!("{bytes:x?}"))
}

fn buffer_count(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = buffered(wrong, 0x5F, 1);
    for n in 2..=31 {
        odd.has(BUFFER_STATE, n - 1, "the sets that wait")?;
        more(&mut odd, n.into()..=n.into());
    }
    more(&mut odd, 32..=32);
    let full = odd.get(BUFFER_STATE);
    held(full >> 5 & 3 == 2, || format!("32 sets: {full:#x}"))?;
    number(&mut odd);
    odd.has(BUFFER_STATE, 31, "one was read")?;
    for _ in 0..31 {
        number(&mut odd);
    }
    odd.has(BUFFER_STATE, 0x20, "all were read")
}

/// The choice: 31.
fn buffer_count_full(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = buffered(wrong, 0x40, 32);
    odd.has(BUFFER_STATE, 0xDF, "32 sets")
}

/// The choice: one set more than the number.
fn watermark(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = buffered(wrong, 0x43, 2);
    odd.set(CONTROL3, 4);
    for (n, wanted) in [(3, 3), (4, 0x84), (5, 0x85)] {
        more(&mut odd, n..=n);
        odd.has(BUFFER_STATE, wanted, &format!("{n} sets"))?;
        odd.calls(wanted > 0x80, &format!("{n} sets"))?;
    }
    number(&mut odd);
    odd.has(BUFFER_STATE, 0x84, "four are left")?;
    number(&mut odd);
    odd.has(BUFFER_STATE, 3, "three are left")
}

/// The choice: the last set again.
fn buffer_empty(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = buffered(wrong, 0x40, 2);
    let found = [0; 4].map(|_| number(&mut odd));
    held(found == [1, 2, 2, 2], || format!("{found:?}"))
}

/// The first generator with this configuration and a threshold of 512 thousandths of g, and its pin.
fn watching(wrong: Option<Wrong>, config: u8) -> Odd {
    let mut odd = Odd::new(wrong, LIES);
    odd.feels([0; 3]);
    odd.sets(&[
        (WATCH, config),
        (WATCH + 2, 32),
        (CONTROL3, 0x40),
        (CONTROL1, HUNDRED),
    ]);
    odd.passes(1600 * US);
    odd
}

/// The sensor feels this for a set. Whether the generator is active then.
fn felt(odd: &mut Odd, acceleration: [i32; 3]) -> bool {
    odd.feels(acceleration);
    odd.passes(10 * MS);
    odd.pins().0[0]
}

fn sees(odd: &mut Odd, table: &[([i32; 3], bool)], why: &str) -> Result<(), String> {
    for (acceleration, wanted) in table {
        let found = felt(odd, *acceleration);
        held(found == *wanted, || {
            format!("{why}, {acceleration:?}: {found}")
        })?;
    }
    Ok(())
}

const LOW: [i32; 3] = [100, 100, 100];

fn watch(wrong: Option<Wrong>) -> Result<(), String> {
    for axis in 0..3 {
        let mut high = LOW;
        high[axis] = 700;
        let mut odd = watching(wrong, 2 << (2 * axis));
        let others = [700, 700, 700].map(|x: i32| x);
        let mut others = others;
        others[axis] = 100;
        sees(
            &mut odd,
            &[(LOW, false), (high, true), (others, false)],
            "above",
        )?;
        let mut odd = watching(wrong, 1 << (2 * axis));
        sees(
            &mut odd,
            &[(LOW, true), (others, true), (high, false)],
            "below",
        )?;
    }
    // One of two is enough. Exactly the threshold is neither above nor below it.
    let mut odd = watching(wrong, 0x22);
    sees(
        &mut odd,
        &[
            ([700, 0, 0], true),
            ([0, 0, 700], true),
            ([0, 700, 0], false),
        ],
        "X or Z",
    )?;
    let mut odd = watching(wrong, 3);
    odd.sets(&[(CONTROL4, 0x20), (WATCH + 2, 125)]);
    let table = [
        ([7750, 0, 0], false),
        ([7800, 0, 0], true),
        ([7700, 0, 0], true),
    ];
    sees(&mut odd, &table, "at the threshold, 125 steps of 62")?;
    // The second generator works in the same way.
    let mut odd = watching(wrong, 0);
    odd.sets(&[(WATCH + 4, 8), (WATCH + 6, 32), (CONTROL3, 0x20)]);
    sees(
        &mut odd,
        &[([700, 0, 0], false), ([0, 700, 0], true)],
        "the second one",
    )
}

/// The choice: the sign does not count.
fn watch_sign(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = watching(wrong, 2);
    sees(
        &mut odd,
        &[([-700, 0, 0], true), ([-100, 0, 0], false)],
        "above",
    )
}

fn watch_all(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = watching(wrong, 0x86);
    let table = [
        ([700, 100, 0], true),
        ([700, 700, 0], false),
        ([100, 100, 0], false),
    ];
    sees(&mut odd, &table, "X above and Y below")?;
    let mut odd = watching(wrong, 0x80);
    sees(&mut odd, &[(LOW, false)], "nothing is enabled")
}

fn watch_step(wrong: Option<Wrong>) -> Result<(), String> {
    for (code, step) in [(0, 16), (1, 32), (2, 62), (3, 186)] {
        let mut odd = watching(wrong, 2);
        odd.sets(&[(CONTROL4, code << 4), (WATCH + 2, 120)]);
        let table = [
            ([120 * step - 60, 0, 0], false),
            ([120 * step + 60, 0, 0], true),
        ];
        sees(&mut odd, &table, &format!("120 steps of {step}"))?;
    }
    Ok(())
}

fn watch_duration(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = watching(wrong, 2);
    odd.set(WATCH + 3, 3);
    let (high, low) = ([700, 0, 0], [0; 3]);
    let table = [
        (high, false),
        (high, false),
        (high, false),
        (high, true),
        (low, false),
        (high, false),
    ];
    sees(&mut odd, &table, "three periods")
}

fn watch_position(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = watching(wrong, 0xE2);
    let table = [
        ([700, 0, 0], true),
        ([700, 0, 0], true),
        ([-700, 0, 0], false),
        ([0, 700, 0], false),
        ([0, 0, 700], true),
        ([0; 3], false),
    ];
    sees(&mut odd, &table, "X up or Z up")?;
    let mut odd = watching(wrong, 0xC1);
    sees(
        &mut odd,
        &[([700, 0, 0], false), ([-700, 0, 0], true), ([0; 3], false)],
        "X down",
    )?;
    let mut odd = watching(wrong, 0xC3);
    odd.sets(&[(CONTROL4, 0x20), (WATCH + 2, 125)]);
    let table = [
        ([7750, 0, 0], false),
        ([-7750, 0, 0], false),
        ([7800, 0, 0], true),
        ([-7800, 0, 0], true),
    ];
    sees(&mut odd, &table, "at the threshold, 125 steps of 62")
}

fn watch_movement(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = watching(wrong, 0x7F);
    let table = [
        ([700, 0, 0], true),
        ([700, 0, 0], false),
        ([0, 700, 0], true),
        ([0, 700, 0], false),
        ([0; 3], false),
        ([0, 700, 0], true),
    ];
    sees(&mut odd, &table, "every direction")
}

fn watch_flat(wrong: Option<Wrong>) -> Result<(), String> {
    for (n, bit) in [(0, 4), (4, 1)] {
        let mut odd = watching(wrong, 0);
        odd.sets(&[
            (WATCH + n, 0xFF),
            (WATCH + n + 2, 32),
            (CONTROL3, 0x40 >> (n / 4)),
        ]);
        sees(&mut odd, &[([0, 0, 700], true)], "six directions")?;
        odd.set(CONTROL5, bit);
        sees(
            &mut odd,
            &[([0, 0, 700], false), ([0, 700, 0], true)],
            "four directions",
        )?;
        odd.set(CONTROL5, 5 ^ bit);
        sees(&mut odd, &[([0, 0, 700], true)], "the bit of the other one")?;
    }
    Ok(())
}

fn watch_kept(wrong: Option<Wrong>) -> Result<(), String> {
    for (n, bit) in [(0, 8), (4, 2)] {
        let mut odd = watching(wrong, 0);
        odd.sets(&[
            (WATCH + n, 0x0A),
            (WATCH + n + 2, 32),
            (CONTROL3, 0x40 >> (n / 4)),
            (CONTROL5, bit),
        ]);
        let table = [
            ([700, 0, 0], true),
            ([0; 3], true),
            ([0, 700, 0], true),
            ([0; 3], true),
        ];
        sees(&mut odd, &table, "it is kept")?;
        odd.has(WATCH + n + 1, 0x42, "the first event")?;
        odd.calls(false, "it was read")?;
        odd.has(WATCH + n + 1, 0, "it was read")?;
        odd.set(CONTROL5, 10 ^ bit);
        sees(
            &mut odd,
            &[([700, 0, 0], true), ([0; 3], false)],
            "the bit of the other one",
        )?;
        sees(
            &mut odd,
            &[([700, 0, 0], true)],
            "a read changes nothing then",
        )?;
        odd.has(WATCH + n + 1, 0x42, "not kept")?;
        odd.has(WATCH + n + 1, 0x42, "not kept, and read again")?;
    }
    Ok(())
}

/// The choice: it is not shown.
fn watch_source(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = watching(wrong, 2);
    felt(&mut odd, [700, 700, 0]);
    odd.has(WATCH + 1, 0x42, "X alone is enabled")
}

fn pin_1(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = watching(wrong, 2);
    odd.sets(&[(CONTROL3, 0), (WATCH + 4, 8), (WATCH + 6, 32)]);
    for (control, first, second) in [
        (0, false, false),
        (0x40, true, false),
        (0x20, false, true),
        (0x60, true, true),
    ] {
        odd.set(CONTROL3, control);
        let table = [([700, 0, 0], first), ([0, 700, 0], second), ([0; 3], false)];
        sees(&mut odd, &table, &format!("{control:#x}"))?;
    }
    // A new set, until it is read.
    odd.set(CONTROL3, 0x10);
    odd.passes(10 * MS);
    odd.calls(true, "a new set")?;
    odd.values(OUT);
    odd.calls(false, "it was read")?;
    // The buffer.
    for (control, sets, wanted) in [(4, 3, false), (4, 4, true), (2, 31, false), (2, 32, true)] {
        let mut odd = buffered(wrong, 0x43, sets);
        odd.set(CONTROL3, control);
        odd.calls(wanted, &format!("{control:#x} with {sets} sets"))?;
    }
    Ok(())
}

fn pin_2(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = watching(wrong, 2);
    odd.sets(&[(CONTROL3, 0x10), (WATCH + 4, 8), (WATCH + 6, 32)]);
    for (control, first, second) in [
        (0, false, false),
        (0x40, true, false),
        (0x20, false, true),
        (0x60, true, true),
    ] {
        odd.set(CONTROL6, control);
        for (acceleration, wanted) in [([700, 0, 0], first), ([0, 700, 0], second), ([0; 3], false)]
        {
            felt(&mut odd, acceleration);
            odd.shows(
                ([true, wanted], None),
                &format!("{control:#x}, {acceleration:?}"),
            )?;
        }
    }
    Ok(())
}

fn pin_sense(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = watching(wrong, 2);
    for (control, active) in [(0x40, true), (0x42, false)] {
        odd.set(CONTROL6, control);
        felt(&mut odd, [0; 3]);
        odd.shows(([!active; 2], None), "at rest")?;
        felt(&mut odd, [700, 0, 0]);
        odd.shows(([active; 2], None), "active")?;
    }
    Ok(())
}

/// The choice: both do the same.
fn pin_ready(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = runs(wrong);
    for control in [0x10, 8] {
        odd.set(CONTROL3, control);
        odd.calls(true, "a new set")?;
    }
    odd.values(OUT);
    odd.calls(false, "it was read")
}

/// The field alone, with these values in thousandths of a gauss.
fn magnet(wrong: Option<Wrong>, field: [i32; 3]) -> Odd {
    let mut odd = Odd::new(wrong, LIES);
    odd.around.field = field;
    odd
}

fn field_mode(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = magnet(wrong, [150; 3]);
    odd.set(field::CONFIG_A, 0x0D);
    odd.comes(field::STATUS, 9400, "one set")?;
    odd.has(field::CONFIG_A, 0x0F, "it is idle again")?;
    odd.passes(1000 * MS);
    odd.has(field::STATUS, 0, "no other one")?;
    odd.set(field::CONFIG_A, 0x0C);
    odd.comes(field::STATUS, 9400, "one after the other")?;
    odd.comes(field::STATUS, 10_000, "one after the other")?;
    for idle in [0x0E, 0x0F] {
        odd.set(field::CONFIG_A, idle);
        odd.passes(1000 * MS);
        odd.has(field::STATUS, 0, "idle")?;
    }
    Ok(())
}

fn field_rate(wrong: Option<Wrong>) -> Result<(), String> {
    for (code, period) in [(0, 100_000), (1, 50_000), (2, 20_000), (3, 10_000)] {
        let mut odd = magnet(wrong, [0; 3]);
        odd.set(field::CONFIG_A, code << 2);
        odd.comes(field::STATUS, 9400, "the first set")?;
        odd.comes(field::STATUS, period, &format!("rate {code}"))?;
        odd.comes(field::STATUS, period, &format!("rate {code} once more"))?;
    }
    Ok(())
}

fn field_start(wrong: Option<Wrong>) -> Result<(), String> {
    for (a, b, time) in [
        (0, 0, 9400),
        (0x10, 0, 6400),
        (0x0C, 2, 19_400),
        (0x18, 2, 26_400),
        (0x11, 0, 6400),
    ] {
        let mut odd = magnet(wrong, [0; 3]);
        odd.sets(&[(field::CONFIG_B, b), (field::CONFIG_A, a)]);
        odd.comes(field::STATUS, time, &format!("{a:#x} {b:#x}"))?;
    }
    // Another rate or another power begins a period, and the same value once more changes nothing.
    let mut odd = magnet(wrong, [0; 3]);
    odd.set(field::CONFIG_A, 0x0C);
    odd.comes(field::STATUS, 9400, "the first set")?;
    odd.passes(4 * MS);
    odd.set(field::CONFIG_A, 0x08);
    odd.comes(field::STATUS, 20_000, "another rate")?;
    odd.passes(4 * MS);
    odd.set(field::CONFIG_A, 0x08);
    odd.comes(field::STATUS, 16_000, "the same rate")?;
    odd.passes(4 * MS);
    odd.set(field::CONFIG_A, 0x18);
    odd.comes(field::STATUS, 20_000, "less power")
}

fn field_scale(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = magnet(wrong, [1500, -300, 49_000]);
    odd.set(field::CONFIG_A, 0);
    odd.passes(10 * MS);
    odd.gives(field::OUT, [1000, -200, 32_666], "in steps of 1.5")
}

fn field_offset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = magnet(wrong, [1500, 1500, 1500]);
    write(
        &mut odd,
        FIELD,
        field::OFFSET | 0x80,
        &[0x2C, 0x01, 0x38, 0xFF, 0xE8, 0x03],
    );
    odd.set(field::CONFIG_A, 0);
    odd.passes(10 * MS);
    odd.gives(
        field::OUT,
        [700, 1200, 0],
        "300, -200 and 1000 are subtracted",
    )
}

fn field_bytes(wrong: Option<Wrong>) -> Result<(), String> {
    for (config, wanted) in [(0, [0xE8, 3]), (8, [3, 0xE8])] {
        let mut odd = magnet(wrong, [1500, 0, 0]);
        odd.sets(&[(field::CONFIG_C, config), (field::CONFIG_A, 0)]);
        odd.passes(10 * MS);
        let found = read(&mut odd, FIELD, field::OUT | 0x80, 2);
        held(found == wanted, || format!("{config}: {found:x?}"))?;
    }
    Ok(())
}

fn field_forget(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = magnet(wrong, [900; 3]);
    let places = [
        field::OFFSET,
        field::OFFSET + 5,
        field::CONFIG_B,
        field::CONFIG_C,
        field::THRESHOLD,
    ];
    for place in places {
        odd.set(place, 0x0B);
    }
    odd.sets(&[(field::INTERRUPT_CONTROL, 7), (field::CONFIG_A, 0x0C)]);
    odd.passes(100 * MS);
    odd.values(field::OUT);
    odd.set(field::CONFIG_A, 0x2C);
    for place in places {
        odd.has(place, 0, "it was told to forget")?;
    }
    odd.has(field::INTERRUPT_CONTROL, 0xE0, "it was told to forget")?;
    odd.has(field::CONFIG_A, 3, "it was told to forget")?;
    odd.has(field::INTERRUPT_SOURCE, 1, "no interrupt is left")?;
    odd.has(field::WHO, 0x40, "its name")?;
    odd.passes(1000 * MS);
    odd.has(field::STATUS, 0, "it is idle")
}

fn field_deaf(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = magnet(wrong, [0; 3]);
    odd.set(field::CONFIG_C, 0x20);
    start(&mut odd);
    let answers = send(&mut odd, FIELD << 1);
    stop(&mut odd);
    held(!answers, || "it still answers".to_owned())?;
    odd.has(WHO, 0x33, "the other half answers")
}

/// The field with a threshold of 300 thousandths of a gauss, and its interrupt.
fn compared(wrong: Option<Wrong>, control: u8, field: [i32; 3]) -> Odd {
    let mut odd = magnet(wrong, field);
    odd.sets(&[
        (field::THRESHOLD, 200),
        (field::INTERRUPT_CONTROL, control),
        (field::CONFIG_A, 0x0C),
    ]);
    odd.passes(9400 * US);
    odd
}

fn field_watch(wrong: Option<Wrong>) -> Result<(), String> {
    for (control, felt, wanted) in [
        (0xE5, [450, 450, -450], 0xC5),
        (0xE5, [-450, -450, 450], 0x39),
        (0xE5, [300, -300, 0], 0),
        (0xE5, [302, -302, 0], 0x89),
        (0x85, [450, 450, 450], 0x81),
        (0x45, [450, 450, 450], 0x41),
        (0x25, [450, -450, -450], 0x05),
        (0xE4, [450, 450, 450], 0),
    ] {
        let mut odd = compared(wrong, control, felt);
        odd.has(
            field::INTERRUPT_SOURCE,
            wanted,
            &format!("{control:#x} {felt:?}"),
        )?;
    }
    // The upper byte of the threshold, and the end of an interrupt that is not kept.
    let mut odd = compared(wrong, 0xE5, [450; 3]);
    odd.set(field::THRESHOLD + 1, 1);
    odd.passes(10 * MS);
    odd.has(field::INTERRUPT_SOURCE, 0, "456 steps")?;
    odd.set(field::THRESHOLD + 1, 0);
    odd.passes(10 * MS);
    odd.set(field::INTERRUPT_CONTROL, 0xE4);
    odd.has(field::INTERRUPT_SOURCE, 0, "it was switched off")
}

fn field_watch_offset(wrong: Option<Wrong>) -> Result<(), String> {
    for (config, wanted) in [(0, 0x81), (8, 0)] {
        let mut odd = magnet(wrong, [450, 0, 0]);
        odd.sets(&[
            (field::OFFSET, 200),
            (field::CONFIG_B, config),
            (field::THRESHOLD, 200),
        ]);
        odd.sets(&[(field::INTERRUPT_CONTROL, 0xE5), (field::CONFIG_A, 0x0C)]);
        odd.passes(10 * MS);
        odd.has(
            field::INTERRUPT_SOURCE,
            wanted,
            &format!("300 steps, 200 taken away, {config}"),
        )?;
    }
    Ok(())
}

fn field_watch_kept(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = compared(wrong, 0xE7, [450, 0, 0]);
    odd.around.field = [0, 450, 0];
    odd.passes(30 * MS);
    odd.around.field = [0; 3];
    odd.passes(30 * MS);
    odd.has(field::INTERRUPT_SOURCE, 0x81, "the first one is kept")?;
    odd.has(field::INTERRUPT_SOURCE, 0, "it was read")?;
    // Not kept: a read changes nothing, and the next set does.
    let mut odd = compared(wrong, 0xE5, [450, 0, 0]);
    odd.has(field::INTERRUPT_SOURCE, 0x81, "not kept")?;
    odd.has(field::INTERRUPT_SOURCE, 0x81, "not kept, and read again")?;
    odd.around.field = [0; 3];
    odd.passes(10 * MS);
    odd.has(field::INTERRUPT_SOURCE, 0, "it is over")
}

fn field_watch_sense(wrong: Option<Wrong>) -> Result<(), String> {
    for (control, rests, active) in [(0xE1, 1, 0), (0xE5, 0, 1)] {
        let mut odd = compared(wrong, control, [0; 3]);
        odd.has(field::INTERRUPT_SOURCE, rests, "no interrupt")?;
        odd.around.field = [450, 0, 0];
        odd.passes(10 * MS);
        odd.has(field::INTERRUPT_SOURCE, 0x80 | active, "an interrupt")?;
    }
    Ok(())
}

/// The choice: a field beyond the range.
fn field_overflow(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = compared(wrong, 0xE4, [0; 3]);
    odd.has(field::INTERRUPT_SOURCE, 0, "a field in the range")?;
    odd.around.field = [0, 50_000, 0];
    odd.passes(10 * MS);
    odd.around.field = [0; 3];
    odd.passes(10 * MS);
    odd.has(field::INTERRUPT_SOURCE, 2, "it was beyond the range")?;
    odd.has(field::INTERRUPT_SOURCE, 0, "it was read")
}

fn field_pin(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = compared(wrong, 0xE5, [0; 3]);
    odd.set(field::CONFIG_C, 1);
    odd.shows(([false; 2], Some(true)), "a new set")?;
    odd.values(field::OUT);
    odd.shows(([false; 2], Some(false)), "it was read")?;
    for config in [0x40, 0x41] {
        odd.set(field::CONFIG_C, config);
        odd.around.field = [0; 3];
        odd.passes(10 * MS);
        odd.shows(([false; 2], Some(false)), "no interrupt")?;
        odd.around.field = [450; 3];
        odd.passes(10 * MS);
        odd.shows(([false; 2], Some(true)), "an interrupt")?;
    }
    odd.set(field::INTERRUPT_CONTROL, 0xE1);
    odd.shows(([false; 2], Some(false)), "the other sense")
}

/// The choice: the sensor does not drive it.
fn field_pin_off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut odd = compared(wrong, 0xE5, [450; 3]);
    odd.shows(([false; 2], None), "without a use")
}

/// The choice: they change nothing in a value.
fn field_quality(wrong: Option<Wrong>) -> Result<(), String> {
    for (a, b) in [(0x0C, 0), (0x9C, 0), (0x0C, 0x17)] {
        let mut odd = magnet(wrong, [900, -900, 300]);
        odd.sets(&[(field::CONFIG_B, b), (field::CONFIG_A, a)]);
        odd.passes(50 * MS);
        odd.gives(field::OUT, [600, -600, 200], &format!("{a:#x} {b:#x}"))?;
    }
    Ok(())
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract = include_str!("../../../../profiles/lsm303agr-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}

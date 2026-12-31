//! The cache's contract checks, realized (`MCU-RP2350.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::rp2040_bus`] has the rules that all devices of the chip
//! share, and [`wrong`] has the caches that each break one of the contract's obligations.
//!
//! Where the data sheet leaves a point open, the examination holds the model to its own choice, which is not a
//! fact about the chip: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::rp2040_bus::tests::Fault;
use crate::rp2040_bus::PLACE;

mod wrong;
use wrong::{Port, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-XIP2-MAP-POS",
        obligation: "OB-XIP2-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-XIP2-MAP-NEG",
        obligation: "OB-XIP2-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-XIP2-ALIAS-POS",
        obligation: "OB-XIP2-ALIAS",
        evidence: Evidence::Keeps(alias),
    },
    ContractCheck {
        id: "CHK-XIP2-ALIAS-NEG",
        obligation: "OB-XIP2-ALIAS",
        evidence: Evidence::Refuses(alias, Wrong::Bus(Fault::PlacesExchanged)),
    },
    ContractCheck {
        id: "CHK-XIP2-ALIAS-READ-POS",
        obligation: "OB-XIP2-ALIAS-READ",
        evidence: Evidence::Keeps(alias_read),
    },
    ContractCheck {
        id: "CHK-XIP2-ALIAS-READ-NEG",
        obligation: "OB-XIP2-ALIAS-READ",
        evidence: Evidence::Refuses(alias_read, Wrong::Bus(Fault::OtherPlacesReadZero)),
    },
    ContractCheck {
        id: "CHK-XIP2-NARROW-WRITE-POS",
        obligation: "OB-XIP2-NARROW-WRITE",
        evidence: Evidence::Keeps(narrow_write),
    },
    ContractCheck {
        id: "CHK-XIP2-NARROW-WRITE-NEG",
        obligation: "OB-XIP2-NARROW-WRITE",
        evidence: Evidence::Refuses(narrow_write, Wrong::Bus(Fault::NarrowWritesItsBytes)),
    },
    ContractCheck {
        id: "CHK-XIP2-NARROW-READ-POS",
        obligation: "OB-XIP2-NARROW-READ",
        evidence: Evidence::Keeps(narrow_read),
    },
    ContractCheck {
        id: "CHK-XIP2-NARROW-READ-NEG",
        obligation: "OB-XIP2-NARROW-READ",
        evidence: Evidence::Refuses(narrow_read, Wrong::Bus(Fault::NarrowReadsTheLowest)),
    },
    ContractCheck {
        id: "CHK-XIP2-ACCESS-OTHER-POS",
        obligation: "OB-XIP2-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-XIP2-ACCESS-OTHER-NEG",
        obligation: "OB-XIP2-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-XIP2-RESERVED-POS",
        obligation: "OB-XIP2-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-XIP2-RESERVED-NEG",
        obligation: "OB-XIP2-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-XIP2-RESERVED-BITS-POS",
        obligation: "OB-XIP2-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-XIP2-RESERVED-BITS-NEG",
        obligation: "OB-XIP2-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-XIP2-READ-ONLY-POS",
        obligation: "OB-XIP2-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-XIP2-READ-ONLY-NEG",
        obligation: "OB-XIP2-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-XIP2-WINDOWS-POS",
        obligation: "OB-XIP2-WINDOWS",
        evidence: Evidence::Keeps(windows),
    },
    ContractCheck {
        id: "CHK-XIP2-WINDOWS-NEG",
        obligation: "OB-XIP2-WINDOWS",
        evidence: Evidence::Refuses(windows, Wrong::UncachedIsCached),
    },
    ContractCheck {
        id: "CHK-XIP2-SIZE-POS",
        obligation: "OB-XIP2-SIZE",
        evidence: Evidence::Keeps(size),
    },
    ContractCheck {
        id: "CHK-XIP2-SIZE-NEG",
        obligation: "OB-XIP2-SIZE",
        evidence: Evidence::Refuses(size, Wrong::HalfTheSets),
    },
    ContractCheck {
        id: "CHK-XIP2-HIT-POS",
        obligation: "OB-XIP2-HIT",
        evidence: Evidence::Keeps(hit),
    },
    ContractCheck {
        id: "CHK-XIP2-HIT-NEG",
        obligation: "OB-XIP2-HIT",
        evidence: Evidence::Refuses(hit, Wrong::NeverHits),
    },
    ContractCheck {
        id: "CHK-XIP2-FILL-POS",
        obligation: "OB-XIP2-FILL",
        evidence: Evidence::Keeps(fill),
    },
    ContractCheck {
        id: "CHK-XIP2-FILL-NEG",
        obligation: "OB-XIP2-FILL",
        evidence: Evidence::Refuses(fill, Wrong::FillsOneWord),
    },
    ContractCheck {
        id: "CHK-XIP2-UNCACHED-POS",
        obligation: "OB-XIP2-UNCACHED",
        evidence: Evidence::Keeps(uncached),
    },
    ContractCheck {
        id: "CHK-XIP2-UNCACHED-NEG",
        obligation: "OB-XIP2-UNCACHED",
        evidence: Evidence::Refuses(uncached, Wrong::UncachedFills),
    },
    ContractCheck {
        id: "CHK-XIP2-UNTRANSLATED-POS",
        obligation: "OB-XIP2-UNTRANSLATED",
        evidence: Evidence::Keeps(untranslated),
    },
    ContractCheck {
        id: "CHK-XIP2-UNTRANSLATED-NEG",
        obligation: "OB-XIP2-UNTRANSLATED",
        evidence: Evidence::Refuses(untranslated, Wrong::TranslatesAll),
    },
    ContractCheck {
        id: "CHK-XIP2-UPPER-HALF-POS",
        obligation: "OB-XIP2-UPPER-HALF",
        evidence: Evidence::Keeps(upper_half),
    },
    ContractCheck {
        id: "CHK-XIP2-UPPER-HALF-NEG",
        obligation: "OB-XIP2-UPPER-HALF",
        evidence: Evidence::Refuses(upper_half, Wrong::UpperHalfIsRead),
    },
    ContractCheck {
        id: "CHK-XIP2-WRITE-POS",
        obligation: "OB-XIP2-WRITE",
        evidence: Evidence::Keeps(write),
    },
    ContractCheck {
        id: "CHK-XIP2-WRITE-NEG",
        obligation: "OB-XIP2-WRITE",
        evidence: Evidence::Refuses(write, Wrong::WritesThrough),
    },
    ContractCheck {
        id: "CHK-XIP2-NOT-WRITABLE-POS",
        obligation: "OB-XIP2-NOT-WRITABLE",
        evidence: Evidence::Keeps(not_writable),
    },
    ContractCheck {
        id: "CHK-XIP2-NOT-WRITABLE-NEG",
        obligation: "OB-XIP2-NOT-WRITABLE",
        evidence: Evidence::Refuses(not_writable, Wrong::WritesReadOnly),
    },
    ContractCheck {
        id: "CHK-XIP2-WRITE-UNCACHED-POS",
        obligation: "OB-XIP2-WRITE-UNCACHED",
        evidence: Evidence::Keeps(write_uncached),
    },
    ContractCheck {
        id: "CHK-XIP2-WRITE-UNCACHED-NEG",
        obligation: "OB-XIP2-WRITE-UNCACHED",
        evidence: Evidence::Refuses(write_uncached, Wrong::UncachedWritesHitToo),
    },
    ContractCheck {
        id: "CHK-XIP2-EVICT-POS",
        obligation: "OB-XIP2-EVICT",
        evidence: Evidence::Keeps(evict),
    },
    ContractCheck {
        id: "CHK-XIP2-EVICT-NEG",
        obligation: "OB-XIP2-EVICT",
        evidence: Evidence::Refuses(evict, Wrong::EvictionForgets),
    },
    ContractCheck {
        id: "CHK-XIP2-EVICT-RANDOM-POS",
        obligation: "OB-XIP2-EVICT-RANDOM",
        evidence: Evidence::Keeps(evict_random),
    },
    ContractCheck {
        id: "CHK-XIP2-EVICT-RANDOM-NEG",
        obligation: "OB-XIP2-EVICT-RANDOM",
        evidence: Evidence::Refuses(evict_random, Wrong::EvictsTheFirst),
    },
    ContractCheck {
        id: "CHK-XIP2-EVICT-ORDER-POS",
        obligation: "OB-XIP2-EVICT-ORDER",
        evidence: Evidence::Keeps(evict_order),
    },
    ContractCheck {
        id: "CHK-XIP2-EVICT-ORDER-NEG",
        obligation: "OB-XIP2-EVICT-ORDER",
        evidence: Evidence::Refuses(evict_order, Wrong::RunsDiffer),
    },
    ContractCheck {
        id: "CHK-XIP2-PINNED-POS",
        obligation: "OB-XIP2-PINNED",
        evidence: Evidence::Keeps(pinned),
    },
    ContractCheck {
        id: "CHK-XIP2-PINNED-NEG",
        obligation: "OB-XIP2-PINNED",
        evidence: Evidence::Refuses(pinned, Wrong::PinnedGivesWay),
    },
    ContractCheck {
        id: "CHK-XIP2-ENABLE-POS",
        obligation: "OB-XIP2-ENABLE",
        evidence: Evidence::Keeps(enable),
    },
    ContractCheck {
        id: "CHK-XIP2-ENABLE-NEG",
        obligation: "OB-XIP2-ENABLE",
        evidence: Evidence::Refuses(enable, Wrong::SideIsIgnored),
    },
    ContractCheck {
        id: "CHK-XIP2-SPLIT-POS",
        obligation: "OB-XIP2-SPLIT",
        evidence: Evidence::Keeps(split),
    },
    ContractCheck {
        id: "CHK-XIP2-SPLIT-NEG",
        obligation: "OB-XIP2-SPLIT",
        evidence: Evidence::Refuses(split, Wrong::SplitDoesNothing),
    },
    ContractCheck {
        id: "CHK-XIP2-CLOSED-UNCACHED-POS",
        obligation: "OB-XIP2-CLOSED-UNCACHED",
        evidence: Evidence::Keeps(closed_uncached),
    },
    ContractCheck {
        id: "CHK-XIP2-CLOSED-UNCACHED-NEG",
        obligation: "OB-XIP2-CLOSED-UNCACHED",
        evidence: Evidence::Refuses(closed_uncached, Wrong::UncachedIsOpen),
    },
    ContractCheck {
        id: "CHK-XIP2-CLOSED-UNTRANSLATED-POS",
        obligation: "OB-XIP2-CLOSED-UNTRANSLATED",
        evidence: Evidence::Keeps(closed_untranslated),
    },
    ContractCheck {
        id: "CHK-XIP2-CLOSED-UNTRANSLATED-NEG",
        obligation: "OB-XIP2-CLOSED-UNTRANSLATED",
        evidence: Evidence::Refuses(closed_untranslated, Wrong::UntranslatedIsOpen),
    },
    ContractCheck {
        id: "CHK-XIP2-MAINT-SIDE-POS",
        obligation: "OB-XIP2-MAINT-SIDE",
        evidence: Evidence::Keeps(maint_side),
    },
    ContractCheck {
        id: "CHK-XIP2-MAINT-SIDE-NEG",
        obligation: "OB-XIP2-MAINT-SIDE",
        evidence: Evidence::Refuses(maint_side, Wrong::AnyoneMaintains),
    },
    ContractCheck {
        id: "CHK-XIP2-INVALIDATE-POS",
        obligation: "OB-XIP2-INVALIDATE",
        evidence: Evidence::Keeps(invalidate),
    },
    ContractCheck {
        id: "CHK-XIP2-INVALIDATE-NEG",
        obligation: "OB-XIP2-INVALIDATE",
        evidence: Evidence::Refuses(invalidate, Wrong::InvalidateWritesBack),
    },
    ContractCheck {
        id: "CHK-XIP2-CLEAN-POS",
        obligation: "OB-XIP2-CLEAN",
        evidence: Evidence::Keeps(clean),
    },
    ContractCheck {
        id: "CHK-XIP2-CLEAN-NEG",
        obligation: "OB-XIP2-CLEAN",
        evidence: Evidence::Refuses(clean, Wrong::CleanForgets),
    },
    ContractCheck {
        id: "CHK-XIP2-CLEAN-TAG-POS",
        obligation: "OB-XIP2-CLEAN-TAG",
        evidence: Evidence::Keeps(clean_tag),
    },
    ContractCheck {
        id: "CHK-XIP2-CLEAN-TAG-NEG",
        obligation: "OB-XIP2-CLEAN-TAG",
        evidence: Evidence::Refuses(clean_tag, Wrong::CleanKeepsTheTag),
    },
    ContractCheck {
        id: "CHK-XIP2-PIN-POS",
        obligation: "OB-XIP2-PIN",
        evidence: Evidence::Keeps(pin),
    },
    ContractCheck {
        id: "CHK-XIP2-PIN-NEG",
        obligation: "OB-XIP2-PIN",
        evidence: Evidence::Refuses(pin, Wrong::PinLeavesTheOther),
    },
    ContractCheck {
        id: "CHK-XIP2-PIN-DATA-POS",
        obligation: "OB-XIP2-PIN-DATA",
        evidence: Evidence::Keeps(pin_data),
    },
    ContractCheck {
        id: "CHK-XIP2-PIN-DATA-NEG",
        obligation: "OB-XIP2-PIN-DATA",
        evidence: Evidence::Refuses(pin_data, Wrong::PinCopies),
    },
    ContractCheck {
        id: "CHK-XIP2-PIN-MEMORY-POS",
        obligation: "OB-XIP2-PIN-MEMORY",
        evidence: Evidence::Keeps(pin_memory),
    },
    ContractCheck {
        id: "CHK-XIP2-PIN-MEMORY-NEG",
        obligation: "OB-XIP2-PIN-MEMORY",
        evidence: Evidence::Refuses(pin_memory, Wrong::PinnedUpperIsReadOnly),
    },
    ContractCheck {
        id: "CHK-XIP2-MAINT-READ-POS",
        obligation: "OB-XIP2-MAINT-READ",
        evidence: Evidence::Keeps(maint_read),
    },
    ContractCheck {
        id: "CHK-XIP2-MAINT-READ-NEG",
        obligation: "OB-XIP2-MAINT-READ",
        evidence: Evidence::Refuses(maint_read, Wrong::MaintReadsOnes),
    },
    ContractCheck {
        id: "CHK-XIP2-MAINT-OTHER-POS",
        obligation: "OB-XIP2-MAINT-OTHER",
        evidence: Evidence::Keeps(maint_other),
    },
    ContractCheck {
        id: "CHK-XIP2-MAINT-OTHER-NEG",
        obligation: "OB-XIP2-MAINT-OTHER",
        evidence: Evidence::Refuses(maint_other, Wrong::OthersInvalidate),
    },
    ContractCheck {
        id: "CHK-XIP2-MAINT-OFF-POS",
        obligation: "OB-XIP2-MAINT-OFF",
        evidence: Evidence::Keeps(maint_off),
    },
    ContractCheck {
        id: "CHK-XIP2-MAINT-OFF-NEG",
        obligation: "OB-XIP2-MAINT-OFF",
        evidence: Evidence::Refuses(maint_off, Wrong::MaintNeedsEn),
    },
    ContractCheck {
        id: "CHK-XIP2-SPLIT-MAINT-POS",
        obligation: "OB-XIP2-SPLIT-MAINT",
        evidence: Evidence::Keeps(split_maint),
    },
    ContractCheck {
        id: "CHK-XIP2-SPLIT-MAINT-NEG",
        obligation: "OB-XIP2-SPLIT-MAINT",
        evidence: Evidence::Refuses(split_maint, Wrong::SplitMaintainsBoth),
    },
    ContractCheck {
        id: "CHK-XIP2-CLEAN-ERROR-POS",
        obligation: "OB-XIP2-CLEAN-ERROR",
        evidence: Evidence::Keeps(clean_error),
    },
    ContractCheck {
        id: "CHK-XIP2-CLEAN-ERROR-NEG",
        obligation: "OB-XIP2-CLEAN-ERROR",
        evidence: Evidence::Refuses(clean_error, Wrong::CleanErrorForgets),
    },
    ContractCheck {
        id: "CHK-XIP2-MEMORY-ERROR-POS",
        obligation: "OB-XIP2-MEMORY-ERROR",
        evidence: Evidence::Keeps(memory_error),
    },
    ContractCheck {
        id: "CHK-XIP2-MEMORY-ERROR-NEG",
        obligation: "OB-XIP2-MEMORY-ERROR",
        evidence: Evidence::Refuses(memory_error, Wrong::ErrorFillsZeros),
    },
    ContractCheck {
        id: "CHK-XIP2-HIT-TIME-POS",
        obligation: "OB-XIP2-HIT-TIME",
        evidence: Evidence::Keeps(hit_time),
    },
    ContractCheck {
        id: "CHK-XIP2-HIT-TIME-NEG",
        obligation: "OB-XIP2-HIT-TIME",
        evidence: Evidence::Refuses(hit_time, Wrong::HitsTakeTwo),
    },
    ContractCheck {
        id: "CHK-XIP2-MISS-TIME-POS",
        obligation: "OB-XIP2-MISS-TIME",
        evidence: Evidence::Keeps(miss_time),
    },
    ContractCheck {
        id: "CHK-XIP2-MISS-TIME-NEG",
        obligation: "OB-XIP2-MISS-TIME",
        evidence: Evidence::Refuses(miss_time, Wrong::MissesAreFree),
    },
    ContractCheck {
        id: "CHK-XIP2-BUSY-POS",
        obligation: "OB-XIP2-BUSY",
        evidence: Evidence::Keeps(busy),
    },
    ContractCheck {
        id: "CHK-XIP2-BUSY-NEG",
        obligation: "OB-XIP2-BUSY",
        evidence: Evidence::Refuses(busy, Wrong::TwoAtOnce),
    },
    ContractCheck {
        id: "CHK-XIP2-HIT-UNDER-MISS-POS",
        obligation: "OB-XIP2-HIT-UNDER-MISS",
        evidence: Evidence::Keeps(hit_under_miss),
    },
    ContractCheck {
        id: "CHK-XIP2-HIT-UNDER-MISS-NEG",
        obligation: "OB-XIP2-HIT-UNDER-MISS",
        evidence: Evidence::Refuses(hit_under_miss, Wrong::HitsWaitToo),
    },
    ContractCheck {
        id: "CHK-XIP2-POWER-DOWN-POS",
        obligation: "OB-XIP2-POWER-DOWN",
        evidence: Evidence::Keeps(power_down),
    },
    ContractCheck {
        id: "CHK-XIP2-POWER-DOWN-NEG",
        obligation: "OB-XIP2-POWER-DOWN",
        evidence: Evidence::Refuses(power_down, Wrong::EnabledWhileDown),
    },
    ContractCheck {
        id: "CHK-XIP2-POWER-KEEPS-POS",
        obligation: "OB-XIP2-POWER-KEEPS",
        evidence: Evidence::Keeps(power_keeps),
    },
    ContractCheck {
        id: "CHK-XIP2-POWER-KEEPS-NEG",
        obligation: "OB-XIP2-POWER-KEEPS",
        evidence: Evidence::Refuses(power_keeps, Wrong::DownForgets),
    },
    ContractCheck {
        id: "CHK-XIP2-CTRL-SIDE-POS",
        obligation: "OB-XIP2-CTRL-SIDE",
        evidence: Evidence::Keeps(ctrl_side),
    },
    ContractCheck {
        id: "CHK-XIP2-CTRL-SIDE-NEG",
        obligation: "OB-XIP2-CTRL-SIDE",
        evidence: Evidence::Refuses(ctrl_side, Wrong::AnyoneSwitches),
    },
    ContractCheck {
        id: "CHK-XIP2-COUNT-POS",
        obligation: "OB-XIP2-COUNT",
        evidence: Evidence::Keeps(count),
    },
    ContractCheck {
        id: "CHK-XIP2-COUNT-NEG",
        obligation: "OB-XIP2-COUNT",
        evidence: Evidence::Refuses(count, Wrong::CountsReadsOnly),
    },
    ContractCheck {
        id: "CHK-XIP2-COUNT-HIT-POS",
        obligation: "OB-XIP2-COUNT-HIT",
        evidence: Evidence::Keeps(count_hit),
    },
    ContractCheck {
        id: "CHK-XIP2-COUNT-HIT-NEG",
        obligation: "OB-XIP2-COUNT-HIT",
        evidence: Evidence::Refuses(count_hit, Wrong::CountsMissesToo),
    },
    ContractCheck {
        id: "CHK-XIP2-COUNT-OTHER-POS",
        obligation: "OB-XIP2-COUNT-OTHER",
        evidence: Evidence::Keeps(count_other),
    },
    ContractCheck {
        id: "CHK-XIP2-COUNT-OTHER-NEG",
        obligation: "OB-XIP2-COUNT-OTHER",
        evidence: Evidence::Refuses(count_other, Wrong::CountsMaintenance),
    },
    ContractCheck {
        id: "CHK-XIP2-COUNT-END-POS",
        obligation: "OB-XIP2-COUNT-END",
        evidence: Evidence::Keeps(count_end),
    },
    ContractCheck {
        id: "CHK-XIP2-COUNT-END-NEG",
        obligation: "OB-XIP2-COUNT-END",
        evidence: Evidence::Refuses(count_end, Wrong::CountersGoRound),
    },
    ContractCheck {
        id: "CHK-XIP2-COUNT-CLEAR-POS",
        obligation: "OB-XIP2-COUNT-CLEAR",
        evidence: Evidence::Keeps(count_clear),
    },
    ContractCheck {
        id: "CHK-XIP2-COUNT-CLEAR-NEG",
        obligation: "OB-XIP2-COUNT-CLEAR",
        evidence: Evidence::Refuses(count_clear, Wrong::CountersAreWritten),
    },
    ContractCheck {
        id: "CHK-XIP2-STREAM-POS",
        obligation: "OB-XIP2-STREAM",
        evidence: Evidence::Keeps(stream),
    },
    ContractCheck {
        id: "CHK-XIP2-STREAM-NEG",
        obligation: "OB-XIP2-STREAM",
        evidence: Evidence::Refuses(stream, Wrong::StreamOtherWord),
    },
    ContractCheck {
        id: "CHK-XIP2-STREAM-COUNT-POS",
        obligation: "OB-XIP2-STREAM-COUNT",
        evidence: Evidence::Keeps(stream_count),
    },
    ContractCheck {
        id: "CHK-XIP2-STREAM-COUNT-NEG",
        obligation: "OB-XIP2-STREAM-COUNT",
        evidence: Evidence::Refuses(stream_count, Wrong::AddressStays),
    },
    ContractCheck {
        id: "CHK-XIP2-STREAM-STOP-POS",
        obligation: "OB-XIP2-STREAM-STOP",
        evidence: Evidence::Keeps(stream_stop),
    },
    ContractCheck {
        id: "CHK-XIP2-STREAM-STOP-NEG",
        obligation: "OB-XIP2-STREAM-STOP",
        evidence: Evidence::Refuses(stream_stop, Wrong::TheLastOneStillComes),
    },
    ContractCheck {
        id: "CHK-XIP2-STREAM-CHANGE-POS",
        obligation: "OB-XIP2-STREAM-CHANGE",
        evidence: Evidence::Keeps(stream_change),
    },
    ContractCheck {
        id: "CHK-XIP2-STREAM-CHANGE-NEG",
        obligation: "OB-XIP2-STREAM-CHANGE",
        evidence: Evidence::Refuses(stream_change, Wrong::ChangeWaits),
    },
    ContractCheck {
        id: "CHK-XIP2-STREAM-PAUSE-POS",
        obligation: "OB-XIP2-STREAM-PAUSE",
        evidence: Evidence::Keeps(stream_pause),
    },
    ContractCheck {
        id: "CHK-XIP2-STREAM-PAUSE-NEG",
        obligation: "OB-XIP2-STREAM-PAUSE",
        evidence: Evidence::Refuses(stream_pause, Wrong::StreamNeverPauses),
    },
    ContractCheck {
        id: "CHK-XIP2-STREAM-WAIT-POS",
        obligation: "OB-XIP2-STREAM-WAIT",
        evidence: Evidence::Keeps(stream_wait),
    },
    ContractCheck {
        id: "CHK-XIP2-STREAM-WAIT-NEG",
        obligation: "OB-XIP2-STREAM-WAIT",
        evidence: Evidence::Refuses(stream_wait, Wrong::StreamIsPushedAside),
    },
    ContractCheck {
        id: "CHK-XIP2-STREAM-CACHE-POS",
        obligation: "OB-XIP2-STREAM-CACHE",
        evidence: Evidence::Keeps(stream_cache),
    },
    ContractCheck {
        id: "CHK-XIP2-STREAM-CACHE-NEG",
        obligation: "OB-XIP2-STREAM-CACHE",
        evidence: Evidence::Refuses(stream_cache, Wrong::StreamIsCounted),
    },
    ContractCheck {
        id: "CHK-XIP2-STREAM-ERROR-POS",
        obligation: "OB-XIP2-STREAM-ERROR",
        evidence: Evidence::Keeps(stream_error),
    },
    ContractCheck {
        id: "CHK-XIP2-STREAM-ERROR-NEG",
        obligation: "OB-XIP2-STREAM-ERROR",
        evidence: Evidence::Refuses(stream_error, Wrong::StreamErrorEnds),
    },
    ContractCheck {
        id: "CHK-XIP2-FIFO-POS",
        obligation: "OB-XIP2-FIFO",
        evidence: Evidence::Keeps(fifo),
    },
    ContractCheck {
        id: "CHK-XIP2-FIFO-NEG",
        obligation: "OB-XIP2-FIFO",
        evidence: Evidence::Refuses(fifo, Wrong::FlagsExchanged),
    },
    ContractCheck {
        id: "CHK-XIP2-FIFO-READ-POS",
        obligation: "OB-XIP2-FIFO-READ",
        evidence: Evidence::Keeps(fifo_read),
    },
    ContractCheck {
        id: "CHK-XIP2-FIFO-READ-NEG",
        obligation: "OB-XIP2-FIFO-READ",
        evidence: Evidence::Refuses(fifo_read, Wrong::ReadLeavesTheWord),
    },
    ContractCheck {
        id: "CHK-XIP2-FIFO-EMPTY-POS",
        obligation: "OB-XIP2-FIFO-EMPTY",
        evidence: Evidence::Keeps(fifo_empty),
    },
    ContractCheck {
        id: "CHK-XIP2-FIFO-EMPTY-NEG",
        obligation: "OB-XIP2-FIFO-EMPTY",
        evidence: Evidence::Refuses(fifo_empty, Wrong::EmptyReadsOnes),
    },
    ContractCheck {
        id: "CHK-XIP2-AUX-POS",
        obligation: "OB-XIP2-AUX",
        evidence: Evidence::Keeps(aux),
    },
    ContractCheck {
        id: "CHK-XIP2-AUX-NEG",
        obligation: "OB-XIP2-AUX",
        evidence: Evidence::Refuses(aux, Wrong::AuxLeavesTheWord),
    },
    ContractCheck {
        id: "CHK-XIP2-REQUEST-POS",
        obligation: "OB-XIP2-REQUEST",
        evidence: Evidence::Keeps(request),
    },
    ContractCheck {
        id: "CHK-XIP2-REQUEST-NEG",
        obligation: "OB-XIP2-REQUEST",
        evidence: Evidence::Refuses(request, Wrong::AsksWhenFull),
    },
    ContractCheck {
        id: "CHK-XIP2-RESET-POS",
        obligation: "OB-XIP2-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-XIP2-RESET-NEG",
        obligation: "OB-XIP2-RESET",
        evidence: Evidence::Refuses(reset, Wrong::StartsDisabled),
    },
    ContractCheck {
        id: "CHK-XIP2-RESET-KEEPS-POS",
        obligation: "OB-XIP2-RESET-KEEPS",
        evidence: Evidence::Keeps(reset_keeps),
    },
    ContractCheck {
        id: "CHK-XIP2-RESET-KEEPS-NEG",
        obligation: "OB-XIP2-RESET-KEEPS",
        evidence: Evidence::Refuses(reset_keeps, Wrong::ResetForgets),
    },
    ContractCheck {
        id: "CHK-XIP2-POWER-UP-POS",
        obligation: "OB-XIP2-POWER-UP",
        evidence: Evidence::Keeps(power_up),
    },
    ContractCheck {
        id: "CHK-XIP2-POWER-UP-NEG",
        obligation: "OB-XIP2-POWER-UP",
        evidence: Evidence::Refuses(power_up, Wrong::WakesValid),
    },
];

/// The three other windows.
const PAST: u32 = 1 << 26;
const CARE: u32 = 2 << 26;
const RAW: u32 = 3 << 26;
/// What the write to the window of maintenance does, by the lowest bits of its address.
const DROP: u32 = CARE;
const CLEAN: u32 = CARE | 1;
const DROP_AT: u32 = CARE | 2;
const CLEAN_AT: u32 = CARE | 3;
const PIN: u32 = CARE | 7;
/// The second way, in the address of such a write.
const SECOND: u32 = 1 << 13;
/// Both memories may be written.
const OPEN_BOTH: u32 = 3 << WRITABLE;

/// Two memories. Each byte is the lowest byte of its line's number and place, until it is written. An access takes 4
/// cycles, and 2 for each byte.
#[derive(Default)]
pub(super) struct Desk {
    pub(super) written: std::collections::BTreeMap<u32, u8>,
    /// Each access: `r` or `w`, the address, `+` and the number of bytes; behind it `!` without translation.
    pub(super) log: Vec<String>,
    pub(super) is_silent: bool,
}

impl Desk {
    pub(super) fn byte(&self, at: u32) -> u8 {
        self.written
            .get(&at)
            .copied()
            .unwrap_or((at ^ at >> 7 ^ at >> 14) as u8)
    }

    pub(super) fn word(&self, at: u32, bytes: u32) -> u64 {
        (0..bytes).fold(0, |word, n| word | u64::from(self.byte(at + n)) << (8 * n))
    }

    fn note(&mut self, way: char, at: u32, bytes: usize, is_translated: bool) -> Option<u64> {
        let end = if is_translated { "" } else { "!" };
        self.log.push(format!("{way}{at:x}+{bytes}{end}"));
        (!self.is_silent).then_some(4 + 2 * bytes as u64)
    }

    /// What has reached the memories since the last look.
    pub(super) fn cut(&mut self) -> String {
        std::mem::take(&mut self.log).join(" ")
    }
}

impl Memory for Desk {
    fn fetch(&mut self, address: u32, bytes: u32, is_translated: bool) -> Option<(u64, u64)> {
        let time = self.note('r', address, bytes as usize, is_translated)?;
        Some((self.word(address, bytes), time))
    }

    fn put(&mut self, address: u32, data: &[u8], is_translated: bool) -> Option<u64> {
        let time = self.note('w', address, data.len(), is_translated)?;
        self.written.extend((address..).zip(data.iter().copied()));
        Some(time)
    }
}

/// A cache before its two memories.
struct Bench {
    port: Port,
    desk: Desk,
    is_secure: bool,
}

impl Bench {
    fn new(wrong: Option<Wrong>) -> Self {
        Self {
            port: Port::started(wrong),
            desk: Desk::default(),
            is_secure: true,
        }
    }

    /// One whose memories may be written.
    fn open(wrong: Option<Wrong>) -> Result<Self, String> {
        let mut bench = Self::new(wrong);
        bench.port.writes(CTRL, 3 | OPEN_BOTH)?;
        Ok(bench)
    }

    /// A read of a word: what it gives, how long the bus waits, and what reaches the memories.
    fn read(&mut self, address: u32, wanted: u64, time: u64, log: &str) -> Result<(), String> {
        let answer = self
            .port
            .block
            .fetch(address, 4, self.is_secure, &mut self.desk);
        held(answer == Ok((wanted, time)), || {
            format!("{address:#x}: {answer:x?}, not {wanted:#x} after {time}")
        })?;
        let found = self.desk.cut();
        self.rests();
        held(found == log, || {
            format!("{address:#x}: '{found}', not '{log}'")
        })
    }

    /// A read of what the memory has, from the cache or not.
    fn reads(&mut self, address: u32, is_hit: bool) -> Result<(), String> {
        let place = address & WITHIN;
        let wanted = self.desk.word(place, 4);
        let answer = self
            .port
            .block
            .fetch(address, 4, self.is_secure, &mut self.desk);
        held(answer.map(|(word, _)| word) == Ok(wanted), || {
            format!("{address:#x}: {answer:x?}, not {wanted:#x}")
        })?;
        let log = self.desk.cut();
        self.rests();
        held(log.is_empty() == is_hit, || {
            format!("{address:#x}: '{log}'")
        })
    }

    fn write(&mut self, address: u32, data: u32, log: &str) -> Result<(), String> {
        let answer =
            self.port
                .block
                .put(address, &data.to_le_bytes(), self.is_secure, &mut self.desk);
        held(answer.is_ok(), || {
            format!("a write at {address:#x}: {answer:x?}")
        })?;
        let found = self.desk.cut();
        self.rests();
        held(found == log, || {
            format!("a write at {address:#x}: '{found}', not '{log}'")
        })
    }

    fn refuses(&mut self, address: u32, why: &str) -> Result<(), String> {
        let answer = self
            .port
            .block
            .fetch(address, 4, self.is_secure, &mut self.desk);
        held(answer == Err(Refusal), || {
            format!("{why}: a read gives {answer:x?}")
        })?;
        let answer = self
            .port
            .block
            .put(address, &[0], self.is_secure, &mut self.desk);
        held(answer == Err(Refusal), || {
            format!("{why}: a write gives {answer:x?}")
        })
    }

    /// The next access does not wait for the last one.
    fn rests(&mut self) {
        self.passes(100);
        self.desk.log.clear();
    }

    fn passes(&mut self, cycles: u64) {
        self.port.block.advance(cycles, &mut self.desk);
    }

    fn counts(&mut self, hits: u32, all: u32) -> Result<(), String> {
        self.port.reads(CTR_HIT, hits, "hits")?;
        self.port.reads(CTR_ACC, all, "accesses")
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
    let mut bench = Bench::new(wrong);
    bench.port.writes(0x14, 0x1000_0100)?;
    bench.port.writes(0x18, 3)?;
    bench.passes(24);
    bench.port.reads(0x14, 0x1000_0108, "STREAM_ADDR")?;
    bench.port.reads(0x18, 1, "STREAM_CTR")?;
    bench.port.reads(0x08, 4, "STAT")?;
    let wanted = bench.desk.word(0x100, 4) as u32;
    bench.port.reads(0x1C, wanted, "STREAM_FIFO")?;
    bench.reads(0, false)?;
    bench.reads(4, true)?;
    bench.reads(0, true)?;
    bench.port.reads(0x0C, 2, "CTR_HIT")?;
    bench.port.reads(0x10, 3, "CTR_ACC")?;
    bench.port.writes(0x00, 0)?;
    bench.reads(0, false)
}

fn windows(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.reads(0x100, false)?;
    for (address, is_hit) in [(0x100, true), (PAST | 0x100, false), (RAW | 0x100, false)] {
        bench.reads(address, is_hit)?;
        bench.reads(1 << 28 | address, is_hit)?;
    }
    bench.write(DROP_AT | 0x100, 0, "")?;
    bench.reads(0x100, false)
}

fn size(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    // 16 KiB of the first memory: every line of the cache
    for place in (0..0x4000).step_by(8) {
        bench.reads(place, false)?;
    }
    for place in (0..0x4000).step_by(4) {
        bench.reads(place, true)?;
    }
    bench.reads(0x4000, false)
}

fn hit(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.reads(0x123_4560, false)?;
    let wanted = bench.desk.word(0x123_4564, 4);
    bench.desk.written.insert(0x123_4564, !wanted as u8);
    bench.read(0x123_4564, wanted, 0, "")
}

fn fill(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    let (first, second) = (bench.desk.word(0x20_0008, 4), bench.desk.word(0x20_000C, 4));
    bench.read(0x20_000C, second, 20, "r200008+8")?;
    bench.read(0x20_0008, first, 0, "")
}

fn uncached(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    for _ in 0..2 {
        let wanted = bench.desk.word(0x40, 4);
        bench.read(PAST | 0x40, wanted, 12, "r40+4")?;
    }
    let answer = bench
        .port
        .block
        .fetch(PAST | 0x43, 1, true, &mut bench.desk);
    held(answer == Ok((bench.desk.word(0x43, 1), 6)), || {
        format!("a byte: {answer:x?}")
    })
}

fn untranslated(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::open(wrong)?;
    let wanted = bench.desk.word(0x40, 4);
    bench.read(RAW | 0x40, wanted, 12, "r40+4!")?;
    bench.write(RAW | 0x100_0040, 1, "w1000040+4!")?;
    bench.read(PAST | 0x40, wanted, 12, "r40+4")
}

/// The choice: it is refused.
fn upper_half(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::open(wrong)?;
    for address in [0x200_0000, 0x3FF_FFFC, PAST | 0x200_0000, RAW | 0x200_0000] {
        bench.refuses(address, "no memory is there")?;
    }
    let log = bench.desk.cut();
    held(log.is_empty(), || log)
}

fn write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::open(wrong)?;
    bench.write(0x100_0104, 0x1122_3344, "r1000100+8")?;
    bench.write(0x100_0100, 0x5566_7788, "")?;
    bench.read(0x100_0104, 0x1122_3344, 0, "")?;
    let old = bench.desk.word(0x100_0100, 4);
    bench.read(PAST | 0x100_0100, old, 12, "r1000100+4")?;
    bench.write(CLEAN_AT | 0x100_0100, 0, "w1000100+8")?;
    bench.read(PAST | 0x100_0100, 0x5566_7788, 12, "r1000100+4")
}

fn not_writable(wrong: Option<Wrong>) -> Result<(), String> {
    for (bit, open, shut) in [(10, 0x500, 0x100_0500), (11, 0x100_0500, 0x500)] {
        let mut bench = Bench::new(wrong);
        bench.port.writes(CTRL, 3 | 1 << bit)?;
        let old = bench.desk.word(shut, 4);
        bench.write(shut, 0x1234_5678, &format!("r{shut:x}+8"))?;
        bench.read(shut, old, 0, "")?;
        bench.write(PAST | shut, 0x1234_5678, &format!("r{shut:x}+4"))?;
        bench.write(CLEAN_AT | shut, 0, "")?;
        bench.write(open, 0x1234_5678, &format!("r{open:x}+8"))?;
        bench.read(open, 0x1234_5678, 0, "")?;
    }
    Ok(())
}

fn write_uncached(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::open(wrong)?;
    let old = bench.desk.word(0x80, 4);
    bench.reads(0x80, false)?;
    bench.write(PAST | 0x80, 0x0BAD_CAFE, "w80+4")?;
    bench.read(0x80, old, 0, "")?;
    bench.read(PAST | 0x80, 0x0BAD_CAFE, 12, "r80+4")
}

fn evict(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::open(wrong)?;
    bench.write(0x40, 7, "r40+8")?;
    bench.write(0x2040, 8, "r2040+8")?;
    let answer = bench.port.block.fetch(0x4040, 4, true, &mut bench.desk);
    let log = bench.desk.cut();
    held(
        ["w40+8 r4040+8", "w2040+8 r4040+8"].contains(&log.as_str()),
        || format!("one of two goes out: '{log}'"),
    )?;
    held(answer.is_ok_and(|(_, time)| time == 40), || {
        format!("both take their time: {answer:x?}")
    })?;
    bench.rests();
    for address in [0x40, 0x2040] {
        let answer = bench.port.block.fetch(address, 4, true, &mut bench.desk);
        held(
            answer.is_ok_and(|(word, _)| word == 7 + u64::from(address >> 13)),
            || format!("{address:#x}: {answer:x?}"),
        )?;
    }
    Ok(())
}

fn evict_random(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    let mut ways = String::new();
    for n in 0..66 {
        bench.reads(n << 13, false)?;
        let way = bench.port.block.find(n << 13, true);
        ways.push(if way == Some(0) { '0' } else { '1' });
    }
    let ways = &ways[2..];
    held(
        ["000", "111", "010", "101"]
            .iter()
            .all(|part| ways.contains(part)),
        || format!("no turn: {ways}"),
    )
}

/// The choice: an empty place first, and the same sequence in each run.
fn evict_order(wrong: Option<Wrong>) -> Result<(), String> {
    let ways = [0, 1].map(|_| {
        let mut bench = Bench::new(wrong);
        let ways: Vec<_> = (0..40)
            .map(|n| {
                bench.reads(n << 13, false).ok();
                bench.port.block.find(n << 13, true)
            })
            .collect();
        ways
    });
    held(ways[0][..2] == [Some(0), Some(1)], || {
        format!("the empty ones first: {:?}", &ways[0][..2])
    })?;
    held(ways[0] == ways[1], || "two runs differ".to_string())
}

fn pinned(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::open(wrong)?;
    bench.write(PIN | 0x200_0040, 0, "")?;
    bench.write(PIN | SECOND | 0x200_0040, 0, "")?;
    bench.write(0x200_0040, 0xABCD, "")?;
    for _ in 0..2 {
        let wanted = bench.desk.word(0x40, 4);
        bench.read(0x40, wanted, 12, "r40+4")?;
        bench.write(0x44, 5, "w44+4")?;
    }
    bench.read(0x200_0040, 0xABCD, 0, "")
}

fn enable(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.reads(0x40, false)?;
    for (control, own, other) in [
        (1, true, false),
        (2, false, true),
        (0, false, false),
        (3, true, true),
    ] {
        bench.port.writes(CTRL, control)?;
        for (is_secure, is_hit) in [(true, own), (false, other)] {
            bench.is_secure = is_secure;
            bench.reads(0x40, is_hit)?;
        }
    }
    Ok(())
}

fn split(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.port.writes(CTRL, 3 | SPLIT_WAYS)?;
    bench.reads(0x40, false)?;
    bench.is_secure = false;
    bench.reads(0x40, false)?;
    bench.reads(0x2040, false)?;
    bench.reads(0x40, false)?;
    bench.is_secure = true;
    bench.reads(0x40, true)?;
    bench.reads(0x4040, false)?;
    bench.reads(0x40, false)
}

fn closed(wrong: Option<Wrong>, window: u32, bits: u32) -> Result<(), String> {
    for (bit, is_secure) in [(bits, true), (bits + 1, false)] {
        let mut bench = Bench::new(wrong);
        bench.port.writes(CTRL, 3 | 1 << bit)?;
        bench.is_secure = is_secure;
        bench.refuses(window | 0x40, "it is closed")?;
        let log = bench.desk.cut();
        held(log.is_empty(), || log)?;
        bench.is_secure = !is_secure;
        bench.reads(window | 0x40, false)?;
        bench.is_secure = is_secure;
        bench.reads(if window == PAST { RAW } else { PAST } | 0x40, false)?;
    }
    Ok(())
}

fn closed_uncached(wrong: Option<Wrong>) -> Result<(), String> {
    closed(wrong, PAST, 4)
}

fn closed_untranslated(wrong: Option<Wrong>) -> Result<(), String> {
    closed(wrong, RAW, 6)
}

fn maint_side(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.reads(0x40, false)?;
    bench.is_secure = false;
    bench.refuses(DROP_AT | 0x40, "the other side")?;
    bench.reads(0x40, true)?;
    bench.port.writes(CTRL, 3 | MAINT_NONSEC)?;
    bench.write(DROP_AT | 0x40, 0, "")?;
    bench.reads(0x40, false)
}

fn invalidate(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::open(wrong)?;
    for (way, address) in [
        (0, DROP | 0x40),
        (0, DROP_AT | 0x40),
        (1, DROP | SECOND | 0x40),
        (1, DROP_AT | 0x2040),
    ] {
        for place in [0x40, 0x2040] {
            bench.write(DROP_AT | place, 0, "")?;
        }
        bench.write(0x40, 1, "r40+8")?;
        bench.write(0x2040, 2, "r2040+8")?;
        // an address that is not there, and what is written does not matter
        bench.write(DROP_AT | 0x4040, !0, "")?;
        bench.write(address, !0, "")?;
        for (n, place) in [(0_u64, 0x40), (1, 0x2040)] {
            if n == way {
                bench.reads(place, false)?;
            } else {
                bench.read(place, n + 1, 0, "")?;
            }
        }
    }
    Ok(())
}

fn clean(wrong: Option<Wrong>) -> Result<(), String> {
    for address in [CLEAN | 0x40, CLEAN_AT | 0x40] {
        let mut bench = Bench::open(wrong)?;
        bench.reads(0x40, false)?;
        bench.write(address, 0, "")?;
        bench.write(0x40, 0x99, "")?;
        let answer = bench.port.block.put(address, &[1], true, &mut bench.desk);
        held(answer == Ok(20), || format!("it takes {answer:?}"))?;
        let log = bench.desk.cut();
        held(log == "w40+8", || format!("the line goes out: '{log}'"))?;
        bench.rests();
        bench.write(address, 0, "")?;
        bench.read(0x44, bench.desk.word(0x44, 4), 0, "")?;
        bench.read(0x40, 0x99, 0, "")?;
    }
    Ok(())
}

/// The erratum.
fn clean_tag(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::open(wrong)?;
    bench.write(0x100_0040, 0x99, "r1000040+8")?;
    bench.write(CLEAN | 0x40, 0, "w1000040+8")?;
    bench.read(0x40, 0x99, 0, "")?;
    bench.reads(0x100_0040, false)?;
    // the way round it: an address that no memory has
    bench.write(DROP | 0x40, 0, "")?;
    bench.write(DROP | SECOND | 0x40, 0, "")?;
    bench.write(0x100_0040, 0x77, "r1000040+8")?;
    bench.write(CLEAN | 0x3FF_C040, 0, "w1000040+8")?;
    bench.reads(0x40, false)
}

fn pin(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::open(wrong)?;
    bench.write(0x2040, 0x11, "r2040+8")?;
    // the line was in the first way, and is in the second one now, without its data
    bench.write(PIN | 0x2040, 0, "")?;
    bench.read(0x2040, 0, 0, "")?;
    bench.write(0x2040, 0x22, "")?;
    // what the first way held is still there, at another address
    bench.write(PIN | 0x4040, 0, "")?;
    bench.read(0x4040, 0x11, 0, "")?;
    bench.read(0x2040, 0x22, 0, "")?;
    // the second pin of a way counts
    bench.write(PIN | 0x6040, 0, "")?;
    bench.reads(0x2040, false)
}

fn pin_data(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.write(PIN | 0x40, 0, "")?;
    bench.read(0x40, 0, 0, "")?;
    // it is read-only like its window, and stays when it is cleaned
    bench.write(0x40, 5, "")?;
    bench.write(CLEAN_AT | 0x40, 0, "")?;
    bench.read(0x40, 0, 0, "")
}

fn pin_memory(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    for place in (0..0x4000).step_by(8) {
        bench.write(PIN | 0x3FF_C000 | place, 0, "")?;
    }
    for place in (0..0x4000).step_by(4) {
        bench.write(0x3FF_C000 | place, place ^ 0x5A5A_0000, "")?;
    }
    for place in (0..0x4000).step_by(4) {
        bench.read(0x3FF_C000 | place, u64::from(place ^ 0x5A5A_0000), 0, "")?;
    }
    Ok(())
}

/// The choice: 0.
fn maint_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.reads(0x40, false)?;
    bench.read(DROP | 0x40, 0, 0, "")?;
    bench.reads(0x40, true)
}

/// The choice: nothing.
fn maint_other(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.reads(0x40, false)?;
    for operation in 4..7 {
        bench.write(CARE | 0x40 | operation, 0, "")?;
        bench.reads(0x40, true)?;
    }
    Ok(())
}

/// The choice: they work while the cache is off, and not while it is powered down.
fn maint_off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    for (control, is_hit) in [(0, false), (POWER_DOWN, true)] {
        bench.port.writes(CTRL, 3)?;
        bench.reads(0x40, false)?;
        bench.port.writes(CTRL, control)?;
        bench.write(DROP_AT | 0x40, 0, "")?;
        bench.port.writes(CTRL, 3)?;
        bench.reads(0x40, is_hit)?;
        bench.write(DROP_AT | 0x40, 0, "")?;
    }
    Ok(())
}

/// The choice: the own way alone.
fn split_maint(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.port.writes(CTRL, 3 | SPLIT_WAYS)?;
    for is_secure in [true, false] {
        bench.is_secure = is_secure;
        bench.reads(0x40, false)?;
    }
    bench.is_secure = true;
    for address in [DROP | SECOND | 0x40, DROP_AT | 0x40] {
        bench.write(address, 0, "")?;
    }
    bench.reads(0x40, false)?;
    bench.is_secure = false;
    bench.reads(0x40, true)
}

/// The choice: the line stays as it is.
fn clean_error(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::open(wrong)?;
    bench.write(0x40, 0x99, "r40+8")?;
    bench.desk.is_silent = true;
    let answer = bench
        .port
        .block
        .put(CLEAN_AT | 0x40, &[0], true, &mut bench.desk);
    held(answer == Err(Refusal), || format!("it gives {answer:?}"))?;
    bench.desk.is_silent = false;
    bench.desk.cut();
    bench.read(0x40, 0x99, 0, "")?;
    bench.write(CLEAN_AT | 0x40, 0, "w40+8")
}

fn memory_error(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::open(wrong)?;
    bench.desk.is_silent = true;
    for address in [0x40, PAST | 0x40, RAW | 0x40] {
        bench.refuses(address, "the memory does not answer")?;
    }
    bench.desk.is_silent = false;
    bench.desk.cut();
    bench.rests();
    bench.reads(0x40, false)
}

fn hit_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::open(wrong)?;
    bench.reads(0x40, false)?;
    bench.read(0x40, bench.desk.word(0x40, 4), 0, "")?;
    let answer = bench.port.block.put(0x40, &[1], true, &mut bench.desk);
    held(answer == Ok(0), || format!("a write: {answer:?}"))
}

fn miss_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.read(0x40, bench.desk.word(0x40, 4), 20, "r40+8")?;
    bench.read(PAST | 0x40, bench.desk.word(0x40, 4), 12, "r40+4")
}

fn busy(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    let times: Vec<_> = [0x40, 0x80, PAST | 0xC0]
        .map(|address| {
            let answer = bench.port.block.fetch(address, 4, true, &mut bench.desk);
            bench.passes(5);
            answer.map(|(_, time)| time)
        })
        .into();
    held(times == [Ok(20), Ok(15 + 20), Ok(30 + 12)], || {
        format!("one after another: {times:?}")
    })
}

/// The choice: it waits for nobody.
fn hit_under_miss(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.reads(0x40, false)?;
    bench.port.block.fetch(0x80, 4, true, &mut bench.desk).ok();
    bench.desk.cut();
    bench.read(0x40, bench.desk.word(0x40, 4), 0, "")
}

fn power_down(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.reads(0x40, false)?;
    bench.port.writes(CTRL, POWER_DOWN | 3)?;
    bench.port.reads(CTRL, POWER_DOWN, "both are 0")?;
    bench.port.writes(CTRL + 2 * PLACE, 3)?;
    bench.port.reads(CTRL, POWER_DOWN, "and stay 0")?;
    bench.reads(0x40, false)
}

fn power_keeps(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::open(wrong)?;
    bench.write(0x40, 9, "r40+8")?;
    bench.port.writes(CTRL, POWER_DOWN)?;
    bench.port.writes(CTRL, 3)?;
    bench.read(0x40, 9, 0, "")
}

fn ctrl_side(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.port.block.is_secure = false;
    bench.port.writes(CTRL, 0)?;
    bench.port.reads(CTRL, 0x83, "it is as before")?;
    bench.port.block.is_secure = true;
    bench.port.writes(CTRL, 0)?;
    bench.port.reads(CTRL, 0, "this side may")
}

fn count(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::open(wrong)?;
    for address in [0x40, PAST | 0x40, RAW | 0x40] {
        bench
            .port
            .block
            .fetch(address, 1, true, &mut bench.desk)
            .ok();
        bench
            .port
            .block
            .put(address, &[1], true, &mut bench.desk)
            .ok();
    }
    bench.port.reads(CTR_ACC, 6, "three reads and three writes")
}

fn count_hit(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::open(wrong)?;
    for address in [0x40, 0x44, PAST | 0x40, 0x40, 0x80] {
        bench
            .port
            .block
            .fetch(address, 4, true, &mut bench.desk)
            .ok();
    }
    bench.write(0x80, 1, "r40+8 r40+4 r80+8")?;
    bench.port.reads(CTR_HIT, 3, "two reads and a write")
}

/// The choice: they are not.
fn count_other(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.write(DROP | 0x40, 0, "")?;
    bench.port.block.fetch(DROP, 4, true, &mut bench.desk).ok();
    bench.refuses(0x200_0000, "no memory")?;
    bench.counts(0, 0)
}

fn count_end(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.reads(0x40, false)?;
    (bench.port.block.hits, bench.port.block.accesses) = (!1, !1);
    bench.reads(0x40, true)?;
    bench.counts(!0, !0)?;
    bench.reads(0x40, true)?;
    bench.counts(!0, !0)
}

fn count_clear(wrong: Option<Wrong>) -> Result<(), String> {
    for data in [0, 1, 6, !0] {
        let mut bench = Bench::new(wrong);
        bench.reads(0x40, false)?;
        (0..5).try_for_each(|_| bench.reads(0x40, true))?;
        bench.port.writes(CTR_HIT, data)?;
        bench.counts(0, 6)?;
        bench.port.writes(CTR_ACC, data)?;
        bench.counts(0, 0)?;
    }
    Ok(())
}

/// A cache with a stream that has begun.
fn streams(wrong: Option<Wrong>, from: u32, words: u32) -> Result<Bench, String> {
    let mut bench = Bench::new(wrong);
    bench.port.writes(STREAM_ADDR, from)?;
    bench.port.writes(STREAM_CTR, words)?;
    Ok(bench)
}

fn stream(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = streams(wrong, 0x1100_0100, 5)?;
    for n in 0..5 {
        bench.passes(12);
        let wanted = bench.desk.word(0x100_0100 + 4 * n, 4) as u32;
        bench.port.reads(STREAM_FIFO, wanted, "in their order")?;
    }
    bench.passes(100);
    bench.port.reads(STAT, FIFO_EMPTY, "no more")
}

fn stream_count(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = streams(wrong, 0x100, 2)?;
    for (address, left) in [(0x100, 2), (0x104, 1), (0x108, 0), (0x108, 0)] {
        bench.port.reads(STREAM_ADDR, address, "the next address")?;
        bench.port.reads(STREAM_CTR, left, "words that are left")?;
        bench.passes(12);
    }
    Ok(())
}

fn stream_stop(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = streams(wrong, 0x100, 3)?;
    bench.passes(6);
    bench.port.writes(STREAM_CTR, 0)?;
    bench.passes(100);
    bench.port.reads(STAT, FIFO_EMPTY, "the word is dropped")?;
    bench.port.reads(STREAM_ADDR, 0x100, "it was not read")
}

/// The choice: the read under way is dropped, and the stream goes on there.
fn stream_change(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = streams(wrong, 0x100, 1)?;
    bench.passes(6);
    bench.port.writes(STREAM_ADDR, 0x200)?;
    bench.passes(100);
    let wanted = bench.desk.word(0x200, 4) as u32;
    bench.port.reads(STREAM_FIFO, wanted, "from the new place")
}

fn stream_pause(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.port.block.fetch(0x40, 4, true, &mut bench.desk).ok();
    bench.port.writes(STREAM_CTR, 1)?;
    bench.passes(20 + 9 + 11);
    bench
        .port
        .reads(STAT, FIFO_EMPTY, "nine cycles after the miss it begins")?;
    bench.passes(1);
    bench.port.reads(STAT, 0, "and takes twelve")
}

/// The choice: it waits.
fn stream_wait(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = streams(wrong, 0x100, 1)?;
    bench.passes(5);
    let answer = bench
        .port
        .block
        .fetch(PAST | 0x40, 4, true, &mut bench.desk);
    held(answer.is_ok_and(|(_, time)| time == 7 + 12), || {
        format!("{answer:x?}")
    })?;
    bench.passes(7);
    bench.port.reads(STAT, 0, "the word has come")
}

/// The choice: they do not know each other.
fn stream_cache(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = streams(wrong, 0x100, 2)?;
    bench.passes(24);
    bench.counts(0, 0)?;
    bench.reads(0x100, false)
}

/// The choice: it asks again.
fn stream_error(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = streams(wrong, 0x100, 1)?;
    bench.desk.is_silent = true;
    bench.passes(50);
    bench.port.reads(STREAM_CTR, 1, "it waits")?;
    bench.desk.is_silent = false;
    bench.passes(12);
    let wanted = bench.desk.word(0x100, 4) as u32;
    bench.port.reads(STREAM_FIFO, wanted, "the word comes")
}

fn fifo(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = streams(wrong, 0x100, 3)?;
    for flags in [FIFO_EMPTY, 0, FIFO_FULL, FIFO_FULL] {
        bench.port.reads(STAT, flags, "the flags")?;
        bench.passes(12);
    }
    bench.port.reads(STREAM_CTR, 1, "the third one has no room")
}

fn fifo_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = streams(wrong, 0x100, 2)?;
    bench.passes(24);
    for (at, flags) in [(0x100, 0), (0x104, FIFO_EMPTY)] {
        let wanted = bench.desk.word(at, 4) as u32;
        bench.port.reads(STREAM_FIFO, wanted, "the oldest one")?;
        bench.port.reads(STAT, flags, "one less")?;
    }
    Ok(())
}

/// The choice: 0.
fn fifo_empty(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).reads(STREAM_FIFO, 0, "nothing is there")
}

fn aux(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = streams(wrong, 0x100, 2)?;
    bench.passes(24);
    let words = [0, 1].map(|_| bench.port.block.take());
    let wanted = [0x100, 0x104].map(|at| bench.desk.word(at, 4) as u32);
    held(words == wanted, || format!("{words:x?}, not {wanted:x?}"))?;
    bench.port.reads(STAT, FIFO_EMPTY, "both are taken")
}

fn request(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = streams(wrong, 0x100, 2)?;
    let mut asks = |cycles| {
        bench.passes(cycles);
        bench.port.block.is_requested()
    };
    let found = [asks(0), asks(12), asks(12)];
    held(found == [false, true, true], || format!("{found:?}"))
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for why in ["after a power-up", "after a reset"] {
        for (at, word) in [
            (CTRL, 0x83),
            (STAT, 2),
            (CTR_HIT, 0),
            (CTR_ACC, 0),
            (STREAM_ADDR, 0),
            (STREAM_CTR, 0),
        ] {
            port.reads(at, word, why)?;
        }
        for (at, word) in [(CTRL, 0), (STREAM_ADDR, 4), (STREAM_CTR, 7)] {
            port.writes(at, word)?;
        }
        port.block.reset();
    }
    Ok(())
}

fn reset_keeps(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.write(PIN | 0x200_0040, 0, "")?;
    bench.write(0x200_0040, 0xABCD, "")?;
    bench.reads(0x2048, false)?;
    bench.port.block.reset();
    bench.read(0x200_0040, 0xABCD, 0, "")?;
    bench.reads(0x2048, true)
}

/// The choice: no line is valid.
fn power_up(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    (0..0x4000)
        .step_by(8)
        .try_for_each(|place| bench.reads(place, false))
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract = include_str!("../../../../profiles/rp2350-xip-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}

//! The contract checks of the cache of the flash memory, realized (`MCU-RP2040.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::rp2040_bus`] has the rules that all devices of the chip
//! share, and [`wrong`] has the caches that each break one of the contract's obligations.
//!
//! The memory behind the cache takes 20 cycles for a word, and remembers for which it was asked.
//!
//! Where the data sheet leaves a point open, the examination holds the model to its own choice, which is not a
//! fact about the chip: the first line of each says so.
use super::tests::Slow;
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::rp2040_bus::tests::Fault;

mod wrong;
use wrong::{Port, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-XIP-MAP-POS",
        obligation: "OB-XIP-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-XIP-MAP-NEG",
        obligation: "OB-XIP-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-XIP-ALIAS-POS",
        obligation: "OB-XIP-ALIAS",
        evidence: Evidence::Keeps(alias),
    },
    ContractCheck {
        id: "CHK-XIP-ALIAS-NEG",
        obligation: "OB-XIP-ALIAS",
        evidence: Evidence::Refuses(alias, Wrong::Bus(Fault::PlacesExchanged)),
    },
    ContractCheck {
        id: "CHK-XIP-ALIAS-READ-POS",
        obligation: "OB-XIP-ALIAS-READ",
        evidence: Evidence::Keeps(alias_read),
    },
    ContractCheck {
        id: "CHK-XIP-ALIAS-READ-NEG",
        obligation: "OB-XIP-ALIAS-READ",
        evidence: Evidence::Refuses(alias_read, Wrong::Bus(Fault::OtherPlacesReadZero)),
    },
    ContractCheck {
        id: "CHK-XIP-NARROW-WRITE-POS",
        obligation: "OB-XIP-NARROW-WRITE",
        evidence: Evidence::Keeps(narrow_write),
    },
    ContractCheck {
        id: "CHK-XIP-NARROW-WRITE-NEG",
        obligation: "OB-XIP-NARROW-WRITE",
        evidence: Evidence::Refuses(narrow_write, Wrong::Bus(Fault::NarrowWritesItsBytes)),
    },
    ContractCheck {
        id: "CHK-XIP-NARROW-READ-POS",
        obligation: "OB-XIP-NARROW-READ",
        evidence: Evidence::Keeps(narrow_read),
    },
    ContractCheck {
        id: "CHK-XIP-NARROW-READ-NEG",
        obligation: "OB-XIP-NARROW-READ",
        evidence: Evidence::Refuses(narrow_read, Wrong::Bus(Fault::NarrowReadsTheLowest)),
    },
    ContractCheck {
        id: "CHK-XIP-ACCESS-OTHER-POS",
        obligation: "OB-XIP-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-XIP-ACCESS-OTHER-NEG",
        obligation: "OB-XIP-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-XIP-RESERVED-POS",
        obligation: "OB-XIP-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-XIP-RESERVED-NEG",
        obligation: "OB-XIP-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-XIP-RESERVED-BITS-POS",
        obligation: "OB-XIP-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-XIP-RESERVED-BITS-NEG",
        obligation: "OB-XIP-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-XIP-READ-ONLY-POS",
        obligation: "OB-XIP-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-XIP-READ-ONLY-NEG",
        obligation: "OB-XIP-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-XIP-SIZE-POS",
        obligation: "OB-XIP-SIZE",
        evidence: Evidence::Keeps(size),
    },
    ContractCheck {
        id: "CHK-XIP-SIZE-NEG",
        obligation: "OB-XIP-SIZE",
        evidence: Evidence::Refuses(size, Wrong::HalfTheSets),
    },
    ContractCheck {
        id: "CHK-XIP-ADDRESS-POS",
        obligation: "OB-XIP-ADDRESS",
        evidence: Evidence::Keeps(address),
    },
    ContractCheck {
        id: "CHK-XIP-ADDRESS-NEG",
        obligation: "OB-XIP-ADDRESS",
        evidence: Evidence::Refuses(address, Wrong::AddressIsWhole),
    },
    ContractCheck {
        id: "CHK-XIP-HIT-POS",
        obligation: "OB-XIP-HIT",
        evidence: Evidence::Keeps(hit),
    },
    ContractCheck {
        id: "CHK-XIP-HIT-NEG",
        obligation: "OB-XIP-HIT",
        evidence: Evidence::Refuses(hit, Wrong::HitsAskTheMemory),
    },
    ContractCheck {
        id: "CHK-XIP-FILL-POS",
        obligation: "OB-XIP-FILL",
        evidence: Evidence::Keeps(fill),
    },
    ContractCheck {
        id: "CHK-XIP-FILL-NEG",
        obligation: "OB-XIP-FILL",
        evidence: Evidence::Refuses(fill, Wrong::KeepsOneWord),
    },
    ContractCheck {
        id: "CHK-XIP-FILL-ORDER-POS",
        obligation: "OB-XIP-FILL-ORDER",
        evidence: Evidence::Keeps(fill_order),
    },
    ContractCheck {
        id: "CHK-XIP-FILL-ORDER-NEG",
        obligation: "OB-XIP-FILL-ORDER",
        evidence: Evidence::Refuses(fill_order, Wrong::WaitsForOneWord),
    },
    ContractCheck {
        id: "CHK-XIP-REPLACE-POS",
        obligation: "OB-XIP-REPLACE",
        evidence: Evidence::Keeps(replace),
    },
    ContractCheck {
        id: "CHK-XIP-REPLACE-NEG",
        obligation: "OB-XIP-REPLACE",
        evidence: Evidence::Refuses(replace, Wrong::ReplacesTheLastUsed),
    },
    ContractCheck {
        id: "CHK-XIP-LOOK-POS",
        obligation: "OB-XIP-LOOK",
        evidence: Evidence::Keeps(look),
    },
    ContractCheck {
        id: "CHK-XIP-LOOK-NEG",
        obligation: "OB-XIP-LOOK",
        evidence: Evidence::Refuses(look, Wrong::LooksAndFills),
    },
    ContractCheck {
        id: "CHK-XIP-REFILL-POS",
        obligation: "OB-XIP-REFILL",
        evidence: Evidence::Keeps(refill),
    },
    ContractCheck {
        id: "CHK-XIP-REFILL-NEG",
        obligation: "OB-XIP-REFILL",
        evidence: Evidence::Refuses(refill, Wrong::RefillsFromItself),
    },
    ContractCheck {
        id: "CHK-XIP-FILL-AGAIN-POS",
        obligation: "OB-XIP-FILL-AGAIN",
        evidence: Evidence::Keeps(fill_again),
    },
    ContractCheck {
        id: "CHK-XIP-FILL-AGAIN-NEG",
        obligation: "OB-XIP-FILL-AGAIN",
        evidence: Evidence::Refuses(fill_again, Wrong::KeepsTheLineTwice),
    },
    ContractCheck {
        id: "CHK-XIP-BYPASS-POS",
        obligation: "OB-XIP-BYPASS",
        evidence: Evidence::Keeps(bypass),
    },
    ContractCheck {
        id: "CHK-XIP-BYPASS-NEG",
        obligation: "OB-XIP-BYPASS",
        evidence: Evidence::Refuses(bypass, Wrong::BypassIsAnswered),
    },
    ContractCheck {
        id: "CHK-XIP-OFF-POS",
        obligation: "OB-XIP-OFF",
        evidence: Evidence::Keeps(off),
    },
    ContractCheck {
        id: "CHK-XIP-OFF-NEG",
        obligation: "OB-XIP-OFF",
        evidence: Evidence::Refuses(off, Wrong::OffFillsToo),
    },
    ContractCheck {
        id: "CHK-XIP-OFF-KEEPS-POS",
        obligation: "OB-XIP-OFF-KEEPS",
        evidence: Evidence::Keeps(off_keeps),
    },
    ContractCheck {
        id: "CHK-XIP-OFF-KEEPS-NEG",
        obligation: "OB-XIP-OFF-KEEPS",
        evidence: Evidence::Refuses(off_keeps, Wrong::OffForgets),
    },
    ContractCheck {
        id: "CHK-XIP-DELETE-POS",
        obligation: "OB-XIP-DELETE",
        evidence: Evidence::Keeps(delete),
    },
    ContractCheck {
        id: "CHK-XIP-DELETE-NEG",
        obligation: "OB-XIP-DELETE",
        evidence: Evidence::Refuses(delete, Wrong::WritesDeleteNothing),
    },
    ContractCheck {
        id: "CHK-XIP-DELETE-OFF-POS",
        obligation: "OB-XIP-DELETE-OFF",
        evidence: Evidence::Keeps(delete_off),
    },
    ContractCheck {
        id: "CHK-XIP-DELETE-OFF-NEG",
        obligation: "OB-XIP-DELETE-OFF",
        evidence: Evidence::Refuses(delete_off, Wrong::DeletesWhileOff),
    },
    ContractCheck {
        id: "CHK-XIP-BAD-WRITE-POS",
        obligation: "OB-XIP-BAD-WRITE",
        evidence: Evidence::Keeps(bad_write),
    },
    ContractCheck {
        id: "CHK-XIP-BAD-WRITE-NEG",
        obligation: "OB-XIP-BAD-WRITE",
        evidence: Evidence::Refuses(bad_write, Wrong::BadWritesPass),
    },
    ContractCheck {
        id: "CHK-XIP-HIT-TIME-POS",
        obligation: "OB-XIP-HIT-TIME",
        evidence: Evidence::Keeps(hit_time),
    },
    ContractCheck {
        id: "CHK-XIP-HIT-TIME-NEG",
        obligation: "OB-XIP-HIT-TIME",
        evidence: Evidence::Refuses(hit_time, Wrong::HitsTakeTwo),
    },
    ContractCheck {
        id: "CHK-XIP-MISS-TIME-POS",
        obligation: "OB-XIP-MISS-TIME",
        evidence: Evidence::Keeps(miss_time),
    },
    ContractCheck {
        id: "CHK-XIP-MISS-TIME-NEG",
        obligation: "OB-XIP-MISS-TIME",
        evidence: Evidence::Refuses(miss_time, Wrong::MissesAreFree),
    },
    ContractCheck {
        id: "CHK-XIP-BUSY-POS",
        obligation: "OB-XIP-BUSY",
        evidence: Evidence::Keeps(busy),
    },
    ContractCheck {
        id: "CHK-XIP-BUSY-NEG",
        obligation: "OB-XIP-BUSY",
        evidence: Evidence::Refuses(busy, Wrong::TwoAtOnce),
    },
    ContractCheck {
        id: "CHK-XIP-UNANSWERED-POS",
        obligation: "OB-XIP-UNANSWERED",
        evidence: Evidence::Keeps(unanswered),
    },
    ContractCheck {
        id: "CHK-XIP-UNANSWERED-NEG",
        obligation: "OB-XIP-UNANSWERED",
        evidence: Evidence::Refuses(unanswered, Wrong::SilenceReadsZero),
    },
    ContractCheck {
        id: "CHK-XIP-SRAM-POS",
        obligation: "OB-XIP-SRAM",
        evidence: Evidence::Keeps(sram),
    },
    ContractCheck {
        id: "CHK-XIP-SRAM-NEG",
        obligation: "OB-XIP-SRAM",
        evidence: Evidence::Refuses(sram, Wrong::SramIsThereOnce),
    },
    ContractCheck {
        id: "CHK-XIP-SRAM-ON-POS",
        obligation: "OB-XIP-SRAM-ON",
        evidence: Evidence::Keeps(sram_on),
    },
    ContractCheck {
        id: "CHK-XIP-SRAM-ON-NEG",
        obligation: "OB-XIP-SRAM-ON",
        evidence: Evidence::Refuses(sram_on, Wrong::SramIsOpen),
    },
    ContractCheck {
        id: "CHK-XIP-SRAM-PLACE-POS",
        obligation: "OB-XIP-SRAM-PLACE",
        evidence: Evidence::Keeps(sram_place),
    },
    ContractCheck {
        id: "CHK-XIP-SRAM-PLACE-NEG",
        obligation: "OB-XIP-SRAM-PLACE",
        evidence: Evidence::Refuses(sram_place, Wrong::LinesExchanged),
    },
    ContractCheck {
        id: "CHK-XIP-SRAM-TIME-POS",
        obligation: "OB-XIP-SRAM-TIME",
        evidence: Evidence::Keeps(sram_time),
    },
    ContractCheck {
        id: "CHK-XIP-SRAM-TIME-NEG",
        obligation: "OB-XIP-SRAM-TIME",
        evidence: Evidence::Refuses(sram_time, Wrong::SramNeverWaits),
    },
    ContractCheck {
        id: "CHK-XIP-POWER-DOWN-POS",
        obligation: "OB-XIP-POWER-DOWN",
        evidence: Evidence::Keeps(power_down),
    },
    ContractCheck {
        id: "CHK-XIP-POWER-DOWN-NEG",
        obligation: "OB-XIP-POWER-DOWN",
        evidence: Evidence::Refuses(power_down, Wrong::EnabledWhileDown),
    },
    ContractCheck {
        id: "CHK-XIP-POWER-SRAM-POS",
        obligation: "OB-XIP-POWER-SRAM",
        evidence: Evidence::Keeps(power_sram),
    },
    ContractCheck {
        id: "CHK-XIP-POWER-SRAM-NEG",
        obligation: "OB-XIP-POWER-SRAM",
        evidence: Evidence::Refuses(power_sram, Wrong::SramWhileDown),
    },
    ContractCheck {
        id: "CHK-XIP-POWER-KEEPS-POS",
        obligation: "OB-XIP-POWER-KEEPS",
        evidence: Evidence::Keeps(power_keeps),
    },
    ContractCheck {
        id: "CHK-XIP-POWER-KEEPS-NEG",
        obligation: "OB-XIP-POWER-KEEPS",
        evidence: Evidence::Refuses(power_keeps, Wrong::DownForgets),
    },
    ContractCheck {
        id: "CHK-XIP-POWER-UP-POS",
        obligation: "OB-XIP-POWER-UP",
        evidence: Evidence::Keeps(power_up),
    },
    ContractCheck {
        id: "CHK-XIP-POWER-UP-NEG",
        obligation: "OB-XIP-POWER-UP",
        evidence: Evidence::Refuses(power_up, Wrong::WakesWithOnes),
    },
    ContractCheck {
        id: "CHK-XIP-FLUSH-POS",
        obligation: "OB-XIP-FLUSH",
        evidence: Evidence::Keeps(flush),
    },
    ContractCheck {
        id: "CHK-XIP-FLUSH-NEG",
        obligation: "OB-XIP-FLUSH",
        evidence: Evidence::Refuses(flush, Wrong::FlushSparesALine),
    },
    ContractCheck {
        id: "CHK-XIP-FLUSH-DATA-POS",
        obligation: "OB-XIP-FLUSH-DATA",
        evidence: Evidence::Keeps(flush_data),
    },
    ContractCheck {
        id: "CHK-XIP-FLUSH-DATA-NEG",
        obligation: "OB-XIP-FLUSH-DATA",
        evidence: Evidence::Refuses(flush_data, Wrong::FlushClearsTheData),
    },
    ContractCheck {
        id: "CHK-XIP-FLUSH-TIME-POS",
        obligation: "OB-XIP-FLUSH-TIME",
        evidence: Evidence::Keeps(flush_time),
    },
    ContractCheck {
        id: "CHK-XIP-FLUSH-TIME-NEG",
        obligation: "OB-XIP-FLUSH-TIME",
        evidence: Evidence::Refuses(flush_time, Wrong::FlushIsShorter),
    },
    ContractCheck {
        id: "CHK-XIP-FLUSH-WAIT-POS",
        obligation: "OB-XIP-FLUSH-WAIT",
        evidence: Evidence::Keeps(flush_wait),
    },
    ContractCheck {
        id: "CHK-XIP-FLUSH-WAIT-NEG",
        obligation: "OB-XIP-FLUSH-WAIT",
        evidence: Evidence::Refuses(flush_wait, Wrong::NobodyWaitsForAFlush),
    },
    ContractCheck {
        id: "CHK-XIP-FLUSH-READ-POS",
        obligation: "OB-XIP-FLUSH-READ",
        evidence: Evidence::Keeps(flush_read),
    },
    ContractCheck {
        id: "CHK-XIP-FLUSH-READ-NEG",
        obligation: "OB-XIP-FLUSH-READ",
        evidence: Evidence::Refuses(flush_read, Wrong::FlushReadsAtOnce),
    },
    ContractCheck {
        id: "CHK-XIP-FLUSH-AGAIN-POS",
        obligation: "OB-XIP-FLUSH-AGAIN",
        evidence: Evidence::Keeps(flush_again),
    },
    ContractCheck {
        id: "CHK-XIP-FLUSH-AGAIN-NEG",
        obligation: "OB-XIP-FLUSH-AGAIN",
        evidence: Evidence::Refuses(flush_again, Wrong::SecondFlushIsLost),
    },
    ContractCheck {
        id: "CHK-XIP-FLUSH-OFF-POS",
        obligation: "OB-XIP-FLUSH-OFF",
        evidence: Evidence::Keeps(flush_off),
    },
    ContractCheck {
        id: "CHK-XIP-FLUSH-OFF-NEG",
        obligation: "OB-XIP-FLUSH-OFF",
        evidence: Evidence::Refuses(flush_off, Wrong::FlushNeedsEn),
    },
    ContractCheck {
        id: "CHK-XIP-FLUSH-SRAM-POS",
        obligation: "OB-XIP-FLUSH-SRAM",
        evidence: Evidence::Keeps(flush_sram),
    },
    ContractCheck {
        id: "CHK-XIP-FLUSH-SRAM-NEG",
        obligation: "OB-XIP-FLUSH-SRAM",
        evidence: Evidence::Refuses(flush_sram, Wrong::SramIsShutInAFlush),
    },
    ContractCheck {
        id: "CHK-XIP-READY-POS",
        obligation: "OB-XIP-READY",
        evidence: Evidence::Keeps(ready),
    },
    ContractCheck {
        id: "CHK-XIP-READY-NEG",
        obligation: "OB-XIP-READY",
        evidence: Evidence::Refuses(ready, Wrong::AlwaysReady),
    },
    ContractCheck {
        id: "CHK-XIP-COUNT-POS",
        obligation: "OB-XIP-COUNT",
        evidence: Evidence::Keeps(count),
    },
    ContractCheck {
        id: "CHK-XIP-COUNT-NEG",
        obligation: "OB-XIP-COUNT",
        evidence: Evidence::Refuses(count, Wrong::CountsWhatIsAsked),
    },
    ContractCheck {
        id: "CHK-XIP-COUNT-HIT-POS",
        obligation: "OB-XIP-COUNT-HIT",
        evidence: Evidence::Keeps(count_hit),
    },
    ContractCheck {
        id: "CHK-XIP-COUNT-HIT-NEG",
        obligation: "OB-XIP-COUNT-HIT",
        evidence: Evidence::Refuses(count_hit, Wrong::CountsMissesToo),
    },
    ContractCheck {
        id: "CHK-XIP-COUNT-WRITE-POS",
        obligation: "OB-XIP-COUNT-WRITE",
        evidence: Evidence::Keeps(count_write),
    },
    ContractCheck {
        id: "CHK-XIP-COUNT-WRITE-NEG",
        obligation: "OB-XIP-COUNT-WRITE",
        evidence: Evidence::Refuses(count_write, Wrong::CountsWrites),
    },
    ContractCheck {
        id: "CHK-XIP-COUNT-SRAM-POS",
        obligation: "OB-XIP-COUNT-SRAM",
        evidence: Evidence::Keeps(count_sram),
    },
    ContractCheck {
        id: "CHK-XIP-COUNT-SRAM-NEG",
        obligation: "OB-XIP-COUNT-SRAM",
        evidence: Evidence::Refuses(count_sram, Wrong::CountsTheSram),
    },
    ContractCheck {
        id: "CHK-XIP-COUNT-END-POS",
        obligation: "OB-XIP-COUNT-END",
        evidence: Evidence::Keeps(count_end),
    },
    ContractCheck {
        id: "CHK-XIP-COUNT-END-NEG",
        obligation: "OB-XIP-COUNT-END",
        evidence: Evidence::Refuses(count_end, Wrong::CountersGoRound),
    },
    ContractCheck {
        id: "CHK-XIP-COUNT-CLEAR-POS",
        obligation: "OB-XIP-COUNT-CLEAR",
        evidence: Evidence::Keeps(count_clear),
    },
    ContractCheck {
        id: "CHK-XIP-COUNT-CLEAR-NEG",
        obligation: "OB-XIP-COUNT-CLEAR",
        evidence: Evidence::Refuses(count_clear, Wrong::ClearNeedsAOne),
    },
    ContractCheck {
        id: "CHK-XIP-STREAM-POS",
        obligation: "OB-XIP-STREAM",
        evidence: Evidence::Keeps(stream),
    },
    ContractCheck {
        id: "CHK-XIP-STREAM-NEG",
        obligation: "OB-XIP-STREAM",
        evidence: Evidence::Refuses(stream, Wrong::StreamStands),
    },
    ContractCheck {
        id: "CHK-XIP-STREAM-COUNT-POS",
        obligation: "OB-XIP-STREAM-COUNT",
        evidence: Evidence::Keeps(stream_count),
    },
    ContractCheck {
        id: "CHK-XIP-STREAM-COUNT-NEG",
        obligation: "OB-XIP-STREAM-COUNT",
        evidence: Evidence::Refuses(stream_count, Wrong::StreamCountsInBytes),
    },
    ContractCheck {
        id: "CHK-XIP-STREAM-STOP-POS",
        obligation: "OB-XIP-STREAM-STOP",
        evidence: Evidence::Keeps(stream_stop),
    },
    ContractCheck {
        id: "CHK-XIP-STREAM-STOP-NEG",
        obligation: "OB-XIP-STREAM-STOP",
        evidence: Evidence::Refuses(stream_stop, Wrong::TheLastOneStillComes),
    },
    ContractCheck {
        id: "CHK-XIP-STREAM-CHANGE-POS",
        obligation: "OB-XIP-STREAM-CHANGE",
        evidence: Evidence::Keeps(stream_change),
    },
    ContractCheck {
        id: "CHK-XIP-STREAM-CHANGE-NEG",
        obligation: "OB-XIP-STREAM-CHANGE",
        evidence: Evidence::Refuses(stream_change, Wrong::ChangeWaitsForTheWord),
    },
    ContractCheck {
        id: "CHK-XIP-STREAM-PAUSE-POS",
        obligation: "OB-XIP-STREAM-PAUSE",
        evidence: Evidence::Keeps(stream_pause),
    },
    ContractCheck {
        id: "CHK-XIP-STREAM-PAUSE-NEG",
        obligation: "OB-XIP-STREAM-PAUSE",
        evidence: Evidence::Refuses(stream_pause, Wrong::NoPause),
    },
    ContractCheck {
        id: "CHK-XIP-STREAM-WAIT-POS",
        obligation: "OB-XIP-STREAM-WAIT",
        evidence: Evidence::Keeps(stream_wait),
    },
    ContractCheck {
        id: "CHK-XIP-STREAM-WAIT-NEG",
        obligation: "OB-XIP-STREAM-WAIT",
        evidence: Evidence::Refuses(stream_wait, Wrong::StreamIsPushedAside),
    },
    ContractCheck {
        id: "CHK-XIP-STREAM-BYPASS-POS",
        obligation: "OB-XIP-STREAM-BYPASS",
        evidence: Evidence::Keeps(stream_bypass),
    },
    ContractCheck {
        id: "CHK-XIP-STREAM-BYPASS-NEG",
        obligation: "OB-XIP-STREAM-BYPASS",
        evidence: Evidence::Refuses(stream_bypass, Wrong::BypassMakesNoPause),
    },
    ContractCheck {
        id: "CHK-XIP-STREAM-CACHE-POS",
        obligation: "OB-XIP-STREAM-CACHE",
        evidence: Evidence::Keeps(stream_cache),
    },
    ContractCheck {
        id: "CHK-XIP-STREAM-CACHE-NEG",
        obligation: "OB-XIP-STREAM-CACHE",
        evidence: Evidence::Refuses(stream_cache, Wrong::StreamIsCounted),
    },
    ContractCheck {
        id: "CHK-XIP-STREAM-FLUSH-POS",
        obligation: "OB-XIP-STREAM-FLUSH",
        evidence: Evidence::Keeps(stream_flush),
    },
    ContractCheck {
        id: "CHK-XIP-STREAM-FLUSH-NEG",
        obligation: "OB-XIP-STREAM-FLUSH",
        evidence: Evidence::Refuses(stream_flush, Wrong::StreamsDuringAFlush),
    },
    ContractCheck {
        id: "CHK-XIP-STREAM-ROOM-POS",
        obligation: "OB-XIP-STREAM-ROOM",
        evidence: Evidence::Keeps(stream_room),
    },
    ContractCheck {
        id: "CHK-XIP-STREAM-ROOM-NEG",
        obligation: "OB-XIP-STREAM-ROOM",
        evidence: Evidence::Refuses(stream_room, Wrong::ReadsAhead),
    },
    ContractCheck {
        id: "CHK-XIP-FIFO-POS",
        obligation: "OB-XIP-FIFO",
        evidence: Evidence::Keeps(fifo),
    },
    ContractCheck {
        id: "CHK-XIP-FIFO-NEG",
        obligation: "OB-XIP-FIFO",
        evidence: Evidence::Refuses(fifo, Wrong::FlagsExchanged),
    },
    ContractCheck {
        id: "CHK-XIP-FIFO-READ-POS",
        obligation: "OB-XIP-FIFO-READ",
        evidence: Evidence::Keeps(fifo_read),
    },
    ContractCheck {
        id: "CHK-XIP-FIFO-READ-NEG",
        obligation: "OB-XIP-FIFO-READ",
        evidence: Evidence::Refuses(fifo_read, Wrong::ReadLeavesTheWord),
    },
    ContractCheck {
        id: "CHK-XIP-FIFO-EMPTY-POS",
        obligation: "OB-XIP-FIFO-EMPTY",
        evidence: Evidence::Keeps(fifo_empty),
    },
    ContractCheck {
        id: "CHK-XIP-FIFO-EMPTY-NEG",
        obligation: "OB-XIP-FIFO-EMPTY",
        evidence: Evidence::Refuses(fifo_empty, Wrong::EmptyReadsOnes),
    },
    ContractCheck {
        id: "CHK-XIP-AUX-POS",
        obligation: "OB-XIP-AUX",
        evidence: Evidence::Keeps(aux),
    },
    ContractCheck {
        id: "CHK-XIP-AUX-NEG",
        obligation: "OB-XIP-AUX",
        evidence: Evidence::Refuses(aux, Wrong::AuxLeavesTheWord),
    },
    ContractCheck {
        id: "CHK-XIP-REQUEST-POS",
        obligation: "OB-XIP-REQUEST",
        evidence: Evidence::Keeps(request),
    },
    ContractCheck {
        id: "CHK-XIP-REQUEST-NEG",
        obligation: "OB-XIP-REQUEST",
        evidence: Evidence::Refuses(request, Wrong::AsksWhenFull),
    },
    ContractCheck {
        id: "CHK-XIP-RESET-POS",
        obligation: "OB-XIP-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-XIP-RESET-NEG",
        obligation: "OB-XIP-RESET",
        evidence: Evidence::Refuses(reset, Wrong::StartsDisabled),
    },
    ContractCheck {
        id: "CHK-XIP-RESET-DATA-POS",
        obligation: "OB-XIP-RESET-DATA",
        evidence: Evidence::Keeps(reset_data),
    },
    ContractCheck {
        id: "CHK-XIP-RESET-DATA-NEG",
        obligation: "OB-XIP-RESET-DATA",
        evidence: Evidence::Refuses(reset_data, Wrong::ResetClearsTheData),
    },
];

/// The windows.
const ASKED: u32 = CACHED << 24;
const LOOKED: u32 = LOOKS << 24;
const FILLED: u32 = FILLS << 24;
const PASSED: u32 = BYPASS << 24;
const OPEN: u32 = SRAM << 24;

impl Port {
    /// A cache whose first flush is over.
    fn ready(wrong: Option<Wrong>) -> Self {
        let mut port = Self::started(wrong);
        port.cycles(FLUSHING);
        port
    }

    fn cycles(&mut self, count: u64) {
        (0..count).for_each(|_| self.block.cycle());
    }

    /// Read a word of the flash memory, wait as long as the bus does, and say how many words the memory was asked for.
    fn gets(&mut self, address: u32) -> Result<usize, String> {
        let before = self.block.memory.asked.len();
        let (word, waits) = self
            .block
            .fetch(address)
            .map_err(|no| format!("{address:#x}: {no:?}"))?;
        let holds = Slow::holds(address & WITHIN & !3);
        held(word == holds, || {
            format!("{address:#x} is {word:#x}, not {holds:#x}")
        })?;
        self.cycles(waits);
        Ok(self.block.memory.asked.len() - before)
    }

    /// Read words, of which the cache has all or none.
    fn finds(&mut self, addresses: &[u32], has_all: bool) -> Result<(), String> {
        for address in addresses {
            let asked = self.gets(*address)?;
            held((asked == 0) == has_all, || {
                format!("{address:#x}: {asked} words were read")
            })?;
        }
        Ok(())
    }

    /// How long the bus waits for a read.
    fn waits_for(&mut self, address: u32, wanted: u64) -> Result<(), String> {
        let answer = self.block.fetch(address).map(|(_, waits)| waits);
        held(answer == Ok(wanted), || {
            format!("{address:#x} takes {answer:?}, not {wanted}")
        })
    }

    /// Write a word, and wait as long as the bus does.
    fn puts(&mut self, address: u32, word: u32) -> Result<(), String> {
        let answer = self.block.put(address, &word.to_le_bytes());
        let waits = answer.map_err(|no| format!("a write at {address:#x}: {no:?}"))?;
        self.cycles(waits);
        Ok(())
    }

    fn refuses(&mut self, address: u32) -> Result<(), String> {
        let answer = self.block.fetch(address);
        held(answer == Err(Refusal::Fault), || {
            format!("{address:#x} is {answer:x?}")
        })?;
        self.refuses_a_write(address)
    }

    fn refuses_a_write(&mut self, address: u32) -> Result<(), String> {
        let answer = self.block.put(address, &[0xEE; 4]);
        held(answer == Err(Refusal::Fault), || {
            format!("a write at {address:#x} is {answer:x?}")
        })
    }

    /// A word of the memory of the cache.
    fn holds(&mut self, address: u32, wanted: u32) -> Result<(), String> {
        let answer = self.block.fetch(address).map(|(word, _)| word);
        held(answer == Ok(wanted), || {
            format!("{address:#x} is {answer:x?}, not {wanted:#x}")
        })
    }

    fn counts(&mut self, hits: u32, all: u32) -> Result<(), String> {
        self.reads(CTR_HIT, hits, "the hits")?;
        self.reads(CTR_ACC, all, "all reads")
    }

    /// Start a stream at `address`.
    fn streams(&mut self, address: u32, length: u32) -> Result<(), String> {
        self.writes(STREAM_ADDR, address)?;
        self.writes(STREAM_CTR, length)
    }

    fn asks(&self, wanted: bool, why: &str) -> Result<(), String> {
        held(self.block.is_requested() == wanted, || {
            format!("{why}: not {wanted}")
        })
    }
}

/// Of so many reads of the memory the last ones, by their address.
fn asked(port: &Port, wanted: &[u32]) -> Result<(), String> {
    let asked = &port.block.memory.asked;
    held(asked.ends_with(wanted), || {
        format!("the memory was asked for {asked:x?}, not {wanted:x?}")
    })
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.writes(0x14, 0x1000_0100)?;
    port.writes(0x18, 9)?;
    port.reads(0x14, 0x1000_0100, "the address")?;
    port.reads(0x18, 9, "the length")?;
    port.writes(0x18, 1)?;
    port.cycles(20);
    for window in [ASKED, LOOKED, PASSED] {
        port.gets(window)?;
    }
    port.reads(0x00, 3, "the switches")?;
    port.reads(0x04, 0, "the flush")?;
    port.reads(0x08, 1, "the flags")?;
    port.reads(0x0C, 1, "one hit")?;
    port.reads(0x10, 3, "three reads")?;
    port.reads(0x1C, 0x4433_2211, "the word of the stream")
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

fn size(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    let all: Vec<u32> = (0..2048).map(|line| ASKED + 8 * line).collect();
    port.finds(&all, false)?;
    port.finds(&all, true)?;
    // a third line for each set
    let more: Vec<u32> = (0..1024).map(|line| ASKED + 0x4000 + 8 * line).collect();
    port.finds(&more, false)
}

fn address(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    for window in [LOOKED, PASSED] {
        port.block
            .fetch(window + 0xFF_FFFE)
            .map_err(|no| format!("{no:?}"))?;
        asked(&port, &[0xFF_FFFC])?;
    }
    port.finds(&[FILLED + 0xAB_CDE8], false)?;
    port.finds(&[ASKED + 0xAB_CDE8], true)
}

fn hit(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.finds(&[ASKED + 0x100], false)?;
    port.finds(&[ASKED + 0x100, LOOKED + 0x100], true)
}

fn fill(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.finds(&[ASKED + 0x104], false)?;
    port.finds(&[ASKED + 0x100, ASKED + 0x104], true)
}

/// The choice: the lower one first, and the bus waits for both.
fn fill_order(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.waits_for(ASKED + 0x104, 40)?;
    asked(&port, &[0x100, 0x104])
}

/// The choice: an empty place, or the line whose last use is longer ago.
fn replace(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    let [a, b, c] = [0, 0x2000, 0x4000].map(|line| ASKED + 0x100 + line);
    port.finds(&[a, b], false)?;
    port.finds(&[a], true)?;
    port.finds(&[c], false)?;
    port.finds(&[a, c], true)?;
    port.puts(c, 0)?;
    port.finds(&[b], false)?;
    port.finds(&[a, b], true)
}

fn look(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.finds(&[LOOKED + 0x100, LOOKED + 0x100, ASKED + 0x100], false)
}

fn refill(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.finds(&[FILLED + 0x100, FILLED + 0x100], false)?;
    port.finds(&[ASKED + 0x100, ASKED + 0x104], true)
}

/// The choice: it is replaced where it stands.
fn fill_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.finds(&[ASKED + 0x100, ASKED + 0x2100], false)?;
    // another word in the first line
    port.writes(CTRL, 0)?;
    port.puts(OPEN + 0x100, 0xEEEE_EEEE)?;
    port.writes(CTRL, 3)?;
    port.finds(&[FILLED + 0x100], false)?;
    port.finds(&[ASKED + 0x100, ASKED + 0x2100], true)
}

fn bypass(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.finds(
        &[
            PASSED + 0x100,
            PASSED + 0x100,
            ASKED + 0x100,
            PASSED + 0x100,
        ],
        false,
    )
}

fn off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.writes(CTRL, 0)?;
    for window in [ASKED, LOOKED, FILLED, PASSED] {
        port.finds(&[window + 0x100, window + 0x100], false)?;
    }
    port.writes(CTRL, 3)?;
    port.finds(&[ASKED + 0x100], false)
}

/// The choice: it is.
fn off_keeps(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.finds(&[ASKED + 0x100], false)?;
    port.writes(CTRL, 0)?;
    port.writes(CTRL, 3)?;
    port.finds(&[ASKED + 0x100], true)
}

fn delete(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.finds(&[ASKED + 0x100, ASKED + 0x108, ASKED + 0x2100], false)?;
    port.puts(ASKED + 0x104, 0xEEEE_EEEE)?;
    port.finds(&[ASKED + 0x108, ASKED + 0x2100], true)?;
    port.finds(&[ASKED + 0x100], false)
}

/// The choice: it does not.
fn delete_off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.finds(&[ASKED + 0x100], false)?;
    port.writes(CTRL, 0)?;
    port.puts(ASKED + 0x100, 0)?;
    port.writes(CTRL, 3)?;
    port.finds(&[ASKED + 0x100], true)
}

fn bad_write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.finds(&[ASKED + 0x100], false)?;
    let others = [LOOKED, FILLED, PASSED].map(|window| window + 0x100);
    for window in others {
        port.refuses_a_write(window)?;
    }
    port.writes(CTRL, 1)?;
    for window in others {
        port.puts(window, 0)?;
    }
    port.finds(&[ASKED + 0x100], true)
}

fn hit_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.gets(ASKED + 0x100)?;
    port.waits_for(ASKED + 0x100, 0)?;
    port.waits_for(LOOKED + 0x100, 0)
}

fn miss_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.waits_for(LOOKED + 0x100, 20)?;
    port.cycles(20);
    port.waits_for(PASSED + 0x100, 20)
}

fn busy(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.gets(ASKED + 0x100)?;
    port.waits_for(PASSED + 0x200, 20)?;
    port.cycles(5);
    port.waits_for(ASKED + 0x100, 15)?;
    port.waits_for(PASSED + 0x200, 35)
}

/// The choice: it is refused.
fn unanswered(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.block.memory.end = 0x100;
    for window in [ASKED, PASSED] {
        let answer = port.block.fetch(window + 0x100);
        held(answer == Err(Refusal::Unanswered), || {
            format!("{window:#x}: {answer:x?}")
        })?;
    }
    Ok(())
}

fn sram(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.writes(CTRL, 0)?;
    for word in 0..0x1000 {
        port.puts(OPEN + 4 * word, !word)?;
    }
    for word in 0..0x1000 {
        port.holds(OPEN + 4 * word, !word)?;
        port.holds(OPEN + 4 * word + 0x4000 * (1 + word % 1023), !word)?;
    }
    port.block
        .put(OPEN + 0x21, &[0xAB])
        .map_err(|no| format!("{no:?}"))?;
    port.block
        .put(OPEN + 0x22, &[0xCD, 0xEF])
        .map_err(|no| format!("{no:?}"))?;
    port.holds(OPEN + 0x20, 0xEFCD_ABF7)
}

fn sram_on(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.refuses(OPEN)?;
    port.writes(CTRL, 0)?;
    port.holds(OPEN, 0)
}

/// The choice: the first line of a set is in the lower half, the second one in the upper half.
fn sram_place(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.finds(&[ASKED + 0x100, ASKED + 0x2100, ASKED + 0x5FF8], false)?;
    port.writes(CTRL, 0)?;
    port.holds(OPEN + 0x100, Slow::holds(0x100))?;
    port.holds(OPEN + 0x104, Slow::holds(0x104))?;
    port.holds(OPEN + 0x2100, Slow::holds(0x2100))?;
    port.holds(OPEN + 0x1FF8, Slow::holds(0x5FF8))
}

fn sram_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.writes(CTRL, 0)?;
    port.waits_for(OPEN, 0)?;
    for (cycles, waits) in [(1, 1), (2, 0)] {
        port.puts(OPEN, 1)?;
        port.cycles(cycles);
        port.waits_for(OPEN + 0x40, waits)?;
        port.cycles(waits + 1);
        port.waits_for(OPEN + 0x40, 0)?;
    }
    Ok(())
}

fn power_down(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.writes(CTRL, 0xB)?;
    port.reads(CTRL, 0xA, "it is powered down")?;
    port.writes(CTRL, 0xB)?;
    port.reads(CTRL, 0xA, "and stays disabled")?;
    port.finds(&[ASKED + 0x100, ASKED + 0x100], false)?;
    port.writes(CTRL, 3)?;
    port.reads(CTRL, 3, "it is powered again")
}

fn power_sram(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.writes(CTRL, 8)?;
    port.refuses(OPEN)?;
    port.writes(CTRL, 0)?;
    port.holds(OPEN, 0)
}

fn power_keeps(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.finds(&[ASKED + 0x100], false)?;
    port.writes(CTRL, 8)?;
    port.writes(CTRL, 0)?;
    port.holds(OPEN + 0x100, Slow::holds(0x100))?;
    port.writes(CTRL, 3)?;
    port.finds(&[ASKED + 0x100], true)
}

/// The choice: zeros.
fn power_up(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.writes(CTRL, 0)?;
    [0, 0x1FFC, 0x3FFC]
        .iter()
        .try_for_each(|at| port.holds(OPEN + at, 0))
}

fn flush(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    let lines = [0x100, 0x2100, 0x1FF8, 0x3FF8].map(|at| ASKED + at);
    port.finds(&lines, false)?;
    port.writes(FLUSH, 0)?;
    port.finds(&lines, true)?;
    port.writes(FLUSH, 1)?;
    port.finds(&lines, false)
}

fn flush_data(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.writes(CTRL, 0)?;
    port.puts(OPEN + 0x40, 0x1234_5678)?;
    port.writes(FLUSH, 1)?;
    port.cycles(FLUSHING);
    port.holds(OPEN + 0x40, 0x1234_5678)
}

/// The choice: 1,025.
fn flush_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for _ in 0..2 {
        port.cycles(1024);
        port.reads(STAT, 2, "after 1,024 cycles")?;
        port.cycles(1);
        port.reads(STAT, 3, "after one more")?;
        port.writes(FLUSH, 1)?;
    }
    Ok(())
}

fn flush_wait(wrong: Option<Wrong>) -> Result<(), String> {
    for window in [ASKED, LOOKED, PASSED] {
        let mut port = Port::started(wrong);
        port.cycles(1000);
        port.waits_for(window + 0x100, if window == ASKED { 65 } else { 45 })?;
    }
    let mut port = Port::started(wrong);
    port.cycles(1000);
    let waits = port.block.put(ASKED + 0x100, &[0; 4]);
    held(waits == Ok(25), || format!("a write waits {waits:?}"))
}

fn flush_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.cycles(1000);
    let waits = [(FLUSH, false), (FLUSH, true), (STAT, false)]
        .map(|(at, is_write)| port.block.waits(at, is_write));
    held(waits == [25, 0, 0], || {
        format!("the registers wait {waits:?}")
    })?;
    port.cycles(25);
    let waits = port.block.waits(FLUSH, false);
    held(waits == 0, || format!("it waits {waits} afterwards"))?;
    port.reads(FLUSH, 0, "it is over")
}

/// The choice: it begins anew.
fn flush_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.cycles(1000);
    port.writes(FLUSH, 1)?;
    port.cycles(1024);
    port.reads(STAT, 2, "the second one is under way")?;
    port.cycles(1);
    port.reads(STAT, 3, "it is over")
}

/// The choice: it does.
fn flush_off(wrong: Option<Wrong>) -> Result<(), String> {
    for control in [0, 8] {
        let mut port = Port::ready(wrong);
        port.finds(&[ASKED + 0x100], false)?;
        port.writes(CTRL, control)?;
        port.writes(FLUSH, 1)?;
        port.reads(STAT, 2, "it is under way")?;
        port.cycles(FLUSHING);
        port.writes(CTRL, 3)?;
        port.finds(&[ASKED + 0x100], false)?;
    }
    Ok(())
}

/// The choice: it is done, and counted.
fn flush_sram(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(CTRL, 0)?;
    port.puts(OPEN + 0x40, 0x1234_5678)?;
    port.holds(OPEN + 0x40, 0x1234_5678)?;
    port.cycles(FLUSHING);
    port.puts(OPEN + 0x44, 1)?;
    port.holds(OPEN + 0x40, 0x1234_5678)?;
    let risky = port.block.notes().risky;
    held(risky == 1, || format!("{risky} writes are counted"))
}

fn ready(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads(STAT, 2, "during the first flush")?;
    port.cycles(FLUSHING);
    port.reads(STAT, 3, "after it")
}

fn count(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    for (n, window) in [ASKED, LOOKED, FILLED, PASSED].iter().enumerate() {
        port.gets(window + 0x100)?;
        port.reads(CTR_ACC, n as u32 + 1, "one more")?;
    }
    port.writes(CTRL, 0)?;
    port.gets(ASKED + 0x100)?;
    port.reads(CTR_ACC, 5, "while the cache is disabled")
}

fn count_hit(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    for (address, hits) in [
        (ASKED, 0),
        (ASKED + 4, 1),
        (LOOKED, 2),
        (LOOKED + 8, 2),
        (PASSED, 2),
        (FILLED, 2),
    ] {
        port.gets(address)?;
        port.reads(CTR_HIT, hits, "the hits")?;
    }
    Ok(())
}

fn count_write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.gets(ASKED + 0x100)?;
    port.puts(ASKED + 0x100, 0)?;
    port.refuses_a_write(PASSED)?;
    port.counts(0, 1)
}

/// The choice: they are not.
fn count_sram(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.writes(CTRL, 0)?;
    port.holds(OPEN, 0)?;
    port.puts(OPEN, 1)?;
    port.counts(0, 0)
}

fn count_end(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.gets(ASKED + 0x100)?;
    port.block.hits = u32::MAX - 1;
    port.block.accesses = u32::MAX - 1;
    port.gets(ASKED + 0x100)?;
    port.counts(u32::MAX, u32::MAX)?;
    port.gets(ASKED + 0x100)?;
    port.counts(u32::MAX, u32::MAX)
}

fn count_clear(wrong: Option<Wrong>) -> Result<(), String> {
    for place in 0..4 {
        let mut port = Port::ready(wrong);
        for _ in 0..4 {
            port.gets(ASKED + 0x100)?;
        }
        port.counts(3, 4)?;
        port.writes(CTR_HIT + place * 0x1000, 0)?;
        port.counts(0, 4)?;
        port.writes(CTR_ACC + place * 0x1000, 1)?;
        port.counts(0, 0)?;
    }
    Ok(())
}

fn stream(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.streams(ASKED + 0x100, 5)?;
    for word in 0..5 {
        port.cycles(20);
        port.reads(STREAM_FIFO, Slow::holds(0x100 + 4 * word), "the next word")?;
    }
    port.cycles(100);
    port.reads(STAT, 3, "no more words come")
}

fn stream_count(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.streams(ASKED + 0x103, 9)?;
    for word in 0..9 {
        port.reads(STREAM_ADDR, ASKED + 0x100 + 4 * word, "the next address")?;
        port.reads(STREAM_CTR, 9 - word, "what is left")?;
        port.cycles(19);
        port.reads(STREAM_CTR, 9 - word, "a cycle too early")?;
        port.cycles(1);
        port.block.take();
    }
    port.cycles(100);
    port.reads(STREAM_ADDR, ASKED + 0x124, "the end")?;
    port.reads(STREAM_CTR, 0, "nothing is left")
}

fn stream_stop(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.streams(ASKED + 0x100, 5)?;
    port.cycles(30);
    port.writes(STREAM_CTR, 0)?;
    port.cycles(100);
    port.reads(STAT, 1, "one word has come")?;
    port.reads(STREAM_CTR, 0, "it is over")?;
    port.reads(STREAM_ADDR, ASKED + 0x104, "the dropped one does not count")
}

/// The choice: it drops the read that is under way.
fn stream_change(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.streams(ASKED + 0x200, 2)?;
    port.cycles(10);
    port.writes(STREAM_ADDR, ASKED + 0x100)?;
    port.cycles(19);
    port.reads(STAT, 3, "the first one is dropped")?;
    port.cycles(1);
    port.reads(STREAM_FIFO, Slow::holds(0x100), "from the new address")?;
    port.reads(STREAM_CTR, 1, "one is left")?;
    port.cycles(10);
    port.writes(STREAM_CTR, 2)?;
    port.cycles(19);
    port.reads(STAT, 3, "that one is dropped too")?;
    port.cycles(1);
    port.reads(STREAM_FIFO, Slow::holds(0x104), "and read again")
}

fn stream_pause(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.waits_for(ASKED + 0x200, 40)?;
    port.streams(ASKED + 0x100, 1)?;
    port.cycles(40 + 7 + 19);
    port.reads(STAT, 3, "a cycle too early")?;
    port.cycles(1);
    port.reads(STAT, 1, "seven cycles after the miss")?;
    // a hit makes no pause
    port.block.take();
    port.waits_for(ASKED + 0x200, 0)?;
    port.writes(STREAM_CTR, 1)?;
    port.cycles(20);
    port.reads(STAT, 1, "at once after a hit")
}

/// The choice: it waits.
fn stream_wait(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.gets(ASKED + 0x200)?;
    port.cycles(PAUSE);
    port.streams(ASKED + 0x100, 1)?;
    port.cycles(5);
    port.waits_for(ASKED + 0x200, 0)?;
    port.waits_for(PASSED + 0x200, 15 + 20)?;
    port.cycles(15);
    port.reads(STAT, 1, "the word of the stream is there")
}

/// The choice: it does.
fn stream_bypass(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.waits_for(PASSED + 0x200, 20)?;
    port.streams(ASKED + 0x100, 1)?;
    port.cycles(20 + 7 + 19);
    port.reads(STAT, 3, "a cycle too early")?;
    port.cycles(1);
    port.reads(STAT, 1, "seven cycles after the read")
}

/// The choice: none of the three.
fn stream_cache(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.gets(ASKED + 0x100)?;
    port.streams(ASKED + 0x100, 4)?;
    port.cycles(7 + 40);
    asked(&port, &[0x100, 0x104, 0x100, 0x104])?;
    port.block.take();
    port.cycles(20);
    port.counts(0, 1)?;
    port.writes(STREAM_CTR, 0)?;
    port.finds(&[ASKED + 0x108], false)
}

/// The choice: it begins no read.
fn stream_flush(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.streams(ASKED + 0x100, 1)?;
    port.cycles(FLUSHING + 19);
    port.reads(STAT, 3, "a cycle too early")?;
    port.cycles(1);
    port.reads(STAT, 1, "after the flush")
}

/// The choice: it does not.
fn stream_room(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.streams(ASKED + 0x100, 3)?;
    port.cycles(200);
    asked(&port, &[0x100, 0x104])?;
    port.block.take();
    port.cycles(20);
    asked(&port, &[0x104, 0x108])?;
    port.reads(STAT, 5, "the queue is full again")
}

fn fifo(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.streams(ASKED + 0x100, 4)?;
    for flags in [3, 1, 5, 5] {
        port.reads(STAT, flags, "so many words are there")?;
        port.cycles(20);
    }
    port.reads(STREAM_CTR, 2, "two had no room")
}

fn fifo_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.streams(ASKED + 0x100, 2)?;
    port.cycles(40);
    port.reads(STREAM_FIFO, Slow::holds(0x100), "the oldest one")?;
    port.reads(STAT, 1, "one is left")?;
    port.reads(STREAM_FIFO, Slow::holds(0x104), "the other one")?;
    port.reads(STAT, 3, "none is left")
}

/// The choice: 0.
fn fifo_empty(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.reads(STREAM_FIFO, 0, "nothing is there")?;
    port.reads(STAT, 3, "and nothing has changed")
}

fn aux(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.streams(ASKED + 0x100, 2)?;
    port.cycles(40);
    for word in [0x100, 0x104] {
        let found = port.block.take();
        held(found == Slow::holds(word), || {
            format!("{found:#x} is not the word at {word:#x}")
        })?;
    }
    port.reads(STAT, 3, "both are gone")
}

fn request(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.asks(false, "before the stream")?;
    port.streams(ASKED + 0x100, 1)?;
    port.cycles(20);
    port.asks(true, "with a word")?;
    port.block.take();
    port.asks(false, "without one")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for _ in 0..2 {
        for (at, word) in [
            (CTRL, 3),
            (STAT, 2),
            (CTR_HIT, 0),
            (CTR_ACC, 0),
            (STREAM_ADDR, 0),
            (STREAM_CTR, 0),
        ] {
            port.reads(at, word, "after a reset")?;
        }
        port.refuses(OPEN)?;
        port.cycles(FLUSHING);
        port.reads(STAT, 3, "after the flush")?;
        port.finds(&[ASKED + 0x100], false)?;
        port.finds(&[ASKED + 0x100], true)?;
        port.streams(ASKED + 0x100, 9)?;
        port.cycles(70);
        port.writes(CTRL, 8)?;
        port.block.reset();
    }
    Ok(())
}

fn reset_data(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::ready(wrong);
    port.writes(CTRL, 0)?;
    port.puts(OPEN + 0x40, 0x1234_5678)?;
    port.block.reset();
    port.cycles(FLUSHING);
    port.writes(CTRL, 0)?;
    port.holds(OPEN + 0x40, 0x1234_5678)
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract = include_str!("../../../../profiles/rp2040-xip-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}

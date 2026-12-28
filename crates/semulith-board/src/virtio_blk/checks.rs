//! The disk's contract checks, realized (`P7-COMPUTER.2`).
//!
//! [`crate::contract`] says what a check is, and [`wrong`] has the disks that each break one of the
//! contract's 58 obligations. [`super::bench`] is the machine around them.
//!
//! Twenty-one obligations record what the specification leaves open. Their examinations hold the model to
//! its own choice, which is not a fact about the standard: the first line of each says so.
use super::bench::{
    Bench, Data, Device, ANSWER, AVAILABLE, BASE, BOTH, DATA, HEADER_AT, NEXT, OUT, TABLE, USED,
};
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use AccessWidth::{B, D, H, W};

mod wrong;
use wrong::{Port, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-VBLK-LAYOUT-POS",
        obligation: "OB-VBLK-LAYOUT",
        evidence: Evidence::Keeps(layout),
    },
    ContractCheck {
        id: "CHK-VBLK-LAYOUT-NEG",
        obligation: "OB-VBLK-LAYOUT",
        evidence: Evidence::Refuses(layout, Wrong::StatusElsewhere),
    },
    ContractCheck {
        id: "CHK-VBLK-MAGIC-POS",
        obligation: "OB-VBLK-MAGIC",
        evidence: Evidence::Keeps(magic),
    },
    ContractCheck {
        id: "CHK-VBLK-MAGIC-NEG",
        obligation: "OB-VBLK-MAGIC",
        evidence: Evidence::Refuses(magic, Wrong::LegacyVersion),
    },
    ContractCheck {
        id: "CHK-VBLK-DEVICE-ID-POS",
        obligation: "OB-VBLK-DEVICE-ID",
        evidence: Evidence::Keeps(device_id),
    },
    ContractCheck {
        id: "CHK-VBLK-DEVICE-ID-NEG",
        obligation: "OB-VBLK-DEVICE-ID",
        evidence: Evidence::Refuses(device_id, Wrong::NetworkCard),
    },
    ContractCheck {
        id: "CHK-VBLK-VENDOR-POS",
        obligation: "OB-VBLK-VENDOR",
        evidence: Evidence::Keeps(vendor),
    },
    ContractCheck {
        id: "CHK-VBLK-VENDOR-NEG",
        obligation: "OB-VBLK-VENDOR",
        evidence: Evidence::Refuses(vendor, Wrong::AnotherVendor),
    },
    ContractCheck {
        id: "CHK-VBLK-ACCESS-32-POS",
        obligation: "OB-VBLK-ACCESS-32",
        evidence: Evidence::Keeps(access_32),
    },
    ContractCheck {
        id: "CHK-VBLK-ACCESS-32-NEG",
        obligation: "OB-VBLK-ACCESS-32",
        evidence: Evidence::Refuses(access_32, Wrong::RefusesHalves),
    },
    ContractCheck {
        id: "CHK-VBLK-ACCESS-OTHER-POS",
        obligation: "OB-VBLK-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-VBLK-ACCESS-OTHER-NEG",
        obligation: "OB-VBLK-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::AnswersBytes),
    },
    ContractCheck {
        id: "CHK-VBLK-DIRECTION-POS",
        obligation: "OB-VBLK-DIRECTION",
        evidence: Evidence::Keeps(direction),
    },
    ContractCheck {
        id: "CHK-VBLK-DIRECTION-NEG",
        obligation: "OB-VBLK-DIRECTION",
        evidence: Evidence::Refuses(direction, Wrong::OnesForWriteOnly),
    },
    ContractCheck {
        id: "CHK-VBLK-SHARED-MEMORY-POS",
        obligation: "OB-VBLK-SHARED-MEMORY",
        evidence: Evidence::Keeps(shared_memory),
    },
    ContractCheck {
        id: "CHK-VBLK-SHARED-MEMORY-NEG",
        obligation: "OB-VBLK-SHARED-MEMORY",
        evidence: Evidence::Refuses(shared_memory, Wrong::EmptyRegion),
    },
    ContractCheck {
        id: "CHK-VBLK-FEATURE-WORDS-POS",
        obligation: "OB-VBLK-FEATURE-WORDS",
        evidence: Evidence::Keeps(feature_words),
    },
    ContractCheck {
        id: "CHK-VBLK-FEATURE-WORDS-NEG",
        obligation: "OB-VBLK-FEATURE-WORDS",
        evidence: Evidence::Refuses(feature_words, Wrong::OneFeatureWord),
    },
    ContractCheck {
        id: "CHK-VBLK-FEATURES-MUST-POS",
        obligation: "OB-VBLK-FEATURES-MUST",
        evidence: Evidence::Keeps(features_must),
    },
    ContractCheck {
        id: "CHK-VBLK-FEATURES-MUST-NEG",
        obligation: "OB-VBLK-FEATURES-MUST",
        evidence: Evidence::Refuses(features_must, Wrong::NoVersion1),
    },
    ContractCheck {
        id: "CHK-VBLK-FEATURES-CHOICE-POS",
        obligation: "OB-VBLK-FEATURES-CHOICE",
        evidence: Evidence::Keeps(features_choice),
    },
    ContractCheck {
        id: "CHK-VBLK-FEATURES-CHOICE-NEG",
        obligation: "OB-VBLK-FEATURES-CHOICE",
        evidence: Evidence::Refuses(features_choice, Wrong::OffersQueues),
    },
    ContractCheck {
        id: "CHK-VBLK-FEATURES-OK-POS",
        obligation: "OB-VBLK-FEATURES-OK",
        evidence: Evidence::Keeps(features_ok),
    },
    ContractCheck {
        id: "CHK-VBLK-FEATURES-OK-NEG",
        obligation: "OB-VBLK-FEATURES-OK",
        evidence: Evidence::Refuses(features_ok, Wrong::AcceptsAnything),
    },
    ContractCheck {
        id: "CHK-VBLK-FEATURES-VERSION-POS",
        obligation: "OB-VBLK-FEATURES-VERSION",
        evidence: Evidence::Keeps(features_version),
    },
    ContractCheck {
        id: "CHK-VBLK-FEATURES-VERSION-NEG",
        obligation: "OB-VBLK-FEATURES-VERSION",
        evidence: Evidence::Refuses(features_version, Wrong::AcceptsOldDrivers),
    },
    ContractCheck {
        id: "CHK-VBLK-FEATURES-LATE-POS",
        obligation: "OB-VBLK-FEATURES-LATE",
        evidence: Evidence::Keeps(features_late),
    },
    ContractCheck {
        id: "CHK-VBLK-FEATURES-LATE-NEG",
        obligation: "OB-VBLK-FEATURES-LATE",
        evidence: Evidence::Refuses(features_late, Wrong::TakesLateFeatures),
    },
    ContractCheck {
        id: "CHK-VBLK-STATUS-POS",
        obligation: "OB-VBLK-STATUS",
        evidence: Evidence::Keeps(status),
    },
    ContractCheck {
        id: "CHK-VBLK-STATUS-NEG",
        obligation: "OB-VBLK-STATUS",
        evidence: Evidence::Refuses(status, Wrong::HidesDriverOk),
    },
    ContractCheck {
        id: "CHK-VBLK-STATUS-CLEAR-POS",
        obligation: "OB-VBLK-STATUS-CLEAR",
        evidence: Evidence::Keeps(status_clear),
    },
    ContractCheck {
        id: "CHK-VBLK-STATUS-CLEAR-NEG",
        obligation: "OB-VBLK-STATUS-CLEAR",
        evidence: Evidence::Refuses(status_clear, Wrong::ClearsFlags),
    },
    ContractCheck {
        id: "CHK-VBLK-RESET-POS",
        obligation: "OB-VBLK-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-VBLK-RESET-NEG",
        obligation: "OB-VBLK-RESET",
        evidence: Evidence::Refuses(reset, Wrong::ResetKeepsInterrupts),
    },
    ContractCheck {
        id: "CHK-VBLK-RESET-REST-POS",
        obligation: "OB-VBLK-RESET-REST",
        evidence: Evidence::Keeps(reset_rest),
    },
    ContractCheck {
        id: "CHK-VBLK-RESET-REST-NEG",
        obligation: "OB-VBLK-RESET-REST",
        evidence: Evidence::Refuses(reset_rest, Wrong::ResetKeepsFeatures),
    },
    ContractCheck {
        id: "CHK-VBLK-BEFORE-DRIVER-OK-POS",
        obligation: "OB-VBLK-BEFORE-DRIVER-OK",
        evidence: Evidence::Keeps(before_driver_ok),
    },
    ContractCheck {
        id: "CHK-VBLK-BEFORE-DRIVER-OK-NEG",
        obligation: "OB-VBLK-BEFORE-DRIVER-OK",
        evidence: Evidence::Refuses(before_driver_ok, Wrong::EagerDevice),
    },
    ContractCheck {
        id: "CHK-VBLK-EARLY-NOTIFY-POS",
        obligation: "OB-VBLK-EARLY-NOTIFY",
        evidence: Evidence::Keeps(early_notify),
    },
    ContractCheck {
        id: "CHK-VBLK-EARLY-NOTIFY-NEG",
        obligation: "OB-VBLK-EARLY-NOTIFY",
        evidence: Evidence::Refuses(early_notify, Wrong::RemembersEarly),
    },
    ContractCheck {
        id: "CHK-VBLK-NEEDS-RESET-POS",
        obligation: "OB-VBLK-NEEDS-RESET",
        evidence: Evidence::Keeps(needs_reset),
    },
    ContractCheck {
        id: "CHK-VBLK-NEEDS-RESET-NEG",
        obligation: "OB-VBLK-NEEDS-RESET",
        evidence: Evidence::Refuses(needs_reset, Wrong::SilentFailure),
    },
    ContractCheck {
        id: "CHK-VBLK-QUEUE-SELECT-POS",
        obligation: "OB-VBLK-QUEUE-SELECT",
        evidence: Evidence::Keeps(queue_select),
    },
    ContractCheck {
        id: "CHK-VBLK-QUEUE-SELECT-NEG",
        obligation: "OB-VBLK-QUEUE-SELECT",
        evidence: Evidence::Refuses(queue_select, Wrong::TwoQueues),
    },
    ContractCheck {
        id: "CHK-VBLK-QUEUE-SIZE-POS",
        obligation: "OB-VBLK-QUEUE-SIZE",
        evidence: Evidence::Keeps(queue_size),
    },
    ContractCheck {
        id: "CHK-VBLK-QUEUE-SIZE-NEG",
        obligation: "OB-VBLK-QUEUE-SIZE",
        evidence: Evidence::Refuses(queue_size, Wrong::SmallerQueue),
    },
    ContractCheck {
        id: "CHK-VBLK-QUEUE-READY-POS",
        obligation: "OB-VBLK-QUEUE-READY",
        evidence: Evidence::Keeps(queue_ready),
    },
    ContractCheck {
        id: "CHK-VBLK-QUEUE-READY-NEG",
        obligation: "OB-VBLK-QUEUE-READY",
        evidence: Evidence::Refuses(queue_ready, Wrong::WorksWhenTakenBack),
    },
    ContractCheck {
        id: "CHK-VBLK-QUEUE-LOCKED-POS",
        obligation: "OB-VBLK-QUEUE-LOCKED",
        evidence: Evidence::Keeps(queue_locked),
    },
    ContractCheck {
        id: "CHK-VBLK-QUEUE-LOCKED-NEG",
        obligation: "OB-VBLK-QUEUE-LOCKED",
        evidence: Evidence::Refuses(queue_locked, Wrong::MovesLiveQueue),
    },
    ContractCheck {
        id: "CHK-VBLK-QUEUE-RESTART-POS",
        obligation: "OB-VBLK-QUEUE-RESTART",
        evidence: Evidence::Keeps(queue_restart),
    },
    ContractCheck {
        id: "CHK-VBLK-QUEUE-RESTART-NEG",
        obligation: "OB-VBLK-QUEUE-RESTART",
        evidence: Evidence::Refuses(queue_restart, Wrong::GoesOnWhereItWas),
    },
    ContractCheck {
        id: "CHK-VBLK-INTERRUPT-POS",
        obligation: "OB-VBLK-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-VBLK-INTERRUPT-NEG",
        obligation: "OB-VBLK-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::SilentLine),
    },
    ContractCheck {
        id: "CHK-VBLK-INTERRUPT-ACK-POS",
        obligation: "OB-VBLK-INTERRUPT-ACK",
        evidence: Evidence::Keeps(interrupt_ack),
    },
    ContractCheck {
        id: "CHK-VBLK-INTERRUPT-ACK-NEG",
        obligation: "OB-VBLK-INTERRUPT-ACK",
        evidence: Evidence::Refuses(interrupt_ack, Wrong::AckClearsAll),
    },
    ContractCheck {
        id: "CHK-VBLK-GENERATION-POS",
        obligation: "OB-VBLK-GENERATION",
        evidence: Evidence::Keeps(generation),
    },
    ContractCheck {
        id: "CHK-VBLK-GENERATION-NEG",
        obligation: "OB-VBLK-GENERATION",
        evidence: Evidence::Refuses(generation, Wrong::GenerationCounts),
    },
    ContractCheck {
        id: "CHK-VBLK-ADDRESSES-POS",
        obligation: "OB-VBLK-ADDRESSES",
        evidence: Evidence::Keeps(addresses),
    },
    ContractCheck {
        id: "CHK-VBLK-ADDRESSES-NEG",
        obligation: "OB-VBLK-ADDRESSES",
        evidence: Evidence::Refuses(addresses, Wrong::LowHalvesOnly),
    },
    ContractCheck {
        id: "CHK-VBLK-DESCRIPTOR-POS",
        obligation: "OB-VBLK-DESCRIPTOR",
        evidence: Evidence::Keeps(descriptor),
    },
    ContractCheck {
        id: "CHK-VBLK-DESCRIPTOR-NEG",
        obligation: "OB-VBLK-DESCRIPTOR",
        evidence: Evidence::Refuses(descriptor, Wrong::IgnoresNext),
    },
    ContractCheck {
        id: "CHK-VBLK-AVAILABLE-POS",
        obligation: "OB-VBLK-AVAILABLE",
        evidence: Evidence::Keeps(available),
    },
    ContractCheck {
        id: "CHK-VBLK-AVAILABLE-NEG",
        obligation: "OB-VBLK-AVAILABLE",
        evidence: Evidence::Refuses(available, Wrong::AlwaysFirstEntry),
    },
    ContractCheck {
        id: "CHK-VBLK-USED-POS",
        obligation: "OB-VBLK-USED",
        evidence: Evidence::Keeps(used),
    },
    ContractCheck {
        id: "CHK-VBLK-USED-NEG",
        obligation: "OB-VBLK-USED",
        evidence: Evidence::Refuses(used, Wrong::AnnouncesFirst),
    },
    ContractCheck {
        id: "CHK-VBLK-USED-LENGTH-POS",
        obligation: "OB-VBLK-USED-LENGTH",
        evidence: Evidence::Keeps(used_length),
    },
    ContractCheck {
        id: "CHK-VBLK-USED-LENGTH-NEG",
        obligation: "OB-VBLK-USED-LENGTH",
        evidence: Evidence::Refuses(used_length, Wrong::CountsTheRoom),
    },
    ContractCheck {
        id: "CHK-VBLK-WRITES-ONLY-POS",
        obligation: "OB-VBLK-WRITES-ONLY",
        evidence: Evidence::Keeps(writes_only),
    },
    ContractCheck {
        id: "CHK-VBLK-WRITES-ONLY-NEG",
        obligation: "OB-VBLK-WRITES-ONLY",
        evidence: Evidence::Refuses(writes_only, Wrong::ScribblesOnDescriptors),
    },
    ContractCheck {
        id: "CHK-VBLK-FRAMING-POS",
        obligation: "OB-VBLK-FRAMING",
        evidence: Evidence::Keeps(framing),
    },
    ContractCheck {
        id: "CHK-VBLK-FRAMING-NEG",
        obligation: "OB-VBLK-FRAMING",
        evidence: Evidence::Refuses(framing, Wrong::HeaderInOnePart),
    },
    ContractCheck {
        id: "CHK-VBLK-NOTIFY-POS",
        obligation: "OB-VBLK-NOTIFY",
        evidence: Evidence::Keeps(notify),
    },
    ContractCheck {
        id: "CHK-VBLK-NOTIFY-NEG",
        obligation: "OB-VBLK-NOTIFY",
        evidence: Evidence::Refuses(notify, Wrong::OneForEach),
    },
    ContractCheck {
        id: "CHK-VBLK-NOTIFY-LESS-POS",
        obligation: "OB-VBLK-NOTIFY-LESS",
        evidence: Evidence::Keeps(notify_less),
    },
    ContractCheck {
        id: "CHK-VBLK-NOTIFY-LESS-NEG",
        obligation: "OB-VBLK-NOTIFY-LESS",
        evidence: Evidence::Refuses(notify_less, Wrong::SuppressesNotifications),
    },
    ContractCheck {
        id: "CHK-VBLK-USED-NOTIFY-POS",
        obligation: "OB-VBLK-USED-NOTIFY",
        evidence: Evidence::Keeps(used_notify),
    },
    ContractCheck {
        id: "CHK-VBLK-USED-NOTIFY-NEG",
        obligation: "OB-VBLK-USED-NOTIFY",
        evidence: Evidence::Refuses(used_notify, Wrong::AlwaysInterrupts),
    },
    ContractCheck {
        id: "CHK-VBLK-QUEUE-BROKEN-POS",
        obligation: "OB-VBLK-QUEUE-BROKEN",
        evidence: Evidence::Keeps(queue_broken),
    },
    ContractCheck {
        id: "CHK-VBLK-QUEUE-BROKEN-NEG",
        obligation: "OB-VBLK-QUEUE-BROKEN",
        evidence: Evidence::Refuses(queue_broken, Wrong::CarriesOnBroken),
    },
    ContractCheck {
        id: "CHK-VBLK-TIME-POS",
        obligation: "OB-VBLK-TIME",
        evidence: Evidence::Keeps(time),
    },
    ContractCheck {
        id: "CHK-VBLK-TIME-NEG",
        obligation: "OB-VBLK-TIME",
        evidence: Evidence::Refuses(time, Wrong::NeedsTwoCalls),
    },
    ContractCheck {
        id: "CHK-VBLK-ORDER-POS",
        obligation: "OB-VBLK-ORDER",
        evidence: Evidence::Keeps(order),
    },
    ContractCheck {
        id: "CHK-VBLK-ORDER-NEG",
        obligation: "OB-VBLK-ORDER",
        evidence: Evidence::Refuses(order, Wrong::LastFirst),
    },
    ContractCheck {
        id: "CHK-VBLK-CAPACITY-POS",
        obligation: "OB-VBLK-CAPACITY",
        evidence: Evidence::Keeps(capacity),
    },
    ContractCheck {
        id: "CHK-VBLK-CAPACITY-NEG",
        obligation: "OB-VBLK-CAPACITY",
        evidence: Evidence::Refuses(capacity, Wrong::CountsBytes),
    },
    ContractCheck {
        id: "CHK-VBLK-CONFIG-ABSENT-POS",
        obligation: "OB-VBLK-CONFIG-ABSENT",
        evidence: Evidence::Keeps(config_absent),
    },
    ContractCheck {
        id: "CHK-VBLK-CONFIG-ABSENT-NEG",
        obligation: "OB-VBLK-CONFIG-ABSENT",
        evidence: Evidence::Refuses(config_absent, Wrong::ShowsBlockSize),
    },
    ContractCheck {
        id: "CHK-VBLK-REQUEST-POS",
        obligation: "OB-VBLK-REQUEST",
        evidence: Evidence::Keeps(request),
    },
    ContractCheck {
        id: "CHK-VBLK-REQUEST-NEG",
        obligation: "OB-VBLK-REQUEST",
        evidence: Evidence::Refuses(request, Wrong::SectorIs32Bits),
    },
    ContractCheck {
        id: "CHK-VBLK-READ-POS",
        obligation: "OB-VBLK-READ",
        evidence: Evidence::Keeps(read),
    },
    ContractCheck {
        id: "CHK-VBLK-READ-NEG",
        obligation: "OB-VBLK-READ",
        evidence: Evidence::Refuses(read, Wrong::ReadsOneSector),
    },
    ContractCheck {
        id: "CHK-VBLK-WRITE-POS",
        obligation: "OB-VBLK-WRITE",
        evidence: Evidence::Keeps(write),
    },
    ContractCheck {
        id: "CHK-VBLK-WRITE-NEG",
        obligation: "OB-VBLK-WRITE",
        evidence: Evidence::Refuses(write, Wrong::WritesOneSector),
    },
    ContractCheck {
        id: "CHK-VBLK-READ-ONLY-POS",
        obligation: "OB-VBLK-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-VBLK-READ-ONLY-NEG",
        obligation: "OB-VBLK-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::WritesAnyway),
    },
    ContractCheck {
        id: "CHK-VBLK-FLUSH-POS",
        obligation: "OB-VBLK-FLUSH",
        evidence: Evidence::Keeps(flush),
    },
    ContractCheck {
        id: "CHK-VBLK-FLUSH-NEG",
        obligation: "OB-VBLK-FLUSH",
        evidence: Evidence::Refuses(flush, Wrong::FlushesNothing),
    },
    ContractCheck {
        id: "CHK-VBLK-STABLE-POS",
        obligation: "OB-VBLK-STABLE",
        evidence: Evidence::Keeps(stable),
    },
    ContractCheck {
        id: "CHK-VBLK-STABLE-NEG",
        obligation: "OB-VBLK-STABLE",
        evidence: Evidence::Refuses(stable, Wrong::ForgetsWithoutFlush),
    },
    ContractCheck {
        id: "CHK-VBLK-POWER-LOSS-POS",
        obligation: "OB-VBLK-POWER-LOSS",
        evidence: Evidence::Keeps(power_loss),
    },
    ContractCheck {
        id: "CHK-VBLK-POWER-LOSS-NEG",
        obligation: "OB-VBLK-POWER-LOSS",
        evidence: Evidence::Refuses(power_loss, Wrong::KeepsVolatile),
    },
    ContractCheck {
        id: "CHK-VBLK-GET-ID-POS",
        obligation: "OB-VBLK-GET-ID",
        evidence: Evidence::Keeps(get_id),
    },
    ContractCheck {
        id: "CHK-VBLK-GET-ID-NEG",
        obligation: "OB-VBLK-GET-ID",
        evidence: Evidence::Refuses(get_id, Wrong::ShortId),
    },
    ContractCheck {
        id: "CHK-VBLK-ID-STRING-POS",
        obligation: "OB-VBLK-ID-STRING",
        evidence: Evidence::Keeps(id_string),
    },
    ContractCheck {
        id: "CHK-VBLK-ID-STRING-NEG",
        obligation: "OB-VBLK-ID-STRING",
        evidence: Evidence::Refuses(id_string, Wrong::AnotherId),
    },
    ContractCheck {
        id: "CHK-VBLK-STATUS-OK-POS",
        obligation: "OB-VBLK-STATUS-OK",
        evidence: Evidence::Keeps(status_ok),
    },
    ContractCheck {
        id: "CHK-VBLK-STATUS-OK-NEG",
        obligation: "OB-VBLK-STATUS-OK",
        evidence: Evidence::Refuses(status_ok, Wrong::OkIsOne),
    },
    ContractCheck {
        id: "CHK-VBLK-STATUS-UNSUPPORTED-POS",
        obligation: "OB-VBLK-STATUS-UNSUPPORTED",
        evidence: Evidence::Keeps(status_unsupported),
    },
    ContractCheck {
        id: "CHK-VBLK-STATUS-UNSUPPORTED-NEG",
        obligation: "OB-VBLK-STATUS-UNSUPPORTED",
        evidence: Evidence::Refuses(status_unsupported, Wrong::UnsupportedIsError),
    },
    ContractCheck {
        id: "CHK-VBLK-STATUS-ERROR-POS",
        obligation: "OB-VBLK-STATUS-ERROR",
        evidence: Evidence::Keeps(status_error),
    },
    ContractCheck {
        id: "CHK-VBLK-STATUS-ERROR-NEG",
        obligation: "OB-VBLK-STATUS-ERROR",
        evidence: Evidence::Refuses(status_error, Wrong::ErrorIsOk),
    },
    ContractCheck {
        id: "CHK-VBLK-BEYOND-POS",
        obligation: "OB-VBLK-BEYOND",
        evidence: Evidence::Keeps(beyond),
    },
    ContractCheck {
        id: "CHK-VBLK-BEYOND-NEG",
        obligation: "OB-VBLK-BEYOND",
        evidence: Evidence::Refuses(beyond, Wrong::ReadsWhatIsThere),
    },
    ContractCheck {
        id: "CHK-VBLK-REQUEST-SHORT-POS",
        obligation: "OB-VBLK-REQUEST-SHORT",
        evidence: Evidence::Keeps(request_short),
    },
    ContractCheck {
        id: "CHK-VBLK-REQUEST-SHORT-NEG",
        obligation: "OB-VBLK-REQUEST-SHORT",
        evidence: Evidence::Refuses(request_short, Wrong::AnswersAnyway),
    },
];

/// `Status` of a device that has started and then needs a reset.
const STOPPED: u32 = 15 | DEVICE_NEEDS_RESET;

/// A machine whose driver has started the disk, with a queue of four descriptors.
fn machine(wrong: Option<Wrong>) -> Bench<Port> {
    let mut bench = Port::bench(wrong);
    bench.start(BOTH);
    bench
}

impl Bench<Port> {
    /// The power goes and comes back, and the driver starts again.
    fn restart(&mut self) {
        self.device.restart();
        self.start(BOTH);
    }

    /// Hold the number of forbidden accesses to `wanted`.
    fn counted(&self, wanted: u64) -> Result<(), String> {
        let count = self.device.part.forbidden();
        held(count == wanted, || {
            format!("{count} accesses are counted, not {wanted}")
        })
    }

    /// Read one sector and hold each byte of it to `wanted`.
    fn holds(&mut self, sector: u64, wanted: u8, why: &str) -> Result<(), String> {
        self.ask(READ, sector, &Data::Room(512));
        self.answered(0, why)?;
        self.filled(0, wanted, why)
    }

    /// Offer two reads of one sector each, the second with a header, data and a status of its own.
    fn offer_two(&mut self) {
        self.lay_out(READ, 5, &Data::Room(512));
        self.ram.put(HEADER_AT + 0x20, &[0; 16]);
        self.ram.put(HEADER_AT + 0x28, &[6]);
        self.describe(3, HEADER_AT + 0x20, 16, NEXT, 4);
        self.describe(4, DATA + 512, 512, NEXT | OUT, 5);
        self.describe(5, ANSWER + 1, 1, OUT, 0);
        self.offer(0);
        self.offer(3);
    }
}

fn layout(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    for (offset, value) in [
        (0x000, 0x7472_6976),
        (0x004, 2),
        (0x008, 2),
        (0x034, 128),
        (0x044, 1),
        (0x060, 0),
        (0x070, 15),
        (0x0b0, u32::MAX),
        (0x0fc, 0),
        (0x100, 8),
    ] {
        bench.is(offset, value, "each register has its own place")?;
    }
    bench.ask(READ, 1, &Data::Room(512));
    bench.is(
        0x060,
        1,
        "a request reaches the device by the registers that are only written",
    )?;
    bench.writes(0x064, 1);
    bench.is(0x060, 0, "and so does an acknowledgement")
}

fn magic(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Port::bench(wrong);
    bench.is(MAGIC_VALUE, 0x7472_6976, "the letters virt")?;
    bench.is(VERSION, 2, "not the legacy interface")
}

fn device_id(wrong: Option<Wrong>) -> Result<(), String> {
    Port::bench(wrong).is(DEVICE_ID, 2, "a block device")
}

/// The choice: the letters SEML.
fn vendor(wrong: Option<Wrong>) -> Result<(), String> {
    Port::bench(wrong).is(VENDOR_ID, 0x4C4D_4553, "the laboratory's own")
}

fn access_32(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    bench.is(CONFIG, 8, "the lower half of a field of 64 bits")?;
    bench.is(CONFIG + 4, 0, "and its upper half")?;
    bench.is(CONFIG + 12, 126, "a field of 32 bits")?;
    bench.is(STATUS, 15, "a register")
}

/// The choice: refused, but for parts of a field.
fn access_other(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    let port = &mut bench.device;
    for (offset, width, wanted) in [
        (MAGIC_VALUE, B, Err(Failure::AccessFault)),
        (MAGIC_VALUE, H, Err(Failure::AccessFault)),
        (MAGIC_VALUE, D, Err(Failure::AccessFault)),
        (CONFIG, D, Err(Failure::AccessFault)),
        (STATUS + 2, W, Err(Failure::Misaligned)),
        (CONFIG + 1, H, Err(Failure::Misaligned)),
        (CONFIG, B, Ok(8)),
        (CONFIG + 12, H, Ok(126)),
        (CONFIG + 13, B, Ok(0)),
    ] {
        let answer = port.load(offset, width);
        held(answer == wanted, || {
            format!("a load of {width:?} at {offset:#x} is {answer:x?}, not {wanted:x?}")
        })?;
        let stored = port.store(offset, width, 0);
        held(stored == wanted.map(|_| ()), || {
            format!("a store of {width:?} at {offset:#x} is {stored:?}")
        })?;
    }
    bench.is(STATUS, 15, "no store had an effect")
}

/// The choice: reads 0, ignores the store, and counts it.
fn direction(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    let mut count = 0;
    for offset in [
        0x014, 0x018, 0x020, 0x024, 0x030, 0x038, 0x050, 0x064, 0x080, 0x094, 0x0ac, 0x0c0, 0x0f8,
    ] {
        bench.is(offset, 0, "it is not there to be read")?;
        count += 1;
        bench.counted(count)?;
    }
    for offset in [
        0x000, 0x004, 0x008, 0x00c, 0x010, 0x018, 0x034, 0x060, 0x088, 0x0b0, 0x0bc, 0x0c0, 0x0fc,
    ] {
        bench.writes(offset, 1);
        count += 1;
        bench.counted(count)?;
    }
    bench.is(MAGIC_VALUE, 0x7472_6976, "a store does nothing")?;
    bench.holds(5, 0xA5, "and the disk goes on")?;
    let mut bench = Port::bench(wrong);
    bench.writes(0x088, 1);
    bench.counted(1)
}

fn shared_memory(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    for region in [0, 1, u32::MAX] {
        bench.writes(SHM_SEL, region);
        for offset in [0xb0, 0xb4, 0xb8, 0xbc] {
            bench.is(offset, u32::MAX, "no region")?;
        }
    }
    bench.counted(0)
}

fn feature_words(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Port::bench(wrong);
    bench.writes(DEVICE_FEATURES_SEL, 1);
    bench.is(DEVICE_FEATURES, F_VERSION_1, "word 1")?;
    bench.writes(DEVICE_FEATURES_SEL, 0);
    bench.is(DEVICE_FEATURES, FEATURES, "word 0")?;
    bench.writes(DEVICE_FEATURES_SEL, 2);
    bench.is(DEVICE_FEATURES, 0, "there is nothing behind them")?;
    let status = bench.negotiate(BOTH);
    held(status == 11, || {
        format!("each word is accepted in its place: {status}")
    })?;
    let status = bench.negotiate([F_VERSION_1, F_FLUSH]);
    held(status == 3, || format!("and not in the other's: {status}"))
}

fn features_must(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Port::bench(wrong);
    for (word, bit) in [(0, F_FLUSH), (1, F_VERSION_1)] {
        bench.writes(DEVICE_FEATURES_SEL, word);
        let offered = bench.reads(DEVICE_FEATURES);
        held(offered & bit != 0, || {
            format!("word {word} is {offered:#x}, without {bit:#x}")
        })?;
    }
    Ok(())
}

/// The choice: one more, the greatest number of data parts.
fn features_choice(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Port::bench(wrong);
    for (word, offered) in [(0, F_FLUSH | F_SEG_MAX), (1, F_VERSION_1)] {
        bench.writes(DEVICE_FEATURES_SEL, word);
        bench.is(DEVICE_FEATURES, offered, "these and no others")?;
    }
    bench.is(CONFIG + 12, QUEUE_MAX - 2, "with its field")
}

fn features_ok(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Port::bench(wrong);
    for first in [0, F_FLUSH, F_SEG_MAX, F_FLUSH | F_SEG_MAX] {
        let status = bench.negotiate([first, F_VERSION_1]);
        held(status == 11, || format!("{first:#x} is a subset: {status}"))?;
    }
    for bit in 0..32 {
        for (number, offered) in [FEATURES, F_VERSION_1].into_iter().enumerate() {
            if offered >> bit & 1 == 0 {
                let mut accepted = BOTH;
                accepted[number] |= 1 << bit;
                let status = bench.negotiate(accepted);
                held(status == 3, || {
                    format!("bit {bit} of word {number} was not offered: {status}")
                })?;
            }
        }
    }
    // A bit that nobody offers may be taken back before the agreement, in any word.
    for (word, bits) in [(0, 1), (1, F_VERSION_1 | 2), (2, 1), (u32::MAX, 1 << 31)] {
        for status in [0, 1, 3] {
            bench.writes(STATUS, status);
        }
        for (word, bits) in [(word, bits), (word, 0), (0, 0), (1, F_VERSION_1)] {
            bench.writes(DRIVER_FEATURES_SEL, word);
            bench.writes(DRIVER_FEATURES, bits);
        }
        bench.writes(STATUS, 11);
        bench.is(STATUS, 11, "the driver has taken the bit back")?;
    }
    for (more, wanted) in [(0, 11), (1, 3)] {
        for status in [0, 1, 3] {
            bench.writes(STATUS, status);
        }
        for (word, bits) in [(0, 0), (1, F_VERSION_1), (2, more), (3, 0)] {
            bench.writes(DRIVER_FEATURES_SEL, word);
            bench.writes(DRIVER_FEATURES, bits);
        }
        bench.writes(STATUS, 11);
        bench.is(STATUS, wanted, "there is no feature 64")?;
    }
    bench.place_queue();
    bench.writes(QUEUE_READY, 1);
    bench.writes(STATUS, 7);
    bench.ask(READ, 0, &Data::Room(512));
    bench.gave_back(0, (0, 0), "a driver that goes on all the same gets nothing")
}

/// The choice: the device does not go on.
fn features_version(wrong: Option<Wrong>) -> Result<(), String> {
    let status = Port::bench(wrong).negotiate([F_FLUSH, 0]);
    held(status == 3, || format!("a legacy driver: {status}"))
}

/// The choice: the store does nothing, and is counted.
fn features_late(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    bench.writes(DRIVER_FEATURES_SEL, 0);
    bench.writes(DRIVER_FEATURES, 0);
    bench.counted(1)?;
    bench.ask(WRITE, 3, &Data::Bytes(&[0x11; 512]));
    bench.restart();
    bench.holds(
        3,
        0xA3,
        "the flush is still accepted, so the write was not stable",
    )
}

fn status(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Port::bench(wrong);
    bench.is(STATUS, 0, "at the start")?;
    let agreed = bench.negotiate(BOTH);
    held(agreed == 11, || format!("three flags are set: {agreed}"))?;
    for (data, wanted) in [(15, 15), (15 | DEVICE_NEEDS_RESET, 15), (0x8F, 0x8F)] {
        bench.writes(STATUS, data);
        bench.is(STATUS, wanted, "the flags that the driver sets")?;
    }
    bench.counted(0)
}

/// The choice: the flag stays, and the store is counted.
/// The choice: the flag stays, the flags that the store sets are set, and the store is counted.
fn status_clear(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    bench.writes(STATUS, 1);
    bench.is(STATUS, 15, "only a reset clears a flag")?;
    bench.counted(1)?;
    let mut bench = Port::bench(wrong);
    for (number, (flag, status)) in (0..).zip([(1, 1), (2, 3), (0x80, 0x83)]) {
        bench.writes(STATUS, flag);
        bench.is(STATUS, status, "each flag on its own")?;
        bench.counted(number)?;
    }
    Ok(())
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    bench.ask(WRITE, 2, &Data::Bytes(&[0x77; 512]));
    bench.lay_out(READ, 2, &Data::Room(512));
    bench.offer(0);
    bench.writes(QUEUE_NOTIFY, 0);
    bench.writes(STATUS, 0);
    for offset in [STATUS, INTERRUPT_STATUS, QUEUE_READY] {
        bench.is(offset, 0, "after a reset")?;
    }
    bench.line(false, "after a reset")?;
    bench.work();
    bench.gave_back(1, (0, 1), "the second request was not carried out")?;
    bench.start(BOTH);
    bench.holds(2, 0x77, "the disk holds what was written")
}

/// The choice: everything is 0.
fn reset_rest(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    for status in [0, 1, 3, 11] {
        bench.writes(STATUS, status);
    }
    bench.is(STATUS, 3, "nothing is accepted")?;
    bench.negotiate(BOTH);
    bench.writes(QUEUE_READY, 1);
    bench.is(QUEUE_READY, 0, "the queue has no size")?;
    bench.is(STATUS, 11 | DEVICE_NEEDS_RESET, "and the device says so")
}

fn before_driver_ok(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Port::bench(wrong);
    bench.negotiate(BOTH);
    bench.place_queue();
    bench.writes(QUEUE_READY, 1);
    bench.ask(READ, 0, &Data::Room(512));
    bench.gave_back(0, (0, 0), "the driver is not ready")?;
    bench.line(false, "the driver is not ready")
}

/// The choice: it is lost, and counted.
fn early_notify(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Port::bench(wrong);
    bench.negotiate(BOTH);
    bench.place_queue();
    bench.writes(QUEUE_NOTIFY, 0);
    bench.counted(1)?;
    bench.writes(QUEUE_READY, 1);
    bench.ask(READ, 5, &Data::Room(512));
    bench.counted(2)?;
    bench.writes(STATUS, 15);
    bench.work();
    bench.gave_back(0, (0, 0), "the notification came too early")?;
    bench.writes(QUEUE_NOTIFY, 1);
    bench.work();
    bench.counted(3)?;
    bench.gave_back(0, (0, 0), "this one is for a queue that is not there")?;
    bench.notify();
    bench.gave_back(1, (0, 513), "this one counts")
}

fn needs_reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Port::bench(wrong);
    bench.negotiate(BOTH);
    bench.writes(QUEUE_READY, 1);
    bench.is(STATUS, 11 | DEVICE_NEEDS_RESET, "a queue without a size")?;
    bench.is(INTERRUPT_STATUS, 0, "no notification before DRIVER_OK")?;
    bench.start(BOTH);
    bench.describe(0, HEADER_AT, 16, NEXT, 0);
    bench.offer(0);
    bench.notify();
    bench.is(STATUS, STOPPED, "a chain without an end")?;
    bench.is(INTERRUPT_STATUS, 2, "the configuration has changed")?;
    bench.line(true, "the configuration has changed")?;
    bench.ask(READ, 0, &Data::Room(512));
    bench.gave_back(0, (0, 0), "only a reset ends it")?;
    bench.start(BOTH);
    bench.holds(0, 0xA0, "after the reset")
}

fn queue_select(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Port::bench(wrong);
    bench.negotiate(BOTH);
    bench.place_queue();
    bench.writes(QUEUE_SEL, 1);
    for offset in [QUEUE_NUM, QUEUE_DESC, QUEUE_READY] {
        bench.writes(offset, 1);
    }
    bench.counted(3)?;
    bench.writes(QUEUE_SEL, 0);
    bench.is(QUEUE_READY, 0, "queue 0 was not meant")?;
    bench.writes(QUEUE_READY, 1);
    bench.is(QUEUE_READY, 1, "and is as it was described")?;

    let mut bench = machine(wrong);
    bench.writes(QUEUE_SEL, 1);
    bench.is(QUEUE_NUM_MAX, 0, "there is no queue 1")?;
    bench.is(QUEUE_READY, 0, "there is no queue 1")?;
    bench.writes(QUEUE_READY, 0);
    bench.writes(QUEUE_NUM, 0);
    bench.counted(2)?;
    bench.writes(QUEUE_SEL, 0);
    bench.is(QUEUE_READY, 1, "queue 0 was not meant")?;
    bench.holds(1, 0xA1, "queue 0 was not meant")
}

/// The choice: 128.
fn queue_size(wrong: Option<Wrong>) -> Result<(), String> {
    Port::bench(wrong).is(QUEUE_NUM_MAX, 128, "the greatest size")?;
    for size in [1, 2, 64, 128] {
        let mut bench = Port::bench(wrong);
        bench.size = size;
        bench.start(BOTH);
        bench.is(QUEUE_READY, 1, "a power of 2 up to it")?;
    }
    Ok(())
}

fn queue_ready(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    bench.is(QUEUE_READY, 1, "the driver has written 1")?;
    bench.ask(READ, 0, &Data::Room(512));
    let writes = bench.ram.written.len();
    bench.writes(QUEUE_READY, 1);
    bench.notify();
    held(bench.ram.written.len() == writes, || {
        "a second 1 begins the queue anew".to_owned()
    })?;
    bench.lay_out(READ, 0, &Data::Room(512));
    bench.offer(0);
    bench.writes(QUEUE_NOTIFY, 0);
    bench.writes(QUEUE_READY, 0);
    bench.is(QUEUE_READY, 0, "the driver has written 0")?;
    bench.work();
    bench.notify();
    bench.gave_back(1, (0, 513), "the device does not touch the queue")
}

/// The choice: the store does nothing, and is counted.
fn queue_locked(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    bench.writes(QUEUE_DEVICE, (USED + 0x800) as u32);
    bench.writes(QUEUE_NUM, 2);
    bench.counted(2)?;
    for number in 1..=4 {
        bench.ask(READ, 0, &Data::Room(512));
        bench.gave_back(number, (0, 513), "the queue is where it was, and as large")?;
    }
    Ok(())
}

/// The choice: at the first entry of both rings.
fn queue_restart(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    bench.ask(READ, 0, &Data::Room(512));
    bench.writes(QUEUE_READY, 0);
    bench.place_queue();
    bench.writes(QUEUE_READY, 1);
    bench.ask(READ, 1, &Data::Room(512));
    bench.gave_back(1, (0, 513), "a new queue begins at 0")
}

fn interrupt(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    bench.is(INTERRUPT_STATUS, 0, "nothing has happened")?;
    bench.line(false, "nothing has happened")?;
    bench.ask(READ, 0, &Data::Room(512));
    for _ in 0..2 {
        bench.is(
            INTERRUPT_STATUS,
            1,
            "a buffer was used, and a load does not end it",
        )?;
        bench.line(true, "a buffer was used")?;
    }
    bench.writes(INTERRUPT_ACK, 1);
    bench.is(INTERRUPT_STATUS, 0, "it is acknowledged")?;
    bench.line(false, "it is acknowledged")
}

fn interrupt_ack(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    bench.ask(READ, 0, &Data::Room(512));
    bench.describe(0, HEADER_AT, 16, NEXT, 0);
    bench.offer(0);
    bench.notify();
    bench.is(INTERRUPT_STATUS, 3, "both events")?;
    bench.writes(INTERRUPT_ACK, 1);
    bench.is(INTERRUPT_STATUS, 2, "the first is acknowledged")?;
    bench.line(true, "the second is not")
}

fn generation(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    let first = bench.reads(CONFIG_GENERATION);
    bench.ask(WRITE, 0, &Data::Bytes(&[1; 512]));
    bench.is(CONFIG_GENERATION, first, "the configuration never changes")
}

fn addresses(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Port::bench(wrong);
    bench.negotiate(BOTH);
    bench.place_queue();
    // The upper half first, over something else.
    for (offset, addr) in [
        (QUEUE_DESC, TABLE),
        (QUEUE_DRIVER, AVAILABLE),
        (QUEUE_DEVICE, USED),
    ] {
        bench.writes(offset, u32::MAX);
        bench.writes(offset + 4, (addr >> 32) as u32);
        bench.writes(offset, addr as u32);
    }
    bench.writes(QUEUE_READY, 1);
    bench.writes(STATUS, 15);
    bench.ask(READ, 0, &Data::Room(512));
    bench.gave_back(1, (0, 513), "all three parts are above 4 GiB")
}

fn descriptor(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    bench.header(READ, 6);
    bench.describe(3, HEADER_AT, 16, NEXT, 0);
    bench.describe(0, DATA, 512, NEXT | OUT, 2);
    bench.describe(2, ANSWER, 1, OUT, 1);
    bench.offer(3);
    bench.notify();
    bench.gave_back(1, (3, 513), "the chain is 3, 0, 2")?;
    bench.filled(0, 0xA6, "the chain is 3, 0, 2")
}

fn available(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Port::bench(wrong);
    bench.size = 8;
    bench.start(BOTH);
    bench.offer_two();
    bench.notify();
    let entries = [bench.entry(0), bench.entry(1), bench.entry(2)];
    held(entries == [(0, 513), (3, 513), (0, 0)], || {
        format!("each entry is taken once: {entries:?}")
    })?;
    for number in 3..=20 {
        bench.ask(READ, 0, &Data::Room(512));
        bench.gave_back(number, (0, 513), "the ring goes round")?;
    }
    Ok(())
}

fn used(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    bench.ask(READ, 0, &Data::Room(512));
    bench.gave_back(1, (0, 513), "the first entry")?;
    let place = |addr| {
        bench
            .ram
            .written
            .iter()
            .rposition(|written| *written == addr)
    };
    held(place(USED + 4) < place(USED + 2), || {
        "the index changes before the entry is there".to_owned()
    })?;
    held(place(ANSWER) < place(USED + 2), || {
        "the index changes before the status is there".to_owned()
    })
}

fn used_length(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    bench.ask(READ, 2, &Data::Room(1024));
    bench.gave_back(1, (0, 1025), "two sectors and the status")?;
    bench.ask(WRITE, 2, &Data::Bytes(&[1; 512]));
    bench.gave_back(2, (0, 1), "the status")?;
    bench.ask(READ, 7, &Data::Room(1024));
    bench.filled(0, 0x55, "nothing was read")?;
    bench.gave_back(3, (0, 0), "no byte from the beginning was written")
}

fn writes_only(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    for (kind, data) in [
        (READ, Data::Room(1024)),
        (WRITE, Data::Bytes(&[7; 1024])),
        (FLUSH, Data::Nothing),
        (GET_ID, Data::Room(20)),
    ] {
        bench.lay_out(kind, 2, &data);
        bench.offer(0);
        let mut before = bench.ram.bytes.clone();
        bench.notify();
        let own = |addr: u64, len: usize| (addr - BASE) as usize..(addr - BASE) as usize + len;
        let room = if let Data::Room(len) = data { len } else { 0 };
        for range in [
            own(USED, 6 + 8 * 4),
            own(DATA, room as usize),
            own(ANSWER, 1),
        ] {
            before[range.clone()].copy_from_slice(&bench.ram.bytes[range]);
        }
        let place = (0..before.len()).find(|at| before[*at] != bench.ram.bytes[*at]);
        held(place.is_none(), || {
            format!("the device wrote at {place:x?} for a request of type {kind}")
        })?;
    }
    Ok(())
}

fn framing(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Port::bench(wrong);
    bench.size = 8;
    bench.start(BOTH);
    for (kind, last) in [(READ, 0xA4), (WRITE, 0x33), (READ, 0x33)] {
        bench.header(kind, 3);
        let out = if kind == READ { OUT } else { 0 };
        bench
            .ram
            .put(DATA, &[if out == 0 { 0x33 } else { 0x55 }; 1024]);
        bench.describe(0, HEADER_AT, 1, NEXT, 1);
        bench.describe(1, HEADER_AT + 1, 9, NEXT, 2);
        bench.describe(2, HEADER_AT + 10, 6, NEXT, 3);
        bench.describe(3, DATA, 700, NEXT | out, 4);
        bench.describe(4, DATA + 700, 0, NEXT | out, 5);
        bench.describe(5, DATA + 700, 324, NEXT | out, 6);
        bench.describe(6, ANSWER, 1, OUT, 0);
        bench.offer(0);
        bench.notify();
        bench.answered(0, "a request in seven parts")?;
        bench.filled(1, last, "a request in seven parts")?;
    }
    // The status behind the data, in one part.
    bench.header(READ, 5);
    bench.describe(0, HEADER_AT, 16, NEXT, 1);
    bench.describe(1, DATA, 513, OUT, 0);
    bench.offer(0);
    bench.notify();
    bench.filled(0, 0xA5, "data and status in one part")?;
    let status = bench.ram.get(DATA + 512, 1)[0];
    held(status == 0, || {
        format!("the status behind the data is {status}")
    })
}

fn notify(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Port::bench(wrong);
    bench.size = 8;
    bench.start(BOTH);
    bench.notify();
    bench.gave_back(0, (0, 0), "there is nothing in the queue")?;
    bench.line(false, "there is nothing in the queue")?;
    bench.offer_two();
    bench.notify();
    bench.gave_back(2, (3, 513), "one notification for both")
}

/// The choice: the flags stay 0.
fn notify_less(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    for _ in 0..3 {
        bench.ask(READ, 0, &Data::Room(512));
        let flags = bench.ram.get_16(USED);
        held(flags == 0, || format!("the used ring's flags are {flags}"))?;
    }
    Ok(())
}

fn used_notify(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    // What follows the ring has a meaning only with VIRTIO_F_EVENT_IDX.
    bench.ram.put(AVAILABLE + 4 + 2 * 4, &[9, 9]);
    for (flags, line) in [(1, false), (0, true)] {
        bench.ram.put(AVAILABLE, &[flags, 0]);
        bench.ask(READ, 0, &Data::Room(512));
        bench.answered(0, "it is carried out either way")?;
        bench.line(line, "as the driver wants it")?;
    }
    Ok(())
}

/// A driver's mistake.
type Damage = fn(&mut Bench<Port>);

/// The choice: the device needs a reset.
fn queue_broken(wrong: Option<Wrong>) -> Result<(), String> {
    // With all ones above it, an address from which every part of a queue of 8 leaves the address space.
    const TOP: u32 = 0xFFFF_FFF0;
    for (offset, data) in [
        (QUEUE_NUM, 0),
        (QUEUE_NUM, 3),
        (QUEUE_NUM, 256),
        (QUEUE_DESC, TABLE as u32 + 8),
        (QUEUE_DRIVER, AVAILABLE as u32 + 1),
        (QUEUE_DEVICE, USED as u32 + 2),
        (QUEUE_DESC, TOP),
        (QUEUE_DRIVER, TOP),
        (QUEUE_DEVICE, TOP),
    ] {
        let mut bench = Port::bench(wrong);
        bench.size = 8;
        bench.negotiate(BOTH);
        bench.place_queue();
        bench.writes(offset, data);
        if data == TOP {
            bench.writes(offset + 4, u32::MAX);
        }
        bench.writes(QUEUE_READY, 1);
        bench.is(QUEUE_READY, 0, "such a queue is not used")?;
        bench.is(STATUS, 11 | DEVICE_NEEDS_RESET, "such a queue is not used")?;
    }
    let breaks: [(&str, Damage); 9] = [
        ("the head is not in the table", |bench| {
            bench.describe(4, HEADER_AT, 16, NEXT, 1);
            bench.offer(4);
        }),
        ("the chain leaves the table", |bench| {
            bench.describe(0, HEADER_AT, 16, NEXT, 4);
            bench.offer(0);
        }),
        ("the chain has no end", |bench| {
            bench.describe(2, ANSWER, 1, NEXT | OUT, 1);
            bench.offer(0);
        }),
        ("the header is not in memory", |bench| {
            bench.describe(0, BASE - 8, 16, NEXT, 1);
            bench.offer(0);
        }),
        ("the data are not in memory", |bench| {
            bench.describe(1, u64::MAX - 100, 512, NEXT | OUT, 2);
            bench.offer(0);
        }),
        ("a table of its own", |bench| {
            bench.describe(2, ANSWER, 1, OUT | 4, 0);
            bench.offer(0);
        }),
        ("a part to be read comes last", |bench| {
            bench.describe(2, ANSWER, 1, NEXT | OUT, 3);
            bench.describe(3, DATA, 1, 0, 0);
            bench.offer(0);
        }),
        ("the driver is more than a queue ahead", |bench| {
            bench.ram.put(AVAILABLE + 2, &[5]);
        }),
        ("the used ring is not in memory", |bench| {
            bench.writes(QUEUE_READY, 0);
            bench.writes(QUEUE_DEVICE, 0);
            bench.writes(QUEUE_DEVICE + 4, 0);
            bench.writes(QUEUE_READY, 1);
            bench.offer(0);
        }),
    ];
    for (name, damage) in breaks {
        let mut bench = machine(wrong);
        bench.lay_out(READ, 0, &Data::Room(512));
        damage(&mut bench);
        bench.notify();
        bench.is(STATUS, STOPPED, name)?;
        bench.gave_back(0, (0, 0), name)?;
        at_rest(&bench)?;
    }
    // Whether or not the request would touch it: a flush, a read behind the end, and a kind that is not there.
    for (kind, sector) in [(FLUSH, 0), (READ, 1 << 40), (WRITE, 1 << 40), (11, 0)] {
        let mut bench = machine(wrong);
        bench.lay_out(kind, sector, &Data::Room(512));
        bench.describe(1, BASE - 512, 512, NEXT | OUT, 2);
        bench.offer(0);
        bench.notify();
        bench.is(STATUS, STOPPED, "a part that is not in memory")?;
        bench.gave_back(0, (0, 0), "a part that is not in memory")?;
    }
    // And nothing of a write is carried out whose status has no place.
    let mut bench = machine(wrong);
    bench.lay_out(WRITE, 2, &Data::Bytes(&[0x77; 512]));
    bench.describe(2, BASE - 1, 1, OUT, 0);
    bench.offer(0);
    bench.notify();
    bench.is(STATUS, STOPPED, "the status is not in memory")?;
    bench.start(BOTH);
    bench.holds(2, 0xA2, "the disk is as it was")
}

/// A device that has stopped has nothing to look at, whatever the driver tells it.
fn at_rest(bench: &Bench<Port>) -> Result<(), String> {
    held(!bench.device.part.is_notified(), || {
        "a device that has stopped has something to look at".to_owned()
    })
}

/// The choice: when the board lets the device work, one request at a time.
fn time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Port::bench(wrong);
    bench.size = 8;
    bench.start(BOTH);
    bench.offer_two();
    bench.writes(QUEUE_NOTIFY, 0);
    for (number, wanted) in [(0, true), (1, true), (2, false)] {
        let used = bench.used();
        held(used == number, || {
            format!("{used} requests are done, not {number}")
        })?;
        let served = bench.device.serve(&mut bench.ram);
        held(served == wanted, || {
            format!("call number {number} has carried one out: {served}")
        })?;
    }
    held(!bench.device.part.is_notified(), || {
        "the device does not come to rest".to_owned()
    })
}

/// The choice: one after another, as the driver made them available.
fn order(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Port::bench(wrong);
    bench.size = 8;
    bench.start(BOTH);
    bench.offer_two();
    bench.notify();
    let heads = [bench.entry(0).0, bench.entry(1).0];
    held(heads == [0, 3], || {
        format!("the heads come back as {heads:?}")
    })
}

fn capacity(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Port::bench(wrong);
    bench.is(CONFIG, 8, "eight sectors")?;
    bench.is(CONFIG + 4, 0, "eight sectors")
}

/// The choice: reads 0, ignores the store, and counts it.
fn config_absent(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    let mut count = 0;
    for offset in (0..72).filter(|offset| !matches!(offset, 0..8 | 12..16)) {
        if offset % 4 == 0 {
            bench.is(CONFIG + offset, 0, "the feature is not offered")?;
            count += 1;
        }
        let byte = bench.device.load(CONFIG + offset, B);
        held(byte == Ok(0), || {
            format!("the byte at {offset} is {byte:x?}")
        })?;
        count += 1;
    }
    bench
        .device
        .store(CONFIG + 32, B, 1)
        .map_err(|e| format!("{e:?}"))?;
    bench.counted(count + 1)?;
    bench.is(CONFIG, 8, "the capacity is as it was")
}

fn request(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    bench.ask(READ, 2, &Data::Room(512));
    bench.answered(0, "the reserved bits have no meaning")?;
    bench.filled(0, 0xA2, "sector 2")?;
    bench.ask(READ, 1 << 32 | 2, &Data::Room(512));
    bench.answered(1, "the sector has 64 bits, and the disk ends before it")
}

fn read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    bench.ask(READ, 6, &Data::Room(1024));
    bench.answered(0, "up to the disk's end")?;
    bench.filled(0, 0xA6, "the first sector")?;
    bench.filled(1, 0xA7, "the second sector")
}

fn write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    let mut data = [0x61; 1024];
    data[512..].fill(0x62);
    bench.ask(WRITE, 6, &Data::Bytes(&data));
    bench.answered(0, "up to the disk's end")?;
    for (sector, wanted) in [(5, 0xA5), (6, 0x61), (7, 0x62)] {
        bench.holds(sector, wanted, "each in its place")?;
    }
    bench.ask(READ, 5, &Data::Room(1536));
    bench.filled(2, 0x62, "all three at once")
}

fn read_only(wrong: Option<Wrong>) -> Result<(), String> {
    for accepted in [F_FLUSH, F_FLUSH | F_RO] {
        let mut bench = Port::read_only_bench(wrong);
        bench.writes(DEVICE_FEATURES_SEL, 0);
        bench.is(
            DEVICE_FEATURES,
            F_FLUSH | F_SEG_MAX | F_RO,
            "the disk says so",
        )?;
        bench.start([accepted, F_VERSION_1]);
        bench.ask(WRITE, 3, &Data::Bytes(&[0x11; 512]));
        bench.answered(1, "a write to it")?;
        bench.holds(3, 0xA3, "nothing was written")?;
        bench.ask(FLUSH, 0, &Data::Nothing);
        bench.answered(0, "a flush has nothing to do")?;
        bench.restart();
        bench.writes(DEVICE_FEATURES_SEL, 0);
        held(bench.reads(DEVICE_FEATURES) & F_RO != 0, || {
            "a loss of power makes it writable".to_owned()
        })?;
    }
    Ok(())
}

fn flush(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    bench.ask(WRITE, 3, &Data::Bytes(&[0x11; 512]));
    bench.ask(FLUSH, 0, &Data::Nothing);
    bench.answered(0, "a flush")?;
    bench.restart();
    bench.holds(3, 0x11, "the write came before the flush")
}

fn stable(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Port::bench(wrong);
    bench.start([0, F_VERSION_1]);
    bench.ask(WRITE, 4, &Data::Bytes(&[0x22; 512]));
    bench.restart();
    bench.holds(4, 0x22, "the driver knows no flush")
}

/// The choice: the sector holds what it held before.
fn power_loss(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    bench.ask(WRITE, 3, &Data::Bytes(&[0x11; 512]));
    bench.ask(FLUSH, 0, &Data::Nothing);
    bench.ask(WRITE, 3, &Data::Bytes(&[0x12; 512]));
    bench.holds(3, 0x12, "a read returns what was written last")?;
    bench.restart();
    bench.holds(3, 0x11, "the last write was not flushed")
}

fn get_id(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    bench.lay_out(GET_ID, 0, &Data::Room(20));
    // A byte that is left as it was must not pass for a letter.
    bench.ram.put(DATA, &[0xFF; 20]);
    bench.offer(0);
    bench.notify();
    bench.answered(0, "20 bytes")?;
    bench.gave_back(1, (0, 21), "20 bytes")?;
    let data = bench.ram.get(DATA, 20);
    let end = data.iter().position(|byte| *byte == 0).unwrap_or(20);
    held(
        data[..end].is_ascii() && data[end..].iter().all(|byte| *byte == 0),
        || format!("ASCII and then zeros: {data:x?}"),
    )
}

/// The choice: the laboratory's own.
fn id_string(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    bench.ask(GET_ID, 0, &Data::Room(20));
    let data = bench.ram.get(DATA, 17);
    held(data == b"semulith-lab-disk", || {
        format!("it says {data:x?}")
    })
}

fn status_ok(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    for (kind, data) in [
        (READ, Data::Room(512)),
        (WRITE, Data::Bytes(&[7; 512])),
        (FLUSH, Data::Nothing),
        (GET_ID, Data::Room(20)),
        (READ, Data::Nothing),
    ] {
        bench.ask(kind, 0, &data);
        bench.answered(0, "it was carried out")?;
    }
    Ok(())
}

fn status_unsupported(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    for (number, kind) in (1..).zip([2, 3, 5, 10, 11, 13, 14, u32::MAX]) {
        bench.ask(kind, 0, &Data::Bytes(&[0; 16]));
        bench.answered(2, "its feature is not offered, or it is no type")?;
        bench.gave_back(number, (0, 1), "it has a status all the same")?;
    }
    Ok(())
}

fn status_error(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    bench.ask(READ, 8, &Data::Room(512));
    bench.answered(1, "a read behind the end")?;
    bench.ask(WRITE, 8, &Data::Bytes(&[0; 512]));
    bench.answered(1, "a write behind the end")
}

/// The choice: no part of it is carried out.
fn beyond(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    for (kind, sector, len) in [
        (READ, 7, 1024),
        (READ, u64::MAX, 512),
        (READ, 0, 511),
        (GET_ID, 0, 19),
    ] {
        bench.ask(kind, sector, &Data::Room(len));
        bench.answered(1, "it does not fit")?;
        let data = bench.ram.get(DATA, len as usize);
        held(data.iter().all(|byte| *byte == 0x55), || {
            "a part of it was carried out".to_owned()
        })?;
    }
    for (sector, len) in [(7, 1024), (u64::MAX, 512), (7, 500)] {
        bench.ask(WRITE, sector, &Data::Bytes(&vec![0; len]));
        bench.answered(1, "it does not fit")?;
    }
    bench.holds(7, 0xA7, "nothing was written")
}

/// The choice: the device needs a reset.
fn request_short(wrong: Option<Wrong>) -> Result<(), String> {
    for (header, status) in [(15, 1), (16, 0)] {
        let mut bench = machine(wrong);
        bench.lay_out(FLUSH, 0, &Data::Nothing);
        bench.describe(0, HEADER_AT, header, NEXT, 2);
        bench.describe(2, ANSWER, status, OUT, 0);
        bench.offer(0);
        bench.notify();
        bench.is(STATUS, STOPPED, "it cannot be answered")?;
        bench.gave_back(0, (0, 0), "it cannot be answered")?;
    }
    Ok(())
}

#[test]
fn every_declared_check_holds() {
    run(CHECKS);
}

/// The registry is the contract's list: every declared check, under its own obligation, and no other.
#[test]
fn the_registry_is_what_the_contract_declares() {
    let contract = include_str!("../../../../profiles/virtio-blk-lab-v0/contract-obligations.sexp");
    assert_eq!(declared(contract), realized(CHECKS));
    assert_eq!(CHECKS.len(), 116);
}

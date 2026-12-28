//! The network card's contract checks, realized (`P7-COMPUTER.4`).
//!
//! [`crate::contract`] says what a check is, and [`wrong`] has the cards that each break one of the
//! contract's 59 obligations. [`super::bench`] is the machine around them.
//!
//! Twenty-five obligations record what the specification leaves open. Their examinations hold the model to
//! its own choice, which is not a fact about the standard: the first line of each says so.
use super::bench::{
    packet, Bench, Device, ADDRESS, AVAILABLE, BASE, BOTH, HEADER_AT, INCOMING, NEXT, OUT,
    OUTGOING, ROOM, TABLE, USED,
};
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use AccessWidth::{B, D, H, W};

mod wrong;
use wrong::{Port, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-VNET-LAYOUT-POS",
        obligation: "OB-VNET-LAYOUT",
        evidence: Evidence::Keeps(layout),
    },
    ContractCheck {
        id: "CHK-VNET-LAYOUT-NEG",
        obligation: "OB-VNET-LAYOUT",
        evidence: Evidence::Refuses(layout, Wrong::StatusElsewhere),
    },
    ContractCheck {
        id: "CHK-VNET-MAGIC-POS",
        obligation: "OB-VNET-MAGIC",
        evidence: Evidence::Keeps(magic),
    },
    ContractCheck {
        id: "CHK-VNET-MAGIC-NEG",
        obligation: "OB-VNET-MAGIC",
        evidence: Evidence::Refuses(magic, Wrong::LegacyVersion),
    },
    ContractCheck {
        id: "CHK-VNET-DEVICE-ID-POS",
        obligation: "OB-VNET-DEVICE-ID",
        evidence: Evidence::Keeps(device_id),
    },
    ContractCheck {
        id: "CHK-VNET-DEVICE-ID-NEG",
        obligation: "OB-VNET-DEVICE-ID",
        evidence: Evidence::Refuses(device_id, Wrong::BlockDevice),
    },
    ContractCheck {
        id: "CHK-VNET-VENDOR-POS",
        obligation: "OB-VNET-VENDOR",
        evidence: Evidence::Keeps(vendor),
    },
    ContractCheck {
        id: "CHK-VNET-VENDOR-NEG",
        obligation: "OB-VNET-VENDOR",
        evidence: Evidence::Refuses(vendor, Wrong::AnotherVendor),
    },
    ContractCheck {
        id: "CHK-VNET-ACCESS-32-POS",
        obligation: "OB-VNET-ACCESS-32",
        evidence: Evidence::Keeps(access_32),
    },
    ContractCheck {
        id: "CHK-VNET-ACCESS-32-NEG",
        obligation: "OB-VNET-ACCESS-32",
        evidence: Evidence::Refuses(access_32, Wrong::RefusesBytes),
    },
    ContractCheck {
        id: "CHK-VNET-ACCESS-OTHER-POS",
        obligation: "OB-VNET-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-VNET-ACCESS-OTHER-NEG",
        obligation: "OB-VNET-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::AnswersBytes),
    },
    ContractCheck {
        id: "CHK-VNET-DIRECTION-POS",
        obligation: "OB-VNET-DIRECTION",
        evidence: Evidence::Keeps(direction),
    },
    ContractCheck {
        id: "CHK-VNET-DIRECTION-NEG",
        obligation: "OB-VNET-DIRECTION",
        evidence: Evidence::Refuses(direction, Wrong::OnesForWriteOnly),
    },
    ContractCheck {
        id: "CHK-VNET-SHARED-MEMORY-POS",
        obligation: "OB-VNET-SHARED-MEMORY",
        evidence: Evidence::Keeps(shared_memory),
    },
    ContractCheck {
        id: "CHK-VNET-SHARED-MEMORY-NEG",
        obligation: "OB-VNET-SHARED-MEMORY",
        evidence: Evidence::Refuses(shared_memory, Wrong::EmptyRegion),
    },
    ContractCheck {
        id: "CHK-VNET-FEATURE-WORDS-POS",
        obligation: "OB-VNET-FEATURE-WORDS",
        evidence: Evidence::Keeps(feature_words),
    },
    ContractCheck {
        id: "CHK-VNET-FEATURE-WORDS-NEG",
        obligation: "OB-VNET-FEATURE-WORDS",
        evidence: Evidence::Refuses(feature_words, Wrong::OneFeatureWord),
    },
    ContractCheck {
        id: "CHK-VNET-FEATURES-MUST-POS",
        obligation: "OB-VNET-FEATURES-MUST",
        evidence: Evidence::Keeps(features_must),
    },
    ContractCheck {
        id: "CHK-VNET-FEATURES-MUST-NEG",
        obligation: "OB-VNET-FEATURES-MUST",
        evidence: Evidence::Refuses(features_must, Wrong::NoVersion1),
    },
    ContractCheck {
        id: "CHK-VNET-FEATURES-CHOICE-POS",
        obligation: "OB-VNET-FEATURES-CHOICE",
        evidence: Evidence::Keeps(features_choice),
    },
    ContractCheck {
        id: "CHK-VNET-FEATURES-CHOICE-NEG",
        obligation: "OB-VNET-FEATURES-CHOICE",
        evidence: Evidence::Refuses(features_choice, Wrong::OffersStatus),
    },
    ContractCheck {
        id: "CHK-VNET-FEATURES-OK-POS",
        obligation: "OB-VNET-FEATURES-OK",
        evidence: Evidence::Keeps(features_ok),
    },
    ContractCheck {
        id: "CHK-VNET-FEATURES-OK-NEG",
        obligation: "OB-VNET-FEATURES-OK",
        evidence: Evidence::Refuses(features_ok, Wrong::AcceptsAnything),
    },
    ContractCheck {
        id: "CHK-VNET-FEATURES-VERSION-POS",
        obligation: "OB-VNET-FEATURES-VERSION",
        evidence: Evidence::Keeps(features_version),
    },
    ContractCheck {
        id: "CHK-VNET-FEATURES-VERSION-NEG",
        obligation: "OB-VNET-FEATURES-VERSION",
        evidence: Evidence::Refuses(features_version, Wrong::AcceptsOldDrivers),
    },
    ContractCheck {
        id: "CHK-VNET-FEATURES-LATE-POS",
        obligation: "OB-VNET-FEATURES-LATE",
        evidence: Evidence::Keeps(features_late),
    },
    ContractCheck {
        id: "CHK-VNET-FEATURES-LATE-NEG",
        obligation: "OB-VNET-FEATURES-LATE",
        evidence: Evidence::Refuses(features_late, Wrong::TakesLateFeatures),
    },
    ContractCheck {
        id: "CHK-VNET-STATUS-POS",
        obligation: "OB-VNET-STATUS",
        evidence: Evidence::Keeps(status),
    },
    ContractCheck {
        id: "CHK-VNET-STATUS-NEG",
        obligation: "OB-VNET-STATUS",
        evidence: Evidence::Refuses(status, Wrong::HidesDriverOk),
    },
    ContractCheck {
        id: "CHK-VNET-STATUS-CLEAR-POS",
        obligation: "OB-VNET-STATUS-CLEAR",
        evidence: Evidence::Keeps(status_clear),
    },
    ContractCheck {
        id: "CHK-VNET-STATUS-CLEAR-NEG",
        obligation: "OB-VNET-STATUS-CLEAR",
        evidence: Evidence::Refuses(status_clear, Wrong::ClearsFlags),
    },
    ContractCheck {
        id: "CHK-VNET-RESET-POS",
        obligation: "OB-VNET-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-VNET-RESET-NEG",
        obligation: "OB-VNET-RESET",
        evidence: Evidence::Refuses(reset, Wrong::ResetKeepsInterrupts),
    },
    ContractCheck {
        id: "CHK-VNET-RESET-REST-POS",
        obligation: "OB-VNET-RESET-REST",
        evidence: Evidence::Keeps(reset_rest),
    },
    ContractCheck {
        id: "CHK-VNET-RESET-REST-NEG",
        obligation: "OB-VNET-RESET-REST",
        evidence: Evidence::Refuses(reset_rest, Wrong::ResetKeepsFeatures),
    },
    ContractCheck {
        id: "CHK-VNET-BEFORE-DRIVER-OK-POS",
        obligation: "OB-VNET-BEFORE-DRIVER-OK",
        evidence: Evidence::Keeps(before_driver_ok),
    },
    ContractCheck {
        id: "CHK-VNET-BEFORE-DRIVER-OK-NEG",
        obligation: "OB-VNET-BEFORE-DRIVER-OK",
        evidence: Evidence::Refuses(before_driver_ok, Wrong::EagerDevice),
    },
    ContractCheck {
        id: "CHK-VNET-EARLY-NOTIFY-POS",
        obligation: "OB-VNET-EARLY-NOTIFY",
        evidence: Evidence::Keeps(early_notify),
    },
    ContractCheck {
        id: "CHK-VNET-EARLY-NOTIFY-NEG",
        obligation: "OB-VNET-EARLY-NOTIFY",
        evidence: Evidence::Refuses(early_notify, Wrong::RemembersEarly),
    },
    ContractCheck {
        id: "CHK-VNET-NEEDS-RESET-POS",
        obligation: "OB-VNET-NEEDS-RESET",
        evidence: Evidence::Keeps(needs_reset),
    },
    ContractCheck {
        id: "CHK-VNET-NEEDS-RESET-NEG",
        obligation: "OB-VNET-NEEDS-RESET",
        evidence: Evidence::Refuses(needs_reset, Wrong::SilentFailure),
    },
    ContractCheck {
        id: "CHK-VNET-QUEUE-SELECT-POS",
        obligation: "OB-VNET-QUEUE-SELECT",
        evidence: Evidence::Keeps(queue_select),
    },
    ContractCheck {
        id: "CHK-VNET-QUEUE-SELECT-NEG",
        obligation: "OB-VNET-QUEUE-SELECT",
        evidence: Evidence::Refuses(queue_select, Wrong::ThreeQueues),
    },
    ContractCheck {
        id: "CHK-VNET-QUEUE-SIZE-POS",
        obligation: "OB-VNET-QUEUE-SIZE",
        evidence: Evidence::Keeps(queue_size),
    },
    ContractCheck {
        id: "CHK-VNET-QUEUE-SIZE-NEG",
        obligation: "OB-VNET-QUEUE-SIZE",
        evidence: Evidence::Refuses(queue_size, Wrong::SmallerQueue),
    },
    ContractCheck {
        id: "CHK-VNET-QUEUE-READY-POS",
        obligation: "OB-VNET-QUEUE-READY",
        evidence: Evidence::Keeps(queue_ready),
    },
    ContractCheck {
        id: "CHK-VNET-QUEUE-READY-NEG",
        obligation: "OB-VNET-QUEUE-READY",
        evidence: Evidence::Refuses(queue_ready, Wrong::WorksWhenTakenBack),
    },
    ContractCheck {
        id: "CHK-VNET-QUEUE-LOCKED-POS",
        obligation: "OB-VNET-QUEUE-LOCKED",
        evidence: Evidence::Keeps(queue_locked),
    },
    ContractCheck {
        id: "CHK-VNET-QUEUE-LOCKED-NEG",
        obligation: "OB-VNET-QUEUE-LOCKED",
        evidence: Evidence::Refuses(queue_locked, Wrong::MovesLiveQueue),
    },
    ContractCheck {
        id: "CHK-VNET-QUEUE-RESTART-POS",
        obligation: "OB-VNET-QUEUE-RESTART",
        evidence: Evidence::Keeps(queue_restart),
    },
    ContractCheck {
        id: "CHK-VNET-QUEUE-RESTART-NEG",
        obligation: "OB-VNET-QUEUE-RESTART",
        evidence: Evidence::Refuses(queue_restart, Wrong::GoesOnWhereItWas),
    },
    ContractCheck {
        id: "CHK-VNET-INTERRUPT-POS",
        obligation: "OB-VNET-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-VNET-INTERRUPT-NEG",
        obligation: "OB-VNET-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::SilentLine),
    },
    ContractCheck {
        id: "CHK-VNET-INTERRUPT-ACK-POS",
        obligation: "OB-VNET-INTERRUPT-ACK",
        evidence: Evidence::Keeps(interrupt_ack),
    },
    ContractCheck {
        id: "CHK-VNET-INTERRUPT-ACK-NEG",
        obligation: "OB-VNET-INTERRUPT-ACK",
        evidence: Evidence::Refuses(interrupt_ack, Wrong::AckClearsAll),
    },
    ContractCheck {
        id: "CHK-VNET-GENERATION-POS",
        obligation: "OB-VNET-GENERATION",
        evidence: Evidence::Keeps(generation),
    },
    ContractCheck {
        id: "CHK-VNET-GENERATION-NEG",
        obligation: "OB-VNET-GENERATION",
        evidence: Evidence::Refuses(generation, Wrong::GenerationCounts),
    },
    ContractCheck {
        id: "CHK-VNET-ADDRESSES-POS",
        obligation: "OB-VNET-ADDRESSES",
        evidence: Evidence::Keeps(addresses),
    },
    ContractCheck {
        id: "CHK-VNET-ADDRESSES-NEG",
        obligation: "OB-VNET-ADDRESSES",
        evidence: Evidence::Refuses(addresses, Wrong::LowHalvesOnly),
    },
    ContractCheck {
        id: "CHK-VNET-DESCRIPTOR-POS",
        obligation: "OB-VNET-DESCRIPTOR",
        evidence: Evidence::Keeps(descriptor),
    },
    ContractCheck {
        id: "CHK-VNET-DESCRIPTOR-NEG",
        obligation: "OB-VNET-DESCRIPTOR",
        evidence: Evidence::Refuses(descriptor, Wrong::IgnoresNext),
    },
    ContractCheck {
        id: "CHK-VNET-AVAILABLE-POS",
        obligation: "OB-VNET-AVAILABLE",
        evidence: Evidence::Keeps(available),
    },
    ContractCheck {
        id: "CHK-VNET-AVAILABLE-NEG",
        obligation: "OB-VNET-AVAILABLE",
        evidence: Evidence::Refuses(available, Wrong::AlwaysFirstEntry),
    },
    ContractCheck {
        id: "CHK-VNET-USED-POS",
        obligation: "OB-VNET-USED",
        evidence: Evidence::Keeps(used),
    },
    ContractCheck {
        id: "CHK-VNET-USED-NEG",
        obligation: "OB-VNET-USED",
        evidence: Evidence::Refuses(used, Wrong::AnnouncesFirst),
    },
    ContractCheck {
        id: "CHK-VNET-USED-LENGTH-POS",
        obligation: "OB-VNET-USED-LENGTH",
        evidence: Evidence::Keeps(used_length),
    },
    ContractCheck {
        id: "CHK-VNET-USED-LENGTH-NEG",
        obligation: "OB-VNET-USED-LENGTH",
        evidence: Evidence::Refuses(used_length, Wrong::CountsTheRoom),
    },
    ContractCheck {
        id: "CHK-VNET-WRITES-ONLY-POS",
        obligation: "OB-VNET-WRITES-ONLY",
        evidence: Evidence::Keeps(writes_only),
    },
    ContractCheck {
        id: "CHK-VNET-WRITES-ONLY-NEG",
        obligation: "OB-VNET-WRITES-ONLY",
        evidence: Evidence::Refuses(writes_only, Wrong::ScribblesOnDescriptors),
    },
    ContractCheck {
        id: "CHK-VNET-FRAMING-POS",
        obligation: "OB-VNET-FRAMING",
        evidence: Evidence::Keeps(framing),
    },
    ContractCheck {
        id: "CHK-VNET-FRAMING-NEG",
        obligation: "OB-VNET-FRAMING",
        evidence: Evidence::Refuses(framing, Wrong::HeaderInOnePart),
    },
    ContractCheck {
        id: "CHK-VNET-NOTIFY-POS",
        obligation: "OB-VNET-NOTIFY",
        evidence: Evidence::Keeps(notify),
    },
    ContractCheck {
        id: "CHK-VNET-NOTIFY-NEG",
        obligation: "OB-VNET-NOTIFY",
        evidence: Evidence::Refuses(notify, Wrong::OneForEach),
    },
    ContractCheck {
        id: "CHK-VNET-NOTIFY-LESS-POS",
        obligation: "OB-VNET-NOTIFY-LESS",
        evidence: Evidence::Keeps(notify_less),
    },
    ContractCheck {
        id: "CHK-VNET-NOTIFY-LESS-NEG",
        obligation: "OB-VNET-NOTIFY-LESS",
        evidence: Evidence::Refuses(notify_less, Wrong::SuppressesNotifications),
    },
    ContractCheck {
        id: "CHK-VNET-USED-NOTIFY-POS",
        obligation: "OB-VNET-USED-NOTIFY",
        evidence: Evidence::Keeps(used_notify),
    },
    ContractCheck {
        id: "CHK-VNET-USED-NOTIFY-NEG",
        obligation: "OB-VNET-USED-NOTIFY",
        evidence: Evidence::Refuses(used_notify, Wrong::AlwaysInterrupts),
    },
    ContractCheck {
        id: "CHK-VNET-QUEUE-BROKEN-POS",
        obligation: "OB-VNET-QUEUE-BROKEN",
        evidence: Evidence::Keeps(queue_broken),
    },
    ContractCheck {
        id: "CHK-VNET-QUEUE-BROKEN-NEG",
        obligation: "OB-VNET-QUEUE-BROKEN",
        evidence: Evidence::Refuses(queue_broken, Wrong::CarriesOnBroken),
    },
    ContractCheck {
        id: "CHK-VNET-TIME-POS",
        obligation: "OB-VNET-TIME",
        evidence: Evidence::Keeps(time),
    },
    ContractCheck {
        id: "CHK-VNET-TIME-NEG",
        obligation: "OB-VNET-TIME",
        evidence: Evidence::Refuses(time, Wrong::NeedsTwoCalls),
    },
    ContractCheck {
        id: "CHK-VNET-ORDER-POS",
        obligation: "OB-VNET-ORDER",
        evidence: Evidence::Keeps(order),
    },
    ContractCheck {
        id: "CHK-VNET-ORDER-NEG",
        obligation: "OB-VNET-ORDER",
        evidence: Evidence::Refuses(order, Wrong::LastFirst),
    },
    ContractCheck {
        id: "CHK-VNET-CONFIG-ABSENT-POS",
        obligation: "OB-VNET-CONFIG-ABSENT",
        evidence: Evidence::Keeps(config_absent),
    },
    ContractCheck {
        id: "CHK-VNET-CONFIG-ABSENT-NEG",
        obligation: "OB-VNET-CONFIG-ABSENT",
        evidence: Evidence::Refuses(config_absent, Wrong::ShowsLink),
    },
    ContractCheck {
        id: "CHK-VNET-ADDRESS-POS",
        obligation: "OB-VNET-ADDRESS",
        evidence: Evidence::Keeps(address),
    },
    ContractCheck {
        id: "CHK-VNET-ADDRESS-NEG",
        obligation: "OB-VNET-ADDRESS",
        evidence: Evidence::Refuses(address, Wrong::LastByteFirst),
    },
    ContractCheck {
        id: "CHK-VNET-ADDRESS-VALUE-POS",
        obligation: "OB-VNET-ADDRESS-VALUE",
        evidence: Evidence::Keeps(address_value),
    },
    ContractCheck {
        id: "CHK-VNET-ADDRESS-VALUE-NEG",
        obligation: "OB-VNET-ADDRESS-VALUE",
        evidence: Evidence::Refuses(address_value, Wrong::AnotherAddress),
    },
    ContractCheck {
        id: "CHK-VNET-PACKET-POS",
        obligation: "OB-VNET-PACKET",
        evidence: Evidence::Keeps(packet_is_a_frame),
    },
    ContractCheck {
        id: "CHK-VNET-PACKET-NEG",
        obligation: "OB-VNET-PACKET",
        evidence: Evidence::Refuses(packet_is_a_frame, Wrong::AddsCheckSequence),
    },
    ContractCheck {
        id: "CHK-VNET-HEADER-POS",
        obligation: "OB-VNET-HEADER",
        evidence: Evidence::Keeps(header),
    },
    ContractCheck {
        id: "CHK-VNET-HEADER-NEG",
        obligation: "OB-VNET-HEADER",
        evidence: Evidence::Refuses(header, Wrong::ShortHeader),
    },
    ContractCheck {
        id: "CHK-VNET-SEND-POS",
        obligation: "OB-VNET-SEND",
        evidence: Evidence::Keeps(send),
    },
    ContractCheck {
        id: "CHK-VNET-SEND-NEG",
        obligation: "OB-VNET-SEND",
        evidence: Evidence::Refuses(send, Wrong::KeepsHeader),
    },
    ContractCheck {
        id: "CHK-VNET-SEND-FLAGS-POS",
        obligation: "OB-VNET-SEND-FLAGS",
        evidence: Evidence::Keeps(send_flags),
    },
    ContractCheck {
        id: "CHK-VNET-SEND-FLAGS-NEG",
        obligation: "OB-VNET-SEND-FLAGS",
        evidence: Evidence::Refuses(send_flags, Wrong::RefusesUnknownFlags),
    },
    ContractCheck {
        id: "CHK-VNET-SEND-OFFLOAD-POS",
        obligation: "OB-VNET-SEND-OFFLOAD",
        evidence: Evidence::Keeps(send_offload),
    },
    ContractCheck {
        id: "CHK-VNET-SEND-OFFLOAD-NEG",
        obligation: "OB-VNET-SEND-OFFLOAD",
        evidence: Evidence::Refuses(send_offload, Wrong::CompletesChecksum),
    },
    ContractCheck {
        id: "CHK-VNET-SEND-SIZE-POS",
        obligation: "OB-VNET-SEND-SIZE",
        evidence: Evidence::Keeps(send_size),
    },
    ContractCheck {
        id: "CHK-VNET-SEND-SIZE-NEG",
        obligation: "OB-VNET-SEND-SIZE",
        evidence: Evidence::Refuses(send_size, Wrong::FillsUp),
    },
    ContractCheck {
        id: "CHK-VNET-SEND-BROKEN-POS",
        obligation: "OB-VNET-SEND-BROKEN",
        evidence: Evidence::Keeps(send_broken),
    },
    ContractCheck {
        id: "CHK-VNET-SEND-BROKEN-NEG",
        obligation: "OB-VNET-SEND-BROKEN",
        evidence: Evidence::Refuses(send_broken, Wrong::AnswersAnyway),
    },
    ContractCheck {
        id: "CHK-VNET-RECEIVE-POS",
        obligation: "OB-VNET-RECEIVE",
        evidence: Evidence::Keeps(receive),
    },
    ContractCheck {
        id: "CHK-VNET-RECEIVE-NEG",
        obligation: "OB-VNET-RECEIVE",
        evidence: Evidence::Refuses(receive, Wrong::CountsPacketOnly),
    },
    ContractCheck {
        id: "CHK-VNET-RECEIVE-HEADER-POS",
        obligation: "OB-VNET-RECEIVE-HEADER",
        evidence: Evidence::Keeps(receive_header),
    },
    ContractCheck {
        id: "CHK-VNET-RECEIVE-HEADER-NEG",
        obligation: "OB-VNET-RECEIVE-HEADER",
        evidence: Evidence::Refuses(receive_header, Wrong::NoBuffers),
    },
    ContractCheck {
        id: "CHK-VNET-RECEIVE-REST-POS",
        obligation: "OB-VNET-RECEIVE-REST",
        evidence: Evidence::Keeps(receive_rest),
    },
    ContractCheck {
        id: "CHK-VNET-RECEIVE-REST-NEG",
        obligation: "OB-VNET-RECEIVE-REST",
        evidence: Evidence::Refuses(receive_rest, Wrong::FillsRest),
    },
    ContractCheck {
        id: "CHK-VNET-RECEIVE-EMPTY-POS",
        obligation: "OB-VNET-RECEIVE-EMPTY",
        evidence: Evidence::Keeps(receive_empty),
    },
    ContractCheck {
        id: "CHK-VNET-RECEIVE-EMPTY-NEG",
        obligation: "OB-VNET-RECEIVE-EMPTY",
        evidence: Evidence::Refuses(receive_empty, Wrong::KeepsForLater),
    },
    ContractCheck {
        id: "CHK-VNET-RECEIVE-ROOM-POS",
        obligation: "OB-VNET-RECEIVE-ROOM",
        evidence: Evidence::Keeps(receive_room),
    },
    ContractCheck {
        id: "CHK-VNET-RECEIVE-ROOM-NEG",
        obligation: "OB-VNET-RECEIVE-ROOM",
        evidence: Evidence::Refuses(receive_room, Wrong::CutsToFit),
    },
    ContractCheck {
        id: "CHK-VNET-RECEIVE-BROKEN-POS",
        obligation: "OB-VNET-RECEIVE-BROKEN",
        evidence: Evidence::Keeps(receive_broken),
    },
    ContractCheck {
        id: "CHK-VNET-RECEIVE-BROKEN-NEG",
        obligation: "OB-VNET-RECEIVE-BROKEN",
        evidence: Evidence::Refuses(receive_broken, Wrong::SkipsBuffer),
    },
    ContractCheck {
        id: "CHK-VNET-RECEIVE-FILTER-POS",
        obligation: "OB-VNET-RECEIVE-FILTER",
        evidence: Evidence::Keeps(receive_filter),
    },
    ContractCheck {
        id: "CHK-VNET-RECEIVE-FILTER-NEG",
        obligation: "OB-VNET-RECEIVE-FILTER",
        evidence: Evidence::Refuses(receive_filter, Wrong::OnlyOwnAddress),
    },
];

/// `Status` of a card that has started and then needs a reset.
const STOPPED: u32 = 15 | DEVICE_NEEDS_RESET;
/// The places of the sending queue, with which the examinations of the queues are made.
const Q: usize = SEND as usize;

/// A machine whose driver has started the card, with queues of four descriptors.
fn machine(wrong: Option<Wrong>) -> Bench<Port> {
    let mut bench = Port::bench(wrong);
    bench.start(BOTH);
    bench
}

/// The same, with queues of eight descriptors.
fn larger(wrong: Option<Wrong>) -> Bench<Port> {
    let mut bench = Port::bench(wrong);
    bench.size = 8;
    bench.start(BOTH);
    bench
}

impl Bench<Port> {
    /// Hold the number of forbidden accesses and packets to `wanted`.
    fn counted(&self, wanted: u64) -> Result<(), String> {
        let count = self.device.part.forbidden();
        held(count == wanted, || {
            format!("{count} are counted, not {wanted}")
        })
    }

    /// Send a packet, and hold the wire to it alone.
    fn goes_on(&mut self, why: &str) -> Result<(), String> {
        let packet = packet(60, 0xC3);
        self.wire.clear();
        self.send(&packet);
        self.sent(&[&packet], why)
    }

    /// Offer two packets of 60 bytes, the second with a header of its own in the descriptors 3 and 4.
    fn offer_two(&mut self) -> [Vec<u8>; 2] {
        let packets = [packet(60, 1), packet(60, 2)];
        self.lay_out(&packets[0]);
        self.ram.put(OUTGOING + 0x400, &packets[1]);
        self.describe(SEND, 3, (HEADER_AT, 12), NEXT, 4);
        self.describe(SEND, 4, (OUTGOING + 0x400, 60), 0, 0);
        self.offer(SEND, 0);
        self.offer(SEND, 3);
        packets
    }

    /// Make a chain of `queue` available whose only descriptor goes on with itself.
    fn offer_endless(&mut self, queue: u32) {
        self.describe(queue, 0, (HEADER_AT, 16), NEXT, 0);
        self.offer(queue, 0);
    }
}

fn layout(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    for (offset, value) in [
        (0x000, 0x7472_6976),
        (0x004, 2),
        (0x008, 1),
        (0x034, 128),
        (0x044, 1),
        (0x060, 0),
        (0x070, 15),
        (0x0b0, u32::MAX),
        (0x0fc, 0),
        (0x100, 0x4D45_5302),
    ] {
        bench.is(offset, value, "each register has its own place")?;
    }
    bench.goes_on("a packet reaches the card by the registers that are only written")?;
    bench.is(0x060, 1, "and it says so")?;
    bench.writes(0x064, 1);
    bench.is(0x060, 0, "until that is acknowledged")
}

fn magic(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Port::bench(wrong);
    bench.is(MAGIC_VALUE, 0x7472_6976, "the letters virt")?;
    bench.is(VERSION, 2, "not the legacy interface")
}

fn device_id(wrong: Option<Wrong>) -> Result<(), String> {
    Port::bench(wrong).is(DEVICE_ID, 1, "a network card")
}

/// The choice: the letters SEML.
fn vendor(wrong: Option<Wrong>) -> Result<(), String> {
    Port::bench(wrong).is(VENDOR_ID, 0x4C4D_4553, "the laboratory's own")
}

fn access_32(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    for (at, wanted) in (0..).zip(ADDRESS) {
        let byte = bench.device.load(CONFIG + at, B);
        held(byte == Ok(wanted.into()), || {
            format!("byte {at} of the address is {byte:x?}")
        })?;
    }
    bench.is(STATUS, 15, "a register")
}

/// The choice: refused, but for loads of several bytes of the address at once.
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
        (CONFIG + 2, H, Ok(0x4D45)),
        (CONFIG + 4, W, Ok(0x014C)),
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
    bench.goes_on("and the card goes on")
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
    for (word, offered) in [(1, F_VERSION_1), (0, F_MAC), (2, 0)] {
        bench.writes(DEVICE_FEATURES_SEL, word);
        bench.is(DEVICE_FEATURES, offered, "each word has its own bits")?;
    }
    let status = bench.negotiate(BOTH);
    held(status == 11, || {
        format!("each word is accepted in its place: {status}")
    })?;
    let status = bench.negotiate([F_VERSION_1, F_MAC]);
    held(status == 3, || format!("and not in the other's: {status}"))
}

fn features_must(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Port::bench(wrong);
    bench.writes(DEVICE_FEATURES_SEL, 1);
    let offered = bench.reads(DEVICE_FEATURES);
    held(offered & F_VERSION_1 != 0, || {
        format!("word 1 is {offered:#x}")
    })
}

/// The choice: the address, and nothing else.
fn features_choice(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Port::bench(wrong);
    for (word, offered) in [(0, F_MAC), (1, F_VERSION_1)] {
        bench.writes(DEVICE_FEATURES_SEL, word);
        bench.is(DEVICE_FEATURES, offered, "these and no others")?;
    }
    Ok(())
}

fn features_ok(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Port::bench(wrong);
    for first in [0, F_MAC] {
        let status = bench.negotiate([first, F_VERSION_1]);
        held(status == 11, || format!("{first:#x} is a subset: {status}"))?;
    }
    for bit in 0..32 {
        for (number, offered) in BOTH.into_iter().enumerate() {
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
    // The last of them was not offered. A driver that goes on all the same gets nothing.
    bench.place_queues();
    bench.writes(STATUS, 7);
    bench.send(&packet(60, 0));
    bench.sent(&[], "there is no agreement")?;
    bench.make_room(0, ROOM);
    held(!bench.arrives(&packet(60, 0)), || {
        "a packet arrives without an agreement".to_owned()
    })
}

/// The choice: the device does not go on.
fn features_version(wrong: Option<Wrong>) -> Result<(), String> {
    let status = Port::bench(wrong).negotiate([F_MAC, 0]);
    held(status == 3, || format!("a legacy driver: {status}"))
}

/// The choice: the store does nothing, and is counted.
fn features_late(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    bench.writes(DRIVER_FEATURES_SEL, 0);
    let before = bench.device.part.transport.setup.clone();
    bench.writes(DRIVER_FEATURES, 0);
    bench.counted(1)?;
    held(bench.device.part.transport.setup == before, || {
        "the accepted features have changed".to_owned()
    })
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
    bench.goes_on("before the reset")?;
    bench.offer(SEND, 0);
    bench.make_room(0, ROOM);
    bench.writes(QUEUE_NOTIFY, SEND);
    bench.writes(STATUS, 0);
    for queue in [RECEIVE, SEND] {
        bench.writes(QUEUE_SEL, queue);
        for offset in [STATUS, INTERRUPT_STATUS, QUEUE_READY] {
            bench.is(offset, 0, "after a reset")?;
        }
    }
    bench.line(false, "after a reset")?;
    bench.work();
    bench.gave_back(SEND, 1, (0, 0), "the second packet was not sent")?;
    held(!bench.arrives(&packet(60, 0)), || {
        "a packet arrives after a reset".to_owned()
    })?;
    bench.start(BOTH);
    bench.goes_on("after a new start")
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
    bench.place_queues();
    bench.send(&packet(60, 0));
    bench.sent(&[], "the driver is not ready")?;
    bench.make_room(0, ROOM);
    held(!bench.arrives(&packet(60, 0)), || {
        "a packet arrives before the driver is ready".to_owned()
    })?;
    for queue in [RECEIVE, SEND] {
        bench.gave_back(queue, 0, (0, 0), "the driver is not ready")?;
    }
    bench.line(false, "the driver is not ready")
}

/// The choice: it is lost, and counted.
fn early_notify(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Port::bench(wrong);
    bench.negotiate(BOTH);
    bench.place_queue(SEND);
    bench.writes(QUEUE_NOTIFY, SEND);
    bench.counted(1)?;
    bench.writes(QUEUE_READY, 1);
    bench.send(&packet(60, 0));
    bench.counted(2)?;
    bench.writes(STATUS, 15);
    bench.work();
    bench.sent(&[], "the notification came too early")?;
    for (queue, count) in [(2, 3), (RECEIVE, 4)] {
        bench.writes(QUEUE_NOTIFY, queue);
        bench.work();
        bench.counted(count)?;
        bench.sent(&[], "one is for a queue that is not there or not ready")?;
    }
    bench.notify();
    bench.gave_back(SEND, 1, (0, 0), "this one counts")
}

fn needs_reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Port::bench(wrong);
    bench.negotiate(BOTH);
    bench.writes(QUEUE_READY, 1);
    bench.is(STATUS, 11 | DEVICE_NEEDS_RESET, "a queue without a size")?;
    bench.is(INTERRUPT_STATUS, 0, "no notification before DRIVER_OK")?;
    for queue in [RECEIVE, SEND] {
        bench.start(BOTH);
        bench.offer_endless(queue);
        bench.notify();
        bench.arrives(&packet(60, 0));
        bench.is(STATUS, STOPPED, "a chain without an end")?;
        bench.is(INTERRUPT_STATUS, 2, "the configuration has changed")?;
        bench.line(true, "the configuration has changed")?;
    }
    bench.send(&packet(60, 0));
    bench.sent(&[], "only a reset ends it")?;
    bench.start(BOTH);
    bench.goes_on("after the reset")
}

fn queue_select(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Port::bench(wrong);
    bench.negotiate(BOTH);
    bench.place_queue(SEND);
    bench.writes(QUEUE_SEL, 2);
    bench.is(QUEUE_NUM_MAX, 0, "there is no queue 2")?;
    bench.is(QUEUE_READY, 0, "there is no queue 2")?;
    for offset in [QUEUE_NUM, QUEUE_DESC, QUEUE_READY] {
        bench.writes(offset, 1);
    }
    bench.counted(3)?;
    bench.writes(QUEUE_SEL, RECEIVE);
    bench.is(QUEUE_NUM_MAX, 128, "queue 0 is there")?;
    bench.writes(QUEUE_NUM, 2);
    bench.is(QUEUE_READY, 0, "queue 0 was not meant")?;
    bench.writes(QUEUE_SEL, SEND);
    bench.is(QUEUE_READY, 0, "and neither was queue 1")?;
    bench.writes(QUEUE_READY, 1);
    bench.is(QUEUE_READY, 1, "which is as it was described")?;
    bench.writes(QUEUE_SEL, RECEIVE);
    bench.is(QUEUE_READY, 0, "queue 0 is still not ready")?;
    bench.writes(STATUS, 15);
    bench.goes_on("queue 1 alone sends")
}

/// The choice: 128 for both.
fn queue_size(wrong: Option<Wrong>) -> Result<(), String> {
    for queue in [RECEIVE, SEND] {
        let mut bench = Port::bench(wrong);
        bench.writes(QUEUE_SEL, queue);
        bench.is(QUEUE_NUM_MAX, 128, "the greatest size")?;
        for size in [1, 2, 64, 128] {
            bench.size = size;
            bench.start(BOTH);
            bench.writes(QUEUE_SEL, queue);
            bench.is(QUEUE_READY, 1, "a power of 2 up to it")?;
        }
    }
    Ok(())
}

fn queue_ready(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    bench.is(QUEUE_READY, 1, "the driver has written 1")?;
    bench.goes_on("the queue is ready")?;
    bench.writes(QUEUE_READY, 1);
    bench.notify();
    bench.gave_back(SEND, 1, (0, 0), "a second 1 begins the queue anew")?;
    bench.offer(SEND, 0);
    bench.writes(QUEUE_NOTIFY, SEND);
    for queue in [RECEIVE, SEND] {
        bench.writes(QUEUE_SEL, queue);
        bench.writes(QUEUE_READY, 0);
        bench.is(QUEUE_READY, 0, "the driver has written 0")?;
    }
    bench.work();
    bench.notify();
    bench.gave_back(SEND, 1, (0, 0), "the card does not touch the queue")?;
    bench.make_room(0, ROOM);
    held(!bench.arrives(&packet(60, 0)), || {
        "a packet arrives in a queue that is not ready".to_owned()
    })
}

/// The choice: the store does nothing, and is counted.
fn queue_locked(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    bench.writes(QUEUE_DEVICE, (USED[Q] + 0x800) as u32);
    bench.writes(QUEUE_NUM, 2);
    bench.counted(2)?;
    for number in 1..=4 {
        bench.goes_on("the queue is where it was, and as large")?;
        let used = bench.used(SEND);
        held(used == number, || {
            format!("the used index is {used}, not {number}")
        })?;
    }
    Ok(())
}

/// The choice: at the first entry of both rings.
fn queue_restart(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    bench.goes_on("the first queue")?;
    bench.writes(QUEUE_READY, 0);
    bench.place_queue(SEND);
    bench.writes(QUEUE_READY, 1);
    bench.goes_on("a new queue begins at 0")?;
    bench.gave_back(SEND, 1, (0, 0), "a new queue begins at 0")
}

fn interrupt(wrong: Option<Wrong>) -> Result<(), String> {
    for arrives in [false, true] {
        let mut bench = machine(wrong);
        bench.make_room(0, ROOM);
        bench.is(INTERRUPT_STATUS, 0, "nothing has happened")?;
        bench.line(false, "nothing has happened")?;
        if arrives {
            bench.arrives(&packet(60, 0));
        } else {
            bench.send(&packet(60, 0));
        }
        for _ in 0..2 {
            let why = "a buffer was used, and a load does not end it";
            bench.is(INTERRUPT_STATUS, 1, why)?;
            bench.line(true, why)?;
        }
        bench.writes(INTERRUPT_ACK, 1);
        bench.is(INTERRUPT_STATUS, 0, "it is acknowledged")?;
        bench.line(false, "it is acknowledged")?;
    }
    Ok(())
}

fn interrupt_ack(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    bench.goes_on("the first event")?;
    bench.offer_endless(SEND);
    bench.notify();
    bench.is(INTERRUPT_STATUS, 3, "both events")?;
    bench.writes(INTERRUPT_ACK, 1);
    bench.is(INTERRUPT_STATUS, 2, "the first is acknowledged")?;
    bench.line(true, "the second is not")
}

fn generation(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    let first = bench.reads(CONFIG_GENERATION);
    bench.goes_on("a packet in between")?;
    bench.is(CONFIG_GENERATION, first, "the configuration never changes")
}

fn addresses(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Port::bench(wrong);
    bench.negotiate(BOTH);
    bench.place_queue(SEND);
    // The upper half first, over something else.
    for (offset, addr) in [
        (QUEUE_DESC, TABLE[Q]),
        (QUEUE_DRIVER, AVAILABLE[Q]),
        (QUEUE_DEVICE, USED[Q]),
    ] {
        bench.writes(offset, u32::MAX);
        bench.writes(offset + 4, (addr >> 32) as u32);
        bench.writes(offset, addr as u32);
    }
    bench.writes(QUEUE_READY, 1);
    bench.writes(STATUS, 15);
    bench.goes_on("all three parts are above 4 GiB")
}

fn descriptor(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    let packet = packet(100, 9);
    bench.lay_out(&packet);
    bench.describe(SEND, 3, (HEADER_AT, 12), NEXT, 0);
    bench.describe(SEND, 0, (OUTGOING, 70), NEXT, 2);
    bench.describe(SEND, 2, (OUTGOING + 70, 30), 0, 1);
    bench.offer(SEND, 3);
    bench.notify();
    bench.gave_back(SEND, 1, (3, 0), "the chain is 3, 0, 2")?;
    bench.sent(&[&packet], "the chain is 3, 0, 2")
}

fn available(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = larger(wrong);
    let [first, second] = bench.offer_two();
    bench.notify();
    bench.sent(&[&first, &second], "each entry is taken once")?;
    for number in 3..=20 {
        bench.goes_on("the ring goes round")?;
        bench.gave_back(SEND, number, (0, 0), "the ring goes round")?;
    }
    Ok(())
}

fn used(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = larger(wrong);
    bench.offer_two();
    bench.notify();
    let entries = [bench.entry(SEND, 0), bench.entry(SEND, 1)];
    held(entries == [(0, 0), (3, 0)], || {
        format!("the entries are {entries:?}")
    })?;
    let place = |addr| bench.ram.written.iter().position(|at| *at == addr);
    held(place(USED[Q] + 4) < place(USED[Q] + 2), || {
        "the index changes before the entry is there".to_owned()
    })?;
    bench.make_room(0, ROOM);
    bench.arrives(&packet(60, 0));
    let place = |addr| bench.ram.written.iter().rposition(|at| *at == addr);
    held(place(INCOMING + 12) < place(USED[0] + 2), || {
        "the index changes before the packet is there".to_owned()
    })
}

fn used_length(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    bench.goes_on("a packet")?;
    bench.gave_back(
        SEND,
        1,
        (0, 0),
        "nothing is written for a packet that is sent",
    )
}

fn writes_only(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    bench.lay_out(&packet(60, 3));
    bench.offer(SEND, 0);
    bench.make_room(0, ROOM);
    let mut before = bench.ram.bytes.clone();
    bench.notify();
    bench.arrives(&packet(200, 4));
    let own = |addr: u64, len: usize| (addr - BASE) as usize..(addr - BASE) as usize + len;
    for range in [
        own(USED[0], 6 + 8 * 4),
        own(USED[1], 6 + 8 * 4),
        own(INCOMING, 212),
    ] {
        before[range.clone()].copy_from_slice(&bench.ram.bytes[range]);
    }
    let place = (0..before.len()).find(|at| before[*at] != bench.ram.bytes[*at]);
    held(place.is_none(), || format!("the card wrote at {place:x?}"))
}

fn framing(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = larger(wrong);
    let packet = packet(300, 5);
    bench.lay_out(&packet);
    for (number, part, flags) in [
        (0, (HEADER_AT, 1), NEXT),
        (1, (HEADER_AT + 1, 11), NEXT),
        (2, (OUTGOING, 13), NEXT),
        (3, (OUTGOING + 13, 0), NEXT),
        (4, (OUTGOING + 13, 287), 0),
    ] {
        bench.describe(SEND, number, part, flags, number + 1);
    }
    bench.offer(SEND, 0);
    bench.notify();
    bench.sent(&[&packet], "header and packet in five parts")?;
    // The packet behind the header, in one part.
    bench.ram.put(OUTGOING - 12, &[0; 12]);
    bench.describe(SEND, 0, (OUTGOING - 12, 312), 0, 0);
    bench.offer(SEND, 0);
    bench.notify();
    bench.sent(&[&packet, &packet], "header and packet in one part")?;
    // And what arrives, in three.
    for (number, part, flags) in [
        (0, (INCOMING, 5), OUT | NEXT),
        (1, (INCOMING + 5, 20), OUT | NEXT),
        (2, (INCOMING + 25, 1501), OUT),
    ] {
        bench.describe(RECEIVE, number, part, flags, number + 1);
    }
    bench.offer(RECEIVE, 0);
    bench.arrives(&packet);
    bench.gave_back(RECEIVE, 1, (0, 312), "a buffer in three parts")?;
    held(bench.buffer(0, 312)[12..] == packet, || {
        "the packet is not whole in a buffer of three parts".to_owned()
    })
}

fn notify(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = larger(wrong);
    bench.notify();
    bench.gave_back(SEND, 0, (0, 0), "there is nothing in the queue")?;
    bench.line(false, "there is nothing in the queue")?;
    let [first, second] = bench.offer_two();
    bench.notify();
    bench.sent(&[&first, &second], "one notification for both")
}

/// The choice: the flags stay 0.
fn notify_less(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    bench.make_room(0, ROOM);
    bench.arrives(&packet(60, 0));
    bench.goes_on("a packet")?;
    for ring in USED {
        let flags = bench.ram.get_16(ring);
        held(flags == 0, || format!("the used ring's flags are {flags}"))?;
    }
    Ok(())
}

fn used_notify(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    for queue in [RECEIVE, SEND] {
        let ring = AVAILABLE[queue as usize];
        // What follows the ring has a meaning only with VIRTIO_F_EVENT_IDX.
        bench.ram.put(ring + 4 + 2 * 4, &[9, 9]);
        for (flags, line) in [(1, false), (0, true)] {
            bench.ram.put(ring, &[flags, 0]);
            if queue == SEND {
                bench.goes_on("it is sent either way")?;
            } else {
                bench.make_room(0, ROOM);
                bench.arrives(&packet(60, 0));
            }
            bench.line(line, "as the driver wants it")?;
        }
        bench.writes(INTERRUPT_ACK, 1);
    }
    Ok(())
}

/// A driver's mistake.
type Damage = fn(&mut Bench<Port>);

/// The choice: the device needs a reset.
fn queue_broken(wrong: Option<Wrong>) -> Result<(), String> {
    for (offset, data) in [
        (QUEUE_NUM, 0),
        (QUEUE_NUM, 3),
        (QUEUE_NUM, 256),
        (QUEUE_DESC, TABLE[Q] as u32 + 8),
        (QUEUE_DRIVER, AVAILABLE[Q] as u32 + 1),
        (QUEUE_DEVICE, USED[Q] as u32 + 2),
    ] {
        let mut bench = Port::bench(wrong);
        bench.negotiate(BOTH);
        bench.place_queue(SEND);
        bench.writes(offset, data);
        bench.writes(QUEUE_READY, 1);
        bench.is(QUEUE_READY, 0, "such a queue is not used")?;
        bench.is(STATUS, 11 | DEVICE_NEEDS_RESET, "such a queue is not used")?;
    }
    let breaks: [(&str, Damage); 7] = [
        ("the head is not in the table", |bench| {
            bench.describe(SEND, 4, (HEADER_AT, 12), NEXT, 1);
            bench.offer(SEND, 4);
        }),
        ("the chain leaves the table", |bench| {
            bench.describe(SEND, 0, (HEADER_AT, 12), NEXT, 4);
            bench.offer(SEND, 0);
        }),
        ("the chain has no end", |bench| bench.offer_endless(SEND)),
        ("the header is not in memory", |bench| {
            bench.describe(SEND, 0, (BASE - 8, 12), NEXT, 1);
            bench.offer(SEND, 0);
        }),
        ("the packet is not in memory", |bench| {
            bench.describe(SEND, 1, (u64::MAX - 100, 60), 0, 0);
            bench.offer(SEND, 0);
        }),
        ("a table of its own", |bench| {
            bench.describe(SEND, 1, (OUTGOING, 60), 4, 0);
            bench.offer(SEND, 0);
        }),
        ("the driver is more than a queue ahead", |bench| {
            bench.ram.put(AVAILABLE[Q] + 2, &[5]);
        }),
    ];
    for (name, damage) in breaks {
        let mut bench = machine(wrong);
        bench.lay_out(&packet(60, 0));
        damage(&mut bench);
        bench.notify();
        bench.is(STATUS, STOPPED, name)?;
        bench.gave_back(SEND, 0, (0, 0), name)?;
        bench.sent(&[], name)?;
        held(!bench.device.part.is_notified(), || {
            format!("{name}, and the card has something to look at")
        })?;
    }
    // Whether or not the packet would touch it: a buffer that runs out of memory behind a short packet.
    let mut bench = machine(wrong);
    let last = bench.ram.bytes.len() as u64 + BASE - 100;
    bench.describe(RECEIVE, 0, (last, ROOM), OUT, 0);
    bench.offer(RECEIVE, 0);
    held(!bench.arrives(&packet(60, 0)), || {
        "a packet arrives in a buffer that is not all in memory".to_owned()
    })?;
    bench.is(STATUS, STOPPED, "a buffer that is not all in memory")
}

/// The choice: when the board lets the card work, one packet at a time.
fn time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = larger(wrong);
    let [first, second] = bench.offer_two();
    bench.writes(QUEUE_NOTIFY, SEND);
    for (number, wanted) in [(0, Some(first)), (1, Some(second)), (2, None)] {
        let used = bench.used(SEND);
        held(used == number, || {
            format!("{used} packets are given back, not {number}")
        })?;
        let sent = bench.device.send(&mut bench.ram);
        held(sent == wanted, || {
            format!("turn {number} sends {:?} bytes", sent.map(|p| p.len()))
        })?;
    }
    held(!bench.device.part.is_notified(), || {
        "the card does not come to rest".to_owned()
    })
}

fn order(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = larger(wrong);
    let [first, second] = bench.offer_two();
    bench.notify();
    bench.sent(&[&first, &second], "in the order of the ring")
}

/// The choice: reads 0, ignores the store, and counts it.
fn config_absent(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    for (count, offset) in (1..).zip((6..24).step_by(2)) {
        let field = bench.device.load(CONFIG + offset, H);
        held(field == Ok(0), || {
            format!("the field at {offset} is {field:x?}")
        })?;
        bench.counted(count)?;
    }
    let stored = bench.device.store(CONFIG, B, 1);
    held(stored == Ok(()), || format!("a store is {stored:?}"))?;
    bench.counted(10)?;
    bench.is(CONFIG, 0x4D45_5302, "the address is as it was")
}

fn address(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Port::bench(wrong);
    let first = bench.device.load(CONFIG, B);
    // The first byte on the wire says who gave the address. This one is no manufacturer's.
    held(first == Ok(2), || format!("the first byte is {first:x?}"))
}

/// The choice: what the board has given the card.
fn address_value(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Port::bench(wrong);
    let last = bench.device.load(CONFIG + 5, B);
    held(last == Ok(ADDRESS[5].into()), || {
        format!("the last byte is {last:x?}")
    })
}

fn packet_is_a_frame(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    for len in [60, 1514] {
        bench.wire.clear();
        let packet = packet(len, 6);
        bench.send(&packet);
        let last = bench.wire.first().and_then(|sent| sent.last());
        held(last == packet.last(), || {
            format!("a packet of {len} bytes ends with {last:x?}")
        })?;
    }
    for (number, len, taken) in [
        (0, 13, false),
        (1, 14, true),
        (2, 1514, true),
        (3, 1515, false),
    ] {
        bench.make_room(number, 1600);
        held(bench.arrives(&packet(len, 6)) == taken, || {
            format!("{len} bytes arrive: {}", !taken)
        })?;
    }
    let lost = bench.device.part.lost();
    held(lost == 2, || {
        format!("{lost} are lost that were no packet, not 2")
    })
}

fn header(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    bench.goes_on("the packet begins behind 12 bytes")?;
    bench.make_room(0, ROOM);
    let packet = packet(60, 8);
    bench.arrives(&packet);
    held(bench.buffer(0, 72)[12..] == packet, || {
        "a packet that arrives does not begin behind 12 bytes".to_owned()
    })
}

fn send(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    let packets = [packet(60, 1), packet(777, 2), packet(1514, 3)];
    for (number, packet) in (1..).zip(&packets) {
        bench.send(packet);
        bench.gave_back(SEND, number, (0, 0), "the chain is the driver's again")?;
    }
    bench.sent(&packets.each_ref().map(Vec::as_slice), "each as it was")
}

fn send_flags(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    let packet = packet(60, 7);
    for (number, flag) in (1..).zip([2, 4, 8, 0x80]) {
        bench.lay_out(&packet);
        // csum_start and csum_offset name a place in the packet.
        bench
            .ram
            .put(HEADER_AT, &[flag, 0, 0, 0, 0, 0, 14, 0, 6, 0, 0, 0]);
        bench.offer(SEND, 0);
        bench.notify();
        bench.sent(&vec![packet.as_slice(); number], "the flag has no meaning")?;
    }
    bench.counted(0)
}

/// The choice: the packet is sent as it is, and counted.
fn send_offload(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    let packet = packet(60, 7);
    for (number, (flags, segments)) in (1..).zip([(1, 0), (0, 1), (1, 4)]) {
        bench.lay_out(&packet);
        bench.ram.put(
            HEADER_AT,
            &[flags, segments, 54, 0, 0, 2, 14, 0, 6, 0, 0, 0],
        );
        bench.offer(SEND, 0);
        bench.notify();
        bench.sent(&vec![packet.as_slice(); number], "as it is")?;
        bench.counted(number as u64)?;
    }
    Ok(())
}

/// The choice: from 14 to 1514 bytes a packet is sent as it is. Any other is not, and is counted.
fn send_size(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    let mut refused = 0;
    for (number, len) in (1..).zip([0, 13, 14, 59, 1514, 1515, 0x1000]) {
        bench.wire.clear();
        let packet = packet(len, 7);
        bench.send(&packet);
        if (14..=1514).contains(&len) {
            bench.sent(&[&packet], "as it is")?;
        } else {
            refused += 1;
            bench.sent(&[], "it is no frame")?;
        }
        bench.counted(refused)?;
        bench.gave_back(SEND, number, (0, 0), "either way it is given back")?;
    }
    Ok(())
}

/// The choice: the device needs a reset.
fn send_broken(wrong: Option<Wrong>) -> Result<(), String> {
    for (header, flags) in [(11, 0), (12, OUT)] {
        let mut bench = machine(wrong);
        bench.lay_out(&[]);
        bench.describe(SEND, 0, (HEADER_AT, header), NEXT, 1);
        bench.describe(SEND, 1, (OUTGOING, u32::from(flags) * 30), flags, 0);
        bench.offer(SEND, 0);
        bench.notify();
        bench.is(STATUS, STOPPED, "it is no packet to send")?;
        bench.gave_back(SEND, 0, (0, 0), "it is no packet to send")?;
    }
    Ok(())
}

fn receive(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    let packets = [packet(60, 1), packet(777, 2), packet(1514, 3)];
    for number in 0..3 {
        bench.make_room(2 - number, 1526);
    }
    for (used, packet) in (1..).zip(&packets) {
        held(bench.arrives(packet), || "there was room".to_owned())?;
        let (buffer, len) = (3 - used, packet.len() + 12);
        let wanted = (u32::from(buffer), len as u32);
        bench.gave_back(RECEIVE, used, wanted, "one buffer for one packet")?;
        held(bench.buffer(buffer, len)[12..] == **packet, || {
            format!("packet {used} is not what arrived")
        })?;
    }
    Ok(())
}

fn receive_header(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    bench.make_room(0, ROOM);
    bench.arrives(&packet(60, 0));
    let header = bench.buffer(0, 12);
    held(header[..2] == [0, 0] && header[10..] == [1, 0], || {
        format!("the header is {header:x?}")
    })
}

/// The choice: 0.
fn receive_rest(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    bench.make_room(0, ROOM);
    bench.arrives(&packet(60, 0));
    let rest = &bench.buffer(0, 12)[2..10];
    held(rest == [0; 8], || format!("the other fields are {rest:x?}"))
}

/// The choice: the packet is lost, and counted.
fn receive_empty(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Port::bench(wrong);
    bench.arrives(&packet(60, 1));
    bench.start(BOTH);
    bench.arrives(&packet(60, 2));
    bench.make_room(0, ROOM);
    bench.make_room(1, ROOM);
    bench.arrives(&packet(60, 3));
    bench.gave_back(RECEIVE, 1, (0, 72), "one packet had a buffer")?;
    held(bench.buffer(0, 72)[12..] == packet(60, 3), || {
        "a packet that came too early is kept".to_owned()
    })?;
    let lost = bench.device.part.lost();
    held(lost == 2, || format!("{lost} packets are lost, not 2"))
}

/// The choice: the packet is lost, and its buffer waits for the next.
fn receive_room(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    bench.make_room(0, 71);
    held(!bench.arrives(&packet(60, 1)), || {
        "a packet arrives that is too long".to_owned()
    })?;
    bench.gave_back(RECEIVE, 0, (0, 0), "no part of it arrives")?;
    held(bench.buffer(0, 71) == [0x55; 71], || {
        "a part of it arrives".to_owned()
    })?;
    bench.arrives(&packet(59, 2));
    bench.gave_back(RECEIVE, 1, (0, 71), "the next one fits")
}

/// The choice: the device needs a reset.
fn receive_broken(wrong: Option<Wrong>) -> Result<(), String> {
    let damages: [Damage; 2] = [
        |bench| bench.make_room(0, 11),
        |bench| {
            bench.describe(RECEIVE, 0, (HEADER_AT, 1), NEXT, 1);
            bench.describe(RECEIVE, 1, (INCOMING, ROOM), OUT, 0);
            bench.offer(RECEIVE, 0);
        },
    ];
    for damage in damages {
        let mut bench = machine(wrong);
        damage(&mut bench);
        bench.arrives(&packet(60, 0));
        bench.is(STATUS, STOPPED, "it is no buffer for a packet")?;
        bench.gave_back(RECEIVE, 0, (0, 0), "it is no buffer for a packet")?;
    }
    Ok(())
}

/// The choice: all of them.
fn receive_filter(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = machine(wrong);
    for (used, first) in (1..).zip([[0xFF; 6], [1, 0, 0x5E, 0, 0, 1], [2, 0, 0, 0, 0, 9]]) {
        let mut packet = packet(60, 0);
        packet[..6].copy_from_slice(&first);
        bench.make_room(0, ROOM);
        bench.arrives(&packet);
        bench.gave_back(RECEIVE, used, (0, 72), "for everybody, some, or another")?;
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
    let contract = include_str!("../../../../profiles/virtio-net-lab-v0/contract-obligations.sexp");
    assert_eq!(declared(contract), realized(CHECKS));
    assert_eq!(CHECKS.len(), 118);
}

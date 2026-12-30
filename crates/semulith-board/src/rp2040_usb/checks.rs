//! The contract checks of the USB controller, realized (`MCU-RP2040.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::rp2040_bus`] has the rules that all devices of the chip
//! share, and [`wrong`] has the controllers that each break one of the contract's obligations.
//!
//! In most examinations a program has turned the controller on, and a host has reset it. Then the host sends its
//! packets one by one, and the examination looks at the answers, at the registers and at the memory.
//!
//! Where the data sheet leaves a point open, the examination holds the model to its own choice, which is not a
//! fact about the chip: the first line of each says so.
use super::tests::Script;
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::rp2040_bus::tests::Fault;
use semulith_core::env::AccessWidth::{B, H, W};

mod wrong;
use wrong::{Port, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-USB-MAP-POS",
        obligation: "OB-USB-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-USB-MAP-NEG",
        obligation: "OB-USB-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-USB-ALIAS-POS",
        obligation: "OB-USB-ALIAS",
        evidence: Evidence::Keeps(alias),
    },
    ContractCheck {
        id: "CHK-USB-ALIAS-NEG",
        obligation: "OB-USB-ALIAS",
        evidence: Evidence::Refuses(alias, Wrong::Bus(Fault::PlacesExchanged)),
    },
    ContractCheck {
        id: "CHK-USB-ALIAS-READ-POS",
        obligation: "OB-USB-ALIAS-READ",
        evidence: Evidence::Keeps(alias_read),
    },
    ContractCheck {
        id: "CHK-USB-ALIAS-READ-NEG",
        obligation: "OB-USB-ALIAS-READ",
        evidence: Evidence::Refuses(alias_read, Wrong::Bus(Fault::OtherPlacesReadZero)),
    },
    ContractCheck {
        id: "CHK-USB-NARROW-WRITE-POS",
        obligation: "OB-USB-NARROW-WRITE",
        evidence: Evidence::Keeps(narrow_write),
    },
    ContractCheck {
        id: "CHK-USB-NARROW-WRITE-NEG",
        obligation: "OB-USB-NARROW-WRITE",
        evidence: Evidence::Refuses(narrow_write, Wrong::Bus(Fault::NarrowWritesItsBytes)),
    },
    ContractCheck {
        id: "CHK-USB-NARROW-READ-POS",
        obligation: "OB-USB-NARROW-READ",
        evidence: Evidence::Keeps(narrow_read),
    },
    ContractCheck {
        id: "CHK-USB-NARROW-READ-NEG",
        obligation: "OB-USB-NARROW-READ",
        evidence: Evidence::Refuses(narrow_read, Wrong::Bus(Fault::NarrowReadsTheLowest)),
    },
    ContractCheck {
        id: "CHK-USB-ACCESS-OTHER-POS",
        obligation: "OB-USB-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-USB-ACCESS-OTHER-NEG",
        obligation: "OB-USB-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-USB-RESERVED-POS",
        obligation: "OB-USB-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-USB-RESERVED-NEG",
        obligation: "OB-USB-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-USB-RESERVED-BITS-POS",
        obligation: "OB-USB-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-USB-RESERVED-BITS-NEG",
        obligation: "OB-USB-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-USB-READ-ONLY-POS",
        obligation: "OB-USB-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-USB-READ-ONLY-NEG",
        obligation: "OB-USB-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-USB-MEMORY-POS",
        obligation: "OB-USB-MEMORY",
        evidence: Evidence::Keeps(memory),
    },
    ContractCheck {
        id: "CHK-USB-MEMORY-NEG",
        obligation: "OB-USB-MEMORY",
        evidence: Evidence::Refuses(memory, Wrong::MemoryTakesWords),
    },
    ContractCheck {
        id: "CHK-USB-MEMORY-START-POS",
        obligation: "OB-USB-MEMORY-START",
        evidence: Evidence::Keeps(memory_start),
    },
    ContractCheck {
        id: "CHK-USB-MEMORY-START-NEG",
        obligation: "OB-USB-MEMORY-START",
        evidence: Evidence::Refuses(memory_start, Wrong::MemoryStartsEmpty),
    },
    ContractCheck {
        id: "CHK-USB-RESET-POS",
        obligation: "OB-USB-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-USB-RESET-NEG",
        obligation: "OB-USB-RESET",
        evidence: Evidence::Refuses(reset, Wrong::TrimIsZero),
    },
    ContractCheck {
        id: "CHK-USB-ON-POS",
        obligation: "OB-USB-ON",
        evidence: Evidence::Keeps(on),
    },
    ContractCheck {
        id: "CHK-USB-ON-NEG",
        obligation: "OB-USB-ON",
        evidence: Evidence::Refuses(on, Wrong::HearsWhileOff),
    },
    ContractCheck {
        id: "CHK-USB-PULL-POS",
        obligation: "OB-USB-PULL",
        evidence: Evidence::Keeps(pull),
    },
    ContractCheck {
        id: "CHK-USB-PULL-NEG",
        obligation: "OB-USB-PULL",
        evidence: Evidence::Refuses(pull, Wrong::PullsAlways),
    },
    ContractCheck {
        id: "CHK-USB-PULL-ASLEEP-POS",
        obligation: "OB-USB-PULL-ASLEEP",
        evidence: Evidence::Keeps(pull_asleep),
    },
    ContractCheck {
        id: "CHK-USB-PULL-ASLEEP-NEG",
        obligation: "OB-USB-PULL-ASLEEP",
        evidence: Evidence::Refuses(pull_asleep, Wrong::PowerDownLetsGo),
    },
    ContractCheck {
        id: "CHK-USB-SUPPLY-POS",
        obligation: "OB-USB-SUPPLY",
        evidence: Evidence::Keeps(supply),
    },
    ContractCheck {
        id: "CHK-USB-SUPPLY-NEG",
        obligation: "OB-USB-SUPPLY",
        evidence: Evidence::Refuses(supply, Wrong::OverrideIsIgnored),
    },
    ContractCheck {
        id: "CHK-USB-POWER-NEEDED-POS",
        obligation: "OB-USB-POWER-NEEDED",
        evidence: Evidence::Keeps(power_needed),
    },
    ContractCheck {
        id: "CHK-USB-POWER-NEEDED-NEG",
        obligation: "OB-USB-POWER-NEEDED",
        evidence: Evidence::Refuses(power_needed, Wrong::WorksWithoutPower),
    },
    ContractCheck {
        id: "CHK-USB-SOFTCON-POS",
        obligation: "OB-USB-SOFTCON",
        evidence: Evidence::Keeps(softcon),
    },
    ContractCheck {
        id: "CHK-USB-SOFTCON-NEG",
        obligation: "OB-USB-SOFTCON",
        evidence: Evidence::Refuses(softcon, Wrong::SoftconIsNeeded),
    },
    ContractCheck {
        id: "CHK-USB-BUS-RESET-POS",
        obligation: "OB-USB-BUS-RESET",
        evidence: Evidence::Keeps(bus_reset),
    },
    ContractCheck {
        id: "CHK-USB-BUS-RESET-NEG",
        obligation: "OB-USB-BUS-RESET",
        evidence: Evidence::Refuses(bus_reset, Wrong::ResetIsSilent),
    },
    ContractCheck {
        id: "CHK-USB-RESET-TIME-POS",
        obligation: "OB-USB-RESET-TIME",
        evidence: Evidence::Keeps(reset_time),
    },
    ContractCheck {
        id: "CHK-USB-RESET-TIME-NEG",
        obligation: "OB-USB-RESET-TIME",
        evidence: Evidence::Refuses(reset_time, Wrong::ResetsAtOnce),
    },
    ContractCheck {
        id: "CHK-USB-RESET-KEEPS-POS",
        obligation: "OB-USB-RESET-KEEPS",
        evidence: Evidence::Keeps(reset_keeps),
    },
    ContractCheck {
        id: "CHK-USB-RESET-KEEPS-NEG",
        obligation: "OB-USB-RESET-KEEPS",
        evidence: Evidence::Refuses(reset_keeps, Wrong::ResetClearsTheAddress),
    },
    ContractCheck {
        id: "CHK-USB-CONNECT-POS",
        obligation: "OB-USB-CONNECT",
        evidence: Evidence::Keeps(connect),
    },
    ContractCheck {
        id: "CHK-USB-CONNECT-NEG",
        obligation: "OB-USB-CONNECT",
        evidence: Evidence::Refuses(connect, Wrong::ConnectsWithTheReset),
    },
    ContractCheck {
        id: "CHK-USB-CONNECTION-POS",
        obligation: "OB-USB-CONNECTION",
        evidence: Evidence::Keeps(connection),
    },
    ContractCheck {
        id: "CHK-USB-CONNECTION-NEG",
        obligation: "OB-USB-CONNECTION",
        evidence: Evidence::Refuses(connection, Wrong::ConnectionIsSilent),
    },
    ContractCheck {
        id: "CHK-USB-STATE-CLEAR-POS",
        obligation: "OB-USB-STATE-CLEAR",
        evidence: Evidence::Keeps(state_clear),
    },
    ContractCheck {
        id: "CHK-USB-STATE-CLEAR-NEG",
        obligation: "OB-USB-STATE-CLEAR",
        evidence: Evidence::Refuses(state_clear, Wrong::WriteDisconnects),
    },
    ContractCheck {
        id: "CHK-USB-SUSPEND-POS",
        obligation: "OB-USB-SUSPEND",
        evidence: Evidence::Keeps(suspend),
    },
    ContractCheck {
        id: "CHK-USB-SUSPEND-NEG",
        obligation: "OB-USB-SUSPEND",
        evidence: Evidence::Refuses(suspend, Wrong::NeverSuspends),
    },
    ContractCheck {
        id: "CHK-USB-SUSPEND-TIME-POS",
        obligation: "OB-USB-SUSPEND-TIME",
        evidence: Evidence::Keeps(suspend_time),
    },
    ContractCheck {
        id: "CHK-USB-SUSPEND-TIME-NEG",
        obligation: "OB-USB-SUSPEND-TIME",
        evidence: Evidence::Refuses(suspend_time, Wrong::SuspendsSooner),
    },
    ContractCheck {
        id: "CHK-USB-RESUME-POS",
        obligation: "OB-USB-RESUME",
        evidence: Evidence::Keeps(resume),
    },
    ContractCheck {
        id: "CHK-USB-RESUME-NEG",
        obligation: "OB-USB-RESUME",
        evidence: Evidence::Refuses(resume, Wrong::PacketDoesNotResume),
    },
    ContractCheck {
        id: "CHK-USB-WAKE-POS",
        obligation: "OB-USB-WAKE",
        evidence: Evidence::Keeps(wake),
    },
    ContractCheck {
        id: "CHK-USB-WAKE-NEG",
        obligation: "OB-USB-WAKE",
        evidence: Evidence::Refuses(wake, Wrong::NeverWakes),
    },
    ContractCheck {
        id: "CHK-USB-WAKE-TIME-POS",
        obligation: "OB-USB-WAKE-TIME",
        evidence: Evidence::Keeps(wake_time),
    },
    ContractCheck {
        id: "CHK-USB-WAKE-TIME-NEG",
        obligation: "OB-USB-WAKE-TIME",
        evidence: Evidence::Refuses(wake_time, Wrong::WakesForTen),
    },
    ContractCheck {
        id: "CHK-USB-WAKE-AWAKE-POS",
        obligation: "OB-USB-WAKE-AWAKE",
        evidence: Evidence::Keeps(wake_awake),
    },
    ContractCheck {
        id: "CHK-USB-WAKE-AWAKE-NEG",
        obligation: "OB-USB-WAKE-AWAKE",
        evidence: Evidence::Refuses(wake_awake, Wrong::WakesAwake),
    },
    ContractCheck {
        id: "CHK-USB-LINE-CODES-POS",
        obligation: "OB-USB-LINE-CODES",
        evidence: Evidence::Keeps(line_codes),
    },
    ContractCheck {
        id: "CHK-USB-LINE-CODES-NEG",
        obligation: "OB-USB-LINE-CODES",
        evidence: Evidence::Refuses(line_codes, Wrong::LinesExchanged),
    },
    ContractCheck {
        id: "CHK-USB-FRAME-POS",
        obligation: "OB-USB-FRAME",
        evidence: Evidence::Keeps(frame),
    },
    ContractCheck {
        id: "CHK-USB-FRAME-NEG",
        obligation: "OB-USB-FRAME",
        evidence: Evidence::Refuses(frame, Wrong::FrameIsCounted),
    },
    ContractCheck {
        id: "CHK-USB-FRAME-CLEAR-POS",
        obligation: "OB-USB-FRAME-CLEAR",
        evidence: Evidence::Keeps(frame_clear),
    },
    ContractCheck {
        id: "CHK-USB-FRAME-CLEAR-NEG",
        obligation: "OB-USB-FRAME-CLEAR",
        evidence: Evidence::Refuses(frame_clear, Wrong::FrameStays),
    },
    ContractCheck {
        id: "CHK-USB-ADDRESS-POS",
        obligation: "OB-USB-ADDRESS",
        evidence: Evidence::Keeps(address),
    },
    ContractCheck {
        id: "CHK-USB-ADDRESS-NEG",
        obligation: "OB-USB-ADDRESS",
        evidence: Evidence::Refuses(address, Wrong::AnswersForAll),
    },
    ContractCheck {
        id: "CHK-USB-BIT-POS",
        obligation: "OB-USB-BIT",
        evidence: Evidence::Keeps(bit),
    },
    ContractCheck {
        id: "CHK-USB-BIT-NEG",
        obligation: "OB-USB-BIT",
        evidence: Evidence::Refuses(bit, Wrong::BitIsShorter),
    },
    ContractCheck {
        id: "CHK-USB-TURN-POS",
        obligation: "OB-USB-TURN",
        evidence: Evidence::Keeps(turn),
    },
    ContractCheck {
        id: "CHK-USB-TURN-NEG",
        obligation: "OB-USB-TURN",
        evidence: Evidence::Refuses(turn, Wrong::AnswersAtOnce),
    },
    ContractCheck {
        id: "CHK-USB-STUFFING-POS",
        obligation: "OB-USB-STUFFING",
        evidence: Evidence::Keeps(stuffing),
    },
    ContractCheck {
        id: "CHK-USB-STUFFING-NEG",
        obligation: "OB-USB-STUFFING",
        evidence: Evidence::Refuses(stuffing, Wrong::StuffingTakesTime),
    },
    ContractCheck {
        id: "CHK-USB-SETUP-POS",
        obligation: "OB-USB-SETUP",
        evidence: Evidence::Keeps(setup),
    },
    ContractCheck {
        id: "CHK-USB-SETUP-NEG",
        obligation: "OB-USB-SETUP",
        evidence: Evidence::Refuses(setup, Wrong::SetupNeedsABuffer),
    },
    ContractCheck {
        id: "CHK-USB-SETUP-ARM-POS",
        obligation: "OB-USB-SETUP-ARM",
        evidence: Evidence::Keeps(setup_arm),
    },
    ContractCheck {
        id: "CHK-USB-SETUP-ARM-NEG",
        obligation: "OB-USB-SETUP-ARM",
        evidence: Evidence::Refuses(setup_arm, Wrong::SetupKeepsTheArms),
    },
    ContractCheck {
        id: "CHK-USB-SETUP-ODD-POS",
        obligation: "OB-USB-SETUP-ODD",
        evidence: Evidence::Keeps(setup_odd),
    },
    ContractCheck {
        id: "CHK-USB-SETUP-ODD-NEG",
        obligation: "OB-USB-SETUP-ODD",
        evidence: Evidence::Refuses(setup_odd, Wrong::OddSetupIsFine),
    },
    ContractCheck {
        id: "CHK-USB-SETUP-WRONG-POS",
        obligation: "OB-USB-SETUP-WRONG",
        evidence: Evidence::Keeps(setup_wrong),
    },
    ContractCheck {
        id: "CHK-USB-SETUP-WRONG-NEG",
        obligation: "OB-USB-SETUP-WRONG",
        evidence: Evidence::Refuses(setup_wrong, Wrong::OddSetupIsAcknowledged),
    },
    ContractCheck {
        id: "CHK-USB-SETUP-OTHER-POS",
        obligation: "OB-USB-SETUP-OTHER",
        evidence: Evidence::Keeps(setup_other),
    },
    ContractCheck {
        id: "CHK-USB-SETUP-OTHER-NEG",
        obligation: "OB-USB-SETUP-OTHER",
        evidence: Evidence::Refuses(setup_other, Wrong::SetupForEach),
    },
    ContractCheck {
        id: "CHK-USB-SETUP-BUFFERS-POS",
        obligation: "OB-USB-SETUP-BUFFERS",
        evidence: Evidence::Keeps(setup_buffers),
    },
    ContractCheck {
        id: "CHK-USB-SETUP-BUFFERS-NEG",
        obligation: "OB-USB-SETUP-BUFFERS",
        evidence: Evidence::Refuses(setup_buffers, Wrong::SetupClearsTheBuffers),
    },
    ContractCheck {
        id: "CHK-USB-SENDS-DATA-POS",
        obligation: "OB-USB-SENDS-DATA",
        evidence: Evidence::Keeps(sends_data),
    },
    ContractCheck {
        id: "CHK-USB-SENDS-DATA-NEG",
        obligation: "OB-USB-SENDS-DATA",
        evidence: Evidence::Refuses(sends_data, Wrong::SendsTheWholeBuffer),
    },
    ContractCheck {
        id: "CHK-USB-IN-NAK-POS",
        obligation: "OB-USB-IN-NAK",
        evidence: Evidence::Keeps(in_nak),
    },
    ContractCheck {
        id: "CHK-USB-IN-NAK-NEG",
        obligation: "OB-USB-IN-NAK",
        evidence: Evidence::Refuses(in_nak, Wrong::SilentWithoutABuffer),
    },
    ContractCheck {
        id: "CHK-USB-IN-ACK-POS",
        obligation: "OB-USB-IN-ACK",
        evidence: Evidence::Keeps(in_ack),
    },
    ContractCheck {
        id: "CHK-USB-IN-ACK-NEG",
        obligation: "OB-USB-IN-ACK",
        evidence: Evidence::Refuses(in_ack, Wrong::DoneWithoutTheAnswer),
    },
    ContractCheck {
        id: "CHK-USB-WORD-POS",
        obligation: "OB-USB-WORD",
        evidence: Evidence::Keeps(word),
    },
    ContractCheck {
        id: "CHK-USB-WORD-NEG",
        obligation: "OB-USB-WORD",
        evidence: Evidence::Refuses(word, Wrong::WordKeepsItsBits),
    },
    ContractCheck {
        id: "CHK-USB-IN-TIMEOUT-POS",
        obligation: "OB-USB-IN-TIMEOUT",
        evidence: Evidence::Keeps(in_timeout),
    },
    ContractCheck {
        id: "CHK-USB-IN-TIMEOUT-NEG",
        obligation: "OB-USB-IN-TIMEOUT",
        evidence: Evidence::Refuses(in_timeout, Wrong::TimeoutIsSilent),
    },
    ContractCheck {
        id: "CHK-USB-PATIENCE-POS",
        obligation: "OB-USB-PATIENCE",
        evidence: Evidence::Keeps(patience),
    },
    ContractCheck {
        id: "CHK-USB-PATIENCE-NEG",
        obligation: "OB-USB-PATIENCE",
        evidence: Evidence::Refuses(patience, Wrong::GivesUpSooner),
    },
    ContractCheck {
        id: "CHK-USB-NO-ACK-POS",
        obligation: "OB-USB-NO-ACK",
        evidence: Evidence::Keeps(no_ack),
    },
    ContractCheck {
        id: "CHK-USB-NO-ACK-NEG",
        obligation: "OB-USB-NO-ACK",
        evidence: Evidence::Refuses(no_ack, Wrong::OtherPacketIsFine),
    },
    ContractCheck {
        id: "CHK-USB-TAKES-DATA-POS",
        obligation: "OB-USB-TAKES-DATA",
        evidence: Evidence::Keeps(takes_data),
    },
    ContractCheck {
        id: "CHK-USB-TAKES-DATA-NEG",
        obligation: "OB-USB-TAKES-DATA",
        evidence: Evidence::Refuses(takes_data, Wrong::LengthIsTheGivenOne),
    },
    ContractCheck {
        id: "CHK-USB-OUT-NAK-POS",
        obligation: "OB-USB-OUT-NAK",
        evidence: Evidence::Keeps(out_nak),
    },
    ContractCheck {
        id: "CHK-USB-OUT-NAK-NEG",
        obligation: "OB-USB-OUT-NAK",
        evidence: Evidence::Refuses(out_nak, Wrong::SilentWithoutRoom),
    },
    ContractCheck {
        id: "CHK-USB-OUT-ODD-POS",
        obligation: "OB-USB-OUT-ODD",
        evidence: Evidence::Keeps(out_odd),
    },
    ContractCheck {
        id: "CHK-USB-OUT-ODD-NEG",
        obligation: "OB-USB-OUT-ODD",
        evidence: Evidence::Refuses(out_odd, Wrong::OddDataIsStored),
    },
    ContractCheck {
        id: "CHK-USB-OUT-ODD-ANSWER-POS",
        obligation: "OB-USB-OUT-ODD-ANSWER",
        evidence: Evidence::Keeps(out_odd_answer),
    },
    ContractCheck {
        id: "CHK-USB-OUT-ODD-ANSWER-NEG",
        obligation: "OB-USB-OUT-ODD-ANSWER",
        evidence: Evidence::Refuses(out_odd_answer, Wrong::OddDataIsNotAcknowledged),
    },
    ContractCheck {
        id: "CHK-USB-ODD-FULL-POS",
        obligation: "OB-USB-ODD-FULL",
        evidence: Evidence::Keeps(odd_full),
    },
    ContractCheck {
        id: "CHK-USB-ODD-FULL-NEG",
        obligation: "OB-USB-ODD-FULL",
        evidence: Evidence::Refuses(odd_full, Wrong::KindComesFirst),
    },
    ContractCheck {
        id: "CHK-USB-STALL-POS",
        obligation: "OB-USB-STALL",
        evidence: Evidence::Keeps(stall),
    },
    ContractCheck {
        id: "CHK-USB-STALL-NEG",
        obligation: "OB-USB-STALL",
        evidence: Evidence::Refuses(stall, Wrong::StallIsNak),
    },
    ContractCheck {
        id: "CHK-USB-STALL-FULL-POS",
        obligation: "OB-USB-STALL-FULL",
        evidence: Evidence::Keeps(stall_full),
    },
    ContractCheck {
        id: "CHK-USB-STALL-FULL-NEG",
        obligation: "OB-USB-STALL-FULL",
        evidence: Evidence::Refuses(stall_full, Wrong::StallNeedsABuffer),
    },
    ContractCheck {
        id: "CHK-USB-STALL-ARM-POS",
        obligation: "OB-USB-STALL-ARM",
        evidence: Evidence::Keeps(stall_arm),
    },
    ContractCheck {
        id: "CHK-USB-STALL-ARM-NEG",
        obligation: "OB-USB-STALL-ARM",
        evidence: Evidence::Refuses(stall_arm, Wrong::StallNeedsNoArm),
    },
    ContractCheck {
        id: "CHK-USB-REFUSED-POS",
        obligation: "OB-USB-REFUSED",
        evidence: Evidence::Keeps(refused),
    },
    ContractCheck {
        id: "CHK-USB-REFUSED-NEG",
        obligation: "OB-USB-REFUSED",
        evidence: Evidence::Refuses(refused, Wrong::TellsAlways),
    },
    ContractCheck {
        id: "CHK-USB-ENDPOINT-POS",
        obligation: "OB-USB-ENDPOINT",
        evidence: Evidence::Keeps(endpoint),
    },
    ContractCheck {
        id: "CHK-USB-ENDPOINT-NEG",
        obligation: "OB-USB-ENDPOINT",
        evidence: Evidence::Refuses(endpoint, Wrong::WorksWhileDisabled),
    },
    ContractCheck {
        id: "CHK-USB-DISABLED-POS",
        obligation: "OB-USB-DISABLED",
        evidence: Evidence::Keeps(disabled),
    },
    ContractCheck {
        id: "CHK-USB-DISABLED-NEG",
        obligation: "OB-USB-DISABLED",
        evidence: Evidence::Refuses(disabled, Wrong::DisabledIsNak),
    },
    ContractCheck {
        id: "CHK-USB-PLACE-POS",
        obligation: "OB-USB-PLACE",
        evidence: Evidence::Keeps(place),
    },
    ContractCheck {
        id: "CHK-USB-PLACE-NEG",
        obligation: "OB-USB-PLACE",
        evidence: Evidence::Refuses(place, Wrong::LowBitsCount),
    },
    ContractCheck {
        id: "CHK-USB-DOUBLE-POS",
        obligation: "OB-USB-DOUBLE",
        evidence: Evidence::Keeps(double),
    },
    ContractCheck {
        id: "CHK-USB-DOUBLE-NEG",
        obligation: "OB-USB-DOUBLE",
        evidence: Evidence::Refuses(double, Wrong::SecondNeverComes),
    },
    ContractCheck {
        id: "CHK-USB-DOUBLE-0-POS",
        obligation: "OB-USB-DOUBLE-0",
        evidence: Evidence::Keeps(double_0),
    },
    ContractCheck {
        id: "CHK-USB-DOUBLE-0-NEG",
        obligation: "OB-USB-DOUBLE-0",
        evidence: Evidence::Refuses(double_0, Wrong::ZeroIsSingle),
    },
    ContractCheck {
        id: "CHK-USB-DOUBLE-PLACE-POS",
        obligation: "OB-USB-DOUBLE-PLACE",
        evidence: Evidence::Keeps(double_place),
    },
    ContractCheck {
        id: "CHK-USB-DOUBLE-PLACE-NEG",
        obligation: "OB-USB-DOUBLE-PLACE",
        evidence: Evidence::Refuses(double_place, Wrong::SecondIsAlwaysNear),
    },
    ContractCheck {
        id: "CHK-USB-SELECT-POS",
        obligation: "OB-USB-SELECT",
        evidence: Evidence::Keeps(select),
    },
    ContractCheck {
        id: "CHK-USB-SELECT-NEG",
        obligation: "OB-USB-SELECT",
        evidence: Evidence::Refuses(select, Wrong::SelectStays),
    },
    ContractCheck {
        id: "CHK-USB-DONE-POS",
        obligation: "OB-USB-DONE",
        evidence: Evidence::Keeps(done),
    },
    ContractCheck {
        id: "CHK-USB-DONE-NEG",
        obligation: "OB-USB-DONE",
        evidence: Evidence::Refuses(done, Wrong::DoneAlways),
    },
    ContractCheck {
        id: "CHK-USB-EVERY-TWO-POS",
        obligation: "OB-USB-EVERY-TWO",
        evidence: Evidence::Keeps(every_two),
    },
    ContractCheck {
        id: "CHK-USB-EVERY-TWO-NEG",
        obligation: "OB-USB-EVERY-TWO",
        evidence: Evidence::Refuses(every_two, Wrong::TellsForEach),
    },
    ContractCheck {
        id: "CHK-USB-WHICH-POS",
        obligation: "OB-USB-WHICH",
        evidence: Evidence::Keeps(which),
    },
    ContractCheck {
        id: "CHK-USB-WHICH-NEG",
        obligation: "OB-USB-WHICH",
        evidence: Evidence::Refuses(which, Wrong::WhichIsZero),
    },
    ContractCheck {
        id: "CHK-USB-WHICH-IDLE-POS",
        obligation: "OB-USB-WHICH-IDLE",
        evidence: Evidence::Keeps(which_idle),
    },
    ContractCheck {
        id: "CHK-USB-WHICH-IDLE-NEG",
        obligation: "OB-USB-WHICH-IDLE",
        evidence: Evidence::Refuses(which_idle, Wrong::WhichStays),
    },
    ContractCheck {
        id: "CHK-USB-BOTH-DONE-POS",
        obligation: "OB-USB-BOTH-DONE",
        evidence: Evidence::Keeps(both_done),
    },
    ContractCheck {
        id: "CHK-USB-BOTH-DONE-NEG",
        obligation: "OB-USB-BOTH-DONE",
        evidence: Evidence::Refuses(both_done, Wrong::SecondIsLost),
    },
    ContractCheck {
        id: "CHK-USB-BOTH-INTERRUPTS-POS",
        obligation: "OB-USB-BOTH-INTERRUPTS",
        evidence: Evidence::Keeps(both_interrupts),
    },
    ContractCheck {
        id: "CHK-USB-BOTH-INTERRUPTS-NEG",
        obligation: "OB-USB-BOTH-INTERRUPTS",
        evidence: Evidence::Refuses(both_interrupts, Wrong::TwoComesFirst),
    },
    ContractCheck {
        id: "CHK-USB-DONE-TWICE-POS",
        obligation: "OB-USB-DONE-TWICE",
        evidence: Evidence::Keeps(done_twice),
    },
    ContractCheck {
        id: "CHK-USB-DONE-TWICE-NEG",
        obligation: "OB-USB-DONE-TWICE",
        evidence: Evidence::Refuses(done_twice, Wrong::DoneTwiceIsTwo),
    },
    ContractCheck {
        id: "CHK-USB-LAST-POS",
        obligation: "OB-USB-LAST",
        evidence: Evidence::Keeps(last),
    },
    ContractCheck {
        id: "CHK-USB-LAST-NEG",
        obligation: "OB-USB-LAST",
        evidence: Evidence::Refuses(last, Wrong::LastIsIgnored),
    },
    ContractCheck {
        id: "CHK-USB-ISOCHRONOUS-POS",
        obligation: "OB-USB-ISOCHRONOUS",
        evidence: Evidence::Keeps(isochronous),
    },
    ContractCheck {
        id: "CHK-USB-ISOCHRONOUS-NEG",
        obligation: "OB-USB-ISOCHRONOUS",
        evidence: Evidence::Refuses(isochronous, Wrong::IsochronousWaits),
    },
    ContractCheck {
        id: "CHK-USB-ISOCHRONOUS-KIND-POS",
        obligation: "OB-USB-ISOCHRONOUS-KIND",
        evidence: Evidence::Keeps(isochronous_kind),
    },
    ContractCheck {
        id: "CHK-USB-ISOCHRONOUS-KIND-NEG",
        obligation: "OB-USB-ISOCHRONOUS-KIND",
        evidence: Evidence::Refuses(isochronous_kind, Wrong::IsochronousChecks),
    },
    ContractCheck {
        id: "CHK-USB-ISOCHRONOUS-EMPTY-POS",
        obligation: "OB-USB-ISOCHRONOUS-EMPTY",
        evidence: Evidence::Keeps(isochronous_empty),
    },
    ContractCheck {
        id: "CHK-USB-ISOCHRONOUS-EMPTY-NEG",
        obligation: "OB-USB-ISOCHRONOUS-EMPTY",
        evidence: Evidence::Refuses(isochronous_empty, Wrong::IsochronousRefuses),
    },
    ContractCheck {
        id: "CHK-USB-ABORT-POS",
        obligation: "OB-USB-ABORT",
        evidence: Evidence::Keeps(abort),
    },
    ContractCheck {
        id: "CHK-USB-ABORT-NEG",
        obligation: "OB-USB-ABORT",
        evidence: Evidence::Refuses(abort, Wrong::AbortIsIgnored),
    },
    ContractCheck {
        id: "CHK-USB-ABORT-DONE-POS",
        obligation: "OB-USB-ABORT-DONE",
        evidence: Evidence::Keeps(abort_done),
    },
    ContractCheck {
        id: "CHK-USB-ABORT-DONE-NEG",
        obligation: "OB-USB-ABORT-DONE",
        evidence: Evidence::Refuses(abort_done, Wrong::AbortIsAlwaysDone),
    },
    ContractCheck {
        id: "CHK-USB-ABORT-SILENT-POS",
        obligation: "OB-USB-ABORT-SILENT",
        evidence: Evidence::Keeps(abort_silent),
    },
    ContractCheck {
        id: "CHK-USB-ABORT-SILENT-NEG",
        obligation: "OB-USB-ABORT-SILENT",
        evidence: Evidence::Refuses(abort_silent, Wrong::AbortIsHeard),
    },
    ContractCheck {
        id: "CHK-USB-ABORT-IDLE-POS",
        obligation: "OB-USB-ABORT-IDLE",
        evidence: Evidence::Keeps(abort_idle),
    },
    ContractCheck {
        id: "CHK-USB-ABORT-IDLE-NEG",
        obligation: "OB-USB-ABORT-IDLE",
        evidence: Evidence::Refuses(abort_idle, Wrong::AbortNeedsAPacket),
    },
    ContractCheck {
        id: "CHK-USB-TOO-LONG-POS",
        obligation: "OB-USB-TOO-LONG",
        evidence: Evidence::Keeps(too_long),
    },
    ContractCheck {
        id: "CHK-USB-TOO-LONG-NEG",
        obligation: "OB-USB-TOO-LONG",
        evidence: Evidence::Refuses(too_long, Wrong::TooLongIsCut),
    },
    ContractCheck {
        id: "CHK-USB-BEYOND-POS",
        obligation: "OB-USB-BEYOND",
        evidence: Evidence::Keeps(beyond),
    },
    ContractCheck {
        id: "CHK-USB-BEYOND-NEG",
        obligation: "OB-USB-BEYOND",
        evidence: Evidence::Refuses(beyond, Wrong::BeyondIsZero),
    },
    ContractCheck {
        id: "CHK-USB-ERRORS-POS",
        obligation: "OB-USB-ERRORS",
        evidence: Evidence::Keeps(errors),
    },
    ContractCheck {
        id: "CHK-USB-ERRORS-NEG",
        obligation: "OB-USB-ERRORS",
        evidence: Evidence::Refuses(errors, Wrong::ErrorsExchanged),
    },
    ContractCheck {
        id: "CHK-USB-OVERFLOW-POS",
        obligation: "OB-USB-OVERFLOW",
        evidence: Evidence::Keeps(overflow),
    },
    ContractCheck {
        id: "CHK-USB-OVERFLOW-NEG",
        obligation: "OB-USB-OVERFLOW",
        evidence: Evidence::Refuses(overflow, Wrong::OverflowIsSet),
    },
    ContractCheck {
        id: "CHK-USB-CAUSES-POS",
        obligation: "OB-USB-CAUSES",
        evidence: Evidence::Keeps(causes),
    },
    ContractCheck {
        id: "CHK-USB-CAUSES-NEG",
        obligation: "OB-USB-CAUSES",
        evidence: Evidence::Refuses(causes, Wrong::CausesExchanged),
    },
    ContractCheck {
        id: "CHK-USB-MASK-POS",
        obligation: "OB-USB-MASK",
        evidence: Evidence::Keeps(mask),
    },
    ContractCheck {
        id: "CHK-USB-MASK-NEG",
        obligation: "OB-USB-MASK",
        evidence: Evidence::Refuses(mask, Wrong::ForceNeedsTheMask),
    },
    ContractCheck {
        id: "CHK-USB-CLEAR-POS",
        obligation: "OB-USB-CLEAR",
        evidence: Evidence::Keeps(clear),
    },
    ContractCheck {
        id: "CHK-USB-CLEAR-NEG",
        obligation: "OB-USB-CLEAR",
        evidence: Evidence::Refuses(clear, Wrong::WriteClearsAll),
    },
    ContractCheck {
        id: "CHK-USB-SELF-CLEAR-POS",
        obligation: "OB-USB-SELF-CLEAR",
        evidence: Evidence::Keeps(self_clear),
    },
    ContractCheck {
        id: "CHK-USB-SELF-CLEAR-NEG",
        obligation: "OB-USB-SELF-CLEAR",
        evidence: Evidence::Refuses(self_clear, Wrong::EventsStay),
    },
    ContractCheck {
        id: "CHK-USB-HANDOVER-POS",
        obligation: "OB-USB-HANDOVER",
        evidence: Evidence::Keeps(handover),
    },
    ContractCheck {
        id: "CHK-USB-HANDOVER-NEG",
        obligation: "OB-USB-HANDOVER",
        evidence: Evidence::Refuses(handover, Wrong::HandoverIsLate),
    },
    ContractCheck {
        id: "CHK-USB-SLOW-CLOCK-POS",
        obligation: "OB-USB-SLOW-CLOCK",
        evidence: Evidence::Keeps(slow_clock),
    },
    ContractCheck {
        id: "CHK-USB-SLOW-CLOCK-NEG",
        obligation: "OB-USB-SLOW-CLOCK",
        evidence: Evidence::Refuses(slow_clock, Wrong::LosesEveryOther),
    },
    ContractCheck {
        id: "CHK-USB-DIRECT-POS",
        obligation: "OB-USB-DIRECT",
        evidence: Evidence::Keeps(direct),
    },
    ContractCheck {
        id: "CHK-USB-DIRECT-NEG",
        obligation: "OB-USB-DIRECT",
        evidence: Evidence::Refuses(direct, Wrong::DirectPulls),
    },
    ContractCheck {
        id: "CHK-USB-SIMULATION-POS",
        obligation: "OB-USB-SIMULATION",
        evidence: Evidence::Keeps(simulation),
    },
    ContractCheck {
        id: "CHK-USB-SIMULATION-NEG",
        obligation: "OB-USB-SIMULATION",
        evidence: Evidence::Refuses(simulation, Wrong::SimulationIsFaster),
    },
    ContractCheck {
        id: "CHK-USB-HOST-POS",
        obligation: "OB-USB-HOST",
        evidence: Evidence::Keeps(host),
    },
    ContractCheck {
        id: "CHK-USB-HOST-NEG",
        obligation: "OB-USB-HOST",
        evidence: Evidence::Refuses(host, Wrong::HostIsDone),
    },
];

/// The address that the host has given the device.
const ADDRESS: u8 = 5;
/// The lines of an endpoint: to the host, and from it.
const IN_0: usize = 0;
const OUT_0: usize = 1;
const IN_1: usize = 2;
const OUT_1: usize = 3;
/// What the program writes to `SIE_CTRL` in the beginning.
const STARTS: u32 = PULLUP_EN | 1 << 29;
/// An endpoint that moves data without a promise on the time, with its buffer at 0x180, and an interrupt for each.
const BULK: u32 = ENABLE | EACH_BUFFER | 2 << KIND | 0x180;
const TIMELY: u32 = ENABLE | EACH_BUFFER | ISOCHRONOUS << KIND | 0x180;
const HELLO: &[u8] = b"hello";

const fn to(endpoint: u8) -> To {
    To {
        address: ADDRESS,
        endpoint,
    }
}

fn data(is_odd: bool, bytes: &[u8]) -> Option<Packet> {
    Some(Packet::Data(is_odd, bytes.to_vec()))
}

fn is(answer: &Option<Packet>, wanted: &Option<Packet>, why: &str) -> Result<(), String> {
    held(answer == wanted, || {
        format!("{why}: the answer is {answer:x?}, not {wanted:x?}")
    })
}

impl Port {
    /// A controller that a program has turned on.
    fn on(wrong: Option<Wrong>) -> Result<Self, String> {
        let mut port = Self::started(wrong);
        port.writes(USB_MUXING, 9)?;
        port.writes(USB_PWR, 0xC)?;
        port.writes(MAIN_CTRL, 1)?;
        port.writes(SIE_CTRL, STARTS)?;
        Ok(port)
    }

    /// One that a host has reset, and that has an address.
    fn connected(wrong: Option<Wrong>) -> Result<Self, String> {
        let mut port = Self::on(wrong)?;
        port.does(&[Drive::Reset(100)]);
        port.writes(SIE_STATUS, u32::MAX)?;
        port.writes(ADDR_ENDP, ADDRESS.into())?;
        Ok(port)
    }

    /// The host does all this, and then nothing. What it hears.
    fn does(&mut self, drives: &[Drive]) -> Vec<Option<Packet>> {
        self.block.host.does.extend(drives.iter().cloned());
        self.block.host.is_idle = false;
        while !self.block.host.is_idle {
            self.block.cycle();
        }
        std::mem::take(&mut self.block.host.heard)
    }

    /// One packet, and whether there is an answer.
    fn sends(&mut self, packet: Packet) -> Option<Packet> {
        self.does(&[Drive::Send(packet)]).pop().flatten()
    }

    fn waits(&mut self, bits: u32) {
        self.does(&[Drive::Rest(bits)]);
    }

    /// The eight bytes that say what the host wants.
    fn asks(&mut self, bytes: &[u8]) -> Option<Packet> {
        self.sends(Packet::Setup(to(0)));
        self.sends(Packet::Data(false, bytes.to_vec()))
    }

    fn gets(&mut self, endpoint: u8) -> Option<Packet> {
        self.sends(Packet::In(to(endpoint)))
    }

    fn puts(&mut self, endpoint: u8, is_odd: bool, bytes: &[u8]) -> Option<Packet> {
        self.sends(Packet::Out(to(endpoint)));
        self.sends(Packet::Data(is_odd, bytes.to_vec()))
    }

    /// The program writes to the memory.
    fn fills(&mut self, at: usize, bytes: &[u8]) {
        for (n, byte) in bytes.iter().enumerate() {
            let done = self
                .block
                .store_memory((at + n) as u64, B, u64::from(*byte));
            assert_eq!(done, Ok(()));
        }
    }

    fn puts_word(&mut self, at: usize, word: u32) {
        assert_eq!(self.block.store_memory(at as u64, W, word.into()), Ok(()));
    }

    /// What an endpoint is.
    fn sets(&mut self, line: usize, control: u32) {
        self.puts_word(4 * line, control);
    }

    /// A buffer is handed over: what it is first, and then that it is there.
    fn hands(&mut self, line: usize, word: u32) {
        self.puts_word(
            BUFFER_CONTROL + 4 * line,
            word & !(AVAILABLE | AVAILABLE << 16),
        );
        self.puts_word(BUFFER_CONTROL + 4 * line, word);
    }

    fn has(&self, line: usize, wanted: u32, why: &str) -> Result<(), String> {
        let word = self.block.word(BUFFER_CONTROL + 4 * line);
        held(word == wanted, || {
            format!("{why}: the word of line {line} is {word:#010x}, not {wanted:#010x}")
        })
    }

    fn holds(&self, at: usize, wanted: &[u8], why: &str) -> Result<(), String> {
        let found = &self.block.memory()[at..at + wanted.len()];
        held(found == wanted, || {
            format!("{why}: at {at:#x} are {found:x?}, not {wanted:x?}")
        })
    }

    /// Whether these bits of a register are as wanted.
    fn shows(&mut self, offset: u64, mask: u32, wanted: u32, why: &str) -> Result<(), String> {
        let word = self
            .load(offset, W)
            .map_err(|failure| format!("{failure:?}"))? as u32;
        held(word & mask == wanted, || {
            format!("{why}: {offset:#x} is {word:#010x}, and of {mask:#x} {wanted:#x} was wanted")
        })
    }

    /// An endpoint 1 in both directions, and a buffer of five bytes for the host.
    fn bulk(wrong: Option<Wrong>, control: u32) -> Result<Self, String> {
        let mut port = Self::connected(wrong)?;
        port.sets(IN_1, control);
        port.sets(OUT_1, control);
        port.fills(0x180, HELLO);
        Ok(port)
    }
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let words = [
        (0x00, 0x0003_0011),
        (0x04, 0x0604_0022),
        (0x3C, 0x0205_0033),
        (0x40, 0x8000_0002),
        (0x4C, 0x4000_0001 & !1 | 0x700),
        (0x54, 0x4444),
        (0x60, 0x5555_0000),
        (0x68, 2),
        (0x6C, 0x0066_0077),
        (0x74, 6),
        (0x78, 0x22),
        (0x7C, 0x0055),
        (0x80, 0x1234),
        (0x84, 0x0A0B),
        (0x90, 0x8_0808),
        (0x94, 0x4_0404),
    ];
    for (at, word) in words {
        port.writes(at, word)?;
    }
    for (at, word) in words {
        port.reads(at, word, "its own word")?;
    }
    port.reads(0x44, 0, "it can only be written")?;
    port.reads(0x48, 0, "no frame yet")?;
    port.reads(0x50, 0, "nothing has happened")?;
    port.reads(0x58, 0, "no buffer is done")?;
    port.reads(0x5C, 0, "nor the second one")?;
    port.reads(0x64, 0x5555_0000, "those that have stopped")?;
    port.reads(0x70, 0, "none has refused")?;
    port.reads(0x8C, 0x4_0000, "the causes")?;
    port.reads(0x98, 0x4_0404, "those that interrupt")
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

fn memory(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let block = &mut port.block;
    held(block.memory().len() == 4096, || {
        "it has another size".to_owned()
    })?;
    for (at, width, data, word) in [
        (0xFFC, W, 0x1122_3344, 0x1122_3344),
        (0xFFD, B, 0xFFFF_FFAA, 0x1122_AA44),
        (0xFFE, H, 0xFFFF_BBCC, 0xBBCC_AA44),
        (0xFFF, B, 0xDD, 0xDDCC_AA44),
    ] {
        let stored = block.store_memory(at, width, data);
        let loaded = block.load_memory(0xFFC, W);
        held(stored == Ok(()) && loaded == Ok(word), || {
            format!("{width:?} at {at:#x}: {loaded:x?}, not {word:#x}")
        })?;
    }
    for (at, width, wanted) in [
        (0xFFC, B, 0x44),
        (0xFFD, B, 0xAA),
        (0xFFE, H, 0xDDCC),
        (0xFFF, B, 0xDD),
    ] {
        let loaded = block.load_memory(at, width);
        held(loaded == Ok(wanted), || {
            format!("{width:?} at {at:#x}: {loaded:x?}, not {wanted:#x}")
        })?;
    }
    Ok(())
}

/// The choice: ones when power is applied, and what is there stays at a reset.
fn memory_start(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.holds(0, &[0xFF; 16], "with power")?;
    port.holds(0xFF0, &[0xFF; 16], "with power")?;
    port.fills(0x180, HELLO);
    port.block.reset();
    port.holds(0x180, HELLO, "after a reset")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::connected(wrong)?;
    port.writes(NAK_POLL, 0)?;
    port.writes(USBPHY_TRIM, 0)?;
    port.asks(&[0; 8]);
    port.block.reset();
    port.reads(NAK_POLL, 0x0010_0010, "after a reset")?;
    port.reads(USBPHY_TRIM, 0x1F1F, "after a reset")?;
    for at in [
        ADDR_ENDP, MAIN_CTRL, SIE_CTRL, SIE_STATUS, USB_MUXING, USB_PWR, INTR,
    ] {
        port.reads(at, 0, "after a reset")?;
    }
    Ok(())
}

fn on(wrong: Option<Wrong>) -> Result<(), String> {
    // Everything is there, or one thing is missing.
    for (at, word, is_on) in [
        (MAIN_CTRL, 1, true),
        (MAIN_CTRL, 0, false),
        (MAIN_CTRL, 3, false),
        (USB_MUXING, 8, false),
        (SIE_CTRL, STARTS | TRANSCEIVER_PD, false),
    ] {
        let mut port = Port::on(wrong)?;
        port.writes(at, word)?;
        port.does(&[Drive::Reset(100)]);
        port.shows(
            SIE_STATUS,
            BUS_RESET,
            if is_on { BUS_RESET } else { 0 },
            "a bus reset",
        )?;
        let answer = port
            .sends(Packet::Setup(To {
                address: 0,
                endpoint: 0,
            }))
            .or(port.sends(Packet::Data(false, vec![0; 8])));
        held(answer.is_some() == is_on, || {
            format!("{word:#x} at {at:#x}: it answers {answer:?}")
        })?;
    }
    Ok(())
}

fn pull(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::on(wrong)?;
    port.writes(SIE_CTRL, 0)?;
    port.waits(4);
    port.writes(SIE_CTRL, PULLUP_EN)?;
    port.waits(4);
    port.writes(SIE_CTRL, 0)?;
    port.waits(4);
    let pulls = &port.block.host.pulls;
    held(*pulls == [Pull::Nothing, Pull::Up, Pull::Nothing], || {
        format!("the host sees {pulls:?}")
    })
}

/// The choice: the resistor stays.
fn pull_asleep(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::on(wrong)?;
    port.writes(SIE_CTRL, STARTS | TRANSCEIVER_PD)?;
    port.waits(4);
    let last = port.block.host.pulls.last();
    held(last == Some(&Pull::Up), || {
        format!("the host sees {last:?}")
    })
}

fn supply(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (power, signals, wanted) in [
        (0, (false, false), 0),
        (0, (true, true), VBUS_DETECTED | VBUS_OVER_CURR),
        (0x14, (false, false), 0),
        (0x3C, (false, false), VBUS_DETECTED | VBUS_OVER_CURR),
        (0x28, (true, true), 0),
    ] {
        port.writes(USB_PWR, power)?;
        port.block.set_supply(signals.0, signals.1);
        port.shows(
            SIE_STATUS,
            VBUS_DETECTED | VBUS_OVER_CURR,
            wanted,
            "the two signals",
        )?;
    }
    for (power, control, wanted) in [
        (0, VBUS_EN, true),
        (0, 0, false),
        (2, VBUS_EN, false),
        (3, 0, true),
    ] {
        port.writes(USB_PWR, power)?;
        port.writes(SIE_CTRL, control)?;
        let gives = port.block.gives_power();
        held(gives == wanted, || {
            format!("USB_PWR {power}, SIE_CTRL {control:#x}: it gives power: {gives}")
        })?;
    }
    Ok(())
}

/// The choice: it hears nothing without it.
fn power_needed(wrong: Option<Wrong>) -> Result<(), String> {
    for has_power in [false, true] {
        let mut port = Port::on(wrong)?;
        port.writes(USB_PWR, 0)?;
        port.block.set_supply(has_power, false);
        port.does(&[Drive::Reset(100)]);
        port.shows(
            SIE_STATUS,
            BUS_RESET,
            if has_power { BUS_RESET } else { 0 },
            "a bus reset",
        )?;
    }
    Ok(())
}

/// The choice: it does nothing.
fn softcon(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::on(wrong)?;
    port.writes(USB_MUXING, 1)?;
    port.does(&[Drive::Reset(100)]);
    port.shows(SIE_STATUS, BUS_RESET, BUS_RESET, "without SOFTCON")
}

fn bus_reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::on(wrong)?;
    port.does(&[Drive::Rest(100)]);
    port.shows(SIE_STATUS, BUS_RESET, 0, "at rest")?;
    port.does(&[Drive::Reset(120_000)]);
    port.shows(SIE_STATUS, BUS_RESET, BUS_RESET, "after 10 ms")?;
    port.shows(INTR, 1 << 12, 1 << 12, "it is a cause")?;
    port.writes(SIE_STATUS, BUS_RESET)?;
    port.shows(SIE_STATUS, BUS_RESET, 0, "cleared")
}

/// The choice: 2.5 µs.
fn reset_time(wrong: Option<Wrong>) -> Result<(), String> {
    for (bits, wanted) in [(29, 0), (30, BUS_RESET)] {
        let mut port = Port::on(wrong)?;
        port.does(&[Drive::Reset(bits)]);
        port.shows(SIE_STATUS, BUS_RESET, wanted, "a short one")?;
    }
    Ok(())
}

/// The choice: what a program has written stays.
fn reset_keeps(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::connected(wrong)?;
    port.hands(IN_0, FULL | AVAILABLE | 5);
    port.writes(EP_STALL_ARM, 1)?;
    port.does(&[Drive::Reset(100)]);
    port.reads(ADDR_ENDP, ADDRESS.into(), "its address")?;
    port.reads(EP_STALL_ARM, 1, "the permission to refuse")?;
    port.has(IN_0, FULL | AVAILABLE | 5, "a buffer")
}

/// The choice: from the end of a bus reset to the next one.
fn connect(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::on(wrong)?;
    port.waits(10);
    port.shows(SIE_STATUS, CONNECTED, 0, "before a reset")?;
    port.block.host.does.push_back(Drive::Reset(1_000));
    port.block.host.is_idle = false;
    (0..2_000).for_each(|_| port.block.cycle());
    port.shows(SIE_STATUS, CONNECTED, 0, "while it lasts")?;
    port.waits(1);
    port.shows(SIE_STATUS, CONNECTED, CONNECTED, "after it")?;
    port.writes(SIE_CTRL, 0)?;
    port.shows(SIE_STATUS, CONNECTED, 0, "it has let go")
}

fn connection(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::on(wrong)?;
    port.shows(INTR, DEV_CONN_DIS, 0, "nothing has changed")?;
    for drive in [Drive::Reset(100), Drive::Reset(100)] {
        port.does(&[drive]);
        port.shows(INTR, DEV_CONN_DIS, DEV_CONN_DIS, "the state has changed")?;
        port.writes(SIE_STATUS, CONNECTED)?;
        port.shows(INTR, DEV_CONN_DIS, 0, "cleared")?;
    }
    Ok(())
}

/// The choice: the bit shows the state all the same.
fn state_clear(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::connected(wrong)?;
    port.writes(SIE_STATUS, CONNECTED)?;
    port.shows(SIE_STATUS, CONNECTED, CONNECTED, "it is connected")?;
    port.waits(40_000);
    port.writes(SIE_STATUS, SUSPENDED)?;
    port.shows(SIE_STATUS, SUSPENDED, SUSPENDED, "it is suspended")
}

fn suspend(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::connected(wrong)?;
    for number in 0..12 {
        port.does(&[Drive::Rest(11_960), Drive::Send(Packet::Frame(number))]);
    }
    port.shows(SIE_STATUS, SUSPENDED, 0, "a frame each millisecond")?;
    port.waits(120_000);
    port.shows(SIE_STATUS, SUSPENDED, SUSPENDED, "10 ms without one")?;
    port.shows(INTR, DEV_SUSPEND, DEV_SUSPEND, "the state has changed")?;
    port.writes(SIE_STATUS, SUSPENDED)?;
    port.shows(INTR, DEV_SUSPEND, 0, "cleared")
}

/// The choice: after 3 ms.
fn suspend_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::connected(wrong)?;
    port.does(&[Drive::Send(Packet::Frame(1)), Drive::Rest(35_999)]);
    port.shows(SIE_STATUS, SUSPENDED, 0, "just before")?;
    port.waits(2);
    port.shows(SIE_STATUS, SUSPENDED, SUSPENDED, "just after")
}

fn resume(wrong: Option<Wrong>) -> Result<(), String> {
    for wakes in [
        Drive::Resume(240_000),
        Drive::Send(Packet::Frame(3)),
        Drive::Send(Packet::In(To {
            address: 9,
            endpoint: 0,
        })),
    ] {
        let mut port = Port::connected(wrong)?;
        port.waits(40_000);
        port.shows(SIE_STATUS, SUSPENDED | RESUMED, SUSPENDED, "it sleeps")?;
        port.does(&[wakes]);
        port.shows(SIE_STATUS, SUSPENDED | RESUMED, RESUMED, "it is awake")?;
        port.shows(INTR, 1 << 15, 1 << 15, "it is a cause")?;
        port.writes(SIE_STATUS, RESUMED)?;
        port.shows(INTR, 1 << 15, 0, "cleared")?;
    }
    Ok(())
}

fn wake(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::connected(wrong)?;
    port.waits(40_000);
    port.writes(SIE_CTRL, STARTS | RESUME)?;
    port.waits(1);
    let last = port.block.host.pulls.last();
    held(last == Some(&Pull::Wakes), || {
        format!("the host sees {last:?}")
    })
}

/// The choice: for 1 ms.
fn wake_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::connected(wrong)?;
    port.waits(40_000);
    port.writes(SIE_CTRL, STARTS | RESUME)?;
    for (cycles, wanted) in [(47_999, Pull::Wakes), (1, Pull::Up)] {
        (0..cycles).for_each(|_| port.block.cycle());
        let found = port.block.pull();
        held(found == wanted, || {
            format!("after {cycles} more cycles it is {found:?}")
        })?;
    }
    Ok(())
}

/// The choice: only a bus that is suspended is woken.
fn wake_awake(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::connected(wrong)?;
    port.writes(SIE_CTRL, STARTS | RESUME)?;
    port.waits(1);
    let last = port.block.host.pulls.last();
    held(last == Some(&Pull::Up), || {
        format!("the host sees {last:?}")
    })
}

/// The choice: 0 while both are low, 1 at rest, and 2 while it is woken.
fn line_codes(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::connected(wrong)?;
    for (drive, wanted) in [
        (Drive::Rest(100), 1),
        (Drive::Reset(100), 0),
        (Drive::Resume(100), 2),
    ] {
        port.block.host.does.push_back(drive);
        (0..100).for_each(|_| port.block.cycle());
        port.shows(
            SIE_STATUS,
            3 << LINE_STATE,
            wanted << LINE_STATE,
            "the two wires",
        )?;
        port.waits(1);
    }
    Ok(())
}

fn frame(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::connected(wrong)?;
    for number in [0x7FF, 0, 0x123] {
        port.sends(Packet::Frame(number));
        port.shows(INTR, DEV_SOF, DEV_SOF, "a frame has begun")?;
        port.reads(SOF_RD, number.into(), "its number")?;
    }
    Ok(())
}

fn frame_clear(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::connected(wrong)?;
    port.sends(Packet::Frame(1));
    port.reads(SOF_RD, 1, "the number")?;
    port.shows(INTR, DEV_SOF, 0, "the read has cleared it")
}

fn address(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::connected(wrong)?;
    port.hands(IN_0, FULL | AVAILABLE);
    for other in [0, 4, 0x45, 0x7F] {
        let answer = port.sends(Packet::In(To {
            address: other,
            endpoint: 0,
        }));
        is(&answer, &None, "a packet for another device")?;
    }
    is(&port.gets(0), &data(false, &[]), "its own address")
}

fn bit(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::connected(wrong)?;
    for (packet, bits) in [
        (Packet::Frame(0), 35),
        (Packet::Ack, 19),
        (Packet::Data(false, vec![0; 64]), 547),
        (Packet::Data(true, vec![]), 35),
    ] {
        port.waits(1);
        port.block.host.is_idle = false;
        port.block.host.does.push_back(Drive::Send(packet));
        let mut cycles = 0;
        while !port.block.host.is_idle {
            port.block.cycle();
            cycles += 1;
        }
        // The rest before it, and the first cycle of the one that follows.
        let wanted = 4 * bits + 4;
        held(cycles == wanted, || {
            format!("{bits} bits take {cycles} cycles, not {wanted}")
        })?;
    }
    Ok(())
}

/// How many cycles pass from the end of a packet to that of its answer.
fn answers_after(port: &mut Port, packet: Packet) -> u64 {
    port.waits(1);
    port.block.host.does.push_back(Drive::Send(packet));
    while !matches!(port.block.phase, Phase::Hears(_)) {
        port.block.cycle();
    }
    while matches!(port.block.phase, Phase::Hears(_)) {
        port.block.cycle();
    }
    let mut cycles = 0;
    while port.block.host.heard.is_empty() {
        port.block.cycle();
        cycles += 1;
    }
    port.block.host.heard.clear();
    cycles
}

/// The choice: after 4 bits.
fn turn(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::connected(wrong)?;
    port.hands(IN_0, 0);
    let cycles = answers_after(&mut port, Packet::In(to(0)));
    held(cycles == 4 * (4 + 19), || {
        format!("a refusal is over after {cycles} cycles")
    })
}

/// The choice: they take no time.
fn stuffing(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::connected(wrong)?;
    port.fills(BUFFER_0, &[0xFF; 8]);
    port.hands(IN_0, FULL | AVAILABLE | 8);
    let cycles = answers_after(&mut port, Packet::In(to(0)));
    held(cycles == 4 * (4 + 99), || {
        format!("eight bytes of ones are over after {cycles} cycles")
    })
}

fn setup(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::connected(wrong)?;
    // No buffer is there, and the endpoint refuses everything else.
    port.hands(OUT_0, STALL);
    port.hands(IN_0, STALL);
    port.writes(EP_STALL_ARM, 3)?;
    let bytes = [0x80, 6, 0, 1, 0, 0, 0x40, 0];
    is(&port.asks(&bytes), &Some(Packet::Ack), "a setup packet")?;
    port.holds(0, &bytes, "the eight bytes")?;
    port.shows(SIE_STATUS, SETUP_REC, SETUP_REC, "it has come")?;
    port.shows(INTR, 1 << 16, 1 << 16, "it is a cause")
}

fn setup_arm(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::connected(wrong)?;
    port.writes(EP_STALL_ARM, 3)?;
    port.asks(&[0; 8]);
    port.reads(EP_STALL_ARM, 0, "both bits")
}

fn setup_odd(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::connected(wrong)?;
    port.fills(0, &[7; 8]);
    port.sends(Packet::Setup(to(0)));
    port.sends(Packet::Data(true, vec![1; 8]));
    port.shows(
        SIE_STATUS,
        DATA_SEQ_ERROR | SETUP_REC,
        DATA_SEQ_ERROR,
        "the second kind of data",
    )?;
    port.holds(0, &[7; 8], "it is not taken")
}

/// The choice: no answer.
fn setup_wrong(wrong: Option<Wrong>) -> Result<(), String> {
    for (is_odd, length) in [(true, 8), (false, 7), (false, 9), (false, 0)] {
        let mut port = Port::connected(wrong)?;
        port.sends(Packet::Setup(to(0)));
        let answer = port.sends(Packet::Data(is_odd, vec![0; length]));
        is(&answer, &None, "not a request")?;
        port.shows(SIE_STATUS, SETUP_REC, 0, "none has come")?;
    }
    Ok(())
}

/// The choice: no answer either.
fn setup_other(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::bulk(wrong, BULK)?;
    port.hands(OUT_1, AVAILABLE | 64);
    port.sends(Packet::Setup(to(1)));
    is(
        &port.sends(Packet::Data(false, vec![0; 8])),
        &None,
        "for endpoint 1",
    )?;
    port.shows(SIE_STATUS, SETUP_REC, 0, "none has come")
}

/// The choice: they stay.
fn setup_buffers(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::connected(wrong)?;
    port.hands(IN_0, FULL | AVAILABLE | 3);
    port.hands(OUT_0, AVAILABLE | 64);
    port.asks(&[0; 8]);
    port.has(IN_0, FULL | AVAILABLE | 3, "to the host")?;
    port.has(OUT_0, AVAILABLE | 64, "from the host")
}

fn sends_data(wrong: Option<Wrong>) -> Result<(), String> {
    for is_odd in [false, true] {
        for length in [0, 1, 5, 64] {
            let mut port = Port::bulk(wrong, BULK)?;
            let bytes: Vec<u8> = (0..64).map(|n| n * 3 + 1).collect();
            port.fills(0x180, &bytes);
            port.hands(
                IN_1,
                FULL | AVAILABLE | if is_odd { IS_ODD } else { 0 } | length as u32,
            );
            is(&port.gets(1), &data(is_odd, &bytes[..length]), "the buffer")?;
        }
    }
    Ok(())
}

fn in_nak(wrong: Option<Wrong>) -> Result<(), String> {
    for word in [0, FULL | 5, AVAILABLE | 5] {
        let mut port = Port::bulk(wrong, BULK)?;
        port.hands(IN_1, word);
        is(&port.gets(1), &Some(Packet::Nak), "no buffer is there")?;
        port.has(IN_1, word, "nothing has changed")?;
    }
    Ok(())
}

fn in_ack(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::bulk(wrong, BULK)?;
    port.hands(IN_1, FULL | AVAILABLE | 5);
    port.gets(1);
    port.has(
        IN_1,
        FULL | AVAILABLE | 5,
        "the host has not said that it has the data",
    )?;
    port.reads(BUFF_STATUS, 0, "the buffer is not done")?;
    port.sends(Packet::Ack);
    port.shows(SIE_STATUS, ACK_REC, ACK_REC, "it has said so")?;
    port.reads(BUFF_STATUS, 1 << IN_1, "the buffer is done")
}

fn word(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::bulk(wrong, BULK)?;
    port.hands(IN_1, FULL | AVAILABLE | LAST | IS_ODD | RESET_SELECT | 5);
    port.gets(1);
    port.sends(Packet::Ack);
    port.has(IN_1, LAST | IS_ODD | 5, "to the host")?;
    port.hands(OUT_1, AVAILABLE | RESET_SELECT | 64);
    port.puts(1, false, HELLO);
    port.has(OUT_1, FULL | 5, "from the host")
}

fn in_timeout(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::bulk(wrong, BULK)?;
    port.hands(IN_1, FULL | AVAILABLE | 5);
    port.gets(1);
    port.waits(100);
    port.shows(
        SIE_STATUS,
        RX_TIMEOUT | ACK_REC,
        RX_TIMEOUT,
        "no answer has come",
    )?;
    is(
        &port.gets(1),
        &data(false, HELLO),
        "the same data once more",
    )
}

fn patience(wrong: Option<Wrong>) -> Result<(), String> {
    for (bits, wanted) in [(1, ACK_REC), (16, ACK_REC), (18, RX_TIMEOUT)] {
        let mut port = Port::bulk(wrong, BULK)?;
        port.hands(IN_1, FULL | AVAILABLE | 5);
        port.does(&[
            Drive::Send(Packet::In(to(1))),
            Drive::Rest(bits),
            Drive::Send(Packet::Ack),
        ]);
        port.shows(
            SIE_STATUS,
            RX_TIMEOUT | ACK_REC,
            wanted,
            "an answer after some bits",
        )?;
    }
    Ok(())
}

/// The choice: it is as good as none.
fn no_ack(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::bulk(wrong, BULK)?;
    port.hands(IN_1, FULL | AVAILABLE | 5);
    port.gets(1);
    is(&port.gets(1), &data(false, HELLO), "the host asks again")?;
    port.shows(
        SIE_STATUS,
        RX_TIMEOUT | ACK_REC,
        RX_TIMEOUT,
        "without an answer",
    )?;
    port.has(IN_1, FULL | AVAILABLE | 5, "the buffer waits")
}

fn takes_data(wrong: Option<Wrong>) -> Result<(), String> {
    for (is_odd, length) in [(false, 0), (true, 1), (false, 5), (true, 64)] {
        let mut port = Port::bulk(wrong, BULK)?;
        let bytes: Vec<u8> = (0..length)
            .map(|n: u8| n.wrapping_mul(5).wrapping_add(2))
            .collect();
        port.fills(0x180, &[0xEE; 65]);
        let kind = if is_odd { IS_ODD } else { 0 };
        port.hands(OUT_1, AVAILABLE | kind | 64);
        is(
            &port.puts(1, is_odd, &bytes),
            &Some(Packet::Ack),
            "it has room",
        )?;
        port.holds(0x180, &bytes, "the data")?;
        port.holds(0x180 + usize::from(length), &[0xEE], "and no more")?;
        port.has(OUT_1, FULL | kind | u32::from(length), "how much it was")?;
        port.reads(BUFF_STATUS, 1 << OUT_1, "the buffer is done")?;
    }
    Ok(())
}

fn out_nak(wrong: Option<Wrong>) -> Result<(), String> {
    for word in [0, FULL | 5, FULL | AVAILABLE | 5] {
        let mut port = Port::bulk(wrong, BULK)?;
        port.hands(OUT_1, word);
        is(
            &port.puts(1, false, b"other"),
            &Some(Packet::Nak),
            "no buffer is there",
        )?;
        port.holds(0x180, HELLO, "nothing is stored")?;
        port.has(OUT_1, word, "nothing has changed")?;
    }
    Ok(())
}

fn out_odd(wrong: Option<Wrong>) -> Result<(), String> {
    for is_odd in [false, true] {
        let mut port = Port::bulk(wrong, BULK)?;
        let word = AVAILABLE | if is_odd { 0 } else { IS_ODD } | 64;
        port.hands(OUT_1, word);
        port.puts(1, is_odd, b"other");
        port.shows(SIE_STATUS, DATA_SEQ_ERROR, DATA_SEQ_ERROR, "the wrong kind")?;
        port.holds(0x180, HELLO, "nothing is stored")?;
        port.has(OUT_1, word, "the buffer waits")?;
        port.reads(BUFF_STATUS, 0, "it is not done")?;
    }
    Ok(())
}

fn out_odd_answer(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::bulk(wrong, BULK)?;
    port.hands(OUT_1, AVAILABLE | IS_ODD | 64);
    is(
        &port.puts(1, false, b"other"),
        &Some(Packet::Ack),
        "the wrong kind",
    )
}

/// The choice: it is put off, and that is no error.
fn odd_full(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::bulk(wrong, BULK)?;
    port.hands(OUT_1, FULL | IS_ODD | 5);
    is(
        &port.puts(1, false, b"other"),
        &Some(Packet::Nak),
        "the wrong kind, and no room",
    )?;
    port.shows(SIE_STATUS, DATA_SEQ_ERROR, 0, "no error")
}

fn stall(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::bulk(wrong, BULK)?;
    port.hands(IN_1, STALL | FULL | AVAILABLE | 5);
    is(&port.gets(1), &Some(Packet::Stall), "to the host")?;
    port.hands(OUT_1, STALL | AVAILABLE | 64);
    is(
        &port.puts(1, false, b"other"),
        &Some(Packet::Stall),
        "from the host",
    )?;
    port.holds(0x180, HELLO, "nothing is stored")?;
    port.has(OUT_1, STALL | AVAILABLE | 64, "nothing has changed")
}

/// The choice: it refuses all the same.
fn stall_full(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::bulk(wrong, BULK)?;
    port.hands(OUT_1, STALL);
    is(
        &port.puts(1, false, b"other"),
        &Some(Packet::Stall),
        "without a buffer",
    )
}

fn stall_arm(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::connected(wrong)?;
    port.hands(IN_0, STALL);
    port.hands(OUT_0, STALL);
    for (arms, to_host, from_host) in [
        (0, Packet::Nak, Packet::Nak),
        (1, Packet::Stall, Packet::Nak),
        (2, Packet::Nak, Packet::Stall),
    ] {
        port.writes(EP_STALL_ARM, arms)?;
        is(&port.gets(0), &Some(to_host), "to the host")?;
        is(
            &port.puts(0, false, HELLO),
            &Some(from_host),
            "from the host",
        )?;
    }
    Ok(())
}

fn refused(wrong: Option<Wrong>) -> Result<(), String> {
    for (tells, word, wanted) in [
        (0, 0, false),
        (ON_NAK, 0, true),
        (ON_STALL, 0, false),
        (0, STALL, false),
        (ON_NAK, STALL, false),
        (ON_STALL, STALL, true),
    ] {
        let mut port = Port::bulk(wrong, BULK | tells)?;
        port.hands(IN_1, word);
        port.hands(OUT_1, word);
        port.gets(1);
        port.reads(
            EP_STATUS_STALL_NAK,
            u32::from(wanted) << IN_1,
            "to the host",
        )?;
        port.shows(
            INTR,
            EP_STALL_NAK,
            if wanted { EP_STALL_NAK } else { 0 },
            "a cause",
        )?;
        port.writes(EP_STATUS_STALL_NAK, 1 << IN_1)?;
        port.puts(1, false, HELLO);
        port.reads(
            EP_STATUS_STALL_NAK,
            u32::from(wanted) << OUT_1,
            "from the host",
        )?;
        // Endpoint 0 has the two bits elsewhere.
        let bits = if tells & ON_NAK != 0 { EP0_INT_NAK } else { 0 }
            | if tells & ON_STALL != 0 {
                EP0_INT_STALL
            } else {
                0
            };
        port.writes(EP_STATUS_STALL_NAK, u32::MAX)?;
        port.writes(SIE_CTRL, STARTS | bits)?;
        port.writes(EP_STALL_ARM, 3)?;
        port.hands(IN_0, word);
        port.gets(0);
        port.reads(EP_STATUS_STALL_NAK, u32::from(wanted), "endpoint 0")?;
    }
    Ok(())
}

fn endpoint(wrong: Option<Wrong>) -> Result<(), String> {
    for (control, wanted) in [(BULK, data(false, HELLO)), (BULK & !ENABLE, None)] {
        let mut port = Port::bulk(wrong, control)?;
        port.hands(IN_1, FULL | AVAILABLE | 5);
        let answer = port.gets(1);
        held(
            matches!(answer, Some(Packet::Data(..))) == wanted.is_some(),
            || format!("{control:#x}: {answer:?}"),
        )?;
    }
    Ok(())
}

/// The choice: no answer.
fn disabled(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::bulk(wrong, BULK & !ENABLE)?;
    port.hands(OUT_1, AVAILABLE | 64);
    is(&port.gets(1), &None, "to the host")?;
    is(&port.puts(1, false, HELLO), &None, "from the host")
}

fn place(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::connected(wrong)?;
    port.fills(0x100, b"zero");
    port.fills(0x140, b"far!");
    port.fills(0xFC0, b"last");
    port.hands(IN_0, FULL | AVAILABLE | 4);
    is(&port.gets(0), &data(false, b"zero"), "endpoint 0")?;
    // The lowest six bits do not count.
    for (control, wanted) in [
        (0x140, b"far!"),
        (0x147, b"far!"),
        (0x17F, b"far!"),
        (0xFC0, b"last"),
    ] {
        port.sets(30, ENABLE | 2 << KIND | control);
        port.hands(30, FULL | AVAILABLE | 4);
        is(&port.gets(15), &data(false, wanted), "endpoint 15")?;
        port.sends(Packet::Ack);
    }
    Ok(())
}

fn double(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::bulk(wrong, BULK | DOUBLE)?;
    port.fills(0x1C0, b"world");
    let both = FULL | AVAILABLE | 5 | (FULL | AVAILABLE | IS_ODD | 5) << 16;
    port.hands(IN_1, both | RESET_SELECT);
    is(&port.gets(1), &data(false, HELLO), "the first one")?;
    port.sends(Packet::Ack);
    port.has(IN_1, both & 0xFFFF_0000 | 5, "the second one waits")?;
    is(&port.gets(1), &data(true, b"world"), "the second one")?;
    port.sends(Packet::Ack);
    port.has(IN_1, (IS_ODD | 5) << 16 | 5, "both are done")?;
    port.hands(IN_1, both);
    is(&port.gets(1), &data(false, HELLO), "the first one again")
}

fn double_0(wrong: Option<Wrong>) -> Result<(), String> {
    for is_double in [false, true] {
        let mut port = Port::connected(wrong)?;
        port.writes(SIE_CTRL, STARTS | if is_double { 1 << 30 } else { 0 })?;
        port.fills(0x100, HELLO);
        port.fills(0x140, b"world");
        let both = FULL | AVAILABLE | 5 | (FULL | AVAILABLE | 5) << 16;
        port.hands(IN_0, both | RESET_SELECT);
        is(&port.gets(0), &data(false, HELLO), "the first one")?;
        port.sends(Packet::Ack);
        port.hands(IN_0, both);
        let second: &[u8] = if is_double { b"world" } else { HELLO };
        is(&port.gets(0), &data(false, second), "the next one")?;
    }
    Ok(())
}

fn double_place(wrong: Option<Wrong>) -> Result<(), String> {
    for (control, step, apart) in [
        (BULK, 0, 64),
        (BULK, 3, 64),
        (TIMELY, 0, 128),
        (TIMELY, 1, 256),
        (TIMELY, 2, 512),
        (TIMELY, 3, 1024),
    ] {
        let mut port = Port::bulk(wrong, control | DOUBLE)?;
        port.fills(0x180 + apart, b"world");
        port.hands(
            IN_1,
            FULL | AVAILABLE | RESET_SELECT | 5 | (FULL | AVAILABLE | 5) << 16 | step << OFFSET,
        );
        is(&port.gets(1), &data(false, HELLO), "the first one")?;
        port.sends(Packet::Ack);
        is(&port.gets(1), &data(false, b"world"), "the second one")?;
    }
    Ok(())
}

fn select(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::bulk(wrong, BULK | DOUBLE)?;
    port.fills(0x1C0, b"world");
    let both = FULL | AVAILABLE | 5 | (FULL | AVAILABLE | 5) << 16;
    port.hands(IN_1, both | RESET_SELECT);
    port.gets(1);
    port.sends(Packet::Ack);
    port.has(
        IN_1,
        both & 0xFFFF_0000 | 5,
        "the bit is cleared at the end",
    )?;
    // The second one would come now.
    port.hands(IN_1, both | RESET_SELECT);
    is(&port.gets(1), &data(false, HELLO), "back to the first one")
}

fn done(wrong: Option<Wrong>) -> Result<(), String> {
    for (tells, wanted) in [(EACH_BUFFER, 1 << IN_1), (0, 0)] {
        let mut port = Port::bulk(wrong, BULK & !EACH_BUFFER | tells)?;
        port.hands(IN_1, FULL | AVAILABLE | 5);
        port.gets(1);
        port.sends(Packet::Ack);
        port.has(IN_1, 5, "it is done")?;
        port.reads(
            BUFF_STATUS,
            wanted,
            "the program is told if it asks for that",
        )?;
        port.shows(
            INTR,
            BUFFER_DONE,
            if wanted == 0 { 0 } else { BUFFER_DONE },
            "a cause",
        )?;
        port.writes(BUFF_STATUS, 1 << IN_1)?;
        port.reads(BUFF_STATUS, 0, "cleared")?;
    }
    Ok(())
}

/// Hand over both buffers of an endpoint to the host, and let the host take the first, or both.
fn both_go(port: &mut Port, count: u32) {
    port.hands(
        IN_1,
        (FULL | AVAILABLE | 5) << 16 | FULL | AVAILABLE | RESET_SELECT | 5,
    );
    for _ in 0..count {
        port.gets(1);
        port.sends(Packet::Ack);
    }
}

fn every_two(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::bulk(wrong, BULK & !EACH_BUFFER | EVERY_TWO | DOUBLE)?;
    both_go(&mut port, 1);
    port.reads(BUFF_STATUS, 0, "after the first one")?;
    port.gets(1);
    port.sends(Packet::Ack);
    port.reads(BUFF_STATUS, 1 << IN_1, "after the second one")
}

fn which(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::bulk(wrong, BULK | DOUBLE)?;
    both_go(&mut port, 1);
    port.reads(BUFF_CPU_SHOULD_HANDLE, 0, "the first one")?;
    port.writes(BUFF_STATUS, 1 << IN_1)?;
    port.gets(1);
    port.sends(Packet::Ack);
    port.reads(BUFF_STATUS, 1 << IN_1, "another one")?;
    port.reads(BUFF_CPU_SHOULD_HANDLE, 1 << IN_1, "the second one")
}

fn both_done(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::bulk(wrong, BULK | DOUBLE)?;
    both_go(&mut port, 2);
    for (second, is_there) in [(0, 1), (1, 1)] {
        port.reads(BUFF_STATUS, is_there << IN_1, "one is done")?;
        port.reads(BUFF_CPU_SHOULD_HANDLE, second << IN_1, "which one")?;
        port.writes(BUFF_STATUS, 1 << IN_1)?;
    }
    port.reads(BUFF_STATUS, 0, "both are dealt with")
}

/// The choice: each buffer interrupts.
fn both_interrupts(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::bulk(wrong, BULK | EVERY_TWO | DOUBLE)?;
    both_go(&mut port, 1);
    port.reads(BUFF_STATUS, 1 << IN_1, "after the first one")
}

/// The choice: it is one that is done.
fn done_twice(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::bulk(wrong, BULK)?;
    for _ in 0..2 {
        port.hands(IN_1, FULL | AVAILABLE | 5);
        port.gets(1);
        port.sends(Packet::Ack);
    }
    port.writes(BUFF_STATUS, 1 << IN_1)?;
    port.reads(BUFF_STATUS, 0, "cleared once")
}

fn last(wrong: Option<Wrong>) -> Result<(), String> {
    for (word, wanted) in [(0, 0), (LAST, TRANS_COMPLETE)] {
        let mut port = Port::bulk(wrong, BULK)?;
        port.hands(IN_1, FULL | AVAILABLE | word | 5);
        port.gets(1);
        port.sends(Packet::Ack);
        port.shows(SIE_STATUS, TRANS_COMPLETE, wanted, "to the host")?;
        port.writes(SIE_STATUS, TRANS_COMPLETE)?;
        port.hands(OUT_1, AVAILABLE | word | 64);
        port.puts(1, false, HELLO);
        port.shows(SIE_STATUS, TRANS_COMPLETE, wanted, "from the host")?;
        port.shows(INTR, 1 << 3, wanted >> 15, "a cause")?;
    }
    Ok(())
}

fn isochronous(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::bulk(wrong, TIMELY)?;
    port.hands(IN_1, FULL | AVAILABLE | 5);
    is(&port.gets(1), &data(false, HELLO), "to the host")?;
    port.has(IN_1, 5, "done without an answer")?;
    port.waits(100);
    port.shows(SIE_STATUS, RX_TIMEOUT, 0, "none is missed")?;
    port.hands(OUT_1, AVAILABLE | 1023);
    is(&port.puts(1, false, &[9; 200]), &None, "from the host")?;
    port.has(OUT_1, FULL | 200, "done too")?;
    port.holds(0x180, &[9; 200], "the data")
}

fn isochronous_kind(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::bulk(wrong, TIMELY)?;
    port.hands(OUT_1, AVAILABLE | IS_ODD | 1023);
    port.puts(1, false, b"other");
    port.holds(0x180, b"other", "it is stored")?;
    port.shows(SIE_STATUS, DATA_SEQ_ERROR, 0, "no error")
}

fn isochronous_empty(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::bulk(wrong, TIMELY)?;
    port.hands(IN_1, 0);
    port.hands(OUT_1, 0);
    is(&port.gets(1), &None, "to the host")?;
    is(&port.puts(1, false, HELLO), &None, "from the host")
}

fn abort(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::bulk(wrong, BULK)?;
    port.hands(IN_1, FULL | AVAILABLE | 5);
    port.hands(OUT_1, STALL | AVAILABLE | 64);
    port.writes(EP_ABORT, 1 << IN_1 | 1 << OUT_1)?;
    is(&port.gets(1), &Some(Packet::Nak), "to the host")?;
    is(
        &port.puts(1, false, b"other"),
        &Some(Packet::Nak),
        "from the host",
    )?;
    port.has(IN_1, FULL | AVAILABLE | 5, "its buffer stays")?;
    port.writes(EP_ABORT, 0)?;
    is(&port.gets(1), &data(false, HELLO), "it goes on")
}

fn abort_done(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::bulk(wrong, BULK)?;
    port.hands(IN_1, FULL | AVAILABLE | 5);
    port.gets(1);
    port.writes(EP_ABORT, 1 << IN_1)?;
    port.reads(EP_ABORT_DONE, 0, "a packet is under way")?;
    port.sends(Packet::Ack);
    port.has(IN_1, 5, "it has arrived")?;
    port.reads(EP_ABORT_DONE, 1 << IN_1, "now it is safe")?;
    port.shows(INTR, ABORT_DONE, ABORT_DONE, "a cause")?;
    port.writes(EP_ABORT_DONE, 1 << IN_1)?;
    port.reads(EP_ABORT_DONE, 0, "cleared")
}

/// The choice: silence.
fn abort_silent(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::bulk(wrong, TIMELY)?;
    port.hands(IN_1, FULL | AVAILABLE | 5);
    port.writes(EP_ABORT, 1 << IN_1)?;
    is(&port.gets(1), &None, "to the host")
}

/// The choice: at once.
fn abort_idle(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::bulk(wrong, BULK)?;
    port.writes(EP_ABORT, 1 << IN_1)?;
    port.reads(EP_ABORT_DONE, 1 << IN_1, "nothing is under way")
}

/// The choice: they are all stored.
fn too_long(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::bulk(wrong, BULK)?;
    port.hands(OUT_1, AVAILABLE | 2);
    port.puts(1, false, b"other");
    port.holds(0x180, b"other", "five bytes for a buffer of two")?;
    port.has(OUT_1, FULL | 5, "how much it was")
}

/// The choice: it goes on at the beginning of the memory.
fn beyond(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::connected(wrong)?;
    port.sets(IN_1, ENABLE | 2 << KIND | 0xFFC0);
    port.fills(0xFC0, &[1; 64]);
    port.fills(0, b"over");
    port.hands(IN_1, FULL | AVAILABLE | 68);
    let wanted: Vec<u8> = [1; 64].into_iter().chain(*b"over").collect();
    is(&port.gets(1), &data(false, &wanted), "from the end on")
}

fn errors(wrong: Option<Wrong>) -> Result<(), String> {
    for (damage, status, cause) in [
        (Damage::Checksum, CRC_ERROR, 1 << 9),
        (Damage::Stuffing, BIT_STUFF_ERROR, 1 << 8),
    ] {
        let mut port = Port::bulk(wrong, BULK)?;
        port.hands(OUT_1, AVAILABLE | 64);
        port.sends(Packet::Out(to(1)));
        is(
            &port.sends(Packet::Broken(damage)),
            &None,
            "one that nobody can read",
        )?;
        port.shows(
            SIE_STATUS,
            CRC_ERROR | BIT_STUFF_ERROR,
            status,
            "what was wrong",
        )?;
        port.shows(INTR, 3 << 8, cause, "a cause")?;
        port.has(OUT_1, AVAILABLE | 64, "the buffer waits")?;
    }
    Ok(())
}

/// The choice: never.
fn overflow(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::bulk(wrong, BULK)?;
    port.hands(OUT_1, AVAILABLE | 64);
    port.puts(1, false, &[1; 1023]);
    port.sends(Packet::Broken(Damage::Stuffing));
    port.shows(SIE_STATUS, 1 << 26, 0, "RX_OVERFLOW")
}

fn causes(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::connected(wrong)?;
    // Each bit of the state is a cause while it is there.
    for (bit, cause) in [
        (17, 16),
        (11, 15),
        (19, 12),
        (24, 9),
        (25, 8),
        (27, 6),
        (31, 5),
        (18, 3),
    ] {
        port.block.status = 1 << bit;
        port.shows(INTR, 0x1_93E8, 1 << cause, "one cause")?;
        port.writes(SIE_STATUS, 1 << bit)?;
        port.shows(INTR, 0x1_93E8, 0, "cleared")?;
    }
    port.shows(INTR, 1 << 11, 1 << 11, "the supply")
}

fn mask(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::connected(wrong)?;
    port.sends(Packet::Frame(1));
    let is_there = |port: &Port, wanted: bool, why: &str| {
        held(port.block.is_requested() == wanted, || {
            format!("{why}: it interrupts: {}", !wanted)
        })
    };
    is_there(&port, false, "no cause is wanted")?;
    port.writes(INTE, BUFFER_DONE)?;
    is_there(&port, false, "another one is wanted")?;
    port.writes(INTE, DEV_SOF | BUFFER_DONE)?;
    port.reads(INTS, DEV_SOF, "the one that is there")?;
    is_there(&port, true, "it is there")?;
    port.writes(INTE, 0)?;
    port.writes(INTF, 1)?;
    port.reads(INTS, 1, "one that is made to")?;
    is_there(&port, true, "the program wants it")
}

fn clear(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::connected(wrong)?;
    port.asks(&[0; 8]);
    port.sends(Packet::Broken(Damage::Checksum));
    port.writes(SIE_STATUS, SETUP_REC)?;
    port.shows(
        SIE_STATUS,
        SETUP_REC | CRC_ERROR,
        CRC_ERROR,
        "the other one stays",
    )?;
    port.writes(SIE_STATUS, 0)?;
    port.shows(
        SIE_STATUS,
        SETUP_REC | CRC_ERROR,
        CRC_ERROR,
        "a zero does nothing",
    )
}

fn self_clear(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(SIE_CTRL, u32::MAX)?;
    port.reads(SIE_CTRL, 0xFF07_8F4E, "four bits are gone")
}

/// The choice: the buffer is taken as it is, and it is counted.
fn handover(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::bulk(wrong, BULK)?;
    port.puts_word(BUFFER_CONTROL + 4 * IN_1, 0);
    let before = port.block.notes().at_once;
    port.puts_word(BUFFER_CONTROL + 4 * IN_1, FULL | AVAILABLE | 5);
    is(&port.gets(1), &data(false, HELLO), "the new length")?;
    let count = port.block.notes().at_once - before;
    held(count == 1, || format!("{count} are counted"))
}

/// The choice: all is told. The block does not know how fast the other clock is.
fn slow_clock(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::connected(wrong)?;
    let before = port.block.notes().exchanges;
    for n in 0..8 {
        is(&port.asks(&[n; 8]), &Some(Packet::Ack), "a setup packet")?;
        port.shows(SIE_STATUS, SETUP_REC, SETUP_REC, "each of them is told")?;
        port.writes(SIE_STATUS, SETUP_REC)?;
    }
    let count = port.block.notes().exchanges - before;
    held(count == 8, || format!("{count} exchanges are counted"))
}

/// The choice: they hold what is written, and do nothing.
fn direct(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::on(wrong)?;
    port.writes(SIE_CTRL, 1 << 26 | 1 << 25)?;
    port.writes(USBPHY_DIRECT, 0xFF77)?;
    port.writes(USBPHY_DIRECT_OVERRIDE, 0x9FFF)?;
    port.waits(4);
    let last = port.block.host.pulls.last();
    held(last == Some(&Pull::Nothing), || {
        format!("the host sees {last:?}")
    })
}

/// The choice: the times stay.
fn simulation(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::on(wrong)?;
    port.writes(MAIN_CTRL, 0x8000_0001)?;
    port.does(&[Drive::Reset(100), Drive::Rest(12_000)]);
    port.shows(SIE_STATUS, SUSPENDED | BUS_RESET, BUS_RESET, "after 1 ms")
}

/// The choice: nothing, but it is counted.
fn host(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(MAIN_CTRL, 3)?;
    port.writes(SIE_CTRL, 1 << 15 | 1 << 3)?;
    port.writes(SIE_CTRL, 1 << 15 | 1 << 3 | START_TRANS)?;
    port.waits(1_000);
    port.reads(SIE_STATUS, 0, "nothing happens")?;
    let count = port.block.notes().host;
    held(count == 2, || format!("{count} are counted"))
}

/// The choice: 0.
fn which_idle(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::bulk(wrong, BULK | DOUBLE)?;
    both_go(&mut port, 1);
    port.gets(1);
    port.sends(Packet::Ack);
    port.writes(BUFF_STATUS, 1 << IN_1)?;
    port.reads(BUFF_CPU_SHOULD_HANDLE, 1 << IN_1, "the second one waits")?;
    port.writes(BUFF_STATUS, 1 << IN_1)?;
    port.reads(BUFF_CPU_SHOULD_HANDLE, 0, "none waits")
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract = include_str!("../../../../profiles/rp2040-usb-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}

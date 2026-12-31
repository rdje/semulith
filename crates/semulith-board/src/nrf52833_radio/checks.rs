//! The contract checks of the radio, realized (`MCU-NRF52833.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::nrf52_bus`] has the rules that all devices of the chip share, and
//! [`wrong`] has the radios that each break one of the contract's obligations. What a packet looks like in the air comes from the second
//! account of the rules in the tests, which makes it from the registers in another way than the model.
//!
//! Where the product specification leaves a point open, the examination holds the model to its own choice, which is
//! not a fact about the chip: the first line of each says so.
use super::tests::{number, Bits, Registers};
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::nrf52_bus::tests::Fault;
use crate::nrf52_bus::{INTENSET, SHORTS};

mod wrong;
use wrong::{Port, Wrong, RAM};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-RADIO-MAP-POS",
        obligation: "OB-RADIO-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-RADIO-MAP-NEG",
        obligation: "OB-RADIO-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-RADIO-TASK-POS",
        obligation: "OB-RADIO-TASK",
        evidence: Evidence::Keeps(task),
    },
    ContractCheck {
        id: "CHK-RADIO-TASK-NEG",
        obligation: "OB-RADIO-TASK",
        evidence: Evidence::Refuses(task, Wrong::Bus(Fault::TasksStandStill)),
    },
    ContractCheck {
        id: "CHK-RADIO-TASK-OTHER-POS",
        obligation: "OB-RADIO-TASK-OTHER",
        evidence: Evidence::Keeps(task_other),
    },
    ContractCheck {
        id: "CHK-RADIO-TASK-OTHER-NEG",
        obligation: "OB-RADIO-TASK-OTHER",
        evidence: Evidence::Refuses(task_other, Wrong::Bus(Fault::AnyValueStarts)),
    },
    ContractCheck {
        id: "CHK-RADIO-TASK-READ-POS",
        obligation: "OB-RADIO-TASK-READ",
        evidence: Evidence::Keeps(task_read),
    },
    ContractCheck {
        id: "CHK-RADIO-TASK-READ-NEG",
        obligation: "OB-RADIO-TASK-READ",
        evidence: Evidence::Refuses(task_read, Wrong::Bus(Fault::TasksReadOne)),
    },
    ContractCheck {
        id: "CHK-RADIO-EVENT-POS",
        obligation: "OB-RADIO-EVENT",
        evidence: Evidence::Keeps(event),
    },
    ContractCheck {
        id: "CHK-RADIO-EVENT-NEG",
        obligation: "OB-RADIO-EVENT",
        evidence: Evidence::Refuses(event, Wrong::Bus(Fault::EventsFade)),
    },
    ContractCheck {
        id: "CHK-RADIO-EVENT-OTHER-POS",
        obligation: "OB-RADIO-EVENT-OTHER",
        evidence: Evidence::Keeps(event_other),
    },
    ContractCheck {
        id: "CHK-RADIO-EVENT-OTHER-NEG",
        obligation: "OB-RADIO-EVENT-OTHER",
        evidence: Evidence::Refuses(event_other, Wrong::Bus(Fault::AnyValueClears)),
    },
    ContractCheck {
        id: "CHK-RADIO-EVENT-AGAIN-POS",
        obligation: "OB-RADIO-EVENT-AGAIN",
        evidence: Evidence::Keeps(event_again),
    },
    ContractCheck {
        id: "CHK-RADIO-EVENT-AGAIN-NEG",
        obligation: "OB-RADIO-EVENT-AGAIN",
        evidence: Evidence::Refuses(event_again, Wrong::Bus(Fault::KeptEventsAreSilent)),
    },
    ContractCheck {
        id: "CHK-RADIO-INTERRUPT-POS",
        obligation: "OB-RADIO-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-RADIO-INTERRUPT-NEG",
        obligation: "OB-RADIO-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::Bus(Fault::EveryEventInterrupts)),
    },
    ContractCheck {
        id: "CHK-RADIO-INTERRUPT-END-POS",
        obligation: "OB-RADIO-INTERRUPT-END",
        evidence: Evidence::Keeps(interrupt_end),
    },
    ContractCheck {
        id: "CHK-RADIO-INTERRUPT-END-NEG",
        obligation: "OB-RADIO-INTERRUPT-END",
        evidence: Evidence::Refuses(interrupt_end, Wrong::Bus(Fault::InterruptsLinger)),
    },
    ContractCheck {
        id: "CHK-RADIO-ENABLE-POS",
        obligation: "OB-RADIO-ENABLE",
        evidence: Evidence::Keeps(enable),
    },
    ContractCheck {
        id: "CHK-RADIO-ENABLE-NEG",
        obligation: "OB-RADIO-ENABLE",
        evidence: Evidence::Refuses(enable, Wrong::Bus(Fault::SetWritesAll)),
    },
    ContractCheck {
        id: "CHK-RADIO-ENABLE-READ-POS",
        obligation: "OB-RADIO-ENABLE-READ",
        evidence: Evidence::Keeps(enable_read),
    },
    ContractCheck {
        id: "CHK-RADIO-ENABLE-READ-NEG",
        obligation: "OB-RADIO-ENABLE-READ",
        evidence: Evidence::Refuses(enable_read, Wrong::Bus(Fault::EnabledReadsZero)),
    },
    ContractCheck {
        id: "CHK-RADIO-SHORTCUT-POS",
        obligation: "OB-RADIO-SHORTCUT",
        evidence: Evidence::Keeps(shortcut),
    },
    ContractCheck {
        id: "CHK-RADIO-SHORTCUT-NEG",
        obligation: "OB-RADIO-SHORTCUT",
        evidence: Evidence::Refuses(shortcut, Wrong::Bus(Fault::ShortcutsAreOpen)),
    },
    ContractCheck {
        id: "CHK-RADIO-ACCESS-OTHER-POS",
        obligation: "OB-RADIO-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-RADIO-ACCESS-OTHER-NEG",
        obligation: "OB-RADIO-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-RADIO-RESERVED-POS",
        obligation: "OB-RADIO-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-RADIO-RESERVED-NEG",
        obligation: "OB-RADIO-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-RADIO-RESERVED-BITS-POS",
        obligation: "OB-RADIO-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-RADIO-RESERVED-BITS-NEG",
        obligation: "OB-RADIO-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-RADIO-READ-ONLY-POS",
        obligation: "OB-RADIO-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-RADIO-READ-ONLY-NEG",
        obligation: "OB-RADIO-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-RADIO-POWER-POS",
        obligation: "OB-RADIO-POWER",
        evidence: Evidence::Keeps(power),
    },
    ContractCheck {
        id: "CHK-RADIO-POWER-NEG",
        obligation: "OB-RADIO-POWER",
        evidence: Evidence::Refuses(power, Wrong::PowerKeepsTheRegisters),
    },
    ContractCheck {
        id: "CHK-RADIO-POWER-OFF-POS",
        obligation: "OB-RADIO-POWER-OFF",
        evidence: Evidence::Keeps(power_off),
    },
    ContractCheck {
        id: "CHK-RADIO-POWER-OFF-NEG",
        obligation: "OB-RADIO-POWER-OFF",
        evidence: Evidence::Refuses(power_off, Wrong::TasksNeedNoPower),
    },
    ContractCheck {
        id: "CHK-RADIO-STATE-POS",
        obligation: "OB-RADIO-STATE",
        evidence: Evidence::Keeps(state),
    },
    ContractCheck {
        id: "CHK-RADIO-STATE-NEG",
        obligation: "OB-RADIO-STATE",
        evidence: Evidence::Refuses(state, Wrong::StateHasOneSide),
    },
    ContractCheck {
        id: "CHK-RADIO-TXEN-POS",
        obligation: "OB-RADIO-TXEN",
        evidence: Evidence::Keeps(txen),
    },
    ContractCheck {
        id: "CHK-RADIO-TXEN-NEG",
        obligation: "OB-RADIO-TXEN",
        evidence: Evidence::Refuses(txen, Wrong::TransmitterListens),
    },
    ContractCheck {
        id: "CHK-RADIO-RXEN-POS",
        obligation: "OB-RADIO-RXEN",
        evidence: Evidence::Keeps(rxen),
    },
    ContractCheck {
        id: "CHK-RADIO-RXEN-NEG",
        obligation: "OB-RADIO-RXEN",
        evidence: Evidence::Refuses(rxen, Wrong::ReceiverTransmits),
    },
    ContractCheck {
        id: "CHK-RADIO-TXEN-IDLE-POS",
        obligation: "OB-RADIO-TXEN-IDLE",
        evidence: Evidence::Keeps(txen_idle),
    },
    ContractCheck {
        id: "CHK-RADIO-TXEN-IDLE-NEG",
        obligation: "OB-RADIO-TXEN-IDLE",
        evidence: Evidence::Refuses(txen_idle, Wrong::ReceiverStaysOne),
    },
    ContractCheck {
        id: "CHK-RADIO-READY-POS",
        obligation: "OB-RADIO-READY",
        evidence: Evidence::Keeps(ready),
    },
    ContractCheck {
        id: "CHK-RADIO-READY-NEG",
        obligation: "OB-RADIO-READY",
        evidence: Evidence::Refuses(ready, Wrong::BothSidesAreReady),
    },
    ContractCheck {
        id: "CHK-RADIO-RAMP-TIME-POS",
        obligation: "OB-RADIO-RAMP-TIME",
        evidence: Evidence::Keeps(ramp_time),
    },
    ContractCheck {
        id: "CHK-RADIO-RAMP-TIME-NEG",
        obligation: "OB-RADIO-RAMP-TIME",
        evidence: Evidence::Refuses(ramp_time, Wrong::RampIsNeverFast),
    },
    ContractCheck {
        id: "CHK-RADIO-START-POS",
        obligation: "OB-RADIO-START",
        evidence: Evidence::Keeps(start),
    },
    ContractCheck {
        id: "CHK-RADIO-START-NEG",
        obligation: "OB-RADIO-START",
        evidence: Evidence::Refuses(start, Wrong::StartWorksOnce),
    },
    ContractCheck {
        id: "CHK-RADIO-FIRST-BIT-POS",
        obligation: "OB-RADIO-FIRST-BIT",
        evidence: Evidence::Keeps(first_bit),
    },
    ContractCheck {
        id: "CHK-RADIO-FIRST-BIT-NEG",
        obligation: "OB-RADIO-FIRST-BIT",
        evidence: Evidence::Refuses(first_bit, Wrong::FirstBitComesLate),
    },
    ContractCheck {
        id: "CHK-RADIO-STATE-OTHER-POS",
        obligation: "OB-RADIO-STATE-OTHER",
        evidence: Evidence::Keeps(state_other),
    },
    ContractCheck {
        id: "CHK-RADIO-STATE-OTHER-NEG",
        obligation: "OB-RADIO-STATE-OTHER",
        evidence: Evidence::Refuses(state_other, Wrong::StartWaitsForReady),
    },
    ContractCheck {
        id: "CHK-RADIO-STOP-POS",
        obligation: "OB-RADIO-STOP",
        evidence: Evidence::Keeps(stop),
    },
    ContractCheck {
        id: "CHK-RADIO-STOP-NEG",
        obligation: "OB-RADIO-STOP",
        evidence: Evidence::Refuses(stop, Wrong::StopIsIgnored),
    },
    ContractCheck {
        id: "CHK-RADIO-STOP-WHEN-POS",
        obligation: "OB-RADIO-STOP-WHEN",
        evidence: Evidence::Keeps(stop_when),
    },
    ContractCheck {
        id: "CHK-RADIO-STOP-WHEN-NEG",
        obligation: "OB-RADIO-STOP-WHEN",
        evidence: Evidence::Refuses(stop_when, Wrong::StopHasAnEnd),
    },
    ContractCheck {
        id: "CHK-RADIO-DISABLE-POS",
        obligation: "OB-RADIO-DISABLE",
        evidence: Evidence::Keeps(disable),
    },
    ContractCheck {
        id: "CHK-RADIO-DISABLE-NEG",
        obligation: "OB-RADIO-DISABLE",
        evidence: Evidence::Refuses(disable, Wrong::DisableWaitsForThePacket),
    },
    ContractCheck {
        id: "CHK-RADIO-DISABLE-TIME-POS",
        obligation: "OB-RADIO-DISABLE-TIME",
        evidence: Evidence::Keeps(disable_time),
    },
    ContractCheck {
        id: "CHK-RADIO-DISABLE-TIME-NEG",
        obligation: "OB-RADIO-DISABLE-TIME",
        evidence: Evidence::Refuses(disable_time, Wrong::DisableTakesNoTime),
    },
    ContractCheck {
        id: "CHK-RADIO-DISABLE-IDLE-POS",
        obligation: "OB-RADIO-DISABLE-IDLE",
        evidence: Evidence::Keeps(disable_idle),
    },
    ContractCheck {
        id: "CHK-RADIO-DISABLE-IDLE-NEG",
        obligation: "OB-RADIO-DISABLE-IDLE",
        evidence: Evidence::Refuses(disable_idle, Wrong::IdleDisableIsSilent),
    },
    ContractCheck {
        id: "CHK-RADIO-BETWEEN-POS",
        obligation: "OB-RADIO-BETWEEN",
        evidence: Evidence::Keeps(between),
    },
    ContractCheck {
        id: "CHK-RADIO-BETWEEN-NEG",
        obligation: "OB-RADIO-BETWEEN",
        evidence: Evidence::Refuses(between, Wrong::IdleIsSilent),
    },
    ContractCheck {
        id: "CHK-RADIO-RAMP-SENDS-POS",
        obligation: "OB-RADIO-RAMP-SENDS",
        evidence: Evidence::Keeps(ramp_sends),
    },
    ContractCheck {
        id: "CHK-RADIO-RAMP-SENDS-NEG",
        obligation: "OB-RADIO-RAMP-SENDS",
        evidence: Evidence::Refuses(ramp_sends, Wrong::RampUpIsHeard),
    },
    ContractCheck {
        id: "CHK-RADIO-FREQUENCY-POS",
        obligation: "OB-RADIO-FREQUENCY",
        evidence: Evidence::Keeps(frequency),
    },
    ContractCheck {
        id: "CHK-RADIO-FREQUENCY-NEG",
        obligation: "OB-RADIO-FREQUENCY",
        evidence: Evidence::Refuses(frequency, Wrong::LowMapIsIgnored),
    },
    ContractCheck {
        id: "CHK-RADIO-FREQUENCY-OTHER-POS",
        obligation: "OB-RADIO-FREQUENCY-OTHER",
        evidence: Evidence::Keeps(frequency_other),
    },
    ContractCheck {
        id: "CHK-RADIO-FREQUENCY-OTHER-NEG",
        obligation: "OB-RADIO-FREQUENCY-OTHER",
        evidence: Evidence::Refuses(frequency_other, Wrong::FrequencyEndsAtAHundred),
    },
    ContractCheck {
        id: "CHK-RADIO-FREQUENCY-WHEN-POS",
        obligation: "OB-RADIO-FREQUENCY-WHEN",
        evidence: Evidence::Keeps(frequency_when),
    },
    ContractCheck {
        id: "CHK-RADIO-FREQUENCY-WHEN-NEG",
        obligation: "OB-RADIO-FREQUENCY-WHEN",
        evidence: Evidence::Refuses(frequency_when, Wrong::FrequencyCountsAtOnce),
    },
    ContractCheck {
        id: "CHK-RADIO-TXPOWER-POS",
        obligation: "OB-RADIO-TXPOWER",
        evidence: Evidence::Keeps(txpower),
    },
    ContractCheck {
        id: "CHK-RADIO-TXPOWER-NEG",
        obligation: "OB-RADIO-TXPOWER",
        evidence: Evidence::Refuses(txpower, Wrong::PowerHasNoSign),
    },
    ContractCheck {
        id: "CHK-RADIO-TXPOWER-OTHER-POS",
        obligation: "OB-RADIO-TXPOWER-OTHER",
        evidence: Evidence::Keeps(txpower_other),
    },
    ContractCheck {
        id: "CHK-RADIO-TXPOWER-OTHER-NEG",
        obligation: "OB-RADIO-TXPOWER-OTHER",
        evidence: Evidence::Refuses(txpower_other, Wrong::OtherPowersAreZero),
    },
    ContractCheck {
        id: "CHK-RADIO-MODE-POS",
        obligation: "OB-RADIO-MODE",
        evidence: Evidence::Keeps(mode),
    },
    ContractCheck {
        id: "CHK-RADIO-MODE-NEG",
        obligation: "OB-RADIO-MODE",
        evidence: Evidence::Refuses(mode, Wrong::EveryBitHasAMicrosecond),
    },
    ContractCheck {
        id: "CHK-RADIO-MODE-WHEN-POS",
        obligation: "OB-RADIO-MODE-WHEN",
        evidence: Evidence::Keeps(mode_when),
    },
    ContractCheck {
        id: "CHK-RADIO-MODE-WHEN-NEG",
        obligation: "OB-RADIO-MODE-WHEN",
        evidence: Evidence::Refuses(mode_when, Wrong::ModeCountsAtTheStart),
    },
    ContractCheck {
        id: "CHK-RADIO-MODE-OTHER-POS",
        obligation: "OB-RADIO-MODE-OTHER",
        evidence: Evidence::Keeps(mode_other),
    },
    ContractCheck {
        id: "CHK-RADIO-MODE-OTHER-NEG",
        obligation: "OB-RADIO-MODE-OTHER",
        evidence: Evidence::Refuses(mode_other, Wrong::OtherModesAreTheFirst),
    },
    ContractCheck {
        id: "CHK-RADIO-MODE-PAIR-POS",
        obligation: "OB-RADIO-MODE-PAIR",
        evidence: Evidence::Keeps(mode_pair),
    },
    ContractCheck {
        id: "CHK-RADIO-MODE-PAIR-NEG",
        obligation: "OB-RADIO-MODE-PAIR",
        evidence: Evidence::Refuses(mode_pair, Wrong::BothWaysAreHeard),
    },
    ContractCheck {
        id: "CHK-RADIO-PREAMBLE-POS",
        obligation: "OB-RADIO-PREAMBLE",
        evidence: Evidence::Keeps(preamble),
    },
    ContractCheck {
        id: "CHK-RADIO-PREAMBLE-NEG",
        obligation: "OB-RADIO-PREAMBLE",
        evidence: Evidence::Refuses(preamble, Wrong::PreambleIsFixed),
    },
    ContractCheck {
        id: "CHK-RADIO-PREAMBLE-LONG-POS",
        obligation: "OB-RADIO-PREAMBLE-LONG",
        evidence: Evidence::Keeps(preamble_long),
    },
    ContractCheck {
        id: "CHK-RADIO-PREAMBLE-LONG-NEG",
        obligation: "OB-RADIO-PREAMBLE-LONG",
        evidence: Evidence::Refuses(preamble_long, Wrong::PreambleIsShort),
    },
    ContractCheck {
        id: "CHK-RADIO-PREAMBLE-OTHER-POS",
        obligation: "OB-RADIO-PREAMBLE-OTHER",
        evidence: Evidence::Keeps(preamble_other),
    },
    ContractCheck {
        id: "CHK-RADIO-PREAMBLE-OTHER-NEG",
        obligation: "OB-RADIO-PREAMBLE-OTHER",
        evidence: Evidence::Refuses(preamble_other, Wrong::OtherPreamblesAreLong),
    },
    ContractCheck {
        id: "CHK-RADIO-PREAMBLE-RECEIVED-POS",
        obligation: "OB-RADIO-PREAMBLE-RECEIVED",
        evidence: Evidence::Keeps(preamble_received),
    },
    ContractCheck {
        id: "CHK-RADIO-PREAMBLE-RECEIVED-NEG",
        obligation: "OB-RADIO-PREAMBLE-RECEIVED",
        evidence: Evidence::Refuses(preamble_received, Wrong::PreambleMustBeRight),
    },
    ContractCheck {
        id: "CHK-RADIO-ADDRESS-POS",
        obligation: "OB-RADIO-ADDRESS",
        evidence: Evidence::Keeps(address),
    },
    ContractCheck {
        id: "CHK-RADIO-ADDRESS-NEG",
        obligation: "OB-RADIO-ADDRESS",
        evidence: Evidence::Refuses(address, Wrong::PrefixGoesFirst),
    },
    ContractCheck {
        id: "CHK-RADIO-BALEN-POS",
        obligation: "OB-RADIO-BALEN",
        evidence: Evidence::Keeps(balen),
    },
    ContractCheck {
        id: "CHK-RADIO-BALEN-NEG",
        obligation: "OB-RADIO-BALEN",
        evidence: Evidence::Refuses(balen, Wrong::HighBytesAreLeftOut),
    },
    ContractCheck {
        id: "CHK-RADIO-BALEN-OTHER-POS",
        obligation: "OB-RADIO-BALEN-OTHER",
        evidence: Evidence::Keeps(balen_other),
    },
    ContractCheck {
        id: "CHK-RADIO-BALEN-OTHER-NEG",
        obligation: "OB-RADIO-BALEN-OTHER",
        evidence: Evidence::Refuses(balen_other, Wrong::BaseCanBeMissing),
    },
    ContractCheck {
        id: "CHK-RADIO-LOGICAL-POS",
        obligation: "OB-RADIO-LOGICAL",
        evidence: Evidence::Keeps(logical),
    },
    ContractCheck {
        id: "CHK-RADIO-LOGICAL-NEG",
        obligation: "OB-RADIO-LOGICAL",
        evidence: Evidence::Refuses(logical, Wrong::AllHaveBaseZero),
    },
    ContractCheck {
        id: "CHK-RADIO-TXADDRESS-POS",
        obligation: "OB-RADIO-TXADDRESS",
        evidence: Evidence::Keeps(txaddress),
    },
    ContractCheck {
        id: "CHK-RADIO-TXADDRESS-NEG",
        obligation: "OB-RADIO-TXADDRESS",
        evidence: Evidence::Refuses(txaddress, Wrong::SendsToAddressZero),
    },
    ContractCheck {
        id: "CHK-RADIO-RXADDRESSES-POS",
        obligation: "OB-RADIO-RXADDRESSES",
        evidence: Evidence::Keeps(rxaddresses),
    },
    ContractCheck {
        id: "CHK-RADIO-RXADDRESSES-NEG",
        obligation: "OB-RADIO-RXADDRESSES",
        evidence: Evidence::Refuses(rxaddresses, Wrong::ListensToAll),
    },
    ContractCheck {
        id: "CHK-RADIO-RXMATCH-POS",
        obligation: "OB-RADIO-RXMATCH",
        evidence: Evidence::Keeps(rxmatch),
    },
    ContractCheck {
        id: "CHK-RADIO-RXMATCH-NEG",
        obligation: "OB-RADIO-RXMATCH",
        evidence: Evidence::Refuses(rxmatch, Wrong::MatchIsAlwaysZero),
    },
    ContractCheck {
        id: "CHK-RADIO-SEVERAL-ADDRESSES-POS",
        obligation: "OB-RADIO-SEVERAL-ADDRESSES",
        evidence: Evidence::Keeps(several_addresses),
    },
    ContractCheck {
        id: "CHK-RADIO-SEVERAL-ADDRESSES-NEG",
        obligation: "OB-RADIO-SEVERAL-ADDRESSES",
        evidence: Evidence::Refuses(several_addresses, Wrong::HighestAddressCounts),
    },
    ContractCheck {
        id: "CHK-RADIO-FIELDS-POS",
        obligation: "OB-RADIO-FIELDS",
        evidence: Evidence::Keeps(fields),
    },
    ContractCheck {
        id: "CHK-RADIO-FIELDS-NEG",
        obligation: "OB-RADIO-FIELDS",
        evidence: Evidence::Refuses(fields, Wrong::FieldsAreWholeBytes),
    },
    ContractCheck {
        id: "CHK-RADIO-FIELDS-MEMORY-POS",
        obligation: "OB-RADIO-FIELDS-MEMORY",
        evidence: Evidence::Keeps(fields_memory),
    },
    ContractCheck {
        id: "CHK-RADIO-FIELDS-MEMORY-NEG",
        obligation: "OB-RADIO-FIELDS-MEMORY",
        evidence: Evidence::Refuses(fields_memory, Wrong::MissingFieldsHaveAByte),
    },
    ContractCheck {
        id: "CHK-RADIO-S1INCL-POS",
        obligation: "OB-RADIO-S1INCL",
        evidence: Evidence::Keeps(s1incl),
    },
    ContractCheck {
        id: "CHK-RADIO-S1INCL-NEG",
        obligation: "OB-RADIO-S1INCL",
        evidence: Evidence::Refuses(s1incl, Wrong::S1IsNotIncluded),
    },
    ContractCheck {
        id: "CHK-RADIO-S1-EMPTY-POS",
        obligation: "OB-RADIO-S1-EMPTY",
        evidence: Evidence::Keeps(s1_empty),
    },
    ContractCheck {
        id: "CHK-RADIO-S1-EMPTY-NEG",
        obligation: "OB-RADIO-S1-EMPTY",
        evidence: Evidence::Refuses(s1_empty, Wrong::EmptyS1IsCleared),
    },
    ContractCheck {
        id: "CHK-RADIO-FIELDS-LONG-POS",
        obligation: "OB-RADIO-FIELDS-LONG",
        evidence: Evidence::Keeps(fields_long),
    },
    ContractCheck {
        id: "CHK-RADIO-FIELDS-LONG-NEG",
        obligation: "OB-RADIO-FIELDS-LONG",
        evidence: Evidence::Refuses(fields_long, Wrong::HighByteIsFirst),
    },
    ContractCheck {
        id: "CHK-RADIO-PAYLOAD-POS",
        obligation: "OB-RADIO-PAYLOAD",
        evidence: Evidence::Keeps(payload),
    },
    ContractCheck {
        id: "CHK-RADIO-PAYLOAD-NEG",
        obligation: "OB-RADIO-PAYLOAD",
        evidence: Evidence::Refuses(payload, Wrong::PayloadHasOneMore),
    },
    ContractCheck {
        id: "CHK-RADIO-STATLEN-POS",
        obligation: "OB-RADIO-STATLEN",
        evidence: Evidence::Keeps(statlen),
    },
    ContractCheck {
        id: "CHK-RADIO-STATLEN-NEG",
        obligation: "OB-RADIO-STATLEN",
        evidence: Evidence::Refuses(statlen, Wrong::StaticBytesAreMissing),
    },
    ContractCheck {
        id: "CHK-RADIO-MAXLEN-POS",
        obligation: "OB-RADIO-MAXLEN",
        evidence: Evidence::Keeps(maxlen),
    },
    ContractCheck {
        id: "CHK-RADIO-MAXLEN-NEG",
        obligation: "OB-RADIO-MAXLEN",
        evidence: Evidence::Refuses(maxlen, Wrong::PayloadIsNotCut),
    },
    ContractCheck {
        id: "CHK-RADIO-PDUSTAT-POS",
        obligation: "OB-RADIO-PDUSTAT",
        evidence: Evidence::Keeps(pdustat),
    },
    ContractCheck {
        id: "CHK-RADIO-PDUSTAT-NEG",
        obligation: "OB-RADIO-PDUSTAT",
        evidence: Evidence::Refuses(pdustat, Wrong::NobodyTellsOfTheCut),
    },
    ContractCheck {
        id: "CHK-RADIO-CRCINC-POS",
        obligation: "OB-RADIO-CRCINC",
        evidence: Evidence::Keeps(crcinc),
    },
    ContractCheck {
        id: "CHK-RADIO-CRCINC-NEG",
        obligation: "OB-RADIO-CRCINC",
        evidence: Evidence::Refuses(crcinc, Wrong::LengthIsWithoutTheCrc),
    },
    ContractCheck {
        id: "CHK-RADIO-CRC-SHORT-POS",
        obligation: "OB-RADIO-CRC-SHORT",
        evidence: Evidence::Keeps(crc_short),
    },
    ContractCheck {
        id: "CHK-RADIO-CRC-SHORT-NEG",
        obligation: "OB-RADIO-CRC-SHORT",
        evidence: Evidence::Refuses(crc_short, Wrong::ShortLengthIsTheMost),
    },
    ContractCheck {
        id: "CHK-RADIO-ENDIAN-POS",
        obligation: "OB-RADIO-ENDIAN",
        evidence: Evidence::Keeps(endian),
    },
    ContractCheck {
        id: "CHK-RADIO-ENDIAN-NEG",
        obligation: "OB-RADIO-ENDIAN",
        evidence: Evidence::Refuses(endian, Wrong::LowestBitIsAlwaysFirst),
    },
    ContractCheck {
        id: "CHK-RADIO-WHITENING-POS",
        obligation: "OB-RADIO-WHITENING",
        evidence: Evidence::Keeps(whitening),
    },
    ContractCheck {
        id: "CHK-RADIO-WHITENING-NEG",
        obligation: "OB-RADIO-WHITENING",
        evidence: Evidence::Refuses(whitening, Wrong::NothingIsWhitened),
    },
    ContractCheck {
        id: "CHK-RADIO-WHITENING-START-POS",
        obligation: "OB-RADIO-WHITENING-START",
        evidence: Evidence::Keeps(whitening_start),
    },
    ContractCheck {
        id: "CHK-RADIO-WHITENING-START-NEG",
        obligation: "OB-RADIO-WHITENING-START",
        evidence: Evidence::Refuses(whitening_start, Wrong::WhiteningBeginsTurnedRound),
    },
    ContractCheck {
        id: "CHK-RADIO-WHITENING-ONE-POS",
        obligation: "OB-RADIO-WHITENING-ONE",
        evidence: Evidence::Keeps(whitening_one),
    },
    ContractCheck {
        id: "CHK-RADIO-WHITENING-ONE-NEG",
        obligation: "OB-RADIO-WHITENING-ONE",
        evidence: Evidence::Refuses(whitening_one, Wrong::WhiteningCanBeZero),
    },
    ContractCheck {
        id: "CHK-RADIO-CRC-POS",
        obligation: "OB-RADIO-CRC",
        evidence: Evidence::Keeps(crc),
    },
    ContractCheck {
        id: "CHK-RADIO-CRC-NEG",
        obligation: "OB-RADIO-CRC",
        evidence: Evidence::Refuses(crc, Wrong::CrcBeginsWithZero),
    },
    ContractCheck {
        id: "CHK-RADIO-CRC-LENGTH-POS",
        obligation: "OB-RADIO-CRC-LENGTH",
        evidence: Evidence::Keeps(crc_length),
    },
    ContractCheck {
        id: "CHK-RADIO-CRC-LENGTH-NEG",
        obligation: "OB-RADIO-CRC-LENGTH",
        evidence: Evidence::Refuses(crc_length, Wrong::CrcHasThreeBytes),
    },
    ContractCheck {
        id: "CHK-RADIO-CRC-ONE-POS",
        obligation: "OB-RADIO-CRC-ONE",
        evidence: Evidence::Keeps(crc_one),
    },
    ContractCheck {
        id: "CHK-RADIO-CRC-ONE-NEG",
        obligation: "OB-RADIO-CRC-ONE",
        evidence: Evidence::Refuses(crc_one, Wrong::LowestTermCanBeMissing),
    },
    ContractCheck {
        id: "CHK-RADIO-CRC-SKIP-POS",
        obligation: "OB-RADIO-CRC-SKIP",
        evidence: Evidence::Keeps(crc_skip),
    },
    ContractCheck {
        id: "CHK-RADIO-CRC-SKIP-NEG",
        obligation: "OB-RADIO-CRC-SKIP",
        evidence: Evidence::Refuses(crc_skip, Wrong::CrcAlwaysHasTheAddress),
    },
    ContractCheck {
        id: "CHK-RADIO-CRC-SKIP-OTHER-POS",
        obligation: "OB-RADIO-CRC-SKIP-OTHER",
        evidence: Evidence::Keeps(crc_skip_other),
    },
    ContractCheck {
        id: "CHK-RADIO-CRC-SKIP-OTHER-NEG",
        obligation: "OB-RADIO-CRC-SKIP-OTHER",
        evidence: Evidence::Refuses(crc_skip_other, Wrong::ThreeSkipsNothing),
    },
    ContractCheck {
        id: "CHK-RADIO-CRC-RESULT-POS",
        obligation: "OB-RADIO-CRC-RESULT",
        evidence: Evidence::Keeps(crc_result),
    },
    ContractCheck {
        id: "CHK-RADIO-CRC-RESULT-NEG",
        obligation: "OB-RADIO-CRC-RESULT",
        evidence: Evidence::Refuses(crc_result, Wrong::EveryPacketIsRight),
    },
    ContractCheck {
        id: "CHK-RADIO-RXCRC-POS",
        obligation: "OB-RADIO-RXCRC",
        evidence: Evidence::Keeps(rxcrc),
    },
    ContractCheck {
        id: "CHK-RADIO-RXCRC-NEG",
        obligation: "OB-RADIO-RXCRC",
        evidence: Evidence::Refuses(rxcrc, Wrong::RxcrcIsTheOwnOne),
    },
    ContractCheck {
        id: "CHK-RADIO-CRC-NONE-POS",
        obligation: "OB-RADIO-CRC-NONE",
        evidence: Evidence::Keeps(crc_none),
    },
    ContractCheck {
        id: "CHK-RADIO-CRC-NONE-NEG",
        obligation: "OB-RADIO-CRC-NONE",
        evidence: Evidence::Refuses(crc_none, Wrong::NoCrcIsAnError),
    },
    ContractCheck {
        id: "CHK-RADIO-EVENT-ADDRESS-POS",
        obligation: "OB-RADIO-EVENT-ADDRESS",
        evidence: Evidence::Keeps(event_address),
    },
    ContractCheck {
        id: "CHK-RADIO-EVENT-ADDRESS-NEG",
        obligation: "OB-RADIO-EVENT-ADDRESS",
        evidence: Evidence::Refuses(event_address, Wrong::AddressComesEarly),
    },
    ContractCheck {
        id: "CHK-RADIO-EVENT-PAYLOAD-POS",
        obligation: "OB-RADIO-EVENT-PAYLOAD",
        evidence: Evidence::Keeps(event_payload),
    },
    ContractCheck {
        id: "CHK-RADIO-EVENT-PAYLOAD-NEG",
        obligation: "OB-RADIO-EVENT-PAYLOAD",
        evidence: Evidence::Refuses(event_payload, Wrong::EmptyPayloadIsSilent),
    },
    ContractCheck {
        id: "CHK-RADIO-EVENT-END-POS",
        obligation: "OB-RADIO-EVENT-END",
        evidence: Evidence::Keeps(event_end),
    },
    ContractCheck {
        id: "CHK-RADIO-EVENT-END-NEG",
        obligation: "OB-RADIO-EVENT-END",
        evidence: Evidence::Refuses(event_end, Wrong::EndComesWithThePayload),
    },
    ContractCheck {
        id: "CHK-RADIO-EVENT-PHYEND-POS",
        obligation: "OB-RADIO-EVENT-PHYEND",
        evidence: Evidence::Keeps(event_phyend),
    },
    ContractCheck {
        id: "CHK-RADIO-EVENT-PHYEND-NEG",
        obligation: "OB-RADIO-EVENT-PHYEND",
        evidence: Evidence::Refuses(event_phyend, Wrong::PhyendIsSilent),
    },
    ContractCheck {
        id: "CHK-RADIO-POINTER-POS",
        obligation: "OB-RADIO-POINTER",
        evidence: Evidence::Keeps(pointer),
    },
    ContractCheck {
        id: "CHK-RADIO-POINTER-NEG",
        obligation: "OB-RADIO-POINTER",
        evidence: Evidence::Refuses(pointer, Wrong::PointerIsLive),
    },
    ContractCheck {
        id: "CHK-RADIO-CONFIG-WHEN-POS",
        obligation: "OB-RADIO-CONFIG-WHEN",
        evidence: Evidence::Keeps(config_when),
    },
    ContractCheck {
        id: "CHK-RADIO-CONFIG-WHEN-NEG",
        obligation: "OB-RADIO-CONFIG-WHEN",
        evidence: Evidence::Refuses(config_when, Wrong::FormatIsLive),
    },
    ContractCheck {
        id: "CHK-RADIO-LOST-POS",
        obligation: "OB-RADIO-LOST",
        evidence: Evidence::Keeps(lost),
    },
    ContractCheck {
        id: "CHK-RADIO-LOST-NEG",
        obligation: "OB-RADIO-LOST",
        evidence: Evidence::Refuses(lost, Wrong::LostPacketIsForgotten),
    },
    ContractCheck {
        id: "CHK-RADIO-TIFS-POS",
        obligation: "OB-RADIO-TIFS",
        evidence: Evidence::Keeps(tifs),
    },
    ContractCheck {
        id: "CHK-RADIO-TIFS-NEG",
        obligation: "OB-RADIO-TIFS",
        evidence: Evidence::Refuses(tifs, Wrong::SpacingIsIgnored),
    },
    ContractCheck {
        id: "CHK-RADIO-TIFS-ONLY-POS",
        obligation: "OB-RADIO-TIFS-ONLY",
        evidence: Evidence::Keeps(tifs_only),
    },
    ContractCheck {
        id: "CHK-RADIO-TIFS-ONLY-NEG",
        obligation: "OB-RADIO-TIFS-ONLY",
        evidence: Evidence::Refuses(tifs_only, Wrong::SpacingIsAlwaysThere),
    },
    ContractCheck {
        id: "CHK-RADIO-TIFS-SHORT-POS",
        obligation: "OB-RADIO-TIFS-SHORT",
        evidence: Evidence::Keeps(tifs_short),
    },
    ContractCheck {
        id: "CHK-RADIO-TIFS-SHORT-NEG",
        obligation: "OB-RADIO-TIFS-SHORT",
        evidence: Evidence::Refuses(tifs_short, Wrong::ShortSpacingIsDoubled),
    },
    ContractCheck {
        id: "CHK-RADIO-RSSI-POS",
        obligation: "OB-RADIO-RSSI",
        evidence: Evidence::Keeps(rssi),
    },
    ContractCheck {
        id: "CHK-RADIO-RSSI-NEG",
        obligation: "OB-RADIO-RSSI",
        evidence: Evidence::Refuses(rssi, Wrong::SampleIsTurnedRound),
    },
    ContractCheck {
        id: "CHK-RADIO-RSSI-TIME-POS",
        obligation: "OB-RADIO-RSSI-TIME",
        evidence: Evidence::Keeps(rssi_time),
    },
    ContractCheck {
        id: "CHK-RADIO-RSSI-TIME-NEG",
        obligation: "OB-RADIO-RSSI-TIME",
        evidence: Evidence::Refuses(rssi_time, Wrong::SampleTakesAMicrosecond),
    },
    ContractCheck {
        id: "CHK-RADIO-RSSI-SETTLE-POS",
        obligation: "OB-RADIO-RSSI-SETTLE",
        evidence: Evidence::Keeps(rssi_settle),
    },
    ContractCheck {
        id: "CHK-RADIO-RSSI-SETTLE-NEG",
        obligation: "OB-RADIO-RSSI-SETTLE",
        evidence: Evidence::Refuses(rssi_settle, Wrong::SampleIsLate),
    },
    ContractCheck {
        id: "CHK-RADIO-RSSI-OTHER-POS",
        obligation: "OB-RADIO-RSSI-OTHER",
        evidence: Evidence::Keeps(rssi_other),
    },
    ContractCheck {
        id: "CHK-RADIO-RSSI-OTHER-NEG",
        obligation: "OB-RADIO-RSSI-OTHER",
        evidence: Evidence::Refuses(rssi_other, Wrong::SilenceIsStrong),
    },
    ContractCheck {
        id: "CHK-RADIO-RSSISTOP-POS",
        obligation: "OB-RADIO-RSSISTOP",
        evidence: Evidence::Keeps(rssistop),
    },
    ContractCheck {
        id: "CHK-RADIO-RSSISTOP-NEG",
        obligation: "OB-RADIO-RSSISTOP",
        evidence: Evidence::Refuses(rssistop, Wrong::MeasurementCannotStop),
    },
    ContractCheck {
        id: "CHK-RADIO-COUNTER-POS",
        obligation: "OB-RADIO-COUNTER",
        evidence: Evidence::Keeps(counter),
    },
    ContractCheck {
        id: "CHK-RADIO-COUNTER-NEG",
        obligation: "OB-RADIO-COUNTER",
        evidence: Evidence::Refuses(counter, Wrong::CounterIsOneBehind),
    },
    ContractCheck {
        id: "CHK-RADIO-COUNTER-ON-POS",
        obligation: "OB-RADIO-COUNTER-ON",
        evidence: Evidence::Keeps(counter_on),
    },
    ContractCheck {
        id: "CHK-RADIO-COUNTER-ON-NEG",
        obligation: "OB-RADIO-COUNTER-ON",
        evidence: Evidence::Refuses(counter_on, Wrong::CounterStopsAtTheMatch),
    },
    ContractCheck {
        id: "CHK-RADIO-COUNTER-END-POS",
        obligation: "OB-RADIO-COUNTER-END",
        evidence: Evidence::Keeps(counter_end),
    },
    ContractCheck {
        id: "CHK-RADIO-COUNTER-END-NEG",
        obligation: "OB-RADIO-COUNTER-END",
        evidence: Evidence::Refuses(counter_end, Wrong::CounterCannotStop),
    },
    ContractCheck {
        id: "CHK-RADIO-COUNTER-EARLY-POS",
        obligation: "OB-RADIO-COUNTER-EARLY",
        evidence: Evidence::Keeps(counter_early),
    },
    ContractCheck {
        id: "CHK-RADIO-COUNTER-EARLY-NEG",
        obligation: "OB-RADIO-COUNTER-EARLY",
        evidence: Evidence::Refuses(counter_early, Wrong::CounterWaitsForTheAddress),
    },
    ContractCheck {
        id: "CHK-RADIO-DEVICE-POS",
        obligation: "OB-RADIO-DEVICE",
        evidence: Evidence::Keeps(device),
    },
    ContractCheck {
        id: "CHK-RADIO-DEVICE-NEG",
        obligation: "OB-RADIO-DEVICE",
        evidence: Evidence::Refuses(device, Wrong::SortDoesNotCount),
    },
    ContractCheck {
        id: "CHK-RADIO-DEVICE-EVENTS-POS",
        obligation: "OB-RADIO-DEVICE-EVENTS",
        evidence: Evidence::Keeps(device_events),
    },
    ContractCheck {
        id: "CHK-RADIO-DEVICE-EVENTS-NEG",
        obligation: "OB-RADIO-DEVICE-EVENTS",
        evidence: Evidence::Refuses(device_events, Wrong::MissIsSilent),
    },
    ContractCheck {
        id: "CHK-RADIO-DEVICE-WHEN-POS",
        obligation: "OB-RADIO-DEVICE-WHEN",
        evidence: Evidence::Keeps(device_when),
    },
    ContractCheck {
        id: "CHK-RADIO-DEVICE-WHEN-NEG",
        obligation: "OB-RADIO-DEVICE-WHEN",
        evidence: Evidence::Refuses(device_when, Wrong::DeviceComesWithTheEnd),
    },
    ContractCheck {
        id: "CHK-RADIO-DEVICE-NONE-POS",
        obligation: "OB-RADIO-DEVICE-NONE",
        evidence: Evidence::Keeps(device_none),
    },
    ContractCheck {
        id: "CHK-RADIO-DEVICE-NONE-NEG",
        obligation: "OB-RADIO-DEVICE-NONE",
        evidence: Evidence::Refuses(device_none, Wrong::EmptyListIsAMiss),
    },
    ContractCheck {
        id: "CHK-RADIO-DEVICE-SHORT-POS",
        obligation: "OB-RADIO-DEVICE-SHORT",
        evidence: Evidence::Keeps(device_short),
    },
    ContractCheck {
        id: "CHK-RADIO-DEVICE-SHORT-NEG",
        obligation: "OB-RADIO-DEVICE-SHORT",
        evidence: Evidence::Refuses(device_short, Wrong::ShortPayloadIsAMiss),
    },
    ContractCheck {
        id: "CHK-RADIO-DEVICE-ENDIAN-POS",
        obligation: "OB-RADIO-DEVICE-ENDIAN",
        evidence: Evidence::Keeps(device_endian),
    },
    ContractCheck {
        id: "CHK-RADIO-DEVICE-ENDIAN-NEG",
        obligation: "OB-RADIO-DEVICE-ENDIAN",
        evidence: Evidence::Refuses(device_endian, Wrong::BigEndianIsCompared),
    },
    ContractCheck {
        id: "CHK-RADIO-FETCH-WHEN-POS",
        obligation: "OB-RADIO-FETCH-WHEN",
        evidence: Evidence::Keeps(fetch_when),
    },
    ContractCheck {
        id: "CHK-RADIO-FETCH-WHEN-NEG",
        obligation: "OB-RADIO-FETCH-WHEN",
        evidence: Evidence::Refuses(fetch_when, Wrong::FetchesAllAtOnce),
    },
    ContractCheck {
        id: "CHK-RADIO-STORE-WHEN-POS",
        obligation: "OB-RADIO-STORE-WHEN",
        evidence: Evidence::Keeps(store_when),
    },
    ContractCheck {
        id: "CHK-RADIO-STORE-WHEN-NEG",
        obligation: "OB-RADIO-STORE-WHEN",
        evidence: Evidence::Refuses(store_when, Wrong::StoresAtTheEnd),
    },
    ContractCheck {
        id: "CHK-RADIO-RESET-POS",
        obligation: "OB-RADIO-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-RADIO-RESET-NEG",
        obligation: "OB-RADIO-RESET",
        evidence: Evidence::Refuses(reset, Wrong::ResetKeepsTheFrequency),
    },
    ContractCheck {
        id: "CHK-RADIO-OUTSIDE-POS",
        obligation: "OB-RADIO-OUTSIDE",
        evidence: Evidence::Keeps(outside),
    },
    ContractCheck {
        id: "CHK-RADIO-OUTSIDE-NEG",
        obligation: "OB-RADIO-OUTSIDE",
        evidence: Evidence::Refuses(outside, Wrong::OutsideWrapsAround),
    },
];

/// Cycles of the fast ramp-up, of the other one, and of a bit at 1 Mbps.
const FAST: u64 = 640;
const SLOW: u64 = 2240;
const BIT: u64 = 16;
/// Bits of the preamble and of the address in most examinations.
const HEAD: u64 = 8 + 40;
/// What the memory has where nothing was stored.
const BEFORE: u8 = 0x55;
/// `PCNF1` in most examinations: a payload of up to 32 bytes, and a base of 4.
const MORE: u32 = 0x4_0020;
/// `S0` with a byte and `LENGTH` with 8 bits.
const SIZES: u32 = 0x108;

/// The registers of most examinations: Nordic's 1 Mbps, one byte of a CRC, and the fast ramp-up, with ones between packets.
fn usual(changes: &[(u64, u32)]) -> Registers {
    let mut registers: Registers = KEPT.iter().map(|(at, _, value)| (*at, *value)).collect();
    registers.extend([
        (PCNF0, SIZES),
        (PCNF1, MORE),
        (BASE0, 0x1234_56A5),
        (BASE1, 0x89BE_D6C2),
        (PREFIX0, 0x0437_7EC5),
        (PREFIX1, 0x5AA1_0FF0),
        (RXADDRESSES, 1),
        (CRCCNF, 1),
        (CRCPOLY, 0x107),
        (CRCINIT, 0xFF),
        (DATAWHITEIV, 0x65),
        (PACKETPTR, RAM),
        (MODECNF0, 1),
    ]);
    registers.extend(changes.iter().copied());
    registers
}

impl Port {
    /// A radio with these registers, and with the bytes of a packet in its memory.
    fn with(wrong: Option<Wrong>, registers: &Registers, bytes: &[u8]) -> Result<Self, String> {
        let mut port = Self::fresh(wrong);
        for (offset, data) in registers {
            port.writes(*offset, *data)?;
        }
        port.block.memory.bytes[..bytes.len()].copy_from_slice(bytes);
        Ok(port)
    }

    /// The same with the usual registers.
    fn started(wrong: Option<Wrong>) -> Self {
        Self::with(wrong, &usual(&[]), &[0x81, 2, 0x0F, 0xC3])
            .expect("the registers can be written")
    }

    fn runs(&mut self, task: u32) -> Result<(), String> {
        self.writes(4 * u64::from(task), 1)
    }

    /// The radio is turned on and becomes ready.
    fn turns_on(&mut self, task: u32) -> Result<(), String> {
        self.runs(task)?;
        self.until(READY, SLOW + 1, "the ramp-up")?;
        self.forgets();
        Ok(())
    }

    fn forgets(&mut self) {
        (0..32).for_each(|event| self.block.clears(event));
    }

    fn kept(&self) -> u32 {
        self.block.radio.signals.kept()
    }

    /// Exactly these events have happened since the last look.
    fn has(&mut self, events: &[u32], why: &str) -> Result<(), String> {
        let wanted = events.iter().fold(0, |all, event| all | 1 << event);
        let kept = self.kept();
        self.forgets();
        held(kept == wanted, || {
            format!("{why}: the events {kept:#x}, not {wanted:#x}")
        })
    }

    /// Cycles until this event happens.
    fn until(&mut self, event: u32, most: u64, why: &str) -> Result<u64, String> {
        for cycle in 0..=most {
            if self.kept() >> event & 1 == 1 {
                return Ok(cycle);
            }
            self.block.advance(1);
        }
        Err(format!(
            "{why}: event {event} has not happened after {most} cycles"
        ))
    }

    fn state(&mut self, wanted: u32, why: &str) -> Result<(), String> {
        self.reads(STATE, wanted, why)
    }

    /// The bits that go into the air until the packet is over, or until so many cycles have passed.
    fn bits(&mut self, most: u64) -> Vec<bool> {
        let mut levels = Vec::new();
        for _ in 0..most {
            if self.kept() >> END & 1 == 1 {
                break;
            }
            let signal = self.block.sends().filter(|signal| signal.begins);
            levels.extend(signal.and_then(|signal| signal.level));
            self.block.advance(1);
        }
        levels
    }

    /// The signal of a transmitter that fits to the settings of this radio.
    fn signal(&self, dbm: i8) -> Signal {
        let tuned = &self.block.radio.tuned;
        let (way, bit) = tuned.mode.unwrap_or((Way::Nordic, 16));
        Signal {
            megahertz: tuned.megahertz,
            way,
            bit,
            dbm,
            level: None,
            begins: false,
        }
    }

    /// These bits arrive.
    fn arrive(&mut self, levels: &[bool]) {
        for level in levels {
            let signal = Signal {
                level: Some(*level),
                begins: true,
                ..self.signal(-50)
            };
            self.block.hears(Some(signal));
            self.block.advance(signal.bit.into());
        }
        self.block.hears(None);
    }

    /// The memory begins with these bytes, and nothing was stored behind them.
    fn stored(&self, bytes: &[u8], why: &str) -> Result<(), String> {
        let found = &self.block.memory.bytes[..=bytes.len()];
        let is_right = found[..bytes.len()] == *bytes && found[bytes.len()] == BEFORE;
        held(is_right, || format!("{why}: {found:x?}, not {bytes:x?}"))
    }
}

/// A packet with these registers and bytes goes out as the second account has it.
fn sends(wrong: Option<Wrong>, changes: &[(u64, u32)], bytes: &[u8]) -> Result<Port, String> {
    let registers = usual(changes);
    let mut memory = bytes.to_vec();
    memory.resize(wrong::SIZE, BEFORE);
    let wanted = Bits::new(&registers, &memory).levels(&registers);
    let mut port = Port::with(wrong, &registers, bytes)?;
    port.turns_on(TXEN)?;
    port.runs(START)?;
    let found = port.bits(BIT * 600);
    held(found == wanted, || {
        let place = found
            .iter()
            .zip(&wanted)
            .position(|(one, other)| one != other);
        format!(
            "{changes:x?}: {} bits, not {}, and bit {place:?} is another",
            found.len(),
            wanted.len()
        )
    })?;
    Ok(port)
}

/// The bits of a packet with these registers and bytes.
fn levels(registers: &Registers, bytes: &[u8]) -> Vec<bool> {
    let mut memory = bytes.to_vec();
    memory.resize(wrong::SIZE, 0);
    Bits::new(registers, &memory).levels(registers)
}

/// A receiver with these registers that searches for a packet.
fn searches(wrong: Option<Wrong>, registers: &Registers) -> Result<Port, String> {
    let mut port = Port::with(wrong, registers, &[])?;
    port.turns_on(RXEN)?;
    port.runs(START)?;
    Ok(port)
}

/// A packet as the second account has it arrives, and the memory has its bytes.
fn receives(wrong: Option<Wrong>, changes: &[(u64, u32)], bytes: &[u8]) -> Result<Port, String> {
    let registers = usual(changes);
    let mut port = searches(wrong, &registers)?;
    port.arrive(&levels(&registers, bytes));
    let kept = port.kept();
    let wanted = 1 << END | 1 << CRCOK;
    held(kept & (wanted | 1 << CRCERROR) == wanted, || {
        format!("{changes:x?}: the events are {kept:#x}")
    })?;
    port.stored(bytes, "what has come")?;
    Ok(port)
}

/// Both of it.
fn both(wrong: Option<Wrong>, changes: &[(u64, u32)], bytes: &[u8]) -> Result<(), String> {
    sends(wrong, changes, bytes)?;
    receives(wrong, changes, bytes)?;
    Ok(())
}

fn task(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).starts_a_task()
}

/// The choice: nothing starts.
fn task_other(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).starts_nothing_by_another_value()
}

/// The choice: 0.
fn task_read(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).reads_nothing_of_a_task()
}

fn event(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).keeps_an_event()
}

/// The choice: nothing changes.
fn event_other(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).ignores_another_value_for_an_event()
}

fn event_again(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).passes_on_every_event()
}

fn interrupt(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).requests_its_interrupt()
}

/// The choice: the request ends with the store.
fn interrupt_end(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).ends_its_interrupt_at_once()
}

fn enable(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).enables_single_interrupts()
}

fn enable_read(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).reads_what_is_enabled()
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
    let mut port = Port::fresh(wrong);
    let own = KEPT.iter().filter(|(at, ..)| *at != POWER);
    let places: Vec<(u64, u32)> = own
        .zip(1_u32..)
        .map(|((at, mask, _), n)| (*at, (n * 0x0101_0101) & mask))
        .collect();
    for (offset, data) in &places {
        port.writes(*offset, *data)?;
    }
    for (offset, data) in &places {
        let fixed = if *offset == DATAWHITEIV { 0x40 } else { 0 };
        port.reads(
            *offset,
            data | fixed,
            "each register is where the table says",
        )?;
    }
    held(port.block.radio.value(BASE0) == places[6].1, || {
        "address 0 has another base".to_owned()
    })?;
    for offset in [
        CRCSTATUS, RXMATCH, RXCRC, DAI, PDUSTAT, 0x44C, 0x458, RSSISAMPLE, STATE, 0x668, 0x958,
    ] {
        port.reads(offset, 0, "nothing has come")?;
    }
    Ok(())
}

fn shortcut(wrong: Option<Wrong>) -> Result<(), String> {
    Port::fresh(wrong)
        .takes_its_shortcuts(|odd, task| std::mem::take(&mut odd.tasks) >> task & 1 == 1)
}

fn power(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.turns_on(TXEN)?;
    port.writes(INTENSET, 1 << END)?;
    port.runs(START)?;
    port.block.advance(HEAD * BIT);
    port.writes(POWER, 0)?;
    port.state(0, "without power")?;
    held(port.block.sends().is_none(), || {
        "it sends without power".to_owned()
    })?;
    port.writes(POWER, 1)?;
    port.has(&[], "the events are forgotten")?;
    port.reads(INTENSET, 0, "and so are the interrupts")?;
    for (offset, _, value) in &KEPT {
        port.reads(*offset, *value, "as after a reset")?;
    }
    port.state(0, "it is off")
}

/// The choice is that they do nothing.
fn power_off(wrong: Option<Wrong>) -> Result<(), String> {
    for task in [TXEN, RXEN, DISABLE, RSSISTART] {
        let mut port = Port::started(wrong);
        port.writes(POWER, 0)?;
        port.runs(task)?;
        port.block.advance(SLOW + 1);
        port.has(&[], "it has no power")?;
        port.state(0, "it has no power")?;
    }
    Ok(())
}

fn state(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.state(0, "after a reset")?;
    for (task, states) in [(TXEN, [9, 10, 11]), (RXEN, [1, 2, 3])] {
        port.runs(task)?;
        port.state(states[0], "it ramps up")?;
        port.block.advance(FAST - 1);
        port.state(states[0], "it still ramps up")?;
        port.block.advance(1);
        port.state(states[1], "it is idle")?;
        port.runs(START)?;
        port.state(states[2], "it works")?;
        port.runs(DISABLE)?;
        port.state(if task == TXEN { 12 } else { 0 }, "it is turned off")?;
        port.block.advance(6 * BIT);
        port.state(0, "it is off")?;
    }
    Ok(())
}

fn txen(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.turns_on(TXEN)?;
    held(port.block.sends().is_some(), || "no transmitter".to_owned())?;
    port.runs(START)?;
    let bits = port.bits(HEAD * BIT).len() as u64;
    held(bits == HEAD, || format!("{bits} bits go out"))
}

fn rxen(wrong: Option<Wrong>) -> Result<(), String> {
    receives(wrong, &[], &[0x81, 2, 0x0F, 0xC3])?;
    Ok(())
}

fn txen_idle(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.turns_on(RXEN)?;
    port.runs(TXEN)?;
    port.state(9, "it becomes a transmitter")?;
    let time = port.until(TXREADY, SLOW, "it is ready")?;
    held(time == FAST, || format!("it takes {time} cycles"))
}

fn ready(wrong: Option<Wrong>) -> Result<(), String> {
    for (task, event) in [(TXEN, TXREADY), (RXEN, RXREADY)] {
        let mut port = Port::started(wrong);
        port.runs(task)?;
        port.block.advance(FAST - 1);
        port.has(&[], "it is not ready yet")?;
        port.block.advance(1);
        port.has(&[READY, event], "it is ready")?;
    }
    Ok(())
}

fn ramp_time(wrong: Option<Wrong>) -> Result<(), String> {
    for (fast, wanted) in [(0, SLOW), (1, FAST)] {
        for task in [TXEN, RXEN] {
            let mut port = Port::with(wrong, &usual(&[(MODECNF0, fast)]), &[])?;
            port.runs(task)?;
            let time = port.until(READY, SLOW + 1, "the ramp-up")?;
            held(time == wanted, || {
                format!("task {task}, RU {fast}: {time} cycles")
            })?;
        }
    }
    Ok(())
}

fn start(wrong: Option<Wrong>) -> Result<(), String> {
    let bytes = [0x81, 2, 0x0F, 0xC3];
    let wanted = levels(&usual(&[]), &bytes);
    let mut port = sends(wrong, &[], &bytes)?;
    port.forgets();
    port.block.advance(100);
    port.runs(START)?;
    let found = port.bits(BIT * 600);
    held(found == wanted, || {
        format!("{} bits of a second packet", found.len())
    })?;
    let mut port = receives(wrong, &[], &bytes)?;
    port.forgets();
    port.runs(START)?;
    port.arrive(&wanted);
    port.has(
        &[ADDRESS, PAYLOAD, PHYEND, END, CRCOK],
        "a second packet comes",
    )
}

/// The choice is that there is none.
fn first_bit(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.turns_on(TXEN)?;
    port.runs(START)?;
    let signal = port.block.sends();
    let is_there = signal.is_some_and(|signal| signal.begins && signal.level == Some(true));
    held(is_there, || format!("{signal:?} comes first"))
}

/// The choice is that it does nothing.
fn state_other(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(START)?;
    port.runs(STOP)?;
    port.state(0, "it is off")?;
    port.runs(TXEN)?;
    for task in [START, STOP, RXEN, TXEN] {
        port.runs(task)?;
    }
    port.block.advance(FAST);
    port.has(&[READY, TXREADY], "the ramp-up goes on")?;
    port.state(10, "it is idle, and no packet has begun")?;
    for task in [RXEN, TXEN, STOP] {
        port.runs(task)?;
        port.state(10, "it stays idle")?;
    }
    port.runs(DISABLE)?;
    for task in [RXEN, TXEN, START, STOP, DISABLE] {
        port.runs(task)?;
        port.state(12, "it is turned off")?;
    }
    port.block.advance(6 * BIT);
    port.has(&[DISABLED], "it is off")?;
    port.block.advance(100);
    port.state(0, "it stays off")
}

fn stop(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.turns_on(TXEN)?;
    port.runs(START)?;
    port.block.advance(HEAD * BIT + 5);
    port.runs(STOP)?;
    port.state(10, "the packet is stopped")?;
    let bits = port.bits(1_000).len();
    held(bits == 0, || format!("{bits} bits more"))?;
    let mut port = searches(wrong, &usual(&[]))?;
    port.runs(STOP)?;
    port.state(2, "the search is stopped")?;
    port.arrive(&levels(&usual(&[]), &[1, 1, 1]));
    port.has(&[], "nobody listens")?;
    port.stored(&[], "nobody listens")
}

/// The choice is that it is lost, and that no event tells of it.
fn stop_when(wrong: Option<Wrong>) -> Result<(), String> {
    for task in [TXEN, RXEN] {
        let mut port = Port::started(wrong);
        port.turns_on(task)?;
        port.runs(START)?;
        port.block.advance(100);
        port.runs(STOP)?;
        port.has(&[], "at once")?;
        port.block.advance(4_000);
        port.has(&[], "later")?;
    }
    Ok(())
}

fn disable(wrong: Option<Wrong>) -> Result<(), String> {
    for task in [TXEN, RXEN] {
        for phase in 0..3 {
            let mut port = Port::started(wrong);
            port.runs(task)?;
            port.block.advance(if phase == 0 { 100 } else { FAST });
            if phase == 2 {
                port.runs(START)?;
                port.block.advance(100);
            }
            port.forgets();
            port.runs(DISABLE)?;
            port.block.advance(6 * BIT);
            port.has(&[DISABLED], &format!("task {task}, phase {phase}"))?;
            port.state(0, "it is off")?;
        }
    }
    Ok(())
}

fn disable_time(wrong: Option<Wrong>) -> Result<(), String> {
    for (mode, task, wanted) in [
        (0, TXEN, 96),
        (3, TXEN, 96),
        (1, TXEN, 64),
        (4, TXEN, 64),
        (0, RXEN, 0),
        (4, RXEN, 0),
    ] {
        let mut port = Port::with(wrong, &usual(&[(MODE, mode)]), &[])?;
        port.turns_on(task)?;
        port.runs(DISABLE)?;
        let time = port.until(DISABLED, 200, "it is turned off")?;
        held(time == wanted, || {
            format!("mode {mode}, task {task}: {time} cycles")
        })?;
    }
    Ok(())
}

/// The choice is that it happens at once.
fn disable_idle(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(DISABLE)?;
    port.has(&[DISABLED], "it was off")
}

fn between(wrong: Option<Wrong>) -> Result<(), String> {
    for (setting, wanted) in [(0, Some(true)), (1, Some(false)), (2, None)] {
        let mut port = sends(wrong, &[(MODECNF0, setting << 8 | 1)], &[1, 0])?;
        for time in ["behind the packet", "while it is turned off"] {
            let signal = port.block.sends();
            let level = signal.map(|signal| (signal.level, signal.begins));
            held(level == Some((wanted, false)), || {
                format!("{time}, DTX {setting}: {signal:?}")
            })?;
            port.runs(DISABLE)?;
        }
        port.block.advance(6 * BIT);
        held(port.block.sends().is_none(), || {
            "it is off and sends".to_owned()
        })?;
    }
    Ok(())
}

/// The choice is that it sends nothing.
fn ramp_sends(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(TXEN)?;
    for _ in 0..FAST {
        let signal = port.block.sends();
        held(signal.is_none(), || format!("{signal:?}"))?;
        port.block.advance(1);
    }
    held(port.block.sends().is_some(), || {
        "it is ready and silent".to_owned()
    })
}

/// The frequency and the strength of a transmitter with these registers.
fn tuned(wrong: Option<Wrong>, changes: &[(u64, u32)]) -> Result<(u32, i8), String> {
    let mut port = Port::with(wrong, &usual(changes), &[])?;
    port.turns_on(TXEN)?;
    let signal = port.block.sends().ok_or("it sends nothing")?;
    Ok((signal.megahertz, signal.dbm))
}

fn frequency(wrong: Option<Wrong>) -> Result<(), String> {
    for (data, wanted) in [
        (0, 2400),
        (2, 2402),
        (80, 2480),
        (100, 2500),
        (0x100, 2360),
        (0x164, 2460),
    ] {
        let (found, _) = tuned(wrong, &[(FREQUENCY, data)])?;
        held(found == wanted, || format!("{data:#x}: {found} MHz"))?;
    }
    let mut port = searches(wrong, &usual(&[]))?;
    let bits = levels(&usual(&[]), &[1, 0]);
    let near = Signal {
        megahertz: 2403,
        ..port.signal(-10)
    };
    for level in &bits {
        port.block.hears(Some(Signal {
            level: Some(*level),
            begins: true,
            ..near
        }));
        port.block.advance(BIT);
    }
    port.has(&[], "a packet on another frequency")
}

/// The choice is that they go on in steps of 1 MHz.
fn frequency_other(wrong: Option<Wrong>) -> Result<(), String> {
    for (data, wanted) in [(101, 2501), (127, 2527), (0x17F, 2487)] {
        let (found, _) = tuned(wrong, &[(FREQUENCY, data)])?;
        held(found == wanted, || format!("{data:#x}: {found} MHz"))?;
    }
    Ok(())
}

/// The choice is that it does not.
fn frequency_when(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.turns_on(TXEN)?;
    port.writes(FREQUENCY, 50)?;
    port.writes(TXPOWER, 8)?;
    for wanted in [(2402, 0), (2450, 8)] {
        let signal = port.block.sends().ok_or("it sends nothing")?;
        let found = (signal.megahertz, signal.dbm);
        held(found == wanted, || format!("{found:?}, not {wanted:?}"))?;
        port.runs(DISABLE)?;
        port.block.advance(6 * BIT);
        port.turns_on(TXEN)?;
    }
    Ok(())
}

fn txpower(wrong: Option<Wrong>) -> Result<(), String> {
    for (data, wanted) in [(8, 8), (2, 2), (0, 0), (0xFC, -4), (0xEC, -20), (0xD8, -40)] {
        let (_, found) = tuned(wrong, &[(TXPOWER, data)])?;
        held(found == wanted, || format!("{data:#x}: {found} dBm"))?;
    }
    Ok(())
}

/// The choice is that each of them is the number of dBm that it says.
fn txpower_other(wrong: Option<Wrong>) -> Result<(), String> {
    for (data, wanted) in [(1, 1), (0x7F, 127), (0xFF, -1), (0x80, -128)] {
        let (_, found) = tuned(wrong, &[(TXPOWER, data)])?;
        held(found == wanted, || format!("{data:#x}: {found} dBm"))?;
    }
    Ok(())
}

const MODES: [(u32, Way, u32); 4] = [
    (0, Way::Nordic, 16),
    (1, Way::Nordic, 8),
    (3, Way::Bluetooth, 16),
    (4, Way::Bluetooth, 8),
];

fn mode(wrong: Option<Wrong>) -> Result<(), String> {
    for (mode, way, bit) in MODES {
        let mut port = Port::with(wrong, &usual(&[(MODE, mode)]), &[1, 0])?;
        port.turns_on(TXEN)?;
        port.runs(START)?;
        let signal = port.block.sends().ok_or("it sends nothing")?;
        let time = port.until(ADDRESS, 1_000, "the address")?;
        let found = (signal.way, signal.bit, time);
        held(found == (way, bit, HEAD * u64::from(bit)), || {
            format!("mode {mode}: {found:?}")
        })?;
        both(wrong, &[(MODE, mode)], &[0x81, 2, 0x0F, 0xC3])?;
    }
    Ok(())
}

fn mode_when(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.runs(TXEN)?;
    port.writes(MODE, 4)?;
    port.block.advance(FAST);
    port.forgets();
    for wanted in [(Way::Nordic, 16), (Way::Bluetooth, 8)] {
        port.runs(START)?;
        let signal = port.block.sends().ok_or("it sends nothing")?;
        let found = (signal.way, signal.bit);
        held(found == wanted, || format!("{found:?}, not {wanted:?}"))?;
        port.runs(DISABLE)?;
        port.block.advance(6 * BIT);
        port.turns_on(TXEN)?;
    }
    Ok(())
}

/// The choice is that nothing begins, and that it is counted.
fn mode_other(wrong: Option<Wrong>) -> Result<(), String> {
    for mode in [2, 5, 6, 7, 10, 14, 15] {
        for (task, idle) in [(TXEN, 10), (RXEN, 2)] {
            let mut port = Port::with(wrong, &usual(&[(MODE, mode)]), &[1, 0])?;
            port.turns_on(task)?;
            port.runs(START)?;
            port.state(idle, "nothing has begun")?;
            let missed = port.block.radio.missed();
            held(missed == 1, || {
                format!("mode {mode}: {missed} starts are counted")
            })?;
        }
    }
    Ok(())
}

/// The choice is that it is not heard.
fn mode_pair(wrong: Option<Wrong>) -> Result<(), String> {
    let registers = usual(&[]);
    for (_, way, bit) in &MODES[1..] {
        let mut port = searches(wrong, &registers)?;
        for level in levels(&registers, &[1, 0]) {
            let signal = Signal {
                way: *way,
                bit: *bit,
                level: Some(level),
                begins: true,
                ..port.signal(-20)
            };
            port.block.hears(Some(signal));
            port.block.advance(u64::from(*bit));
        }
        port.has(&[], &format!("{way:?}, {bit} cycles"))?;
    }
    Ok(())
}

fn preamble(wrong: Option<Wrong>) -> Result<(), String> {
    for (base, first) in [(0x1234_56A5, 0x55), (0x1234_56A4, 0xAA)] {
        let mut port = Port::with(wrong, &usual(&[(BASE0, base)]), &[1, 0])?;
        port.turns_on(TXEN)?;
        port.runs(START)?;
        let mut bits = port.bits(8 * BIT);
        bits.reverse();
        let found = number(&bits);
        held(found == first, || {
            format!("{base:#x}: the preamble is {found:#x}")
        })?;
    }
    Ok(())
}

fn preamble_long(wrong: Option<Wrong>) -> Result<(), String> {
    for base in [0x1234_56A5, 0x1234_56A4] {
        both(
            wrong,
            &[(PCNF0, SIZES | 1 << 24), (MODE, 4), (BASE0, base)],
            &[0x81, 1, 0x0F],
        )?;
    }
    Ok(())
}

/// The choice is 8 bits.
fn preamble_other(wrong: Option<Wrong>) -> Result<(), String> {
    for size in [2, 3] {
        both(wrong, &[(PCNF0, SIZES | size << 24)], &[0x81, 1, 0x0F])?;
    }
    Ok(())
}

/// The choice is that it does.
fn preamble_received(wrong: Option<Wrong>) -> Result<(), String> {
    let registers = usual(&[]);
    let mut port = searches(wrong, &registers)?;
    let mut bits = levels(&registers, &[0x81, 1, 0x0F]);
    bits[..8].fill(true);
    port.arrive(&bits);
    port.has(
        &[ADDRESS, PAYLOAD, PHYEND, END, CRCOK],
        "a preamble of ones",
    )
}

fn address(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with(
        wrong,
        &usual(&[(BASE0, 0x8000_0301), (PREFIX0, 0x0F)]),
        &[1, 0],
    )?;
    port.turns_on(TXEN)?;
    port.runs(START)?;
    let bits = port.bits(HEAD * BIT);
    let found: String = bits[8..]
        .iter()
        .map(|bit| if *bit { '1' } else { '0' })
        .collect();
    let wanted = concat!("10000000", "11000000", "00000000", "00000001", "11110000");
    held(found == wanted, || format!("the address is {found}"))?;
    receives(wrong, &[(BASE0, 0x8000_0301), (PREFIX0, 0x0F)], &[1, 0])?;
    Ok(())
}

fn balen(wrong: Option<Wrong>) -> Result<(), String> {
    for size in [2, 3, 4] {
        both(wrong, &[(PCNF1, 0x20 | size << 16)], &[0x81, 1, 0x0F])?;
    }
    Ok(())
}

/// The choice is the nearest one of the three.
fn balen_other(wrong: Option<Wrong>) -> Result<(), String> {
    for size in [0, 1, 5, 6, 7] {
        both(wrong, &[(PCNF1, 0x20 | size << 16)], &[0x81, 1, 0x0F])?;
    }
    Ok(())
}

fn logical(wrong: Option<Wrong>) -> Result<(), String> {
    for n in 0..8 {
        both(
            wrong,
            &[(TXADDRESS, n), (RXADDRESSES, 1 << n)],
            &[0x81, 1, 0x0F],
        )?;
    }
    Ok(())
}

fn txaddress(wrong: Option<Wrong>) -> Result<(), String> {
    for n in 0..8 {
        sends(wrong, &[(TXADDRESS, n)], &[0x81, 1, 0x0F])?;
    }
    Ok(())
}

fn rxaddresses(wrong: Option<Wrong>) -> Result<(), String> {
    for n in 0..8 {
        receives(
            wrong,
            &[(TXADDRESS, n), (RXADDRESSES, 1 << n | 0x81)],
            &[0x81, 1, 0x0F],
        )?;
        let registers = usual(&[(TXADDRESS, n), (RXADDRESSES, 0xFF ^ 1 << n)]);
        let mut port = searches(wrong, &registers)?;
        port.arrive(&levels(&registers, &[0x81, 1, 0x0F]));
        port.has(&[], &format!("address {n} is not enabled"))?;
    }
    Ok(())
}

fn rxmatch(wrong: Option<Wrong>) -> Result<(), String> {
    for n in [3, 7, 0, 4] {
        let mut port = receives(
            wrong,
            &[(TXADDRESS, n), (RXADDRESSES, 0xFF)],
            &[0x81, 1, 0x0F],
        )?;
        port.reads(RXMATCH, n, "the number of the address")?;
    }
    Ok(())
}

/// The choice is the lowest one.
fn several_addresses(wrong: Option<Wrong>) -> Result<(), String> {
    let changes = [
        (PREFIX0, 0x3333_00C5),
        (PREFIX1, 0x0033_0000),
        (TXADDRESS, 3),
        (RXADDRESSES, 0xFC),
    ];
    let mut port = receives(wrong, &changes, &[0x81, 1, 0x0F])?;
    port.reads(RXMATCH, 2, "addresses 2, 3 and 6 are the same")
}

fn fields(wrong: Option<Wrong>) -> Result<(), String> {
    for (length, s1) in [(5, 3), (8, 8), (3, 1), (6, 2)] {
        let sizes = 1 << 8 | length | s1 << 16;
        both(wrong, &[(PCNF0, sizes)], &[0x81, 2, 1, 0x0F, 0xC3])?;
        // The other bits of the two bytes do not go out.
        let high = |size: u32| (0xFF_u32 << size) as u8;
        sends(
            wrong,
            &[(PCNF0, sizes)],
            &[0x81, high(length) | 2, high(s1) | 1, 0x0F, 0xC3],
        )?;
    }
    Ok(())
}

fn fields_memory(wrong: Option<Wrong>) -> Result<(), String> {
    both(wrong, &[(PCNF0, 0x4_0108)], &[0x81, 2, 9, 0x0F, 0xC3])?;
    both(wrong, &[(PCNF0, 0x108)], &[0x81, 2, 0x0F, 0xC3])?;
    both(wrong, &[(PCNF0, 0x8)], &[2, 0x0F, 0xC3])?;
    both(wrong, &[(PCNF0, 0), (PCNF1, MORE | 2 << 8)], &[0x0F, 0xC3])
}

fn s1incl(wrong: Option<Wrong>) -> Result<(), String> {
    both(wrong, &[(PCNF0, 0x10_0108)], &[0x81, 2, BEFORE, 0x0F, 0xC3])?;
    both(wrong, &[(PCNF0, 0x14_0108)], &[0x81, 2, 9, 0x0F, 0xC3])
}

/// The choice is that it keeps what it had.
fn s1_empty(wrong: Option<Wrong>) -> Result<(), String> {
    receives(wrong, &[(PCNF0, 0x10_0108)], &[0x81, 2, BEFORE, 0x0F, 0xC3])?;
    Ok(())
}

/// The choice is that the low one is the first.
fn fields_long(wrong: Option<Wrong>) -> Result<(), String> {
    both(wrong, &[(PCNF0, 0x9)], &[2, 0, 0x0F, 0xC3])?;
    both(wrong, &[(PCNF0, 0xB_000C)], &[2, 0, 0x34, 5, 0x0F, 0xC3])?;
    let mut long = vec![0x03, 1];
    long.resize(34, 0x99);
    both(wrong, &[(PCNF0, 0x9)], &long)
}

fn payload(wrong: Option<Wrong>) -> Result<(), String> {
    for size in [0_u8, 1, 7, 32] {
        let mut bytes = vec![0x81, size];
        bytes.extend((0..size).map(|n| n.wrapping_mul(0x35) ^ 0x92));
        both(wrong, &[], &bytes)?;
    }
    Ok(())
}

fn statlen(wrong: Option<Wrong>) -> Result<(), String> {
    both(wrong, &[(PCNF1, MORE | 3 << 8)], &[0x81, 1, 1, 2, 3, 4])?;
    both(wrong, &[(PCNF1, MORE | 1 << 8)], &[0x81, 0, 9])
}

fn maxlen(wrong: Option<Wrong>) -> Result<(), String> {
    let changes = [(PCNF1, 0x4_0003 | 1 << 8)];
    both(wrong, &changes, &[0x81, 9, 1, 2, 3])?;
    both(wrong, &changes, &[0x81, 3, 1, 2, 3])?;
    both(wrong, &changes, &[0x81, 1, 1, 2])?;
    both(wrong, &[(PCNF1, 0x4_0000)], &[0x81, 9])
}

fn pdustat(wrong: Option<Wrong>) -> Result<(), String> {
    for (length, wanted) in [(3, 0), (4, 1), (2, 0), (255, 1)] {
        let bytes = [0x81, length, 1, 2, 3];
        let count = 2 + usize::from(length.min(3));
        let mut port = receives(wrong, &[(PCNF1, 0x4_0003)], &bytes[..count])?;
        port.reads(PDUSTAT, wanted, &format!("LENGTH is {length}"))?;
    }
    Ok(())
}

fn crcinc(wrong: Option<Wrong>) -> Result<(), String> {
    for size in [1, 2, 3] {
        let changes = [(PCNF0, SIZES | 1 << 26), (CRCCNF, size)];
        both(wrong, &changes, &[0x81, 2 + size as u8, 0x0F, 0xC3])?;
        both(wrong, &changes, &[0x81, size as u8])?;
    }
    Ok(())
}

/// The choice is that there is no payload.
fn crc_short(wrong: Option<Wrong>) -> Result<(), String> {
    both(wrong, &[(PCNF0, SIZES | 1 << 26), (CRCCNF, 3)], &[0x81, 1])?;
    both(wrong, &[(PCNF0, SIZES | 1 << 26), (CRCCNF, 2)], &[0x81, 0])
}

fn endian(wrong: Option<Wrong>) -> Result<(), String> {
    both(
        wrong,
        &[(PCNF0, 0x3_0106), (PCNF1, MORE | 1 << 24)],
        &[0x81, 2, 3, 0x0F, 0xC1],
    )?;
    both(wrong, &[(PCNF0, 0x3_0106)], &[0x81, 2, 3, 0x0F, 0xC1])?;
    both(
        wrong,
        &[(PCNF0, 0x3_0109), (PCNF1, MORE | 1 << 24)],
        &[0x81, 2, 0, 3, 0x0F, 0xC1],
    )
}

const WHITE: (u64, u32) = (PCNF1, MORE | 1 << 25);

fn whitening(wrong: Option<Wrong>) -> Result<(), String> {
    // What goes out for zeros is the output of the shift register. These are the bits that Bluetooth's specification has for channel 37.
    let registers = [
        (PCNF0, 0),
        (PCNF1, WHITE.1 | 2 << 8),
        (CRCCNF, 0),
        (DATAWHITEIV, 37),
    ];
    let mut port = Port::with(wrong, &usual(&registers), &[0, 0])?;
    port.turns_on(TXEN)?;
    port.runs(START)?;
    let bits = port.bits(BIT * 600);
    let found: String = bits[HEAD as usize..]
        .iter()
        .map(|bit| if *bit { '1' } else { '0' })
        .collect();
    held(found == "1011000101001011", || {
        format!("zeros go out as {found}")
    })?;
    both(wrong, &[WHITE], &[0x81, 6, 0, 0, 0xFF, 0xFF, 0x0F, 0xC1])
}

fn whitening_start(wrong: Option<Wrong>) -> Result<(), String> {
    for first in [0x41, 0x65, 0x66, 0x67, 0x4B] {
        both(wrong, &[WHITE, (DATAWHITEIV, first)], &[0x81, 2, 0, 0])?;
    }
    Ok(())
}

fn whitening_one(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (data, wanted) in [(0, 0x40), (0x25, 0x65), (0x7F, 0x7F)] {
        port.writes(DATAWHITEIV, data)?;
        port.reads(DATAWHITEIV, wanted, "bit 6 is 1")?;
    }
    both(wrong, &[WHITE, (DATAWHITEIV, 0x25)], &[0x81, 2, 0, 0])
}

fn crc(wrong: Option<Wrong>) -> Result<(), String> {
    for (size, polynomial, first) in [
        (1, 0x107, 0xFF),
        (2, 0x1021, 0xFFFF),
        (3, 0x65B, 0x55_5555),
        (3, 0x86_4CFB, 1),
    ] {
        let changes = [(CRCCNF, size), (CRCPOLY, polynomial), (CRCINIT, first)];
        both(wrong, &changes, &[0x81, 2, 0x0F, 0xC3])?;
    }
    Ok(())
}

fn crc_length(wrong: Option<Wrong>) -> Result<(), String> {
    for size in 0..4 {
        both(
            wrong,
            &[(CRCCNF, size), (CRCPOLY, 0x5B)],
            &[0x81, 2, 0x0F, 0xC3],
        )?;
    }
    Ok(())
}

fn crc_one(wrong: Option<Wrong>) -> Result<(), String> {
    both(wrong, &[(CRCPOLY, 0x106)], &[0x81, 2, 0x0F, 0xC3])
}

fn crc_skip(wrong: Option<Wrong>) -> Result<(), String> {
    for (skip, polynomial) in [(1, 0x107), (2, 0x107), (1, 0x65B), (2, 0x1021)] {
        let changes = [
            (PCNF0, 0x4_0108),
            (CRCCNF, 2 | skip << 8),
            (CRCPOLY, polynomial),
        ];
        both(wrong, &changes, &[0x81, 2, 9, 0x0F, 0xC3])?;
    }
    Ok(())
}

/// The choice is that it is like 1.
fn crc_skip_other(wrong: Option<Wrong>) -> Result<(), String> {
    both(
        wrong,
        &[(CRCCNF, 0x302), (CRCPOLY, 0x1021)],
        &[0x81, 2, 0x0F, 0xC3],
    )
}

/// A packet arrives of which this bit was turned round.
fn receives_a_wrong_one(wrong: Option<Wrong>, bit: usize) -> Result<(Port, u32), String> {
    let registers = usual(&[(CRCCNF, 2), (CRCPOLY, 0x1021)]);
    let mut port = searches(wrong, &registers)?;
    let mut bits = levels(&registers, &[0x81, 2, 0x0F, 0xC3]);
    bits[bit] ^= true;
    port.arrive(&bits);
    Ok((port, number(&bits[bits.len() - 16..])))
}

fn crc_result(wrong: Option<Wrong>) -> Result<(), String> {
    for (bit, is_right) in [(0, true), (48, false), (70, false), (95, false)] {
        let (mut port, _) = receives_a_wrong_one(wrong, bit)?;
        let event = if is_right { CRCOK } else { CRCERROR };
        port.has(
            &[ADDRESS, PAYLOAD, PHYEND, END, event],
            &format!("bit {bit} is wrong"),
        )?;
        port.reads(CRCSTATUS, is_right.into(), "the CRC is right")?;
    }
    Ok(())
}

fn rxcrc(wrong: Option<Wrong>) -> Result<(), String> {
    for bit in [0, 70, 85] {
        let (mut port, crc) = receives_a_wrong_one(wrong, bit)?;
        port.reads(RXCRC, crc, &format!("bit {bit} is wrong"))?;
    }
    Ok(())
}

/// The choice is that `CRCOK` happens.
fn crc_none(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = receives(wrong, &[(CRCCNF, 0)], &[0x81, 2, 0x0F, 0xC3])?;
    port.has(&[ADDRESS, PAYLOAD, PHYEND, END, CRCOK], "it has no CRC")?;
    port.reads(CRCSTATUS, 1, "it has no CRC")
}

/// Cycles from the start of a packet to an event, for a payload of so many bytes.
fn time(wrong: Option<Wrong>, event: u32, size: u8) -> Result<u64, String> {
    let mut port = Port::with(wrong, &usual(&[]), &[0x81, size, 1, 2, 3])?;
    port.turns_on(TXEN)?;
    port.runs(START)?;
    port.until(event, 10_000, "a packet goes out")
}

/// The bits of a packet that have come when an event happens.
fn bits_until(wrong: Option<Wrong>, event: u32, size: u8) -> Result<u64, String> {
    let registers = usual(&[]);
    let mut port = searches(wrong, &registers)?;
    for (n, level) in levels(&registers, &[0x81, size, 1, 2, 3])
        .into_iter()
        .enumerate()
    {
        port.arrive(&[level]);
        if port.kept() >> event & 1 == 1 {
            return Ok(n as u64 + 1);
        }
    }
    Err(format!("event {event} has not happened"))
}

/// The event happens on both sides behind so many bits.
fn comes(wrong: Option<Wrong>, event: u32, size: u8, wanted: u64) -> Result<(), String> {
    let found = [
        time(wrong, event, size)?,
        bits_until(wrong, event, size)? * BIT,
    ];
    held(found == [wanted * BIT; 2], || {
        format!("{size} bytes: it happens after {found:?} cycles")
    })
}

fn event_address(wrong: Option<Wrong>) -> Result<(), String> {
    comes(wrong, ADDRESS, 3, HEAD)
}

fn event_payload(wrong: Option<Wrong>) -> Result<(), String> {
    comes(wrong, PAYLOAD, 3, HEAD + 16 + 24)?;
    comes(wrong, PAYLOAD, 0, HEAD + 16)
}

fn event_end(wrong: Option<Wrong>) -> Result<(), String> {
    comes(wrong, END, 3, HEAD + 16 + 24 + 8)?;
    comes(wrong, END, 0, HEAD + 16 + 8)?;
    sends(wrong, &[], &[1, 0])?.state(10, "the transmitter is idle")?;
    receives(wrong, &[], &[1, 0])?.state(2, "the receiver is idle")
}

fn event_phyend(wrong: Option<Wrong>) -> Result<(), String> {
    comes(wrong, PHYEND, 3, HEAD + 16 + 24 + 8)?;
    comes(wrong, PHYEND, 0, HEAD + 16 + 8)
}

fn pointer(wrong: Option<Wrong>) -> Result<(), String> {
    let registers = usual(&[]);
    let bytes = [0x81, 2, 0x0F, 0xC3, 0x42, 1, 0x77];
    let mut port = Port::with(wrong, &registers, &bytes)?;
    port.turns_on(TXEN)?;
    for (next, packet) in [(RAM + 4, &bytes[..4]), (RAM, &bytes[4..])] {
        port.runs(START)?;
        port.writes(PACKETPTR, next)?;
        let found = port.bits(BIT * 600);
        held(found == levels(&registers, packet), || {
            format!("{packet:x?} does not go out")
        })?;
        port.forgets();
    }
    let mut port = searches(wrong, &registers)?;
    port.writes(PACKETPTR, RAM + 100)?;
    port.arrive(&levels(&registers, &bytes[..4]));
    port.stored(
        &bytes[..4],
        "the pointer has another value for the next one",
    )
}

/// The choice is that they count from the next start on.
fn config_when(wrong: Option<Wrong>) -> Result<(), String> {
    let bytes = [0x81, 2, 0x0F, 0xC3];
    let mut port = Port::with(wrong, &usual(&[]), &bytes)?;
    port.turns_on(TXEN)?;
    for changes in [&[][..], &[WHITE]] {
        port.runs(START)?;
        port.block.advance(BIT);
        port.writes(WHITE.0, WHITE.1)?;
        let mut found = vec![true];
        found.extend(port.bits(BIT * 600));
        held(found == levels(&usual(changes), &bytes), || {
            format!("{changes:x?}: another packet")
        })?;
        port.forgets();
    }
    Ok(())
}

/// The choice is that it goes on, and takes each bit that is missing for a 0.
fn lost(wrong: Option<Wrong>) -> Result<(), String> {
    let registers = usual(&[]);
    let mut port = searches(wrong, &registers)?;
    let bits = levels(&registers, &[0x81, 2, 0xFF, 0xFF]);
    port.arrive(&bits[..68]);
    port.block.advance((bits.len() as u64 - 68) * BIT - 1);
    port.has(&[ADDRESS, PAYLOAD], "the packet goes on")?;
    port.block.advance(1);
    port.has(&[PHYEND, END, CRCERROR], "it is over in time")?;
    port.stored(&[0x81, 2, 0x0F, 0], "the bits that are missing are 0")
}

const TURNS: u32 = END_DISABLE | DISABLED_TXEN;

/// Cycles from the end of a packet to the moment in which the radio is ready for the next one.
fn turnaround(
    wrong: Option<Wrong>,
    changes: &[(u64, u32)],
    shorts: u32,
    sender: bool,
) -> Result<u64, String> {
    let registers = usual(changes);
    let mut port = if sender {
        let mut port = Port::with(wrong, &registers, &[1, 0])?;
        port.turns_on(TXEN)?;
        port.runs(START)?;
        port
    } else {
        searches(wrong, &registers)?
    };
    port.writes(SHORTS, shorts)?;
    if sender {
        port.until(END, 5_000, "the packet goes out")?;
    } else {
        port.arrive(&levels(&registers, &[1, 0]));
    }
    if shorts & END_DISABLE == 0 {
        port.runs(DISABLE)?;
    }
    let mut waited = 0;
    if shorts & (DISABLED_TXEN | DISABLED_RXEN) == 0 {
        waited = port.until(DISABLED, 200, "it is turned off")?;
        port.runs(TXEN)?;
    }
    Ok(waited + port.until(READY, 20_000, "the turnaround")?)
}

fn tifs(wrong: Option<Wrong>) -> Result<(), String> {
    for time in [150, 151, 700] {
        for shorts in [TURNS, END_DISABLE | DISABLED_RXEN] {
            for sender in [false, true] {
                let found = turnaround(wrong, &[(TIFS, time), (MODECNF0, 0)], shorts, sender)?;
                held(found == u64::from(time) * BIT, || {
                    format!("TIFS {time}, {shorts:#x}: {found} cycles")
                })?;
            }
        }
    }
    Ok(())
}

fn tifs_only(wrong: Option<Wrong>) -> Result<(), String> {
    for (fast, shorts, wanted) in [
        (0, 0, SLOW),
        (0, END_DISABLE, SLOW),
        (0, DISABLED_TXEN, SLOW),
        (1, TURNS, FAST),
    ] {
        let found = turnaround(wrong, &[(TIFS, 300), (MODECNF0, fast)], shorts, false)?;
        held(found == wanted, || {
            format!("RU {fast}, {shorts:#x}: {found} cycles")
        })?;
    }
    Ok(())
}

/// The choice is that the next packet comes as soon as it can.
fn tifs_short(wrong: Option<Wrong>) -> Result<(), String> {
    for (time, sender, wanted) in [(100, false, SLOW), (1, false, SLOW), (145, true, SLOW + 96)] {
        let found = turnaround(wrong, &[(TIFS, time), (MODECNF0, 0)], TURNS, sender)?;
        held(found == wanted, || format!("TIFS {time}: {found} cycles"))?;
    }
    Ok(())
}

/// A sample while a signal of this strength is there for so many cycles.
fn sample(wrong: Option<Wrong>, dbm: i8, cycles: u64) -> Result<Port, String> {
    let mut port = searches(wrong, &usual(&[]))?;
    port.block.hears(Some(port.signal(dbm)));
    port.block.advance(cycles);
    port.runs(RSSISTART)?;
    Ok(port)
}

fn rssi(wrong: Option<Wrong>) -> Result<(), String> {
    for (dbm, wanted) in [(-50, 50), (-90, 90), (-1, 1), (-127, 127), (4, 0)] {
        let mut port = sample(wrong, dbm, 1_000)?;
        port.until(RSSIEND, 100, "a sample")?;
        port.has(&[RSSIEND], "a sample is there")?;
        port.reads(RSSISAMPLE, wanted, &format!("{dbm} dBm"))?;
    }
    Ok(())
}

fn rssi_time(wrong: Option<Wrong>) -> Result<(), String> {
    let time = sample(wrong, -50, 1_000)?.until(RSSIEND, 100, "a sample")?;
    held(time == 4, || format!("a sample takes {time} cycles"))
}

/// The choice is that it is that of the new signal.
fn rssi_settle(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = sample(wrong, -50, 0)?;
    port.until(RSSIEND, 100, "a sample")?;
    port.reads(RSSISAMPLE, 50, "the signal is new")
}

/// The choice is 127, the weakest one.
fn rssi_other(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = searches(wrong, &usual(&[]))?;
    port.block.advance(1_000);
    for why in ["there is no signal", "the receiver is idle", "it is off"] {
        port.runs(RSSISTART)?;
        port.block.advance(4);
        port.has(&[RSSIEND], why)?;
        port.reads(RSSISAMPLE, 127, why)?;
        port.block.hears(Some(port.signal(-30)));
        port.runs(if why == "there is no signal" {
            STOP
        } else {
            DISABLE
        })?;
        port.block.advance(1_000);
        port.forgets();
    }
    Ok(())
}

fn rssistop(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = sample(wrong, -50, 1_000)?;
    port.block.advance(3);
    port.runs(RSSISTOP)?;
    port.block.advance(100);
    port.has(&[], "it was stopped")?;
    port.reads(RSSISAMPLE, 0, "it was stopped")
}

/// A shortcut starts the counter at the end of the address.
const COUNTS: u32 = 1 << 6;

/// A transmitter with a long packet whose address is over.
fn counts(wrong: Option<Wrong>, count: u32) -> Result<Port, String> {
    let mut port = Port::with(wrong, &usual(&[(BCC, count)]), &[0x81, 20])?;
    port.turns_on(TXEN)?;
    port.writes(SHORTS, COUNTS)?;
    port.runs(START)?;
    port.block.advance(HEAD * BIT);
    port.has(&[ADDRESS], "the address is over")?;
    Ok(port)
}

fn counter(wrong: Option<Wrong>) -> Result<(), String> {
    for count in [1, 12, 40] {
        let time = counts(wrong, count)?.until(BCMATCH, 2_000, "so many bits")?;
        held(time == u64::from(count) * BIT, || {
            format!("{count} bits: {time} cycles")
        })?;
    }
    let registers = usual(&[(BCC, 12)]);
    let mut port = searches(wrong, &registers)?;
    port.writes(SHORTS, COUNTS)?;
    let bits = levels(&registers, &[0x81, 1, 9]);
    port.arrive(&bits[..HEAD as usize + 11]);
    port.has(&[ADDRESS], "11 bits have come")?;
    port.arrive(&bits[HEAD as usize + 11..HEAD as usize + 12]);
    port.has(&[BCMATCH], "12 bits have come")
}

fn counter_on(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = counts(wrong, 12)?;
    port.block.advance(12 * BIT);
    port.has(&[BCMATCH], "12 bits")?;
    port.writes(BCC, 28)?;
    port.block.advance(16 * BIT - 1);
    port.has(&[], "not 28 yet")?;
    port.block.advance(1);
    port.has(&[BCMATCH], "28 bits")
}

fn counter_end(wrong: Option<Wrong>) -> Result<(), String> {
    for task in [BCSTOP, STOP, DISABLE, END] {
        let mut port = counts(wrong, 100)?;
        if task == END {
            port.writes(BCC, 200)?;
            port.until(END, 5_000, "the packet is over")?;
        } else {
            port.block.advance(50 * BIT);
            port.runs(task)?;
        }
        if task == DISABLE {
            port.block.advance(6 * BIT);
            port.turns_on(TXEN)?;
        }
        port.forgets();
        port.writes(SHORTS, 0)?;
        port.writes(BCC, 60)?;
        port.runs(START)?;
        port.block.advance(HEAD * BIT);
        let kept = port.kept();
        held(kept >> BCMATCH & 1 == 0, || {
            format!("task {task}: it still counts")
        })?;
        port.runs(BCSTART)?;
        let time = port.until(BCMATCH, 2_000, "it begins again")?;
        held(time == 60 * BIT, || {
            format!("task {task}: 60 bits after {time} cycles")
        })?;
    }
    Ok(())
}

/// The choice is that the counter begins there.
fn counter_early(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with(wrong, &usual(&[(BCC, 10)]), &[0x81, 20])?;
    port.turns_on(TXEN)?;
    port.runs(START)?;
    port.runs(BCSTART)?;
    let time = port.until(BCMATCH, 5_000, "ten bits")?;
    held(time == 10 * BIT, || format!("ten bits after {time} cycles"))
}

/// The address of a device, as a payload and in its registers.
const DEVICES: [(u64, u32); 2] = [(DAB + 12, 0x4433_2211), (DAP + 12, 0x6655)];
const NAME: [u8; 8] = [0x81, 6, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66];

/// A packet with this `S0` and this payload comes to a receiver with this list.
fn device_with(wrong: Option<Wrong>, list: u32, sort: u8, bytes: &[u8]) -> Result<Port, String> {
    let mut changes = DEVICES.to_vec();
    changes.push((DACNF, list));
    let mut bytes = bytes.to_vec();
    bytes[0] = sort;
    receives(wrong, &changes, &bytes)
}

fn device(wrong: Option<Wrong>) -> Result<(), String> {
    for (list, sort, is_match) in [
        (0x008, 0x81, true),
        (0x808, 0x81, false),
        (0x808, 0xC1, true),
        (0x008, 0x40, false),
        (0xF7F7, 0x81, false),
        (0x0FF, 0x81, true),
    ] {
        let port = device_with(wrong, list, sort, &NAME)?;
        let kept = port.kept();
        let found = (kept >> DEVMATCH & 1 == 1, kept >> DEVMISS & 1 == 1);
        held(found == (is_match, !is_match), || {
            format!("{list:#x}, {sort:#x}: {found:?}")
        })?;
    }
    for place in 2..8 {
        let mut other = NAME;
        other[place] ^= 0x10;
        let kept = device_with(wrong, 8, 0x81, &other)?.kept();
        held(kept >> DEVMATCH & 1 == 0, || {
            format!("byte {place} is another one")
        })?;
    }
    Ok(())
}

fn device_events(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = device_with(wrong, 0xFF, 0x81, &NAME)?;
    port.has(
        &[ADDRESS, PAYLOAD, PHYEND, END, CRCOK, DEVMATCH],
        "it is in the list",
    )?;
    port.reads(DAI, 3, "its number")?;
    let mut port = device_with(wrong, 0xF7, 0x81, &NAME)?;
    port.has(
        &[ADDRESS, PAYLOAD, PHYEND, END, CRCOK, DEVMISS],
        "it is not in the list",
    )
}

/// The choice is the 48th bit of the payload.
fn device_when(wrong: Option<Wrong>) -> Result<(), String> {
    for (list, event) in [(8, DEVMATCH), (4, DEVMISS)] {
        let registers = usual(&[DEVICES[0], DEVICES[1], (DACNF, list)]);
        let mut port = searches(wrong, &registers)?;
        let bits = levels(&registers, &[&[0x81, 9], &NAME[2..], &[1, 2, 3]].concat());
        let end = HEAD as usize + 16 + 48;
        port.arrive(&bits[..end - 1]);
        port.has(&[ADDRESS], "47 bits")?;
        port.arrive(&bits[end - 1..end]);
        port.has(&[event], "48 bits")?;
    }
    Ok(())
}

/// The choice is that neither of the two events happens.
fn neither(port: &Port, why: &str) -> Result<(), String> {
    let kept = port.kept() & (1 << DEVMATCH | 1 << DEVMISS);
    held(kept == 0, || format!("{why}: the events {kept:#x}"))
}

/// The choice is that it does not.
fn device_none(wrong: Option<Wrong>) -> Result<(), String> {
    neither(&device_with(wrong, 0, 0x81, &NAME)?, "the list is empty")?;
    neither(
        &device_with(wrong, 0xFF00, 0x81, &NAME)?,
        "the list is empty",
    )
}

/// The choice is that neither of them does.
fn device_short(wrong: Option<Wrong>) -> Result<(), String> {
    for size in [0, 5] {
        let mut bytes = NAME[..2 + size].to_vec();
        bytes[1] = size as u8;
        neither(
            &device_with(wrong, 8, 0x81, &bytes)?,
            "the payload is too short",
        )?;
    }
    Ok(())
}

/// The choice is that neither of the two events happens.
fn device_endian(wrong: Option<Wrong>) -> Result<(), String> {
    let changes = [DEVICES[0], DEVICES[1], (DACNF, 8), (PCNF1, MORE | 1 << 24)];
    neither(
        &receives(wrong, &changes, &NAME)?,
        "the highest bit goes first",
    )
}

/// The choice is the beginning of its first bit.
fn fetch_when(wrong: Option<Wrong>) -> Result<(), String> {
    let registers = usual(&[]);
    let mut port = Port::with(wrong, &registers, &[0x81, 3, 1, 2, 3])?;
    port.turns_on(TXEN)?;
    port.runs(START)?;
    // The second byte of the payload begins behind 24 bits.
    let mut found = port.bits((HEAD + 24) * BIT - 1);
    port.block.memory.bytes[3] = 0x77;
    port.block.advance(1);
    port.block.memory.bytes[3..5].copy_from_slice(&[0x99, 0x88]);
    found.extend(port.bits(BIT * 600));
    let wanted = levels(&registers, &[0x81, 3, 1, 0x77, 0x88]);
    held(found == wanted, || "other bytes have gone out".to_owned())
}

/// The choice is the end of its last bit.
fn store_when(wrong: Option<Wrong>) -> Result<(), String> {
    let registers = usual(&[]);
    let mut port = searches(wrong, &registers)?;
    let bytes = [0x81, 2, 0x0F, 0xC3];
    let bits = levels(&registers, &bytes);
    port.arrive(&bits[..HEAD as usize]);
    for n in 0..4 {
        let first = HEAD as usize + 8 * n;
        port.arrive(&bits[first..first + 7]);
        port.stored(&bytes[..n], "one bit is missing")?;
        port.arrive(&bits[first + 7..first + 8]);
        port.stored(&bytes[..=n], "the byte has come")?;
    }
    Ok(())
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::fresh(wrong);
    for (offset, mask, _) in &KEPT {
        port.writes(*offset, mask & 0x5A5A_5A5B)?;
    }
    port.block.reset();
    for (offset, _, value) in &KEPT {
        port.reads(*offset, *value, "after a reset")?;
    }
    for (offset, wanted) in [
        (FREQUENCY, 2),
        (DATAWHITEIV, 0x40),
        (MODECNF0, 0x200),
        (POWER, 1),
        (PCNF0, 0),
        (CRCCNF, 0),
    ] {
        port.reads(offset, wanted, "after a reset")?;
    }
    port.state(0, "after a reset")
}

/// The choice is that a byte is lost, or read as 0, and counted.
fn outside(wrong: Option<Wrong>) -> Result<(), String> {
    let end = RAM + wrong::SIZE as u32;
    let registers = usual(&[(PACKETPTR, end - 3)]);
    let mut port = Port::with(wrong, &registers, &[9, 9, 9])?;
    port.block.memory.bytes[wrong::SIZE - 3..].copy_from_slice(&[0x81, 3, 0x0F]);
    port.turns_on(TXEN)?;
    port.runs(START)?;
    let found = port.bits(BIT * 600);
    held(found == levels(&registers, &[0x81, 3, 0x0F, 0, 0]), || {
        "zeros are missing".to_owned()
    })?;
    let strays = port.block.radio.strays();
    held(strays == 2, || format!("{strays} bytes were counted"))?;
    let mut port = searches(wrong, &registers)?;
    port.arrive(&levels(&registers, &[0x81, 3, 0x0F, 7, 7]));
    port.stored(&[], "nothing goes elsewhere")?;
    let strays = port.block.radio.strays();
    held(strays == 2, || format!("{strays} bytes were counted"))
}

#[test]
fn every_check_of_the_contract_holds() {
    run(CHECKS);
}

#[test]
fn the_registry_is_the_contract() {
    let contract =
        include_str!("../../../../profiles/nrf52833-radio-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
}

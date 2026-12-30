//! The power control's contract checks, realized (`MCU-NRF52833.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::nrf52_bus`] has the rules that all devices of the chip share, and
//! [`wrong`] has the power controls that each break one of the contract's obligations.
//!
//! Where the product specification leaves a point open, the examination holds the model to its own choice, which is
//! not a fact about the chip: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::nrf52_bus::tests::Fault;
use crate::nrf52_bus::{INTENCLR, INTENSET};
use Reset::{Brownout, Lockup, PowerOn, Soft, WakeUp, Watchdog};

mod wrong;
use wrong::{Port, Wrong};

/// Offsets of the registers of two events, and the distance of two parts of the memory.
const WARNED: u64 = 0x108;
const DETECTED: u64 = 0x11C;
const PART: u64 = 0x10;

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-POWER-MAP-POS",
        obligation: "OB-POWER-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-POWER-MAP-NEG",
        obligation: "OB-POWER-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-POWER-TASK-POS",
        obligation: "OB-POWER-TASK",
        evidence: Evidence::Keeps(task),
    },
    ContractCheck {
        id: "CHK-POWER-TASK-NEG",
        obligation: "OB-POWER-TASK",
        evidence: Evidence::Refuses(task, Wrong::Bus(Fault::TasksStandStill)),
    },
    ContractCheck {
        id: "CHK-POWER-TASK-OTHER-POS",
        obligation: "OB-POWER-TASK-OTHER",
        evidence: Evidence::Keeps(task_other),
    },
    ContractCheck {
        id: "CHK-POWER-TASK-OTHER-NEG",
        obligation: "OB-POWER-TASK-OTHER",
        evidence: Evidence::Refuses(task_other, Wrong::Bus(Fault::AnyValueStarts)),
    },
    ContractCheck {
        id: "CHK-POWER-TASK-READ-POS",
        obligation: "OB-POWER-TASK-READ",
        evidence: Evidence::Keeps(task_read),
    },
    ContractCheck {
        id: "CHK-POWER-TASK-READ-NEG",
        obligation: "OB-POWER-TASK-READ",
        evidence: Evidence::Refuses(task_read, Wrong::Bus(Fault::TasksReadOne)),
    },
    ContractCheck {
        id: "CHK-POWER-EVENT-POS",
        obligation: "OB-POWER-EVENT",
        evidence: Evidence::Keeps(event),
    },
    ContractCheck {
        id: "CHK-POWER-EVENT-NEG",
        obligation: "OB-POWER-EVENT",
        evidence: Evidence::Refuses(event, Wrong::Bus(Fault::EventsFade)),
    },
    ContractCheck {
        id: "CHK-POWER-EVENT-OTHER-POS",
        obligation: "OB-POWER-EVENT-OTHER",
        evidence: Evidence::Keeps(event_other),
    },
    ContractCheck {
        id: "CHK-POWER-EVENT-OTHER-NEG",
        obligation: "OB-POWER-EVENT-OTHER",
        evidence: Evidence::Refuses(event_other, Wrong::Bus(Fault::AnyValueClears)),
    },
    ContractCheck {
        id: "CHK-POWER-EVENT-AGAIN-POS",
        obligation: "OB-POWER-EVENT-AGAIN",
        evidence: Evidence::Keeps(event_again),
    },
    ContractCheck {
        id: "CHK-POWER-EVENT-AGAIN-NEG",
        obligation: "OB-POWER-EVENT-AGAIN",
        evidence: Evidence::Refuses(event_again, Wrong::Bus(Fault::KeptEventsAreSilent)),
    },
    ContractCheck {
        id: "CHK-POWER-INTERRUPT-POS",
        obligation: "OB-POWER-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-POWER-INTERRUPT-NEG",
        obligation: "OB-POWER-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::Bus(Fault::EveryEventInterrupts)),
    },
    ContractCheck {
        id: "CHK-POWER-INTERRUPT-END-POS",
        obligation: "OB-POWER-INTERRUPT-END",
        evidence: Evidence::Keeps(interrupt_end),
    },
    ContractCheck {
        id: "CHK-POWER-INTERRUPT-END-NEG",
        obligation: "OB-POWER-INTERRUPT-END",
        evidence: Evidence::Refuses(interrupt_end, Wrong::Bus(Fault::InterruptsLinger)),
    },
    ContractCheck {
        id: "CHK-POWER-ENABLE-POS",
        obligation: "OB-POWER-ENABLE",
        evidence: Evidence::Keeps(enable),
    },
    ContractCheck {
        id: "CHK-POWER-ENABLE-NEG",
        obligation: "OB-POWER-ENABLE",
        evidence: Evidence::Refuses(enable, Wrong::Bus(Fault::SetWritesAll)),
    },
    ContractCheck {
        id: "CHK-POWER-ENABLE-READ-POS",
        obligation: "OB-POWER-ENABLE-READ",
        evidence: Evidence::Keeps(enable_read),
    },
    ContractCheck {
        id: "CHK-POWER-ENABLE-READ-NEG",
        obligation: "OB-POWER-ENABLE-READ",
        evidence: Evidence::Refuses(enable_read, Wrong::Bus(Fault::EnabledReadsZero)),
    },
    ContractCheck {
        id: "CHK-POWER-ACCESS-OTHER-POS",
        obligation: "OB-POWER-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-POWER-ACCESS-OTHER-NEG",
        obligation: "OB-POWER-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-POWER-RESERVED-POS",
        obligation: "OB-POWER-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-POWER-RESERVED-NEG",
        obligation: "OB-POWER-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-POWER-RESERVED-BITS-POS",
        obligation: "OB-POWER-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-POWER-RESERVED-BITS-NEG",
        obligation: "OB-POWER-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-POWER-READ-ONLY-POS",
        obligation: "OB-POWER-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-POWER-READ-ONLY-NEG",
        obligation: "OB-POWER-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-POWER-LATENCY-POS",
        obligation: "OB-POWER-LATENCY",
        evidence: Evidence::Keeps(latency),
    },
    ContractCheck {
        id: "CHK-POWER-LATENCY-NEG",
        obligation: "OB-POWER-LATENCY",
        evidence: Evidence::Refuses(latency, Wrong::AlwaysLowPower),
    },
    ContractCheck {
        id: "CHK-POWER-SLEEP-POS",
        obligation: "OB-POWER-SLEEP",
        evidence: Evidence::Keeps(sleep),
    },
    ContractCheck {
        id: "CHK-POWER-SLEEP-NEG",
        obligation: "OB-POWER-SLEEP",
        evidence: Evidence::Refuses(sleep, Wrong::SleepIsSilent),
    },
    ContractCheck {
        id: "CHK-POWER-WARNS-POS",
        obligation: "OB-POWER-WARNS",
        evidence: Evidence::Keeps(warns),
    },
    ContractCheck {
        id: "CHK-POWER-WARNS-NEG",
        obligation: "OB-POWER-WARNS",
        evidence: Evidence::Refuses(warns, Wrong::NeverWarns),
    },
    ContractCheck {
        id: "CHK-POWER-WARNS-ALREADY-POS",
        obligation: "OB-POWER-WARNS-ALREADY",
        evidence: Evidence::Keeps(warns_already),
    },
    ContractCheck {
        id: "CHK-POWER-WARNS-ALREADY-NEG",
        obligation: "OB-POWER-WARNS-ALREADY",
        evidence: Evidence::Refuses(warns_already, Wrong::OnlyAFallWarns),
    },
    ContractCheck {
        id: "CHK-POWER-WARNS-AGAIN-POS",
        obligation: "OB-POWER-WARNS-AGAIN",
        evidence: Evidence::Keeps(warns_again),
    },
    ContractCheck {
        id: "CHK-POWER-WARNS-AGAIN-NEG",
        obligation: "OB-POWER-WARNS-AGAIN",
        evidence: Evidence::Refuses(warns_again, Wrong::EveryWriteWarns),
    },
    ContractCheck {
        id: "CHK-POWER-THRESHOLD-POS",
        obligation: "OB-POWER-THRESHOLD",
        evidence: Evidence::Keeps(threshold),
    },
    ContractCheck {
        id: "CHK-POWER-THRESHOLD-NEG",
        obligation: "OB-POWER-THRESHOLD",
        evidence: Evidence::Refuses(threshold, Wrong::OneStepHigher),
    },
    ContractCheck {
        id: "CHK-POWER-THRESHOLD-LOW-POS",
        obligation: "OB-POWER-THRESHOLD-LOW",
        evidence: Evidence::Keeps(threshold_low),
    },
    ContractCheck {
        id: "CHK-POWER-THRESHOLD-LOW-NEG",
        obligation: "OB-POWER-THRESHOLD-LOW",
        evidence: Evidence::Refuses(threshold_low, Wrong::LowOnesAreEqual),
    },
    ContractCheck {
        id: "CHK-POWER-THRESHOLD-HIGH-POS",
        obligation: "OB-POWER-THRESHOLD-HIGH",
        evidence: Evidence::Keeps(threshold_high),
    },
    ContractCheck {
        id: "CHK-POWER-THRESHOLD-HIGH-NEG",
        obligation: "OB-POWER-THRESHOLD-HIGH",
        evidence: Evidence::Refuses(threshold_high, Wrong::HighOneNeverCounts),
    },
    ContractCheck {
        id: "CHK-POWER-HYSTERESIS-POS",
        obligation: "OB-POWER-HYSTERESIS",
        evidence: Evidence::Keeps(hysteresis),
    },
    ContractCheck {
        id: "CHK-POWER-HYSTERESIS-NEG",
        obligation: "OB-POWER-HYSTERESIS",
        evidence: Evidence::Refuses(hysteresis, Wrong::NoHysteresis),
    },
    ContractCheck {
        id: "CHK-POWER-LEVELS-POS",
        obligation: "OB-POWER-LEVELS",
        evidence: Evidence::Keeps(levels),
    },
    ContractCheck {
        id: "CHK-POWER-LEVELS-NEG",
        obligation: "OB-POWER-LEVELS",
        evidence: Evidence::Refuses(levels, Wrong::HighestLevels),
    },
    ContractCheck {
        id: "CHK-POWER-FLASH-POS",
        obligation: "OB-POWER-FLASH",
        evidence: Evidence::Keeps(flash),
    },
    ContractCheck {
        id: "CHK-POWER-FLASH-NEG",
        obligation: "OB-POWER-FLASH",
        evidence: Evidence::Refuses(flash, Wrong::FlashStaysOpen),
    },
    ContractCheck {
        id: "CHK-POWER-WATCHES-POS",
        obligation: "OB-POWER-WATCHES",
        evidence: Evidence::Keeps(watches),
    },
    ContractCheck {
        id: "CHK-POWER-WATCHES-NEG",
        obligation: "OB-POWER-WATCHES",
        evidence: Evidence::Refuses(watches, Wrong::AlwaysWatches),
    },
    ContractCheck {
        id: "CHK-POWER-WATCHES-AGAIN-POS",
        obligation: "OB-POWER-WATCHES-AGAIN",
        evidence: Evidence::Keeps(watches_again),
    },
    ContractCheck {
        id: "CHK-POWER-WATCHES-AGAIN-NEG",
        obligation: "OB-POWER-WATCHES-AGAIN",
        evidence: Evidence::Refuses(watches_again, Wrong::ReturnIsSilent),
    },
    ContractCheck {
        id: "CHK-POWER-BROWNOUT-POS",
        obligation: "OB-POWER-BROWNOUT",
        evidence: Evidence::Keeps(brownout),
    },
    ContractCheck {
        id: "CHK-POWER-BROWNOUT-NEG",
        obligation: "OB-POWER-BROWNOUT",
        evidence: Evidence::Refuses(brownout, Wrong::NeverBrownsOut),
    },
    ContractCheck {
        id: "CHK-POWER-MAIN-POS",
        obligation: "OB-POWER-MAIN",
        evidence: Evidence::Keeps(main),
    },
    ContractCheck {
        id: "CHK-POWER-MAIN-NEG",
        obligation: "OB-POWER-MAIN",
        evidence: Evidence::Refuses(main, Wrong::AlwaysNormal),
    },
    ContractCheck {
        id: "CHK-POWER-USB-POS",
        obligation: "OB-POWER-USB",
        evidence: Evidence::Keeps(usb),
    },
    ContractCheck {
        id: "CHK-POWER-USB-NEG",
        obligation: "OB-POWER-USB",
        evidence: Evidence::Refuses(usb, Wrong::RemovalIsSilent),
    },
    ContractCheck {
        id: "CHK-POWER-USB-RESET-POS",
        obligation: "OB-POWER-USB-RESET",
        evidence: Evidence::Keeps(usb_reset),
    },
    ContractCheck {
        id: "CHK-POWER-USB-RESET-NEG",
        obligation: "OB-POWER-USB-RESET",
        evidence: Evidence::Refuses(usb_reset, Wrong::ResetDetects),
    },
    ContractCheck {
        id: "CHK-POWER-USB-READY-POS",
        obligation: "OB-POWER-USB-READY",
        evidence: Evidence::Keeps(usb_ready),
    },
    ContractCheck {
        id: "CHK-POWER-USB-READY-NEG",
        obligation: "OB-POWER-USB-READY",
        evidence: Evidence::Refuses(usb_ready, Wrong::ReadyWithoutADevice),
    },
    ContractCheck {
        id: "CHK-POWER-USB-TIME-POS",
        obligation: "OB-POWER-USB-TIME",
        evidence: Evidence::Keeps(usb_time),
    },
    ContractCheck {
        id: "CHK-POWER-USB-TIME-NEG",
        obligation: "OB-POWER-USB-TIME",
        evidence: Evidence::Refuses(usb_time, Wrong::OneMicrosecondLess),
    },
    ContractCheck {
        id: "CHK-POWER-USB-OFF-POS",
        obligation: "OB-POWER-USB-OFF",
        evidence: Evidence::Keeps(usb_off),
    },
    ContractCheck {
        id: "CHK-POWER-USB-OFF-NEG",
        obligation: "OB-POWER-USB-OFF",
        evidence: Evidence::Refuses(usb_off, Wrong::ReadyStays),
    },
    ContractCheck {
        id: "CHK-POWER-REASON-POS",
        obligation: "OB-POWER-REASON",
        evidence: Evidence::Keeps(reason),
    },
    ContractCheck {
        id: "CHK-POWER-REASON-NEG",
        obligation: "OB-POWER-REASON",
        evidence: Evidence::Refuses(reason, Wrong::ReasonsAreMixedUp),
    },
    ContractCheck {
        id: "CHK-POWER-REASON-ADD-POS",
        obligation: "OB-POWER-REASON-ADD",
        evidence: Evidence::Keeps(reason_add),
    },
    ContractCheck {
        id: "CHK-POWER-REASON-ADD-NEG",
        obligation: "OB-POWER-REASON-ADD",
        evidence: Evidence::Refuses(reason_add, Wrong::LastReasonAlone),
    },
    ContractCheck {
        id: "CHK-POWER-REASON-CLEAR-POS",
        obligation: "OB-POWER-REASON-CLEAR",
        evidence: Evidence::Keeps(reason_clear),
    },
    ContractCheck {
        id: "CHK-POWER-REASON-CLEAR-NEG",
        obligation: "OB-POWER-REASON-CLEAR",
        evidence: Evidence::Refuses(reason_clear, Wrong::WriteReplacesReasons),
    },
    ContractCheck {
        id: "CHK-POWER-REASON-NONE-POS",
        obligation: "OB-POWER-REASON-NONE",
        evidence: Evidence::Keeps(reason_none),
    },
    ContractCheck {
        id: "CHK-POWER-REASON-NONE-NEG",
        obligation: "OB-POWER-REASON-NONE",
        evidence: Evidence::Refuses(reason_none, Wrong::PowerOnKeepsReasons),
    },
    ContractCheck {
        id: "CHK-POWER-RETAINED-POS",
        obligation: "OB-POWER-RETAINED",
        evidence: Evidence::Keeps(retained),
    },
    ContractCheck {
        id: "CHK-POWER-RETAINED-NEG",
        obligation: "OB-POWER-RETAINED",
        evidence: Evidence::Refuses(retained, Wrong::SoftResetClears),
    },
    ContractCheck {
        id: "CHK-POWER-REACHES-POS",
        obligation: "OB-POWER-REACHES",
        evidence: Evidence::Keeps(reaches),
    },
    ContractCheck {
        id: "CHK-POWER-REACHES-NEG",
        obligation: "OB-POWER-REACHES",
        evidence: Evidence::Refuses(reaches, Wrong::ReachesEverything),
    },
    ContractCheck {
        id: "CHK-POWER-OFF-POS",
        obligation: "OB-POWER-OFF",
        evidence: Evidence::Keeps(off),
    },
    ContractCheck {
        id: "CHK-POWER-OFF-NEG",
        obligation: "OB-POWER-OFF",
        evidence: Evidence::Refuses(off, Wrong::NeverOff),
    },
    ContractCheck {
        id: "CHK-POWER-OFF-OTHER-POS",
        obligation: "OB-POWER-OFF-OTHER",
        evidence: Evidence::Keeps(off_other),
    },
    ContractCheck {
        id: "CHK-POWER-OFF-OTHER-NEG",
        obligation: "OB-POWER-OFF-OTHER",
        evidence: Evidence::Refuses(off_other, Wrong::AnyValueTurnsOff),
    },
    ContractCheck {
        id: "CHK-POWER-OFF-READ-POS",
        obligation: "OB-POWER-OFF-READ",
        evidence: Evidence::Keeps(off_read),
    },
    ContractCheck {
        id: "CHK-POWER-OFF-READ-NEG",
        obligation: "OB-POWER-OFF-READ",
        evidence: Evidence::Refuses(off_read, Wrong::OffReadsOne),
    },
    ContractCheck {
        id: "CHK-POWER-OFF-USB-POS",
        obligation: "OB-POWER-OFF-USB",
        evidence: Evidence::Keeps(off_usb),
    },
    ContractCheck {
        id: "CHK-POWER-OFF-USB-NEG",
        obligation: "OB-POWER-OFF-USB",
        evidence: Evidence::Refuses(off_usb, Wrong::CableDoesNotWake),
    },
    ContractCheck {
        id: "CHK-POWER-RAM-POS",
        obligation: "OB-POWER-RAM",
        evidence: Evidence::Keeps(ram),
    },
    ContractCheck {
        id: "CHK-POWER-RAM-NEG",
        obligation: "OB-POWER-RAM",
        evidence: Evidence::Refuses(ram, Wrong::NothingIsKept),
    },
    ContractCheck {
        id: "CHK-POWER-RAM-SET-POS",
        obligation: "OB-POWER-RAM-SET",
        evidence: Evidence::Keeps(ram_set),
    },
    ContractCheck {
        id: "CHK-POWER-RAM-SET-NEG",
        obligation: "OB-POWER-RAM-SET",
        evidence: Evidence::Refuses(ram_set, Wrong::SetReplaces),
    },
    ContractCheck {
        id: "CHK-POWER-RAM-SET-READ-POS",
        obligation: "OB-POWER-RAM-SET-READ",
        evidence: Evidence::Keeps(ram_set_read),
    },
    ContractCheck {
        id: "CHK-POWER-RAM-SET-READ-NEG",
        obligation: "OB-POWER-RAM-SET-READ",
        evidence: Evidence::Refuses(ram_set_read, Wrong::SetReadsZero),
    },
    ContractCheck {
        id: "CHK-POWER-RAM-MISSING-POS",
        obligation: "OB-POWER-RAM-MISSING",
        evidence: Evidence::Keeps(ram_missing),
    },
    ContractCheck {
        id: "CHK-POWER-RAM-MISSING-NEG",
        obligation: "OB-POWER-RAM-MISSING",
        evidence: Evidence::Refuses(ram_missing, Wrong::MissingOnesReadZero),
    },
    ContractCheck {
        id: "CHK-POWER-RAM-TIME-POS",
        obligation: "OB-POWER-RAM-TIME",
        evidence: Evidence::Keeps(ram_time),
    },
    ContractCheck {
        id: "CHK-POWER-RAM-TIME-NEG",
        obligation: "OB-POWER-RAM-TIME",
        evidence: Evidence::Refuses(ram_time, Wrong::ComesALittleLater),
    },
    ContractCheck {
        id: "CHK-POWER-RAMSTATUS-POS",
        obligation: "OB-POWER-RAMSTATUS",
        evidence: Evidence::Keeps(ramstatus),
    },
    ContractCheck {
        id: "CHK-POWER-RAMSTATUS-NEG",
        obligation: "OB-POWER-RAMSTATUS",
        evidence: Evidence::Refuses(ramstatus, Wrong::BothHaveToBeOn),
    },
    ContractCheck {
        id: "CHK-POWER-RAMSTATUS-RESET-POS",
        obligation: "OB-POWER-RAMSTATUS-RESET",
        evidence: Evidence::Keeps(ramstatus_reset),
    },
    ContractCheck {
        id: "CHK-POWER-RAMSTATUS-RESET-NEG",
        obligation: "OB-POWER-RAMSTATUS-RESET",
        evidence: Evidence::Refuses(ramstatus_reset, Wrong::StatusBeginsAtZero),
    },
    ContractCheck {
        id: "CHK-POWER-CONVERTER-POS",
        obligation: "OB-POWER-CONVERTER",
        evidence: Evidence::Keeps(converter),
    },
    ContractCheck {
        id: "CHK-POWER-CONVERTER-NEG",
        obligation: "OB-POWER-CONVERTER",
        evidence: Evidence::Refuses(converter, Wrong::ConverterForgets),
    },
    ContractCheck {
        id: "CHK-POWER-RESET-POS",
        obligation: "OB-POWER-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-POWER-RESET-NEG",
        obligation: "OB-POWER-RESET",
        evidence: Evidence::Refuses(reset, Wrong::SettingsSurvive),
    },
];

/// Every reset, with its bit in `RESETREAS`.
const RESETS: [(Reset, u32); 11] = [
    (PowerOn, 0),
    (Brownout, 0),
    (Reset::Pin, 1),
    (Watchdog, 2),
    (Soft, 4),
    (Lockup, 8),
    (WakeUp(Waker::Pin), 0x1_0000),
    (WakeUp(Waker::Comparator), 0x2_0000),
    (WakeUp(Waker::Debugger), 0x4_0000),
    (WakeUp(Waker::Field), 0x8_0000),
    (WakeUp(Waker::Usb), 0x10_0000),
];

/// `POFCON` for a comparator that is enabled.
fn watch(threshold: u32, high_threshold: u32) -> u32 {
    1 | threshold << 1 | high_threshold << 8
}

impl Port {
    /// The supply at VDD, in millivolts.
    fn volts(&mut self, vdd: u32) -> Option<Reset> {
        self.block.supply(Supply { vdd, vddh: None })
    }

    /// Whether one warning has come since the last call, or none.
    fn warns(&mut self, wanted: bool, why: &str) -> Result<(), String> {
        self.reads(WARNED, wanted.into(), why)?;
        self.writes(WARNED, 0)
    }

    /// Everything that `events` names has happened since the last call, and nothing else.
    fn tells(&mut self, events: &[u32], why: &str) -> Result<(), String> {
        let wanted = events.iter().fold(0, |bits, event| bits | 1 << event);
        let found = self.passed_on(0);
        held(found == wanted, || {
            format!("{why}: the events are {found:#x}, not {wanted:#x}")
        })
    }

    fn sections(&mut self, wanted: [Section; 2], why: &str) -> Result<(), String> {
        let found = [0, 1].map(|section| self.block.section(3, section));
        held(found == wanted, || format!("{why}: {found:?}"))
    }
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
    let mut port = Port::started(wrong);
    port.writes(GPREGRET, 0x12)?;
    port.writes(GPREGRET2, 0x34)?;
    port.writes(POFCON, 0x100)?;
    port.writes(DCDCEN, 1)?;
    port.writes(INTENSET, 4)?;
    for part in 0..PARTS as u64 {
        port.writes(RAM + PART * part, 0x101 * (part as u32 + 1))?;
    }
    for (offset, wanted) in [
        (GPREGRET, 0x12),
        (GPREGRET2, 0x34),
        (POFCON, 0x100),
        (DCDCEN, 1),
        (INTENCLR, 4),
        (RESETREAS, 0),
        (USBREGSTATUS, 0),
        (MAINREGSTATUS, 0),
    ] {
        port.reads(offset, wanted, "each has its own")?;
    }
    for part in 0..PARTS as u64 {
        port.reads(
            RAM + PART * part,
            0x101 * (part as u32 + 1),
            "a register for each part",
        )?;
    }
    Ok(())
}

fn latency(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (task, wanted) in [
        (LOWPWR, false),
        (CONSTLAT, true),
        (CONSTLAT, true),
        (LOWPWR, false),
    ] {
        port.writes(u64::from(4 * task), 1)?;
        held(port.block.has_constant_latency() == wanted, || {
            format!("the mode after task {task}")
        })?;
    }
    Ok(())
}

fn sleep(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (sleeps, events) in [
        (false, &[][..]),
        (true, &[SLEEPENTER]),
        (true, &[]),
        (false, &[SLEEPEXIT]),
        (true, &[SLEEPENTER]),
    ] {
        port.block.sleep(sleeps);
        port.tells(events, "sleep")?;
    }
    Ok(())
}

fn warns(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.volts(2000);
    port.warns(false, "it is not enabled")?;
    port.volts(3000);
    port.writes(POFCON, watch(11, 0))?;
    port.volts(2400);
    port.warns(false, "the threshold itself")?;
    port.volts(2399);
    port.warns(true, "below it")?;
    port.volts(3000);
    port.volts(2399);
    port.warns(true, "below it again")
}

fn warns_already(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.volts(2350);
    port.writes(POFCON, watch(11, 0))?;
    port.warns(true, "it is low already")?;
    port.writes(POFCON, watch(4, 0))?;
    port.warns(false, "the threshold is lower")?;
    port.writes(POFCON, watch(15, 0))?;
    port.warns(true, "and higher again")?;
    port.writes(POFCON, 0)?;
    port.writes(POFCON, watch(11, 0))?;
    port.warns(true, "enabled once more")
}

/// The choice: no.
fn warns_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(POFCON, watch(11, 0))?;
    port.volts(2300);
    port.warns(true, "the first one")?;
    port.writes(POFCON, watch(12, 0))?;
    port.volts(2200);
    port.writes(POFCON, watch(12, 0))?;
    port.warns(false, "it stays low")
}

fn threshold(wrong: Option<Wrong>) -> Result<(), String> {
    for value in 4..16 {
        let level = 1700 + 100 * (value - 4);
        let mut port = Port::started(wrong);
        port.volts(level);
        port.writes(POFCON, watch(value, 15))?;
        port.warns(false, &format!("{level} mV and the value {value}"))?;
        port.volts(level - 1);
        port.warns(true, &format!("a little less than {level} mV"))?;
    }
    Ok(())
}

/// The choice: the steps go on downwards.
fn threshold_low(wrong: Option<Wrong>) -> Result<(), String> {
    for (value, level) in [(0, 1300), (1, 1400), (2, 1500), (3, 1600)] {
        let mut port = Port::started(wrong);
        port.volts(level);
        port.writes(POFCON, watch(value, 0))?;
        port.warns(false, &format!("{level} mV and the value {value}"))?;
        port.volts(level - 1);
        port.warns(true, &format!("a little less than {level} mV"))?;
    }
    Ok(())
}

fn threshold_high(wrong: Option<Wrong>) -> Result<(), String> {
    for value in 0..16 {
        let level = 2700 + 100 * value;
        let mut port = Port::started(wrong);
        let supply = |port: &mut Port, vdd, high| {
            port.block.supply(Supply {
                vdd,
                vddh: Some(high),
            });
        };
        supply(&mut port, 3000, level);
        port.writes(POFCON, watch(11, value))?;
        port.warns(false, &format!("{level} mV and the value {value}"))?;
        supply(&mut port, 3000, level - 1);
        port.warns(true, &format!("a little less than {level} mV"))?;
        supply(&mut port, 3000, 5000);
        supply(&mut port, 2399, 5000);
        port.warns(true, "the other one counts too")?;
    }
    let mut port = Port::started(wrong);
    port.writes(POFCON, watch(11, 15))?;
    port.warns(false, "without a supply at VDDH it does not count")
}

fn hysteresis(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(POFCON, watch(11, 0))?;
    port.volts(2390);
    port.warns(true, "the fall")?;
    port.volts(2410);
    port.volts(2390);
    port.warns(false, "it has not left")?;
    port.volts(2470);
    port.volts(2390);
    port.warns(true, "it has left")
}

/// The choice: the typical ones.
fn levels(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(POFCON, watch(11, 0))?;
    for (between, wanted) in [(2449, false), (2450, true)] {
        port.volts(2399);
        port.writes(WARNED, 0)?;
        port.volts(between);
        port.volts(2399);
        port.warns(wanted, &format!("by way of {between} mV"))?;
    }
    held(port.volts(1600).is_none(), || {
        "1600 mV is enough".to_owned()
    })?;
    held(port.volts(1599) == Some(Brownout), || {
        "1599 mV is too little".to_owned()
    })
}

fn flash(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (setting, vdd, wanted) in [
        (0, 2000, false),
        (watch(11, 0), 2000, true),
        (watch(4, 0), 2000, false),
        (watch(11, 0), 3000, false),
    ] {
        port.volts(vdd);
        port.writes(POFCON, setting)?;
        held(port.block.locks_the_flash() == wanted, || {
            format!("the flash with {vdd} mV and {setting:#x}")
        })?;
    }
    Ok(())
}

fn watches(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(POFCON, watch(11, 0))?;
    port.block.fast_clock(false);
    port.volts(2000);
    port.warns(false, "the fast clock stands")?;
    port.volts(3000);
    port.block.fast_clock(true);
    port.warns(false, "the supply is good again")?;
    port.writes(SYSTEMOFF, 1)?;
    port.volts(2000);
    port.warns(false, "the chip is off")
}

/// The choice: yes.
fn watches_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(POFCON, watch(11, 0))?;
    port.volts(2000);
    port.warns(true, "the fall")?;
    port.block.fast_clock(false);
    port.block.fast_clock(true);
    port.warns(true, "the clock is back")
}

fn brownout(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (vdd, wanted) in [
        (1700, None),
        (1500, Some(Brownout)),
        (1000, None),
        (3000, None),
        (0, Some(Brownout)),
    ] {
        let answer = port.volts(vdd);
        held(answer == wanted, || format!("{vdd} mV: {answer:?}"))?;
    }
    Ok(())
}

fn main(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads(MAINREGSTATUS, 0, "a supply at VDD")?;
    port.block.supply(Supply {
        vdd: 3000,
        vddh: Some(5000),
    });
    port.reads(MAINREGSTATUS, 1, "a supply at VDDH")
}

fn usb(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (is_there, events) in [
        (false, &[][..]),
        (true, &[USBDETECTED]),
        (true, &[]),
        (false, &[USBREMOVED]),
        (true, &[USBDETECTED]),
    ] {
        let answer = port.block.usb_supply(is_there);
        held(answer.is_none(), || format!("{answer:?}"))?;
        port.tells(events, "the supply")?;
        port.reads(USBREGSTATUS, is_there.into(), "its state")?;
    }
    Ok(())
}

/// The choice: no event.
fn usb_reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.usb_supply(true);
    port.resets(Soft);
    port.reads(DETECTED, 0, "it was there before")?;
    port.reads(USBREGSTATUS, 1, "it is there")?;
    port.block.usb_supply(true);
    port.reads(DETECTED, 0, "it is still there")
}

fn usb_ready(wrong: Option<Wrong>) -> Result<(), String> {
    for device_first in [false, true] {
        let mut port = Port::started(wrong);
        for turn in [device_first, !device_first] {
            port.waits(3000);
            port.reads(
                USBREGSTATUS,
                port.block.has_supply().into(),
                "one of the two is missing",
            )?;
            if turn {
                port.block.usb_device(true);
            } else {
                port.block.usb_supply(true);
            }
        }
        port.passed_on(0);
        port.waits(3000);
        port.tells(&[USBPWRRDY], "it is ready")?;
        port.reads(USBREGSTATUS, 3, "both bits")?;
        port.block.usb_device(true);
        port.reads(USBREGSTATUS, 3, "nothing has changed")?;
        port.waits(3000);
        port.tells(&[], "it happens once")?;
    }
    Ok(())
}

/// The choice: the typical time.
fn usb_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.block.usb_supply(true);
    port.block.usb_device(true);
    port.waits(999);
    port.reads(USBREGSTATUS, 1, "999 microseconds")?;
    port.waits(1);
    port.reads(USBREGSTATUS, 3, "a millisecond")
}

/// The choice: 0, and the next time it needs its time again.
fn usb_off(wrong: Option<Wrong>) -> Result<(), String> {
    for by_the_device in [false, true] {
        let mut port = Port::started(wrong);
        port.block.usb_supply(true);
        port.block.usb_device(true);
        port.waits(1000);
        for (is_on, wanted) in [(false, 0), (true, 0)] {
            if by_the_device {
                port.block.usb_device(is_on);
            } else {
                port.block.usb_supply(is_on);
            }
            let is_there = u32::from(by_the_device || is_on);
            port.reads(USBREGSTATUS, wanted | is_there, "it is not ready")?;
        }
        port.waits(1000);
        port.reads(USBREGSTATUS, 3, "it is ready again")?;
    }
    Ok(())
}

fn reason(wrong: Option<Wrong>) -> Result<(), String> {
    for (why, bit) in RESETS {
        let mut port = Port::started(wrong);
        port.resets(why);
        port.reads(RESETREAS, bit, &format!("{why:?}"))?;
        held(why.reason() == bit, || format!("the bit of {why:?}"))?;
    }
    Ok(())
}

fn reason_add(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let mut all = 0;
    for (why, bit) in &RESETS[2..] {
        port.resets(*why);
        all |= bit;
        port.reads(RESETREAS, all, &format!("{why:?} beside the others"))?;
    }
    Ok(())
}

fn reason_clear(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for why in [Soft, Lockup, Watchdog] {
        port.resets(why);
    }
    for (data, left) in [(0, 0xE), (4, 0xA), (4, 0xA), (0x11, 0xA), (0xE, 0)] {
        port.writes(RESETREAS, data)?;
        port.reads(RESETREAS, left, &format!("after {data:#x}"))?;
    }
    Ok(())
}

fn reason_none(wrong: Option<Wrong>) -> Result<(), String> {
    for why in [PowerOn, Brownout] {
        let mut port = Port::started(wrong);
        port.resets(Reset::Pin);
        port.resets(Soft);
        port.resets(why);
        port.reads(RESETREAS, 0, &format!("{why:?}"))?;
    }
    Ok(())
}

fn retained(wrong: Option<Wrong>) -> Result<(), String> {
    for (why, _) in RESETS {
        let stay = matches!(why, Soft | Lockup | WakeUp(_));
        let mut port = Port::started(wrong);
        port.writes(GPREGRET, 0x57)?;
        port.writes(GPREGRET2, 0xA8)?;
        port.writes(RAM + 8 * PART, 0x3_0001)?;
        port.resets(why);
        for (offset, kept, fresh) in [
            (GPREGRET, 0x57, 0),
            (GPREGRET2, 0xA8, 0),
            (RAM + 8 * PART, 0x3_0001, 0xFFFF),
        ] {
            port.reads(offset, if stay { kept } else { fresh }, &format!("{why:?}"))?;
        }
    }
    Ok(())
}

fn reaches(wrong: Option<Wrong>) -> Result<(), String> {
    // The columns of the table: the pins, the parts for a debugger, the watchdog, the retained registers, the reasons.
    let columns = [
        Part::Pins,
        Part::Debug,
        Part::Watchdog,
        Part::Retained,
        Part::Reasons,
    ];
    for (why, _) in RESETS {
        let marks = match why {
            Lockup | Soft => "x....",
            WakeUp(_) => ".xx..",
            Watchdog | Reset::Pin => "xxxx.",
            Brownout | PowerOn => "xxxxx",
        };
        for (part, mark) in columns.into_iter().zip(marks.chars()) {
            held(wrong::reaches(wrong, why, part) == (mark == 'x'), || {
                format!("{why:?} and {part:?}")
            })?;
        }
    }
    Ok(())
}

fn off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    held(!port.block.is_off(), || "it begins off".to_owned())?;
    port.writes(SYSTEMOFF, 1)?;
    port.waits(5000);
    held(port.block.is_off(), || "it is not off".to_owned())?;
    port.resets(WakeUp(Waker::Pin));
    held(!port.block.is_off(), || {
        "a reset does not end it".to_owned()
    })
}

/// The choice: nothing.
fn off_other(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for data in [0, 2, 3, 0x100, u32::MAX] {
        port.writes(SYSTEMOFF, data)?;
        held(!port.block.is_off(), || format!("{data:#x} turns it off"))?;
    }
    Ok(())
}

/// The choice: 0.
fn off_read(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).reads(SYSTEMOFF, 0, "it is only written")
}

fn off_usb(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(SYSTEMOFF, 1)?;
    for (is_there, wanted) in [
        (false, None),
        (true, Some(WakeUp(Waker::Usb))),
        (true, None),
        (false, None),
    ] {
        let answer = port.block.usb_supply(is_there);
        held(answer == wanted, || format!("{is_there}: {answer:?}"))?;
    }
    Ok(())
}

fn ram(wrong: Option<Wrong>) -> Result<(), String> {
    use Section::{IsKept, IsOff, IsOn};
    // Section 0 of part 3 has the bits 0 and 16, and section 1 the bits 1 and 17.
    let rows = [
        (0x0_0003, [IsOn, IsOn], [IsOff, IsOff]),
        (0x0_0001, [IsOn, IsOff], [IsOff, IsOff]),
        (0x1_0002, [IsKept, IsOn], [IsKept, IsOff]),
        (0x2_0002, [IsOff, IsOn], [IsOff, IsKept]),
        (0x3_0001, [IsOn, IsKept], [IsKept, IsKept]),
        (0x0_0000, [IsOff, IsOff], [IsOff, IsOff]),
    ];
    for (word, on, off) in rows {
        let mut port = Port::started(wrong);
        port.writes(RAM + 3 * PART, word)?;
        port.waits(1);
        port.sections(on, &format!("{word:#x} while the chip is on"))?;
        port.writes(SYSTEMOFF, 1)?;
        port.sections(off, &format!("{word:#x} in System OFF"))?;
    }
    Ok(())
}

fn ram_set(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let at = RAM + 7 * PART;
    for (offset, data, wanted) in [
        (4, 0x10_0000, 0x10_FFFF),
        (4, 0, 0x10_FFFF),
        (4, 0x8001_0000, 0x8011_FFFF),
        (8, 0x10_00FF, 0x8001_FF00),
        (8, 0, 0x8001_FF00),
        (4, 1, 0x8001_FF01),
    ] {
        port.writes(at + offset, data)?;
        port.reads(at, wanted, &format!("{data:#x} at {offset}"))?;
    }
    port.reads(at - PART, 0xFFFF, "the part before it")
}

fn ram_set_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for part in 0..PARTS as u64 {
        port.writes(RAM + PART * part, 0x1234_5678)?;
        for other in [4, 8] {
            port.reads(RAM + PART * part + other, 0x1234_5678, "the value of POWER")?;
        }
    }
    Ok(())
}

/// The choice: they are kept.
fn ram_missing(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(RAM, 0xFFFC_FFFC)?;
    port.reads(RAM, 0xFFFC_FFFC, "bits without a section")
}

/// The choice: at once.
fn ram_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(RAM + 3 * PART, 0)?;
    port.writes(RAM + 3 * PART, 3)?;
    port.sections([Section::IsOn; 2], "right after the store")
}

fn ramstatus(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for part in 0..PARTS as u64 {
        port.writes(RAM + PART * part, 0xFFFF_FFFE)?;
    }
    port.reads(RAMSTATUS, 0, "all first sections are off")?;
    for part in 0..8 {
        port.writes(RAM + PART * part, 1)?;
        port.reads(RAMSTATUS, 1 << (part / 2), &format!("part {part}"))?;
        port.writes(RAM + PART * part, 2)?;
    }
    port.writes(RAM + PART * 8, 1)?;
    port.reads(RAMSTATUS, 0, "part 8 has no bit")
}

/// The choice: as the sections are.
fn ramstatus_reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads(RAMSTATUS, 0xF, "the supply has come")?;
    port.resets(Watchdog);
    port.reads(RAMSTATUS, 0xF, "a reset")
}

fn converter(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for data in [1, 0, 1] {
        port.writes(DCDCEN, data)?;
        port.reads(DCDCEN, data, "it is kept")?;
    }
    Ok(())
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    for (why, _) in RESETS {
        let mut port = Port::started(wrong);
        port.writes(INTENSET, u32::MAX)?;
        port.writes(u64::from(4 * CONSTLAT), 1)?;
        port.writes(POFCON, watch(11, 3))?;
        port.writes(DCDCEN, 1)?;
        port.volts(2000);
        port.block.usb_supply(true);
        port.block.usb_device(true);
        port.block.sleep(true);
        port.waits(1000);
        port.resets(why);
        for (offset, wanted) in [(POFCON, 0), (DCDCEN, 0), (INTENSET, 0), (USBREGSTATUS, 1)] {
            port.reads(offset, wanted, &format!("after {why:?}"))?;
        }
        for event in [
            POFWARN,
            SLEEPENTER,
            SLEEPEXIT,
            USBDETECTED,
            USBREMOVED,
            USBPWRRDY,
        ] {
            port.reads(
                0x100 + u64::from(4 * event),
                0,
                &format!("event {event} after {why:?}"),
            )?;
        }
        held(!port.block.has_constant_latency(), || {
            format!("the mode after {why:?}")
        })?;
        port.block.sleep(false);
        port.tells(&[], "the processor is awake after a reset")?;
    }
    let mut port = Port::started(wrong);
    for (offset, wanted) in [(GPREGRET, 0), (GPREGRET2, 0), (RAM, 0xFFFF)] {
        port.reads(offset, wanted, "the supply has come")?;
    }
    Ok(())
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/nrf52833-power-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}

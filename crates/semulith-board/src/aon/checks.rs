//! The contract checks of the always-on domain, realized (`MCU-FE310.2`).
//!
//! [`crate::contract`] says what a check is, and [`wrong`] has the domains that each break one of the
//! contract's 48 obligations.
//!
//! Twenty obligations record what the manual leaves open. Their examinations hold the model to its own choice,
//! which is not a fact about the chip: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use AccessWidth::{B, D, H, W};

mod wrong;
use wrong::{Port, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-AON-MAP-POS",
        obligation: "OB-AON-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-AON-MAP-NEG",
        obligation: "OB-AON-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersReversed),
    },
    ContractCheck {
        id: "CHK-AON-ACCESS-OTHER-POS",
        obligation: "OB-AON-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-AON-ACCESS-OTHER-NEG",
        obligation: "OB-AON-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::AnswersBytes),
    },
    ContractCheck {
        id: "CHK-AON-RESERVED-POS",
        obligation: "OB-AON-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-AON-RESERVED-NEG",
        obligation: "OB-AON-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::OnesInTheGaps),
    },
    ContractCheck {
        id: "CHK-AON-RESERVED-BITS-POS",
        obligation: "OB-AON-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-AON-RESERVED-BITS-NEG",
        obligation: "OB-AON-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::KeepsReservedBits),
    },
    ContractCheck {
        id: "CHK-AON-NAMED-POS",
        obligation: "OB-AON-NAMED",
        evidence: Evidence::Keeps(named),
    },
    ContractCheck {
        id: "CHK-AON-NAMED-NEG",
        obligation: "OB-AON-NAMED",
        evidence: Evidence::Refuses(named, Wrong::BandgapKeeps),
    },
    ContractCheck {
        id: "CHK-AON-LFCLK-POS",
        obligation: "OB-AON-LFCLK",
        evidence: Evidence::Keeps(lfclk),
    },
    ContractCheck {
        id: "CHK-AON-LFCLK-NEG",
        obligation: "OB-AON-LFCLK",
        evidence: Evidence::Refuses(lfclk, Wrong::EveryOtherCycle),
    },
    ContractCheck {
        id: "CHK-AON-LFROSC-POS",
        obligation: "OB-AON-LFROSC",
        evidence: Evidence::Keeps(lfrosc),
    },
    ContractCheck {
        id: "CHK-AON-LFROSC-NEG",
        obligation: "OB-AON-LFROSC",
        evidence: Evidence::Refuses(lfrosc, Wrong::DividesByTheValue),
    },
    ContractCheck {
        id: "CHK-AON-LFROSC-CURVE-POS",
        obligation: "OB-AON-LFROSC-CURVE",
        evidence: Evidence::Keeps(lfrosc_curve),
    },
    ContractCheck {
        id: "CHK-AON-LFROSC-CURVE-NEG",
        obligation: "OB-AON-LFROSC-CURVE",
        evidence: Evidence::Refuses(lfrosc_curve, Wrong::OwnCurve),
    },
    ContractCheck {
        id: "CHK-AON-LFCLK-PAD-POS",
        obligation: "OB-AON-LFCLK-PAD",
        evidence: Evidence::Keeps(lfclk_pad),
    },
    ContractCheck {
        id: "CHK-AON-LFCLK-PAD-NEG",
        obligation: "OB-AON-LFCLK-PAD",
        evidence: Evidence::Refuses(lfclk_pad, Wrong::PadReadsReversed),
    },
    ContractCheck {
        id: "CHK-AON-LFCLK-SOFTWARE-POS",
        obligation: "OB-AON-LFCLK-SOFTWARE",
        evidence: Evidence::Keeps(lfclk_software),
    },
    ContractCheck {
        id: "CHK-AON-LFCLK-SOFTWARE-NEG",
        obligation: "OB-AON-LFCLK-SOFTWARE",
        evidence: Evidence::Refuses(lfclk_software, Wrong::SoftwareCannotSelect),
    },
    ContractCheck {
        id: "CHK-AON-WDOG-COUNT-POS",
        obligation: "OB-AON-WDOG-COUNT",
        evidence: Evidence::Keeps(wdog_count),
    },
    ContractCheck {
        id: "CHK-AON-WDOG-COUNT-NEG",
        obligation: "OB-AON-WDOG-COUNT",
        evidence: Evidence::Refuses(wdog_count, Wrong::CountHas32Bits),
    },
    ContractCheck {
        id: "CHK-AON-WDOG-ENABLE-POS",
        obligation: "OB-AON-WDOG-ENABLE",
        evidence: Evidence::Keeps(wdog_enable),
    },
    ContractCheck {
        id: "CHK-AON-WDOG-ENABLE-NEG",
        obligation: "OB-AON-WDOG-ENABLE",
        evidence: Evidence::Refuses(wdog_enable, Wrong::CountsAsleep),
    },
    ContractCheck {
        id: "CHK-AON-WDOG-SCALE-POS",
        obligation: "OB-AON-WDOG-SCALE",
        evidence: Evidence::Keeps(wdog_scale),
    },
    ContractCheck {
        id: "CHK-AON-WDOG-SCALE-NEG",
        obligation: "OB-AON-WDOG-SCALE",
        evidence: Evidence::Refuses(wdog_scale, Wrong::WatchdogHasNoScale),
    },
    ContractCheck {
        id: "CHK-AON-WDOG-COMPARE-POS",
        obligation: "OB-AON-WDOG-COMPARE",
        evidence: Evidence::Keeps(wdog_compare),
    },
    ContractCheck {
        id: "CHK-AON-WDOG-COMPARE-NEG",
        obligation: "OB-AON-WDOG-COMPARE",
        evidence: Evidence::Refuses(wdog_compare, Wrong::MatchesOnlyAbove),
    },
    ContractCheck {
        id: "CHK-AON-WDOG-ZERO-POS",
        obligation: "OB-AON-WDOG-ZERO",
        evidence: Evidence::Keeps(wdog_zero),
    },
    ContractCheck {
        id: "CHK-AON-WDOG-ZERO-NEG",
        obligation: "OB-AON-WDOG-ZERO",
        evidence: Evidence::Refuses(wdog_zero, Wrong::NeverZero),
    },
    ContractCheck {
        id: "CHK-AON-WDOG-IP-POS",
        obligation: "OB-AON-WDOG-IP",
        evidence: Evidence::Keeps(wdog_ip),
    },
    ContractCheck {
        id: "CHK-AON-WDOG-IP-NEG",
        obligation: "OB-AON-WDOG-IP",
        evidence: Evidence::Refuses(wdog_ip, Wrong::WatchdogIpFollows),
    },
    ContractCheck {
        id: "CHK-AON-WDOG-RESET-POS",
        obligation: "OB-AON-WDOG-RESET",
        evidence: Evidence::Keeps(wdog_reset),
    },
    ContractCheck {
        id: "CHK-AON-WDOG-RESET-NEG",
        obligation: "OB-AON-WDOG-RESET",
        evidence: Evidence::Refuses(wdog_reset, Wrong::BitesWithoutEnable),
    },
    ContractCheck {
        id: "CHK-AON-WDOG-KEY-POS",
        obligation: "OB-AON-WDOG-KEY",
        evidence: Evidence::Keeps(wdog_key),
    },
    ContractCheck {
        id: "CHK-AON-WDOG-KEY-NEG",
        obligation: "OB-AON-WDOG-KEY",
        evidence: Evidence::Refuses(wdog_key, Wrong::WatchdogNeedsNoKey),
    },
    ContractCheck {
        id: "CHK-AON-KEY-READ-POS",
        obligation: "OB-AON-KEY-READ",
        evidence: Evidence::Keeps(key_read),
    },
    ContractCheck {
        id: "CHK-AON-KEY-READ-NEG",
        obligation: "OB-AON-KEY-READ",
        evidence: Evidence::Refuses(key_read, Wrong::WatchdogKeyReadsZero),
    },
    ContractCheck {
        id: "CHK-AON-KEY-OTHER-POS",
        obligation: "OB-AON-KEY-OTHER",
        evidence: Evidence::Keeps(key_other),
    },
    ContractCheck {
        id: "CHK-AON-KEY-OTHER-NEG",
        obligation: "OB-AON-KEY-OTHER",
        evidence: Evidence::Refuses(key_other, Wrong::OtherValueLeavesItOpen),
    },
    ContractCheck {
        id: "CHK-AON-WDOG-FEED-POS",
        obligation: "OB-AON-WDOG-FEED",
        evidence: Evidence::Keeps(wdog_feed),
    },
    ContractCheck {
        id: "CHK-AON-WDOG-FEED-NEG",
        obligation: "OB-AON-WDOG-FEED",
        evidence: Evidence::Refuses(wdog_feed, Wrong::EatsAnything),
    },
    ContractCheck {
        id: "CHK-AON-RTC-COUNT-POS",
        obligation: "OB-AON-RTC-COUNT",
        evidence: Evidence::Keeps(rtc_count),
    },
    ContractCheck {
        id: "CHK-AON-RTC-COUNT-NEG",
        obligation: "OB-AON-RTC-COUNT",
        evidence: Evidence::Refuses(rtc_count, Wrong::HighHas32Bits),
    },
    ContractCheck {
        id: "CHK-AON-RTC-ENABLE-POS",
        obligation: "OB-AON-RTC-ENABLE",
        evidence: Evidence::Keeps(rtc_enable),
    },
    ContractCheck {
        id: "CHK-AON-RTC-ENABLE-NEG",
        obligation: "OB-AON-RTC-ENABLE",
        evidence: Evidence::Refuses(rtc_enable, Wrong::RtcAlwaysCounts),
    },
    ContractCheck {
        id: "CHK-AON-RTC-SCALE-POS",
        obligation: "OB-AON-RTC-SCALE",
        evidence: Evidence::Keeps(rtc_scale),
    },
    ContractCheck {
        id: "CHK-AON-RTC-SCALE-NEG",
        obligation: "OB-AON-RTC-SCALE",
        evidence: Evidence::Refuses(rtc_scale, Wrong::RtcHasNoScale),
    },
    ContractCheck {
        id: "CHK-AON-RTC-COMPARE-POS",
        obligation: "OB-AON-RTC-COMPARE",
        evidence: Evidence::Keeps(rtc_compare),
    },
    ContractCheck {
        id: "CHK-AON-RTC-COMPARE-NEG",
        obligation: "OB-AON-RTC-COMPARE",
        evidence: Evidence::Refuses(rtc_compare, Wrong::RtcMatchesOnlyAbove),
    },
    ContractCheck {
        id: "CHK-AON-RTC-IP-WRITE-POS",
        obligation: "OB-AON-RTC-IP-WRITE",
        evidence: Evidence::Keeps(rtc_ip_write),
    },
    ContractCheck {
        id: "CHK-AON-RTC-IP-WRITE-NEG",
        obligation: "OB-AON-RTC-IP-WRITE",
        evidence: Evidence::Refuses(rtc_ip_write, Wrong::RtcIpCanBeCleared),
    },
    ContractCheck {
        id: "CHK-AON-RTC-IP-FALLS-POS",
        obligation: "OB-AON-RTC-IP-FALLS",
        evidence: Evidence::Keeps(rtc_ip_falls),
    },
    ContractCheck {
        id: "CHK-AON-RTC-IP-FALLS-NEG",
        obligation: "OB-AON-RTC-IP-FALLS",
        evidence: Evidence::Refuses(rtc_ip_falls, Wrong::RtcIpSticks),
    },
    ContractCheck {
        id: "CHK-AON-BACKUP-POS",
        obligation: "OB-AON-BACKUP",
        evidence: Evidence::Keeps(backup),
    },
    ContractCheck {
        id: "CHK-AON-BACKUP-NEG",
        obligation: "OB-AON-BACKUP",
        evidence: Evidence::Refuses(backup, Wrong::BackupIsLostAsleep),
    },
    ContractCheck {
        id: "CHK-AON-BACKUP-COUNT-POS",
        obligation: "OB-AON-BACKUP-COUNT",
        evidence: Evidence::Keeps(backup_count),
    },
    ContractCheck {
        id: "CHK-AON-BACKUP-COUNT-NEG",
        obligation: "OB-AON-BACKUP-COUNT",
        evidence: Evidence::Refuses(backup_count, Wrong::HasMoreBackups),
    },
    ContractCheck {
        id: "CHK-AON-PMU-KEY-POS",
        obligation: "OB-AON-PMU-KEY",
        evidence: Evidence::Keeps(pmu_key),
    },
    ContractCheck {
        id: "CHK-AON-PMU-KEY-NEG",
        obligation: "OB-AON-PMU-KEY",
        evidence: Evidence::Refuses(pmu_key, Wrong::PowerUnitNeedsNoKey),
    },
    ContractCheck {
        id: "CHK-AON-PMU-KEY-READ-POS",
        obligation: "OB-AON-PMU-KEY-READ",
        evidence: Evidence::Keeps(pmu_key_read),
    },
    ContractCheck {
        id: "CHK-AON-PMU-KEY-READ-NEG",
        obligation: "OB-AON-PMU-KEY-READ",
        evidence: Evidence::Refuses(pmu_key_read, Wrong::PowerUnitKeyReadsZero),
    },
    ContractCheck {
        id: "CHK-AON-PMU-PROGRAM-POS",
        obligation: "OB-AON-PMU-PROGRAM",
        evidence: Evidence::Keeps(pmu_program),
    },
    ContractCheck {
        id: "CHK-AON-PMU-PROGRAM-NEG",
        obligation: "OB-AON-PMU-PROGRAM",
        evidence: Evidence::Refuses(pmu_program, Wrong::DelayIsLinear),
    },
    ContractCheck {
        id: "CHK-AON-PMU-BIT-6-POS",
        obligation: "OB-AON-PMU-BIT-6",
        evidence: Evidence::Keeps(pmu_bit_6),
    },
    ContractCheck {
        id: "CHK-AON-PMU-BIT-6-NEG",
        obligation: "OB-AON-PMU-BIT-6",
        evidence: Evidence::Refuses(pmu_bit_6, Wrong::DropsBit6),
    },
    ContractCheck {
        id: "CHK-AON-PMU-DEFAULT-POS",
        obligation: "OB-AON-PMU-DEFAULT",
        evidence: Evidence::Keeps(pmu_default),
    },
    ContractCheck {
        id: "CHK-AON-PMU-DEFAULT-NEG",
        obligation: "OB-AON-PMU-DEFAULT",
        evidence: Evidence::Refuses(pmu_default, Wrong::NoDefaultForSleep),
    },
    ContractCheck {
        id: "CHK-AON-PMU-RESET-POS",
        obligation: "OB-AON-PMU-RESET",
        evidence: Evidence::Keeps(pmu_reset),
    },
    ContractCheck {
        id: "CHK-AON-PMU-RESET-NEG",
        obligation: "OB-AON-PMU-RESET",
        evidence: Evidence::Refuses(pmu_reset, Wrong::StartsAwake),
    },
    ContractCheck {
        id: "CHK-AON-PMU-SLEEP-POS",
        obligation: "OB-AON-PMU-SLEEP",
        evidence: Evidence::Keeps(pmu_sleep),
    },
    ContractCheck {
        id: "CHK-AON-PMU-SLEEP-NEG",
        obligation: "OB-AON-PMU-SLEEP",
        evidence: Evidence::Refuses(pmu_sleep, Wrong::ZeroIsNoRequest),
    },
    ContractCheck {
        id: "CHK-AON-SLEEP-READ-POS",
        obligation: "OB-AON-SLEEP-READ",
        evidence: Evidence::Keeps(sleep_read),
    },
    ContractCheck {
        id: "CHK-AON-SLEEP-READ-NEG",
        obligation: "OB-AON-SLEEP-READ",
        evidence: Evidence::Refuses(sleep_read, Wrong::ReadsTheRequest),
    },
    ContractCheck {
        id: "CHK-AON-SLEEP-EARLY-POS",
        obligation: "OB-AON-SLEEP-EARLY",
        evidence: Evidence::Keeps(sleep_early),
    },
    ContractCheck {
        id: "CHK-AON-SLEEP-EARLY-NEG",
        obligation: "OB-AON-SLEEP-EARLY",
        evidence: Evidence::Refuses(sleep_early, Wrong::ForgetsAnEarlyRequest),
    },
    ContractCheck {
        id: "CHK-AON-PMU-START-POS",
        obligation: "OB-AON-PMU-START",
        evidence: Evidence::Keeps(pmu_start),
    },
    ContractCheck {
        id: "CHK-AON-PMU-START-NEG",
        obligation: "OB-AON-PMU-START",
        evidence: Evidence::Refuses(pmu_start, Wrong::StartsLate),
    },
    ContractCheck {
        id: "CHK-AON-DWAKEUP-POS",
        obligation: "OB-AON-DWAKEUP",
        evidence: Evidence::Keeps(dwakeup),
    },
    ContractCheck {
        id: "CHK-AON-DWAKEUP-NEG",
        obligation: "OB-AON-DWAKEUP",
        evidence: Evidence::Refuses(dwakeup, Wrong::OneEdgeIsEnough),
    },
    ContractCheck {
        id: "CHK-AON-PMUIE-POS",
        obligation: "OB-AON-PMUIE",
        evidence: Evidence::Keeps(pmuie),
    },
    ContractCheck {
        id: "CHK-AON-PMUIE-NEG",
        obligation: "OB-AON-PMUIE",
        evidence: Evidence::Refuses(pmuie, Wrong::EventsSwapped),
    },
    ContractCheck {
        id: "CHK-AON-WAKE-OTHER-POS",
        obligation: "OB-AON-WAKE-OTHER",
        evidence: Evidence::Keeps(wake_other),
    },
    ContractCheck {
        id: "CHK-AON-WAKE-OTHER-NEG",
        obligation: "OB-AON-WAKE-OTHER",
        evidence: Evidence::Refuses(wake_other, Wrong::BitZeroKeepsAwake),
    },
    ContractCheck {
        id: "CHK-AON-WAKE-PENDING-POS",
        obligation: "OB-AON-WAKE-PENDING",
        evidence: Evidence::Keeps(wake_pending),
    },
    ContractCheck {
        id: "CHK-AON-WAKE-PENDING-NEG",
        obligation: "OB-AON-WAKE-PENDING",
        evidence: Evidence::Refuses(wake_pending, Wrong::SleepsOverAnOldEvent),
    },
    ContractCheck {
        id: "CHK-AON-WAKE-BOTH-POS",
        obligation: "OB-AON-WAKE-BOTH",
        evidence: Evidence::Keeps(wake_both),
    },
    ContractCheck {
        id: "CHK-AON-WAKE-BOTH-NEG",
        obligation: "OB-AON-WAKE-BOTH",
        evidence: Evidence::Refuses(wake_both, Wrong::PinComesFirst),
    },
    ContractCheck {
        id: "CHK-AON-CAUSE-POS",
        obligation: "OB-AON-CAUSE",
        evidence: Evidence::Keeps(cause),
    },
    ContractCheck {
        id: "CHK-AON-CAUSE-NEG",
        obligation: "OB-AON-CAUSE",
        evidence: Evidence::Refuses(cause, Wrong::WakeupForgetsTheReset),
    },
    ContractCheck {
        id: "CHK-AON-CAUSE-LAYOUT-POS",
        obligation: "OB-AON-CAUSE-LAYOUT",
        evidence: Evidence::Keeps(cause_layout),
    },
    ContractCheck {
        id: "CHK-AON-CAUSE-LAYOUT-NEG",
        obligation: "OB-AON-CAUSE-LAYOUT",
        evidence: Evidence::Refuses(cause_layout, Wrong::ResetCauseIsNextToIt),
    },
    ContractCheck {
        id: "CHK-AON-RESET-POS",
        obligation: "OB-AON-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-AON-RESET-NEG",
        obligation: "OB-AON-RESET",
        evidence: Evidence::Refuses(reset, Wrong::ResetKeepsTheEnables),
    },
    ContractCheck {
        id: "CHK-AON-RESET-KEPT-POS",
        obligation: "OB-AON-RESET-KEPT",
        evidence: Evidence::Keeps(reset_kept),
    },
    ContractCheck {
        id: "CHK-AON-RESET-KEPT-NEG",
        obligation: "OB-AON-RESET-KEPT",
        evidence: Evidence::Refuses(reset_kept, Wrong::EveryResetClears),
    },
];

const ALL: u32 = u32::MAX;
const TO_WAKE: u64 = 263;
const AWAKE_OUTPUTS: u32 = 0x030;
const ASLEEP_OUTPUTS: u32 = 0x3C0;

/// 1 kHz for each step of the trim, 150 kHz at 16, and no other clock.
pub(super) fn sources() -> Sources {
    Sources {
        ring: std::array::from_fn(|trim| 134_000 + 1_000 * trim as u32),
        external: 0,
        selects_external: false,
    }
}

impl Port {
    fn started(wrong: Option<Wrong>) -> Self {
        Self::new(sources(), wrong)
    }

    /// A chip that is awake, with compare values that no count has reached.
    fn awake(wrong: Option<Wrong>) -> Result<Self, String> {
        let mut port = Self::started(wrong);
        port.dog(WDOGCMP0, 0xFFFF)?;
        port.writes(RTCCMP0, ALL)?;
        port.cycles(TO_WAKE)?;
        Ok(port)
    }

    /// Let cycles pass in which the watchdog does not bite.
    fn cycles(&mut self, count: u64) -> Result<(), String> {
        for cycle in 0..count {
            held(!self.tick(), || format!("it bites after {cycle} cycles"))?;
        }
        Ok(())
    }

    fn writes(&mut self, offset: u64, data: u32) -> Result<(), String> {
        self.store(offset, W, data.into())
            .map_err(|failure| format!("a store at {offset:#x} is refused: {failure:?}"))
    }

    /// The key, then a write to the watchdog.
    fn dog(&mut self, offset: u64, data: u32) -> Result<(), String> {
        self.writes(WDOGKEY, KEY)?;
        self.writes(offset, data)
    }

    /// The key, then a write to the power unit.
    fn power(&mut self, offset: u64, data: u32) -> Result<(), String> {
        self.writes(PMUKEY, KEY)?;
        self.writes(offset, data)
    }

    /// Hold a load of 32 bits to one answer.
    fn reads(&mut self, offset: u64, wanted: u32, why: &str) -> Result<(), String> {
        let answer = self.load(offset, W);
        held(answer == Ok(wanted.into()), || {
            format!("{why}: {offset:#x} is {answer:x?}, not {wanted:#x}")
        })
    }

    fn drives(&self, wanted: u32, why: &str) -> Result<(), String> {
        let outputs = self.outputs();
        held(outputs == wanted, || {
            format!("{why}: {outputs:#x}, not {wanted:#x}")
        })
    }

    fn runs(&self, wanted: Option<u64>, why: &str) -> Result<(), String> {
        let clock = self.lfclk();
        held(clock == wanted, || {
            format!("{why}: {clock:?}, not {wanted:?}")
        })
    }

    /// Fall asleep with these events enabled.
    fn falls_asleep(&mut self, pmuie: u32) -> Result<(), String> {
        self.power(PMUIE, pmuie)?;
        self.power(PMUSLEEP, 1)?;
        self.cycles(9)?;
        self.drives(ASLEEP_OUTPUTS, "asleep")
    }

    /// Let the pin wake the chip, and run the wakeup program.
    fn is_woken_by_the_pin(&mut self) -> Result<(), String> {
        self.dwakeup(true);
        self.cycles(3 + TO_WAKE)?;
        self.dwakeup(false);
        self.drives(AWAKE_OUTPUTS, "awake")
    }
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (offset, data) in [
        (0x048, 1),
        (0x04C, 2),
        (0x060, 3),
        (0x080, 4),
        (0x0BC, 5),
        (0x07C, 1),
    ] {
        port.writes(offset, data)?;
    }
    port.writes(0x040, 3)?;
    port.writes(0x070, 0x4000_0007)?;
    for (offset, data) in [(0x008, 6), (0x020, 7), (0x000, 1)] {
        port.writes(0x01C, 0x51_F15E)?;
        port.writes(offset, data)?;
    }
    for (offset, data) in [
        (0x100, 0x11),
        (0x11C, 0x12),
        (0x120, 0x13),
        (0x13C, 0x14),
        (0x140, 5),
    ] {
        port.writes(0x14C, 0x51_F15E)?;
        port.writes(offset, data)?;
    }
    for (offset, wanted) in [
        (0x000, 1),
        (0x008, 6),
        (0x010, 3),
        (0x020, 7),
        (0x040, 0x1000_0003),
        (0x048, 1),
        (0x04C, 2),
        (0x050, 0x4000_0000),
        (0x060, 3),
        (0x070, 0xC000_0007),
        (0x07C, 0x8000_0001),
        (0x080, 4),
        (0x0BC, 5),
        (0x100, 0x11),
        (0x11C, 0x12),
        (0x120, 0x13),
        (0x13C, 0x14),
        (0x140, 5),
        (0x144, 0),
    ] {
        port.reads(offset, wanted, "each register for itself")?;
    }
    Ok(())
}

/// The choice: refused, by the reason.
fn access_other(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (offset, width, failure) in [
        (BACKUP, B, Failure::AccessFault),
        (BACKUP, H, Failure::AccessFault),
        (BACKUP, D, Failure::AccessFault),
        (BACKUP + 2, W, Failure::Misaligned),
        (BACKUP + 1, H, Failure::Misaligned),
    ] {
        let (loaded, stored) = (port.load(offset, width), port.store(offset, width, 1));
        held(loaded == Err(failure) && stored == Err(failure), || {
            format!("{width:?} at {offset:#x}: {loaded:x?}, {stored:?}")
        })?;
    }
    port.reads(BACKUP, 0, "nothing was written")
}

/// The choice: 0, nothing kept, and counted.
fn reserved(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (round, offset) in [0x004, 0x024, 0x150, 0x304, 0xFFC].into_iter().enumerate() {
        port.writes(offset, ALL)?;
        port.reads(offset, 0, "there is no register")?;
        let count = port.off_map();
        held(count == 2 * round as u64 + 2, || format!("{count} noted"))?;
    }
    let before = port.off_map();
    for offset in [WDOGS, RTCS, PMUCAUSE] {
        port.writes(offset, ALL)?;
        port.reads(offset, 0, "it can only be read")?;
    }
    held(port.off_map() == before + 3, || {
        "three writes are not noted".into()
    })
}

/// The choice: they read 0 and keep nothing.
fn reserved_bits(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(RTCCMP0, ALL)?;
    port.dog(WDOGCFG, ALL)?;
    port.reads(WDOGCFG, 0x1000_330F, "the fields alone")?;
    port.dog(WDOGCMP0, ALL)?;
    port.reads(WDOGCMP0, 0xFFFF, "the fields alone")?;
    port.power(PMUIE, ALL)?;
    port.reads(PMUIE, 0xF, "the fields alone")?;
    port.power(PMUWAKEUPI, ALL)?;
    port.reads(PMUWAKEUPI, 0x3FF, "the fields alone")?;
    port.writes(RTCCFG, ALL)?;
    port.reads(RTCCFG, 0x100F, "the fields alone")?;
    port.writes(LFROSCCFG, ALL)?;
    port.reads(LFROSCCFG, 0xC01F_003F, "the fields alone")?;
    port.writes(LFCLKMUX, ALL)?;
    port.reads(LFCLKMUX, 0x8000_0001, "the fields alone")
}

/// The choice: they read 0 and keep nothing. They are registers, so this is no stray access.
fn named(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for offset in [0x210, 0x300] {
        port.writes(offset, ALL)?;
        port.reads(offset, 0, "named and not described")?;
    }
    held(port.off_map() == 0, || "noted as a stray access".into())
}

fn lfclk(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::awake(wrong)?;
    port.dog(WDOGCFG, ENALWAYS)?;
    port.writes(RTCCFG, ENALWAYS)?;
    port.cycles(7)?;
    port.reads(WDOGCOUNT, 7, "a step for each cycle")?;
    port.reads(RTCCOUNTLO, 7, "a step for each cycle")?;
    port.power(PMUSLEEP, 1)?;
    port.cycles(9)?;
    port.drives(ASLEEP_OUTPUTS, "nine cycles for eight instructions")
}

fn lfrosc(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (lfrosccfg, hz) in [
        (16 << 16 | 4, 30_000),
        (16 << 16, 150_000),
        (31 << 16 | 63, 2_578),
    ] {
        port.writes(LFROSCCFG, ENABLE | lfrosccfg)?;
        port.reads(LFROSCCFG, TOP | ENABLE | lfrosccfg, "ready")?;
        port.runs(Some(hz), "trimmed and divided")?;
    }
    port.writes(LFROSCCFG, TOP)?;
    port.reads(LFROSCCFG, 0, "off")?;
    port.runs(None, "off")
}

/// The choice: what the board says.
fn lfrosc_curve(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for (trim, hz) in [(0, 134_000), (16, 150_000), (31, 165_000)] {
        port.writes(LFROSCCFG, ENABLE | trim << 16)?;
        port.runs(Some(hz), "the board's frequency")?;
    }
    Ok(())
}

fn lfclk_pad(wrong: Option<Wrong>) -> Result<(), String> {
    let external = 32_768;
    for (selects_external, hz, lfclkmux) in [(true, 32_768, 0), (false, 30_000, TOP)] {
        let ring = sources().ring;
        let sources = Sources {
            ring,
            external,
            selects_external,
        };
        let mut port = Port::new(sources, wrong);
        port.runs(Some(hz), "as the pad says")?;
        port.reads(LFCLKMUX, lfclkmux, "the pad")?;
    }
    Ok(())
}

/// The choice: a 1 selects the clock at the pad.
fn lfclk_software(wrong: Option<Wrong>) -> Result<(), String> {
    let external = 32_768;
    let mut port = Port::new(
        Sources {
            external,
            ..sources()
        },
        wrong,
    );
    port.writes(LFCLKMUX, 1)?;
    port.runs(Some(32_768), "selected by the program")?;
    port.writes(LFCLKMUX, 0)?;
    port.runs(Some(30_000), "and back")
}

fn wdog_count(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::awake(wrong)?;
    port.dog(WDOGCOUNT, ALL)?;
    port.reads(WDOGCOUNT, 0x7FFF_FFFF, "31 bits")?;
    port.dog(WDOGCFG, ENALWAYS | 15)?;
    port.cycles(2)?;
    port.reads(WDOGCOUNT, 1, "it begins again")
}

fn wdog_enable(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::awake(wrong)?;
    port.cycles(5)?;
    port.reads(WDOGCOUNT, 0, "no enable")?;
    port.dog(WDOGCFG, COREAWAKE)?;
    port.cycles(5)?;
    port.reads(WDOGCOUNT, 5, "the processor is awake")?;
    // The first instruction of the sleep program ends in the second cycle.
    port.falls_asleep(4)?;
    port.reads(WDOGCOUNT, 7, "it fell asleep in the second cycle")?;
    port.dog(WDOGCFG, ENALWAYS)?;
    port.cycles(5)?;
    port.reads(WDOGCOUNT, 12, "always")
}

fn wdog_scale(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::awake(wrong)?;
    port.dog(WDOGCOUNT, 0x5678_9ABC)?;
    for (scale, wanted) in [(0, 0x9ABC), (4, 0x89AB), (15, 0xACF1)] {
        port.dog(WDOGCFG, scale)?;
        port.reads(WDOGS, wanted, "16 bits from the scale on")?;
    }
    Ok(())
}

fn wdog_compare(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::awake(wrong)?;
    port.dog(WDOGCMP0, 9)?;
    for (count, is_on) in [(8, false), (9, true), (10, true)] {
        port.dog(WDOGCOUNT, count)?;
        port.dog(WDOGCFG, 0)?;
        port.cycles(1)?;
        held(port.watchdog_interrupt() == is_on, || {
            format!("9 and {count}")
        })?;
    }
    Ok(())
}

fn wdog_zero(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::awake(wrong)?;
    port.dog(WDOGCMP0, 3)?;
    port.dog(WDOGCFG, ENALWAYS | ZEROCMP)?;
    for wanted in [1, 2, 3, 0, 1, 2, 3, 0] {
        port.cycles(1)?;
        port.reads(WDOGCOUNT, wanted, "a period of four")?;
    }
    port.dog(WDOGCFG, ENALWAYS)?;
    port.cycles(5)?;
    port.reads(WDOGCOUNT, 5, "without the bit it counts on")
}

fn wdog_ip(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::awake(wrong)?;
    port.dog(WDOGCMP0, 2)?;
    port.dog(WDOGCFG, ENALWAYS)?;
    port.cycles(3)?;
    port.dog(WDOGFEED, FOOD)?;
    port.cycles(1)?;
    port.reads(WDOGCFG, IP0 | ENALWAYS, "it stays")?;
    held(port.watchdog_interrupt(), || "no interrupt".into())?;
    port.dog(WDOGCFG, 0)?;
    held(!port.watchdog_interrupt(), || "still an interrupt".into())?;
    port.dog(WDOGCFG, IP0)?;
    held(port.watchdog_interrupt(), || "a program can set it".into())
}

fn wdog_reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::awake(wrong)?;
    port.dog(WDOGCMP0, 2)?;
    port.dog(WDOGCFG, ENALWAYS)?;
    port.cycles(4)?;
    port.dog(WDOGFEED, FOOD)?;
    port.dog(WDOGCFG, ENALWAYS | RSTEN)?;
    port.cycles(2)?;
    held(port.tick(), || "it does not bite".into())?;
    port.drives(OUTPUTS, "the chip is in reset")
}

fn wdog_key(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::awake(wrong)?;
    for (offset, data) in [(WDOGCMP0, 1), (WDOGCOUNT, 1), (WDOGCFG, 1)] {
        let before = port.load(offset, W).unwrap() as u32;
        port.writes(offset, data)?;
        port.reads(offset, before, "without a key")?;
        port.dog(offset, data)?;
        port.reads(offset, data, "with a key")?;
        port.writes(offset, data + 1)?;
        port.reads(offset, data, "a second write needs a second key")?;
    }
    Ok(())
}

/// The choice: 1 while it is open.
fn key_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads(WDOGKEY, 0, "closed")?;
    port.writes(WDOGKEY, KEY)?;
    port.reads(WDOGKEY, 1, "open")
}

/// The choice: it closes.
fn key_other(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::awake(wrong)?;
    for (key, offset) in [(WDOGKEY, WDOGCOUNT), (PMUKEY, PMUIE)] {
        port.writes(key, KEY)?;
        port.writes(key, KEY + 1)?;
        port.writes(offset, 8)?;
        let value = port.load(offset, W);
        held(value != Ok(8), || format!("{offset:#x} was written"))?;
    }
    Ok(())
}

fn wdog_feed(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::awake(wrong)?;
    port.dog(WDOGCOUNT, 100)?;
    port.dog(WDOGFEED, FOOD + 1)?;
    port.reads(WDOGCOUNT, 100, "that is no food")?;
    port.dog(WDOGFEED, FOOD)?;
    port.reads(WDOGCOUNT, 0, "fed")?;
    port.reads(WDOGFEED, 0, "nothing is kept there")
}

fn rtc_count(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::awake(wrong)?;
    port.writes(RTCCOUNTLO, ALL)?;
    port.writes(RTCCOUNTHI, 0xABCD_FFFF)?;
    port.reads(RTCCOUNTHI, 0xFFFF, "16 bits")?;
    port.reads(RTCCOUNTLO, ALL, "the other half is as it was")?;
    port.writes(RTCCFG, ENALWAYS)?;
    port.cycles(1)?;
    port.writes(RTCCFG, 0)?;
    port.reads(RTCCOUNTHI, 0, "it begins again")?;
    port.reads(RTCCOUNTLO, 0, "it begins again")
}

fn rtc_enable(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::awake(wrong)?;
    port.reads(RTCCOUNTLO, 0, "it has not counted")?;
    port.writes(RTCCFG, ENALWAYS)?;
    port.cycles(3)?;
    port.writes(RTCCFG, 0)?;
    port.cycles(3)?;
    port.reads(RTCCOUNTLO, 3, "three of six cycles")
}

fn rtc_scale(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::awake(wrong)?;
    port.writes(RTCCOUNTHI, 0x1234)?;
    port.writes(RTCCOUNTLO, 0x5678_9ABC)?;
    for (scale, wanted) in [(0, 0x5678_9ABC), (4, 0x4567_89AB), (15, 0x2468_ACF1)] {
        port.writes(RTCCFG, scale)?;
        port.reads(RTCS, wanted, "32 bits from the scale on")?;
    }
    Ok(())
}

fn rtc_compare(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::awake(wrong)?;
    port.writes(RTCCOUNTLO, 50)?;
    for (rtccmp0, is_on) in [(51, false), (50, true), (49, true), (60, false)] {
        port.writes(RTCCMP0, rtccmp0)?;
        port.cycles(1)?;
        port.reads(RTCCFG, if is_on { IP0 } else { 0 }, "the pending bit")?;
        held(port.rtc_interrupt() == is_on, || {
            format!("50 and {rtccmp0}")
        })?;
    }
    Ok(())
}

/// The choice: as the text says.
fn rtc_ip_write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::awake(wrong)?;
    port.writes(RTCCFG, IP0)?;
    port.reads(RTCCFG, 0, "it cannot be set")?;
    port.writes(RTCCMP0, 0)?;
    port.writes(RTCCFG, 0)?;
    port.reads(RTCCFG, IP0, "it cannot be cleared")
}

/// The choice: it goes off with the comparison.
fn rtc_ip_falls(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::awake(wrong)?;
    port.writes(RTCCMP0, 50)?;
    port.writes(RTCCOUNTLO, 50)?;
    port.cycles(1)?;
    held(port.rtc_interrupt(), || "no interrupt".into())?;
    port.writes(RTCCOUNTLO, 49)?;
    port.cycles(1)?;
    held(!port.rtc_interrupt(), || "the count was set back".into())
}

fn backup(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::awake(wrong)?;
    for register in 0..16 {
        port.writes(BACKUP + 4 * register, 0x1111_1111 * register as u32)?;
    }
    port.falls_asleep(4)?;
    port.is_woken_by_the_pin()?;
    for register in 0..16 {
        port.reads(
            BACKUP + 4 * register,
            0x1111_1111 * register as u32,
            "after sleep",
        )?;
    }
    Ok(())
}

/// The choice: sixteen.
fn backup_count(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for offset in [0x0C0, 0x0FC] {
        port.writes(offset, 7)?;
        port.reads(offset, 0, "behind the sixteenth")?;
    }
    port.reads(BACKUP, 0, "the first one is not hit")
}

fn pmu_key(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::awake(wrong)?;
    for (offset, data) in [(PMUWAKEUPI, 0x31), (PMUSLEEPI + 28, 0x32), (PMUIE, 5)] {
        let before = port.load(offset, W).unwrap() as u32;
        port.writes(offset, data)?;
        port.reads(offset, before, "without a key")?;
        port.power(offset, data)?;
        port.reads(offset, data, "with a key")?;
        port.writes(offset, data + 1)?;
        port.reads(offset, data, "a second write needs a second key")?;
    }
    port.writes(PMUSLEEP, 1)?;
    port.cycles(20)?;
    port.drives(AWAKE_OUTPUTS, "nor does it sleep without one")
}

fn pmu_key_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reads(PMUKEY, 0, "closed")?;
    port.writes(PMUKEY, KEY)?;
    port.reads(PMUKEY, 1, "open")?;
    port.writes(PMUIE, 1)?;
    port.reads(PMUKEY, 0, "closed again")
}

/// Every output in turn, behind delays of 1, 2, 4 and so on.
fn pmu_program(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::awake(wrong)?;
    let program = [0x010, 0x021, 0x082, 0x103, 0x204, 0x035, 0x3F0, 0x0B1];
    for (at, instruction) in program.into_iter().enumerate() {
        port.power(PMUSLEEPI + 4 * at as u64, instruction)?;
    }
    port.power(PMUSLEEP, 1)?;
    port.cycles(1)?;
    let mut before = AWAKE_OUTPUTS;
    for instruction in program {
        port.cycles((1 << (instruction & 0xF)) - 1)?;
        port.drives(before, "the delay is not over")?;
        port.cycles(1)?;
        before = instruction & OUTPUTS;
        port.drives(before, "the new outputs")?;
    }
    for (bit, output) in [PMU_OUT_0, PMU_OUT_1].into_iter().enumerate() {
        held(output == 0x10 << bit, || format!("pmu_out_{bit}"))?;
    }
    held([CORERST, HFCLKRST, ISOLATE] == [0x80, 0x100, 0x200], || {
        "their bits".into()
    })
}

/// The choice: an output like the others.
fn pmu_bit_6(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::awake(wrong)?;
    port.power(PMUSLEEPI + 28, 0x040)?;
    port.power(PMUSLEEP, 1)?;
    port.cycles(9)?;
    port.drives(0x040, "bit 6 alone")
}

fn pmu_default(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let wakeup = [0x3F0, 0x2F8, 0x030, 0x030, 0x030, 0x030, 0x030, 0x030];
    let sleep = [0x2F0, 0x3F0, 0x3D0, 0x3C0, 0x3C0, 0x3C0, 0x3C0, 0x3C0];
    for (at, instruction) in wakeup.into_iter().chain(sleep).enumerate() {
        port.reads(PMUWAKEUPI + 4 * at as u64, instruction, "by default")?;
    }
    Ok(())
}

fn pmu_reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for _ in 0..2 {
        port.drives(OUTPUTS, "all are set")?;
        port.cycles(256)?;
        port.drives(OUTPUTS, "1 and 255 cycles")?;
        port.cycles(1)?;
        port.drives(OUTPUTS & !HFCLKRST, "1 and 256 cycles")?;
        port.cycles(1)?;
        port.drives(AWAKE_OUTPUTS, "and one more")?;
        port.reset(Cause::External);
    }
    Ok(())
}

fn pmu_sleep(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::awake(wrong)?;
    port.power(PMUIE, 4)?;
    for value in [1, 0, ALL] {
        port.power(PMUSLEEP, value)?;
        port.cycles(1000)?;
        port.drives(ASLEEP_OUTPUTS, "it sleeps on")?;
        port.is_woken_by_the_pin()?;
        port.cycles(1000)?;
        port.drives(AWAKE_OUTPUTS, "it stays awake")?;
    }
    Ok(())
}

/// The choice: 0.
fn sleep_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::awake(wrong)?;
    port.power(PMUSLEEP, 1)?;
    port.reads(PMUSLEEP, 0, "pmusleep")
}

/// The choice: it is kept until the program has ended.
fn sleep_early(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(RTCCMP0, ALL)?;
    port.cycles(258)?;
    port.power(PMUSLEEP, 1)?;
    port.cycles(TO_WAKE - 258)?;
    port.drives(AWAKE_OUTPUTS, "the program runs to its end")?;
    port.cycles(9)?;
    port.drives(ASLEEP_OUTPUTS, "then it sleeps")
}

/// The choice: one.
fn pmu_start(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::awake(wrong)?;
    port.power(PMUIE, 2)?;
    port.power(PMUSLEEP, 1)?;
    port.cycles(1)?;
    port.drives(AWAKE_OUTPUTS, "the request is seen")?;
    port.cycles(1)?;
    port.drives(0x2F0, "the first instruction waits one cycle")?;
    port.cycles(7)?;
    port.power(PMUWAKEUPI, 0x010)?;
    port.writes(RTCCMP0, 0)?;
    port.cycles(1)?;
    port.drives(ASLEEP_OUTPUTS, "the event is seen")?;
    port.cycles(1)?;
    port.drives(0x010, "the first instruction waits one cycle")
}

fn dwakeup(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::awake(wrong)?;
    port.falls_asleep(4)?;
    for _ in 0..3 {
        port.dwakeup(true);
        port.cycles(1)?;
        port.dwakeup(false);
        port.cycles(1)?;
    }
    port.cycles(TO_WAKE)?;
    port.drives(ASLEEP_OUTPUTS, "never two edges in a row")?;
    port.dwakeup(true);
    port.cycles(2)?;
    port.dwakeup(false);
    port.cycles(1 + TO_WAKE)?;
    port.drives(AWAKE_OUTPUTS, "two edges")
}

fn pmuie(wrong: Option<Wrong>) -> Result<(), String> {
    for (enabled, cause) in [(2, 1), (4, 2)] {
        let mut port = Port::awake(wrong)?;
        port.falls_asleep(6 - enabled)?;
        let happens = |port: &mut Port| {
            if cause == 1 {
                port.writes(RTCCMP0, 0)
            } else {
                port.dwakeup(true);
                Ok(())
            }
        };
        happens(&mut port)?;
        port.cycles(3 + TO_WAKE)?;
        port.drives(ASLEEP_OUTPUTS, "this event is not enabled")?;
        port.power(PMUIE, enabled)?;
        port.cycles(3 + TO_WAKE)?;
        port.drives(AWAKE_OUTPUTS, "now it is")?;
    }
    Ok(())
}

/// The choice: nothing.
fn wake_other(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::awake(wrong)?;
    port.falls_asleep(0b1001)?;
    port.reads(PMUIE, 0b1001, "they are kept")?;
    port.writes(RTCCMP0, 0)?;
    port.dwakeup(true);
    port.cycles(3 + TO_WAKE)?;
    port.drives(ASLEEP_OUTPUTS, "neither lets an event wake")
}

/// The choice: at once.
fn wake_pending(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::awake(wrong)?;
    port.writes(RTCCMP0, 0)?;
    port.power(PMUIE, 2)?;
    port.power(PMUSLEEP, 1)?;
    port.cycles(9)?;
    port.drives(ASLEEP_OUTPUTS, "it falls asleep")?;
    port.cycles(1 + TO_WAKE)?;
    port.drives(AWAKE_OUTPUTS, "and is woken")
}

/// The choice: the counter is the cause.
fn wake_both(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::awake(wrong)?;
    port.falls_asleep(6)?;
    port.dwakeup(true);
    port.cycles(2)?;
    port.writes(RTCCMP0, 0)?;
    port.cycles(1)?;
    port.reads(PMUCAUSE, 1, "both in one cycle")
}

/// The two fields are read where the model has them, which is a choice of its own.
fn cause(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::awake(wrong)?;
    for (reset, number) in [
        (Cause::External, 1),
        (Cause::Watchdog, 2),
        (Cause::PowerOn, 0),
    ] {
        port.reset(reset);
        port.dog(WDOGCMP0, 0xFFFF)?;
        port.writes(RTCCMP0, ALL)?;
        port.cycles(TO_WAKE)?;
        port.reads(PMUCAUSE, number << 8, "after a reset")?;
        port.falls_asleep(6)?;
        port.is_woken_by_the_pin()?;
        port.reads(PMUCAUSE, number << 8 | 2, "the pin")?;
        port.power(PMUSLEEP, 1)?;
        port.cycles(9)?;
        port.writes(RTCCMP0, 0)?;
        port.cycles(1 + TO_WAKE)?;
        port.reads(PMUCAUSE, number << 8 | 1, "the counter")?;
    }
    Ok(())
}

/// The choice: the bits 0 and 1, and the bits 8 and 9.
fn cause_layout(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.reset(Cause::Watchdog);
    port.reads(PMUCAUSE, 0x200, "reset by the watchdog")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for reset in [Cause::External, Cause::Watchdog, Cause::PowerOn] {
        port.writes(RTCCMP0, ALL)?;
        port.writes(RTCCFG, ENALWAYS)?;
        port.writes(LFROSCCFG, 0)?;
        port.writes(LFCLKMUX, 1)?;
        port.dog(WDOGCFG, RSTEN | ENALWAYS | COREAWAKE)?;
        port.power(PMUIE, 6)?;
        port.writes(WDOGKEY, KEY)?;
        port.writes(PMUKEY, KEY)?;
        port.reset(reset);
        port.reads(WDOGCFG, 0, "no enable")?;
        let rtccfg = port.load(RTCCFG, W).unwrap() as u32;
        held(rtccfg & !IP0 == 0, || format!("rtccfg is {rtccfg:#x}"))?;
        port.reads(LFROSCCFG, 0xC010_0004, "trim 16, by 5")?;
        port.reads(LFCLKMUX, TOP, "the ring")?;
        port.reads(PMUIE, 1, "pmuie")?;
        port.reads(WDOGKEY, 0, "closed")?;
        port.reads(PMUKEY, 0, "closed")?;
    }
    Ok(())
}

/// The choice: 0 after power-on, and left alone by any other reset.
fn reset_kept(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let plain = [RTCCOUNTLO, RTCCOUNTHI, RTCCMP0, BACKUP, BACKUP_LAST];
    for (cause, is_kept) in [
        (Cause::External, true),
        (Cause::Watchdog, true),
        (Cause::PowerOn, false),
    ] {
        for offset in plain {
            port.writes(offset, 0x77)?;
        }
        port.dog(WDOGCOUNT, 0x77)?;
        port.dog(WDOGCMP0, 0x77)?;
        port.dog(WDOGCFG, IP0 | ZEROCMP | 5)?;
        port.reset(cause);
        let kept = |value| if is_kept { value } else { 0 };
        for offset in plain.into_iter().chain([WDOGCOUNT, WDOGCMP0]) {
            port.reads(offset, kept(0x77), "after a reset")?;
        }
        port.reads(WDOGCFG, kept(IP0 | ZEROCMP | 5), "after a reset")?;
    }
    Ok(())
}

#[test]
fn the_registry_realizes_every_declared_check() {
    let contract = include_str!("../../../../profiles/sifive-aon-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    assert_eq!(CHECKS.len(), 96);
}

#[test]
fn every_check_keeps_the_model_and_refuses_its_wrong_block() {
    run(CHECKS);
}

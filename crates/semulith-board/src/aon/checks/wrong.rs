//! Always-on domains that each break one of the contract's 48 obligations, for its negative checks.
use super::super::*;

/// A domain that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// The registers lie in reverse order.
    RegistersReversed,
    /// A byte is answered.
    AnswersBytes,
    /// An offset without a register reads all ones.
    OnesInTheGaps,
    /// The reserved bits of `wdogcfg` keep what is written.
    KeepsReservedBits,
    /// `SiFiveBandgap` keeps what is written.
    BandgapKeeps,
    /// Only every other cycle does anything.
    EveryOtherCycle,
    /// The ring is divided by the value of its field, and by 1 for 0.
    DividesByTheValue,
    /// The ring has a frequency of its own, not the board's.
    OwnCurve,
    /// The bit of the pad is the other way round.
    PadReadsReversed,
    /// `lfextclk_sel` does nothing.
    SoftwareCannotSelect,
    /// Bit 31 of the count keeps what is written.
    CountHas32Bits,
    /// The watchdog counts while the processor sleeps.
    CountsAsleep,
    /// `wdogs` is the lowest 16 bits, whatever the scale.
    WatchdogHasNoScale,
    /// An equal count does not match.
    MatchesOnlyAbove,
    /// `wdogzerocmp` does nothing.
    NeverZero,
    /// The pending bit goes off with the comparison.
    WatchdogIpFollows,
    /// The watchdog bites without `wdogrsten`.
    BitesWithoutEnable,
    /// The watchdog can be written without a key.
    WatchdogNeedsNoKey,
    /// `wdogkey` reads 0.
    WatchdogKeyReadsZero,
    /// Another value than the key leaves a lock as it is.
    OtherValueLeavesItOpen,
    /// Any value feeds the watchdog.
    EatsAnything,
    /// The upper half of the count keeps 32 bits.
    HighHas32Bits,
    /// The real-time counter needs no enable.
    RtcAlwaysCounts,
    /// `rtcs` is the low half, whatever the scale.
    RtcHasNoScale,
    /// An equal count does not match.
    RtcMatchesOnlyAbove,
    /// A write to `rtccfg` clears the pending bit.
    RtcIpCanBeCleared,
    /// The pending bit stays until a greater compare value is written.
    RtcIpSticks,
    /// The backup registers lose their values in sleep.
    BackupIsLostAsleep,
    /// There are backup registers behind the sixteenth.
    HasMoreBackups,
    /// The power unit can be written without a key.
    PowerUnitNeedsNoKey,
    /// `pmukey` reads 0.
    PowerUnitKeyReadsZero,
    /// An instruction waits for n cycles, not for 2^n.
    DelayIsLinear,
    /// Bit 6 is no output.
    DropsBit6,
    /// The sleep program is empty after a reset.
    NoDefaultForSleep,
    /// The chip runs at once after a reset.
    StartsAwake,
    /// A 0 in `pmusleep` is no request.
    ZeroIsNoRequest,
    /// `pmusleep` reads what was written.
    ReadsTheRequest,
    /// A request during the wakeup program is lost.
    ForgetsAnEarlyRequest,
    /// A program begins a cycle later.
    StartsLate,
    /// One edge accepts the pin.
    OneEdgeIsEnough,
    /// The bits of the two events are swapped.
    EventsSwapped,
    /// Bit 0 of `pmuie` forbids sleep.
    BitZeroKeepsAwake,
    /// An event that is there already does not wake.
    SleepsOverAnOldEvent,
    /// Of two events the pin is the cause.
    PinComesFirst,
    /// A wakeup clears the cause of the reset.
    WakeupForgetsTheReset,
    /// `resetcause` is in the bits 2 and 3.
    ResetCauseIsNextToIt,
    /// A reset leaves the enables of both counters.
    ResetKeepsTheEnables,
    /// Every reset clears the registers that have no reset value.
    EveryResetClears,
}

/// The domain under examination: the model, or the model with one thing wrong.
pub struct Port {
    aon: Aon,
    wrong: Option<Wrong>,
    /// The last word that was stored, and where.
    stored: u32,
    place: u64,
    /// The next cycle does nothing.
    skips: bool,
    /// The pending bit of the real-time counter, where it is one of its own.
    rtc_ip: bool,
    /// Events that were there when the chip fell asleep.
    old: u32,
}

const EVENTS: u32 = 0b110;

impl Port {
    pub fn new(sources: Sources, wrong: Option<Wrong>) -> Self {
        let mut port = Self {
            aon: Aon::new(sources),
            wrong,
            stored: 0,
            place: 0,
            skips: false,
            rtc_ip: false,
            old: 0,
        };
        let before = port.aon.clone();
        port.after_reset(&before);
        port
    }

    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    pub fn off_map(&self) -> u64 {
        self.aon.off_map()
    }

    pub fn reset(&mut self, cause: Cause) {
        let before = self.aon.clone();
        self.aon.reset(cause);
        self.after_reset(&before);
    }

    fn after_reset(&mut self, before: &Aon) {
        match self.wrong {
            Some(Wrong::NoDefaultForSleep) => self.aon.sleep = [0; 8],
            Some(Wrong::StartsAwake) => (self.aon.outputs, self.aon.phase) = (0x30, AWAKE),
            Some(Wrong::ResetKeepsTheEnables) => {
                self.aon.wdogcfg = before.wdogcfg;
                self.aon.rtccfg = before.rtccfg;
            }
            Some(Wrong::EveryResetClears) => {
                self.aon.backup = [0; 16];
                (self.aon.rtccount, self.aon.rtccmp0) = (0, 0);
                (self.aon.wdogcount, self.aon.wdogcmp0) = (0, 0);
            }
            _ => {}
        }
    }

    pub fn dwakeup(&mut self, is_low: bool) {
        self.aon.dwakeup(is_low);
    }

    pub fn lfclk(&self) -> Option<u64> {
        let mut aon = self.aon.clone();
        match self.wrong {
            Some(Wrong::DividesByTheValue) if aon.lfrosccfg & 0x3F != 0 => aon.lfrosccfg -= 1,
            Some(Wrong::OwnCurve) => aon.sources.ring[16] = 160_000,
            Some(Wrong::SoftwareCannotSelect) => aon.lfclkmux = 0,
            _ => {}
        }
        aon.lfclk()
    }

    pub fn outputs(&self) -> u32 {
        let dropped = if self.is(Wrong::DropsBit6) { 0x40 } else { 0 };
        self.aon.outputs() & !dropped
    }

    pub fn watchdog_interrupt(&self) -> bool {
        self.aon.watchdog_interrupt()
    }

    pub fn rtc_interrupt(&self) -> bool {
        match self.wrong {
            Some(Wrong::RtcMatchesOnlyAbove) => self.aon.rtcs() > self.aon.rtccmp0,
            Some(Wrong::RtcIpCanBeCleared | Wrong::RtcIpSticks) => self.rtc_ip,
            _ => self.aon.rtc_interrupt(),
        }
    }

    pub fn tick(&mut self) -> bool {
        // With nothing wrong this is the model, and nothing is put right behind its back.
        if self.wrong.is_none() {
            return self.aon.tick();
        }
        let before = self.aon.clone();
        let aon = &mut self.aon;
        // What the wrong domain takes for something else during this cycle.
        match self.wrong {
            Some(Wrong::EveryOtherCycle) => {
                self.skips = !self.skips;
                if self.skips {
                    return false;
                }
            }
            Some(Wrong::CountsAsleep) if aon.wdogcfg & COREAWAKE != 0 => aon.wdogcfg |= ENALWAYS,
            Some(Wrong::MatchesOnlyAbove) => aon.wdogcmp0 += 1,
            Some(Wrong::NeverZero) => aon.wdogcfg &= !ZEROCMP,
            Some(Wrong::BitesWithoutEnable) => aon.wdogcfg |= RSTEN,
            Some(Wrong::RtcAlwaysCounts) => aon.rtccfg |= ENALWAYS,
            Some(Wrong::DelayIsLinear) if matches!(aon.phase, WAKING | FALLING_ASLEEP) => {
                aon.left = aon.left.min((aon.instruction() & 0xF).max(1));
            }
            Some(Wrong::OneEdgeIsEnough) if aon.seen & 1 != 0 => aon.seen = 0b11,
            Some(Wrong::EventsSwapped) => {
                aon.pmuie = aon.pmuie & !EVENTS | (aon.pmuie & 2) << 1 | (aon.pmuie & 4) >> 1;
            }
            Some(Wrong::BitZeroKeepsAwake) if aon.pmuie & 1 != 0 => aon.wants_sleep = false,
            Some(Wrong::SleepsOverAnOldEvent) if aon.phase == ASLEEP => {
                self.old &= before.events();
                aon.pmuie &= !self.old;
            }
            _ => {}
        }
        let bites = self.aon.tick();
        let events = self.aon.events();
        let aon = &mut self.aon;
        if bites {
            self.after_reset(&before);
            return true;
        }
        aon.wdogcfg = aon.wdogcfg & IP0 | before.wdogcfg;
        aon.rtccfg = before.rtccfg;
        aon.wdogcmp0 = before.wdogcmp0;
        aon.pmuie = before.pmuie;
        let has_begun = aon.phase != before.phase && matches!(aon.phase, WAKING | FALLING_ASLEEP);
        match self.wrong {
            Some(Wrong::WatchdogIpFollows) if aon.wdogs() < aon.wdogcmp0 => aon.wdogcfg &= !IP0,
            Some(Wrong::RtcIpSticks) => self.rtc_ip |= events & 2 != 0,
            Some(Wrong::RtcIpCanBeCleared) => self.rtc_ip = events & 2 != 0,
            Some(Wrong::BackupIsLostAsleep) if aon.phase == ASLEEP => aon.backup = [0; 16],
            Some(Wrong::StartsLate) if has_begun => aon.left += 1,
            Some(Wrong::SleepsOverAnOldEvent) if before.phase == FALLING_ASLEEP => {
                self.old = events
            }
            Some(Wrong::PinComesFirst) if has_begun && before.seen == 0b11 => {
                aon.wakeupcause = if aon.phase == WAKING { 2 } else { 0 };
            }
            Some(Wrong::WakeupForgetsTheReset) if has_begun => aon.resetcause = 0,
            _ => {}
        }
        false
    }

    pub fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        if self.wrong.is_none() {
            return self.aon.load(offset, width);
        }
        let offset = self.at(offset);
        if width == AccessWidth::B && self.is(Wrong::AnswersBytes) {
            return Ok(0);
        }
        if self.is(Wrong::HasMoreBackups) && (0x0C0..0x100).contains(&offset) {
            return Ok(self.stored.into());
        }
        let strays = self.aon.off_map();
        let value = self.aon.load(offset, width)? as u32;
        let aon = &self.aon;
        let value = match (self.wrong, offset) {
            (Some(Wrong::OnesInTheGaps), _) if aon.off_map() > strays => u32::MAX,
            (Some(Wrong::KeepsReservedBits), WDOGCFG) => value | self.stored & 0xF0,
            (Some(Wrong::BandgapKeeps), BANDGAP) => self.stored,
            (Some(Wrong::PadReadsReversed), LFCLKMUX) => value ^ TOP,
            (Some(Wrong::CountHas32Bits), WDOGCOUNT) => value | self.stored & TOP,
            (Some(Wrong::WatchdogHasNoScale), WDOGS) => aon.wdogcount & 0xFFFF,
            (Some(Wrong::WatchdogKeyReadsZero), WDOGKEY) => 0,
            (Some(Wrong::HighHas32Bits), RTCCOUNTHI) if self.place == offset => self.stored,
            (Some(Wrong::RtcHasNoScale), RTCS) => aon.rtccount as u32,
            (_, RTCCFG) => value & !IP0 | if self.rtc_interrupt() { IP0 } else { 0 },
            (Some(Wrong::PowerUnitKeyReadsZero), PMUKEY) => 0,
            (Some(Wrong::ReadsTheRequest), PMUSLEEP) => self.stored,
            (Some(Wrong::ResetCauseIsNextToIt), PMUCAUSE) => aon.wakeupcause | aon.resetcause << 2,
            _ => value,
        };
        Ok(value.into())
    }

    pub fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        let offset = self.at(offset);
        let open = (self.aon.wdog_is_open, self.aon.pmu_is_open);
        let mut data = data;
        match self.wrong {
            Some(Wrong::WatchdogNeedsNoKey) => self.aon.wdog_is_open = true,
            Some(Wrong::PowerUnitNeedsNoKey) => self.aon.pmu_is_open = true,
            Some(Wrong::EatsAnything) if offset == WDOGFEED => data = FOOD.into(),
            _ => {}
        }
        self.aon.store(offset, width, data)?;
        (self.stored, self.place) = (data as u32, offset);
        let aon = &mut self.aon;
        match (self.wrong, offset) {
            (Some(Wrong::OtherValueLeavesItOpen), WDOGKEY | PMUKEY) if data as u32 != KEY => {
                (aon.wdog_is_open, aon.pmu_is_open) = open;
            }
            (Some(Wrong::ZeroIsNoRequest), PMUSLEEP) if data == 0 => aon.wants_sleep = false,
            (Some(Wrong::ForgetsAnEarlyRequest), PMUSLEEP) if aon.phase == WAKING => {
                aon.wants_sleep = false;
            }
            (Some(Wrong::RtcIpCanBeCleared), RTCCFG) => self.rtc_ip = data as u32 & IP0 != 0,
            (Some(Wrong::RtcIpCanBeCleared | Wrong::RtcIpSticks), RTCCMP0) => {
                self.rtc_ip = aon.rtc_interrupt();
            }
            _ => {}
        }
        Ok(())
    }

    fn at(&self, offset: u64) -> u64 {
        if self.is(Wrong::RegistersReversed) && offset <= PMUKEY {
            PMUKEY - offset
        } else {
            offset
        }
    }
}

impl Aon {
    /// The events that are there, at the bits of `pmuie`.
    fn events(&self) -> u32 {
        u32::from(self.rtc_interrupt()) << 1 | u32::from(self.seen == 0b11) << 2
    }
}

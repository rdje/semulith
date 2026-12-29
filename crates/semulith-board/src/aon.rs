//! The always-on domain of the FE310-G002 (manual v1p7, §6.7, §6.8 and §13 to §16), unit `sifive-aon-lab-v0`:
//! the slow clock, a watchdog, a real-time counter, sixteen words that outlast sleep, and the unit that puts the
//! rest of the chip to sleep and wakes it.
//!
//! [`Aon::tick`] is one cycle of the slow clock, `lfclk`; how fast that is says [`Aon::lfclk`]. Whoever composes
//! the chip holds the processor and its devices in reset while [`Aon::outputs`] has [`CORERST`], and resets the
//! whole chip when a tick says that the watchdog has bitten.
//!
//! The manual leaves these points open. A board that composes the block answers each in its `board.sexp`;
//! until one does, the model does this:
//!
//! - `ACCESS-OTHER`: a misaligned access is refused as such, and one of another width with an access fault.
//! - `RESERVED`, `RESERVED-BITS`, `BACKUP-COUNT`: they read 0 and ignore writes. [`Aon::off_map`] counts the
//!   accesses to an offset that the map does not name, and the writes to a register that can only be read.
//! - `NAMED`: the two registers that the map names and nothing describes read 0 and ignore writes.
//! - `LFROSC-CURVE`: the frequencies are the board's, [`Sources`].
//! - `LFCLK-SOFTWARE`: a 1 in `lfextclk_sel` selects the clock at the pad, whatever the other pad says.
//! - `KEY-READ`, `KEY-OTHER`: `wdogkey` reads its bit, and another value than the key closes both locks.
//! - `RTC-IP-WRITE`, `RTC-IP-FALLS`: the bit cannot be written, and goes off with the comparison.
//! - `PMU-BIT-6`: it is an output like the others, and nothing is connected to it.
//! - `SLEEP-READ`, `SLEEP-EARLY`: `pmusleep` reads 0, and a request is kept until the wakeup program has ended.
//! - `PMU-START`: one cycle after the request or the event the first delay begins.
//! - `WAKE-OTHER`, `WAKE-PENDING`, `WAKE-BOTH`: the bits 0 and 3 of `pmuie` do nothing; an event that is there
//!   when the sleep program ends wakes at once; of two events the counter is the cause.
//! - `CAUSE-LAYOUT`: `wakeupcause` is in the bits 0 and 1 of `pmucause`, and `resetcause` in the bits 8 and 9.
//! - `RESET-KEPT`: what has no value after a reset is 0 after power-on, and any other reset leaves it.
use crate::bus::one_word;
use semulith_core::env::{AccessWidth, Failure};

// Offsets of the watchdog's registers: its settings, its count, the scaled count, food, key and compare value.
const WDOGCFG: u64 = 0x000;
const WDOGCOUNT: u64 = 0x008;
const WDOGS: u64 = 0x010;
const WDOGFEED: u64 = 0x018;
const WDOGKEY: u64 = 0x01C;
const WDOGCMP0: u64 = 0x020;
// Offsets of the counter's: its settings, both halves of its count, the scaled count and the compare value.
const RTCCFG: u64 = 0x040;
const RTCCOUNTLO: u64 = 0x048;
const RTCCOUNTHI: u64 = 0x04C;
const RTCS: u64 = 0x050;
const RTCCMP0: u64 = 0x060;
// Offsets of the slow clock's.
const LFROSCCFG: u64 = 0x070;
const LFCLKMUX: u64 = 0x07C;
// Offset of the first of sixteen backup registers, and of the last.
const BACKUP: u64 = 0x080;
const BACKUP_LAST: u64 = 0x0BC;
// Offsets of the power unit's: two programs of eight instructions, the events that wake, the cause, the
// request to sleep, and the key.
const PMUWAKEUPI: u64 = 0x100;
const PMUSLEEPI: u64 = 0x120;
const PMUIE: u64 = 0x140;
const PMUCAUSE: u64 = 0x144;
const PMUSLEEP: u64 = 0x148;
const PMUKEY: u64 = 0x14C;
// Offsets of the two registers that have a name and no description.
const BANDGAP: u64 = 0x210;
const AONCFG: u64 = 0x300;

// What opens the watchdog's registers, or the power unit's, for one write.
const KEY: u32 = 0x0051_F15E;
// What feeds the watchdog.
const FOOD: u32 = 0x0D09_F00D;

/// The first pin with which a program of the power unit switches a supply on.
pub const PMU_OUT_0: u32 = 1 << 4;
/// The second.
pub const PMU_OUT_1: u32 = 1 << 5;
/// The reset of the processor and its devices.
pub const CORERST: u32 = 1 << 7;
/// The reset of the fast clock.
pub const HFCLKRST: u32 = 1 << 8;
/// The rest of the chip is cut off from this domain.
pub const ISOLATE: u32 = 1 << 9;
const OUTPUTS: u32 = 0x3F0;

const SCALE: u32 = 0xF;
const RSTEN: u32 = 1 << 8;
const ZEROCMP: u32 = 1 << 9;
const ENALWAYS: u32 = 1 << 12;
const COREAWAKE: u32 = 1 << 13;
const IP0: u32 = 1 << 28;
const ENABLE: u32 = 1 << 30;
const TOP: u32 = 1 << 31;

/// What the power unit does. The programs run in the first and in the last.
const WAKING: u8 = 0;
const AWAKE: u8 = 1;
const FALLING_ASLEEP: u8 = 2;
const ASLEEP: u8 = 3;

/// What makes the slow clock, which the board knows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sources {
    /// The ring oscillator's frequency in Hz at each value of its trim, before it is divided.
    pub ring: [u32; 32],
    /// The frequency in Hz of the clock at the pad `psdlfaltclk`. 0 if there is none.
    pub external: u32,
    /// The pad `psdlfaltclksel` is tied low, which selects that clock.
    pub selects_external: bool,
}

carried!(Sources {
    ring,
    external,
    selects_external
});

/// Why the chip was reset (Table 46).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// Power was applied.
    PowerOn = 0,
    /// The reset pin was low.
    External = 1,
    /// The watchdog was not fed.
    Watchdog = 2,
}

/// The domain: its registers, and where its power unit is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Aon {
    sources: Sources,
    lfrosccfg: u32,
    lfclkmux: u32,
    wdogcfg: u32,
    wdogcount: u32,
    wdogcmp0: u32,
    wdog_is_open: bool,
    rtccfg: u32,
    rtccount: u64,
    rtccmp0: u32,
    backup: [u32; 16],
    wakeup: [u32; 8],
    sleep: [u32; 8],
    pmuie: u32,
    wakeupcause: u32,
    resetcause: u32,
    pmu_is_open: bool,
    wants_sleep: bool,
    phase: u8,
    /// The instruction that is waiting, and the cycles that it still waits.
    at: usize,
    left: u32,
    outputs: u32,
    /// The pin `dwakeup_n` is low, and what the last two edges of the clock saw there.
    dwakeup: bool,
    seen: u8,
    off_map: u64,
}

carried!(Aon {
    sources,
    lfrosccfg,
    lfclkmux,
    wdogcfg,
    wdogcount,
    wdogcmp0,
    wdog_is_open,
    rtccfg,
    rtccount,
    rtccmp0,
    backup,
    wakeup,
    sleep,
    pmuie,
    wakeupcause,
    resetcause,
    pmu_is_open,
    wants_sleep,
    phase,
    at,
    left,
    outputs,
    dwakeup,
    seen,
    off_map
});

impl Aon {
    /// The domain when power is applied.
    #[must_use]
    pub fn new(sources: Sources) -> Self {
        let mut aon = Self {
            sources,
            lfrosccfg: 0,
            lfclkmux: 0,
            wdogcfg: 0,
            wdogcount: 0,
            wdogcmp0: 0,
            wdog_is_open: false,
            rtccfg: 0,
            rtccount: 0,
            rtccmp0: 0,
            backup: [0; 16],
            wakeup: [0; 8],
            sleep: [0; 8],
            pmuie: 0,
            wakeupcause: 0,
            resetcause: 0,
            pmu_is_open: false,
            wants_sleep: false,
            phase: WAKING,
            at: 0,
            left: 0,
            outputs: 0,
            dwakeup: false,
            seen: 0,
            off_map: 0,
        };
        aon.reset(Cause::PowerOn);
        aon
    }

    /// The reset of the whole chip (§13.3). The power unit then runs its wakeup program.
    pub fn reset(&mut self, cause: Cause) {
        if cause == Cause::PowerOn {
            (self.wdogcfg, self.wdogcount, self.wdogcmp0) = (0, 0, 0);
            (self.rtccfg, self.rtccount, self.rtccmp0) = (0, 0, 0);
            self.backup = [0; 16];
        }
        self.wdogcfg &= !(RSTEN | ENALWAYS | COREAWAKE);
        self.rtccfg &= !ENALWAYS;
        self.lfrosccfg = ENABLE | 16 << 16 | 4;
        self.lfclkmux = 0;
        self.wakeup = [0x3F0, 0x2F8, 0x030, 0x030, 0x030, 0x030, 0x030, 0x030];
        self.sleep = [0x2F0, 0x3F0, 0x3D0, 0x3C0, 0x3C0, 0x3C0, 0x3C0, 0x3C0];
        self.pmuie = 1;
        self.wakeupcause = 0;
        self.resetcause = cause as u32;
        (self.wdog_is_open, self.pmu_is_open) = (false, false);
        self.wants_sleep = false;
        self.seen = 0;
        self.outputs = OUTPUTS;
        self.begin(WAKING);
    }

    /// Say whether the pin `dwakeup_n` is low.
    pub fn dwakeup(&mut self, is_low: bool) {
        self.dwakeup = is_low;
    }

    /// The frequency in Hz of the slow clock, rounded down. `None` if it stands still.
    #[must_use]
    pub fn lfclk(&self) -> Option<u64> {
        if self.sources.selects_external || self.lfclkmux != 0 {
            let external = self.sources.external;
            return (external != 0).then_some(external.into());
        }
        self.ring()
    }

    fn ring(&self) -> Option<u64> {
        let ring = self.sources.ring[(self.lfrosccfg >> 16 & 0x1F) as usize];
        let ratio = (self.lfrosccfg & 0x3F) + 1;
        (self.lfrosccfg & ENABLE != 0).then_some(u64::from(ring / ratio))
    }

    /// One cycle of the slow clock. True if the watchdog has bitten: the domain has reset itself, and the rest
    /// of the chip has to be reset too.
    #[must_use]
    pub fn tick(&mut self) -> bool {
        let is_awake = self.outputs & CORERST == 0;
        self.sequence();
        self.seen = (self.seen << 1 | u8::from(self.dwakeup)) & 0b11;
        if self.rtccfg & ENALWAYS != 0 {
            self.rtccount = (self.rtccount + 1) & 0xFFFF_FFFF_FFFF;
        }
        let matches = self.wdogs() >= self.wdogcmp0;
        let counts = self.wdogcfg & ENALWAYS != 0 || self.wdogcfg & COREAWAKE != 0 && is_awake;
        if matches {
            self.wdogcfg |= IP0;
        }
        if matches && self.wdogcfg & ZEROCMP != 0 {
            self.wdogcount = 0;
        } else if counts {
            self.wdogcount = (self.wdogcount + 1) & !TOP;
        }
        let bites = matches && self.wdogcfg & RSTEN != 0;
        if bites {
            self.reset(Cause::Watchdog);
        }
        bites
    }

    /// The watchdog's interrupt.
    #[must_use]
    pub fn watchdog_interrupt(&self) -> bool {
        self.wdogcfg & IP0 != 0
    }

    /// The real-time counter's interrupt.
    #[must_use]
    pub fn rtc_interrupt(&self) -> bool {
        self.rtcs() >= self.rtccmp0
    }

    /// The domain will do something by itself: its power unit runs a program or can be woken, or the watchdog can bite.
    #[must_use]
    pub fn may_act(&self) -> bool {
        if self.lfclk().is_none() {
            return false;
        }
        let is_awake = self.outputs & CORERST == 0;
        let counts = self.wdogcfg & ENALWAYS != 0 || self.wdogcfg & COREAWAKE != 0 && is_awake;
        let bites = self.wdogcfg & RSTEN != 0 && (counts || self.wdogs() >= self.wdogcmp0);
        let moves = match self.phase {
            AWAKE => self.wants_sleep,
            ASLEEP => {
                let rings = self.rtccfg & ENALWAYS != 0 || self.rtc_interrupt();
                self.pmuie & (u32::from(rings) << 1 | u32::from(self.dwakeup) << 2) != 0
            }
            _ => true,
        };
        moves || bites
    }

    /// The signals of the power unit, each at its bit of an instruction.
    #[must_use]
    pub fn outputs(&self) -> u32 {
        self.outputs
    }

    /// Accesses to a place where nothing is to be read or written, which a guest cannot see.
    #[must_use]
    pub fn off_map(&self) -> u64 {
        self.off_map
    }

    fn wdogs(&self) -> u32 {
        self.wdogcount >> (self.wdogcfg & SCALE) & 0xFFFF
    }

    fn rtcs(&self) -> u32 {
        (self.rtccount >> (self.rtccfg & SCALE)) as u32
    }

    /// Start the program of a phase.
    fn begin(&mut self, phase: u8) {
        self.phase = phase;
        self.at = 0;
        self.wait();
    }

    /// Load the delay of the instruction that is next.
    fn wait(&mut self) {
        self.left = 1 << (self.instruction() & 0xF);
    }

    fn instruction(&self) -> u32 {
        let program = if self.phase == WAKING {
            &self.wakeup
        } else {
            &self.sleep
        };
        program[self.at % 8]
    }

    /// One cycle of the power unit.
    fn sequence(&mut self) {
        match self.phase {
            AWAKE => {
                if std::mem::take(&mut self.wants_sleep) {
                    self.begin(FALLING_ASLEEP);
                }
            }
            ASLEEP => {
                let events =
                    u32::from(self.rtc_interrupt()) << 1 | u32::from(self.seen == 0b11) << 2;
                let events = events & self.pmuie;
                if events != 0 {
                    self.wakeupcause = events.trailing_zeros();
                    self.begin(WAKING);
                }
            }
            _ => {
                self.left = self.left.saturating_sub(1);
                if self.left == 0 {
                    self.outputs = self.instruction() & OUTPUTS;
                    self.at += 1;
                    if self.at == 8 {
                        self.phase = if self.phase == WAKING { AWAKE } else { ASLEEP };
                    } else {
                        self.wait();
                    }
                }
            }
        }
    }

    /// A guest load of `width` at `offset`, in raw bits.
    ///
    /// # Errors
    /// [`Failure::Misaligned`] for an offset that is not a multiple of the width, and
    /// [`Failure::AccessFault`] for another width than 32 bits.
    pub fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        one_word(offset, width)?;
        let word = (offset / 4) as usize;
        let when = |is_set, bit| if is_set { bit } else { 0 };
        let value = match offset {
            WDOGCFG => self.wdogcfg,
            WDOGCOUNT => self.wdogcount,
            WDOGS => self.wdogs(),
            WDOGKEY => self.wdog_is_open.into(),
            WDOGCMP0 => self.wdogcmp0,
            RTCCFG => self.rtccfg | when(self.rtc_interrupt(), IP0),
            RTCCOUNTLO => self.rtccount as u32,
            RTCCOUNTHI => (self.rtccount >> 32) as u32,
            RTCS => self.rtcs(),
            RTCCMP0 => self.rtccmp0,
            LFROSCCFG => self.lfrosccfg | when(self.ring().is_some(), TOP),
            LFCLKMUX => self.lfclkmux | when(!self.sources.selects_external, TOP),
            BACKUP..=BACKUP_LAST => self.backup[word % 16],
            PMUWAKEUPI..PMUSLEEPI => self.wakeup[word % 8],
            PMUSLEEPI..PMUIE => self.sleep[word % 8],
            PMUIE => self.pmuie,
            PMUCAUSE => self.wakeupcause | self.resetcause << 8,
            PMUKEY => self.pmu_is_open.into(),
            WDOGFEED | PMUSLEEP | BANDGAP | AONCFG => 0,
            _ => {
                self.off_map += 1;
                0
            }
        };
        Ok(value.into())
    }

    /// A guest store of the low `width` bits of `data` at `offset`.
    ///
    /// # Errors
    /// As [`Aon::load`]; a refused store changes nothing.
    pub fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        one_word(offset, width)?;
        let word = (offset / 4) as usize;
        let data = data as u32;
        let is_open = match offset {
            WDOGCFG | WDOGCOUNT | WDOGS | WDOGFEED | WDOGKEY | WDOGCMP0 => {
                std::mem::take(&mut self.wdog_is_open)
            }
            PMUWAKEUPI..=PMUKEY => std::mem::take(&mut self.pmu_is_open),
            _ => true,
        };
        match offset {
            WDOGKEY => self.wdog_is_open = data == KEY,
            PMUKEY => self.pmu_is_open = data == KEY,
            WDOGS | RTCS | PMUCAUSE => self.off_map += 1,
            BANDGAP | AONCFG => {}
            _ if !is_open => {}
            WDOGCFG => {
                let bits = SCALE | RSTEN | ZEROCMP | ENALWAYS | COREAWAKE | IP0;
                self.wdogcfg = data & bits;
            }
            WDOGCOUNT => self.wdogcount = data & !TOP,
            WDOGFEED => {
                if data == FOOD {
                    self.wdogcount = 0;
                }
            }
            WDOGCMP0 => self.wdogcmp0 = data & 0xFFFF,
            RTCCFG => self.rtccfg = data & (SCALE | ENALWAYS),
            RTCCOUNTLO => self.rtccount = self.rtccount >> 32 << 32 | u64::from(data),
            RTCCOUNTHI => {
                self.rtccount = u64::from(data & 0xFFFF) << 32 | self.rtccount & 0xFFFF_FFFF;
            }
            RTCCMP0 => self.rtccmp0 = data,
            LFROSCCFG => self.lfrosccfg = data & (ENABLE | 0x1F << 16 | 0x3F),
            LFCLKMUX => self.lfclkmux = data & 1,
            BACKUP..=BACKUP_LAST => self.backup[word % 16] = data,
            PMUWAKEUPI..PMUSLEEPI => self.wakeup[word % 8] = data & (OUTPUTS | 0xF),
            PMUSLEEPI..PMUIE => self.sleep[word % 8] = data & (OUTPUTS | 0xF),
            PMUIE => self.pmuie = data & 0xF,
            PMUSLEEP => self.wants_sleep = true,
            _ => self.off_map += 1,
        }
        Ok(())
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;

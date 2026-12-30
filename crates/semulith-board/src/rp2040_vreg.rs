//! The supply of the RP2040's core and the reset of the chip (data sheet, §2.10 and §2.12), unit
//! `rp2040-vreg-lab-v0`: a voltage regulator, and what holds the chip in reset until its supply is good.
//!
//! The block is told the voltages that there are, in millivolts, and lets time pass in nanoseconds. It says what the
//! regulator does with its output ([`Supply::output`]), and whether the chip is held in reset ([`Supply::is_held`]).
//! How fast a voltage follows the regulator depends on what hangs on it, and is no matter of this block.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`; until
//! one does, the model does this:
//!
//! - `ALIAS-READ`, `ACCESS-OTHER`, `RESERVED`: as [`crate::rp2040_bus`] says. [`Supply::off_map`] counts.
//! - `RESERVED-BITS`: they read 0 and ignore writes.
//! - `DELAYS`: they have their typical length.
//! - `THRESHOLDS`: they have their nominal value.
//! - `CHANGE-AGAIN`: a second change of the threshold begins its delay anew.
//! - `FLAG-RUN`: a reset by the pin `RUN` clears `PSM_RESTART_FLAG`.
//! - `REASON-BOTH`: of causes that overlap the supply is told first, then the pin, then the debugger.
use crate::rp2040_bus::{Block, Change};

/// Offset of the controls of the regulator.
pub const VREG: u64 = 0x0;
/// Of those of the brown-out detection.
pub const BOD: u64 = 0x4;
/// Of what the last reset came from.
pub const CHIP_RESET: u64 = 0x8;

const EN: u32 = 1;
const HIZ: u32 = 1 << 1;
const VSEL: u32 = 4;
const ROK: u32 = 1 << 12;

const PSM_RESTART_FLAG: u32 = 1 << 24;
const HAD_PSM_RESTART: u32 = 1 << 20;
const HAD_RUN: u32 = 1 << 16;
const HAD_POR: u32 = 1 << 8;

/// What the two registers of controls hold after a reset: 1.10 V, and a threshold of 0.860 V.
const REGULATES: u32 = 11 << VSEL | EN;
const DETECTS: u32 = 9 << VSEL | EN;

/// The core has to have more than this for the chip to start, in millivolts.
const GOOD: u32 = 957;
/// Of the selected voltage the output has to reach so much, in percent,
const REACHED: u32 = 90;
/// and to fall below so much to be out of regulation again.
const LOST: u32 = 87;

// The delays, in nanoseconds.
const POWER_ON: u64 = 3_000;
const BROWN_OUT: u64 = 3_000;
const ACTIVE: u64 = 55_000;
const ENABLE: u64 = 35_000;
const PROGRAM: u64 = 20_000;

/// What the regulator does with its output pin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Output {
    /// It holds so many millivolts there.
    Regulated(u32),
    /// It lets the pin go.
    Released,
    /// It pulls the pin to 0 V.
    Grounded,
}

/// The regulator and the reset of the chip.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Supply {
    regulator: u32,
    detection: u32,
    /// The flag, and the reason for the last reset.
    history: u32,
    /// The voltage of the core, and that at the output of the regulator, in millivolts.
    core: u32,
    given: u32,
    is_regulated: bool,
    /// The pin `RUN` is high.
    runs: bool,
    /// The debugger holds the chip in reset.
    is_rescued: bool,
    /// The supply has been good, and nothing has been wrong since.
    is_powered: bool,
    /// How long the core has been above the first threshold, or below the second one.
    since: u64,
    /// How long it takes until the detection is active.
    wakes: u64,
    /// The threshold that counts, and the one that will, and when.
    threshold: u32,
    next: Option<(u32, u64)>,
    /// The first of the causes that hold the chip in reset. 0: it runs.
    holds: u32,
    off_map: u64,
}

impl Default for Supply {
    fn default() -> Self {
        Self::new()
    }
}

/// The voltage that a code selects at the regulator.
const fn volts(code: u32) -> u32 {
    800 + 50 * code.saturating_sub(5)
}

/// And as a threshold of the detection.
const fn threshold(code: u32) -> u32 {
    473 + 43 * code
}

impl Supply {
    /// The block without power: the chip is held in reset, and `RUN` is high.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            regulator: REGULATES,
            detection: DETECTS,
            history: 0,
            core: 0,
            given: 0,
            is_regulated: false,
            runs: true,
            is_rescued: false,
            is_powered: false,
            since: 0,
            wakes: ACTIVE,
            threshold: threshold(9),
            next: None,
            holds: HAD_POR,
            off_map: 0,
        }
    }

    /// A reset of the registers by the power-on state machine. What the last reset of the chip was is not lost.
    pub fn reset(&mut self) {
        self.is_reset(ENABLE);
    }

    /// The voltage of the core, in millivolts.
    pub fn set_core(&mut self, millivolts: u32) {
        self.core = millivolts;
    }

    /// The voltage at the output of the regulator, in millivolts.
    pub fn set_output(&mut self, millivolts: u32) {
        self.given = millivolts;
        self.look();
    }

    /// The level of the pin `RUN`.
    pub fn set_run(&mut self, level: bool) {
        self.runs = level;
        self.hold();
    }

    /// Whether the debugger holds the chip in reset.
    pub fn set_rescue(&mut self, holds: bool) {
        self.is_rescued = holds;
        self.hold();
    }

    /// Let so many nanoseconds pass.
    pub fn advance(&mut self, nanoseconds: u64) {
        let mut left = nanoseconds;
        while left > 0 {
            let change = self.next.map_or(u64::MAX, |(_, after)| after);
            let limit = if self.is_powered { BROWN_OUT } else { POWER_ON };
            let wakes = if self.wakes > 0 && self.is_powered {
                self.wakes
            } else {
                u64::MAX
            };
            let is_wanting = self.is_wanting();
            let due = if is_wanting {
                limit + 1 - self.since
            } else {
                u64::MAX
            };
            let step = left.min(change).min(wakes).min(due);
            left -= step;
            if self.is_powered {
                self.wakes = self.wakes.saturating_sub(step);
            }
            if is_wanting {
                self.since += step;
            }
            if let Some((threshold, after)) = self.next {
                self.next = (after > step).then_some((threshold, after - step));
                if after == step {
                    self.threshold = threshold;
                }
            }
            if step == due {
                self.is_powered = !self.is_powered;
                // the detection sleeps after every start from the supply, whatever else holds the chip
                self.wakes = if self.is_powered { self.wakes } else { ACTIVE };
                self.hold();
            }
            self.since = if self.is_wanting() { self.since } else { 0 };
        }
    }

    /// What the regulator does with its output.
    #[must_use]
    pub const fn output(&self) -> Output {
        match self.regulator & (EN | HIZ) {
            EN => Output::Regulated(volts(self.regulator >> VSEL & 0xF)),
            0 | HIZ => Output::Grounded,
            _ => Output::Released,
        }
    }

    /// Whether the chip is held in reset.
    #[must_use]
    pub const fn is_held(&self) -> bool {
        self.holds != 0
    }

    /// How many accesses have reached no register. A guest cannot see it.
    #[must_use]
    pub const fn off_map(&self) -> u64 {
        self.off_map
    }

    /// Whether the core has the voltage now that changes something if it lasts: enough of it before the start, or
    /// too little afterwards.
    const fn is_wanting(&self) -> bool {
        if self.is_powered {
            self.detection & EN != 0 && self.wakes == 0 && self.core < self.threshold
        } else {
            self.core > GOOD
        }
    }

    /// Look whether something holds the chip in reset, and what.
    fn hold(&mut self) {
        let cause = if !self.is_powered {
            HAD_POR
        } else if !self.runs {
            HAD_RUN
        } else if self.is_rescued {
            HAD_PSM_RESTART
        } else {
            0
        };
        let was = self.holds;
        if cause == 0 {
            if was != 0 {
                let flag = if was == HAD_PSM_RESTART {
                    PSM_RESTART_FLAG
                } else {
                    0
                };
                self.history = was | flag;
            }
            self.holds = 0;
            return;
        }
        // the reasons stand in the order of their bits, the supply lowest
        self.holds = if was == 0 { cause } else { was.min(cause) };
        if self.holds != was {
            self.is_reset(if cause == HAD_POR { ACTIVE } else { ENABLE });
        }
    }

    fn is_reset(&mut self, wakes: u64) {
        self.regulator = REGULATES;
        self.detection = DETECTS;
        self.threshold = threshold(9);
        self.next = None;
        self.wakes = wakes;
        self.since = 0;
        self.look();
    }

    /// Whether the output is in regulation.
    fn look(&mut self) {
        let Output::Regulated(selected) = self.output() else {
            self.is_regulated = false;
            return;
        };
        let percent = if self.is_regulated { LOST } else { REACHED };
        self.is_regulated = 100 * self.given >= percent * selected;
    }
}

impl Block for Supply {
    fn read(&mut self, offset: u64) -> Option<u32> {
        Some(match offset {
            VREG => self.regulator | if self.is_regulated { ROK } else { 0 },
            BOD => self.detection,
            CHIP_RESET => self.history,
            _ => return None,
        })
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        match offset {
            VREG => {
                let was = self.regulator >> VSEL & 0xF;
                self.regulator = change.of(self.regulator, data) & (0xF << VSEL | HIZ | EN);
                let is_raised = volts(self.regulator >> VSEL & 0xF) > volts(was);
                self.is_regulated &= !is_raised;
                self.look();
            }
            BOD => {
                let was = self.detection;
                self.detection = change.of(was, data) & (0xF << VSEL | EN);
                if self.detection & !was & EN != 0 {
                    self.wakes = ENABLE;
                }
                if (self.detection ^ was) >> VSEL != 0 {
                    self.next = Some((threshold(self.detection >> VSEL), PROGRAM));
                }
            }
            CHIP_RESET => self.history &= !(change.of(0, data) & PSM_RESTART_FLAG),
            _ => return None,
        }
        Some(())
    }

    fn strays(&mut self) -> &mut u64 {
        &mut self.off_map
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;

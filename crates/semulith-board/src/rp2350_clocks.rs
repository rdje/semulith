//! The clock generators of the RP2350 (data sheet, §8.1), unit `rp2350-clocks-lab-v0`: ten clocks, each made
//! from one of several sources and divided, the switches that keep a clock from parts of the chip, a circuit that
//! revives a system clock that stands, and a counter that measures a clock.
//!
//! The block is told how fast its sources are ([`Clocks::set_sources`]) and says how fast each clock is
//! ([`Clocks::output`]), in Hz and rounded down. Its own time is the reference clock: whoever composes the chip
//! gives it the cycles of that clock ([`Clocks::advance`]).
//!
//! After a reset the system clock runs from the ring oscillator, as in the revisions A3 and A4 of the chip. In A2
//! it runs from the reference clock.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`;
//! until one does, the model does this:
//!
//! - `ALIAS-READ`, `ACCESS-OTHER`, `RESERVED`: as [`crate::rp2040_bus`] says. [`Clocks::off_map`] counts.
//! - `RESERVED-BITS`: they read 0 and ignore writes.
//! - `SOURCE-UNNAMED`: a value that names no source gives no clock.
//! - `SOURCE-TEST`: neither do the four sources that the data sheet only names: `PLL_USB_PRIMARY_REF_OPCG`,
//!   `OTP_CLK2FC`, and `PLL_USB_CLKSRC_PRIMARY_DFT`, which has two places.
//! - `TEST-CLOCKS`: the three registers `DFTCLK_…` hold what was written and change nothing.
//! - `SWITCH-DELAY`: the glitchless switch takes two cycles of the reference clock. Until then the old source
//!   drives the clock, and `SELECTED` reads 0.
//! - `SWITCH-AGAIN`: another choice during a switch begins the two cycles anew.
//! - `SWITCH-STOPPED`: a switch to a source that stands is done like any other. There is no clock then.
//!   While the reference clock stands, no switch ends.
//! - `GLITCH`: a new source for a clock that runs works at once and does no harm. [`Clocks::glitches`] counts.
//! - `KILL-AFTER`: once `KILL` is cleared, `ENABLE` counts again.
//! - `ENABLED-STANDS`: `ENABLED` shows `ENABLE`, for a killed clock and for one whose source stands too.
//! - `ALWAYS-READ`: the two bits of `WAKE_EN0` that switch nothing read what was written.
//! - `RESUS-SLOW`: a system clock with less than one cycle in the time counts as one that stands.
//! - `RESUS-DIVIDER`, `RESUS-SELECTED`: a revived clock is the reference clock undivided, and `SELECTED` goes on
//!   showing the choice in `SRC`.
//! - `RESET-SELECTED`: after a reset `SELECTED` of the system clock shows its auxiliary source, as `SRC` does.
//! - `CLEAR-STAYS`: while `CLEAR` is set nothing is revived, not even by `FRCE`.
//! - `COUNT-ROUND`: the counter counts the whole cycles in its time.
//! - `COUNT-NO-REFERENCE`: with a stated reference of 0 kHz the time is over at once, and nothing was counted.
//! - `COUNT-FRACTION`: the fraction of the result counts when it is compared with the limits.
//! - `COUNT-EARLY`: until it is `DONE`, the result reads 0.
//! - `COUNT-DIED`: a count whose clock stands takes its whole time, and is then `DONE` with `DIED` and `FAIL`.
//! - `COUNT-WAITING`: `RUNNING` is set from the start until `DONE`, and `WAITING` during the delay.
//! - `COUNT-AGAIN`: a start during a count begins a new one. The time and the delay are those of the start, and
//!   the limits those of the end.
use crate::rp2040_bus::{Block, Change};

/// A clock that this block makes. The registers of the clocks stand in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clock {
    /// The first of four clocks for pins.
    Gpout0,
    /// The second one.
    Gpout1,
    /// The third one.
    Gpout2,
    /// The fourth one.
    Gpout3,
    /// The reference clock, which counts the time of this block and of the watchdog.
    Ref,
    /// The clock of the processors, the bus and the memory.
    Sys,
    /// The clock of the serial ports and interfaces.
    Peri,
    /// The clock of the fast serial output.
    Hstx,
    /// The clock of USB.
    Usb,
    /// The clock of the converter.
    Adc,
}

/// How fast the sources of the clocks are, in Hz. `None` is a source that stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sources {
    /// The PLL of the system.
    pub pll_sys: Option<u64>,
    /// The PLL of USB.
    pub pll_usb: Option<u64>,
    /// The ring oscillator.
    pub rosc: Option<u64>,
    /// Its second output.
    pub rosc_ph: Option<u64>,
    /// The crystal oscillator.
    pub xosc: Option<u64>,
    /// The low-power oscillator.
    pub lposc: Option<u64>,
    /// The first clock from a pin.
    pub gpin0: Option<u64>,
    /// The second one.
    pub gpin1: Option<u64>,
}

carried!(Sources {
    pll_sys,
    pll_usb,
    rosc,
    rosc_ph,
    xosc,
    lposc,
    gpin0,
    gpin1
});

/// From the registers of one clock to those of the next.
const CLOCK: u64 = SELECTED + 4;
/// Behind the registers of the last one.
const CLOCKS_END: u64 = 0x78;
/// Offset of a clock's control register from its first.
const CTRL: u64 = 0x0;
/// Offset of its divisor.
const DIV: u64 = 0x4;
/// Offset of the register that says which source is chosen, its last one.
const SELECTED: u64 = 0x8;

/// Offset of the first of three registers with test clocks.
pub const DFTCLK_XOSC_CTRL: u64 = 0x78;
/// Behind the last one.
const DFTCLK_END: u64 = 0x84;
/// Offset of the register that switches the revival on.
pub const RESUS_CTRL: u64 = 0x84;
/// Offset of the register that says whether there was one.
pub const RESUS_STATUS: u64 = 0x88;
/// Offset of the frequency of the reference clock, in kHz, as the program states it.
pub const FC0_REF_KHZ: u64 = 0x8C;
/// Offset of the lower limit of a count, in kHz.
pub const FC0_MIN_KHZ: u64 = 0x90;
/// Offset of the upper limit.
pub const FC0_MAX_KHZ: u64 = 0x94;
/// Offset of the delay before a count, in cycles of the reference clock.
pub const FC0_DELAY: u64 = 0x98;
/// Offset of the register that says how long a count takes.
pub const FC0_INTERVAL: u64 = 0x9C;
/// Offset of the register that chooses the clock and starts the count.
pub const FC0_SRC: u64 = 0xA0;
/// Offset of the register that says how the count is.
pub const FC0_STATUS: u64 = 0xA4;
/// Offset of the result.
pub const FC0_RESULT: u64 = 0xA8;
/// Offset of the first of two registers with the switches that hold while the system is awake.
pub const WAKE_EN0: u64 = 0xAC;
/// Offset of the second one.
pub const WAKE_EN1: u64 = 0xB0;
/// Offset of the first of two registers with the switches that hold while the system sleeps.
pub const SLEEP_EN0: u64 = 0xB4;
/// Offset of the second one.
pub const SLEEP_EN1: u64 = 0xB8;
/// Offset of the first of two registers with the switches that hold now.
pub const ENABLED0: u64 = 0xBC;
/// Offset of the second one.
pub const ENABLED1: u64 = 0xC0;
/// Offset of the interrupt as it is.
pub const INTR: u64 = 0xC4;
/// Offset of the register that lets it through.
pub const INTE: u64 = 0xC8;
/// Offset of the register that forces it.
pub const INTF: u64 = 0xCC;
/// Offset of the interrupt as the processors see it.
pub const INTS: u64 = 0xD0;

/// The generator runs.
const ENABLED: u32 = 1 << 28;
const ENABLE: u32 = 1 << 11;
const KILL: u32 = 1 << 10;
/// The bits of a clock for a pin that shape it: `NUDGE`, `PHASE` and `DC50`.
const SHAPE: u32 = 1 << 20 | 3 << 16 | 1 << 12;
/// The same without `DC50`, which three other clocks lack.
const NUDGE_PHASE: u32 = 1 << 20 | 3 << 16;

/// Where the integer part of a divisor begins. Below it are 65,536ths.
const WHOLE: u32 = 16;

const CLEAR: u32 = 1 << 16;
const FRCE: u32 = 1 << 12;
const RESUS_ENABLE: u32 = 1 << 8;
const TIMEOUT: u32 = 0xFF;

const DIED: u32 = 1 << 28;
const FAST: u32 = 1 << 24;
const SLOW: u32 = 1 << 20;
const FAIL: u32 = 1 << 16;
const WAITING: u32 = 1 << 12;
const RUNNING: u32 = 1 << 8;
const DONE: u32 = 1 << 4;
const PASS: u32 = 1 << 0;

/// The second registers of the switches have 31 bits.
const SECOND: u32 = 0x7FFF_FFFF;
/// What cannot be kept from its clock while the system is awake: the bus, and this block.
const ALWAYS: u32 = 1 << 6 | 1 << 0;

/// How many cycles of the reference clock the glitchless switch takes.
const SWITCH: u64 = 2;

/// The ten clocks in the order of their registers.
const ALL: [Clock; 10] = {
    use Clock::{Adc, Gpout0, Gpout1, Gpout2, Gpout3, Hstx, Peri, Ref, Sys, Usb};
    [
        Gpout0, Gpout1, Gpout2, Gpout3, Ref, Sys, Peri, Hstx, Usb, Adc,
    ]
};

/// The switch of the reference clock or the system clock that does not glitch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Switch {
    /// The source at the output.
    now: u32,
    /// The cycles of the reference clock until it is the one in `SRC`. 0 when it is.
    left: u64,
}

carried!(Switch { now, left });

/// One measurement.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Count {
    /// The cycles of the reference clock until it begins to count.
    delay: u64,
    /// The cycles after that until its end.
    left: u64,
    /// The cycles of the clock, times the frequency of the reference clock.
    sum: u64,
    /// The bits of `FC0_STATUS`.
    status: u32,
    /// `FC0_RESULT`.
    result: u32,
    /// `FC0_INTERVAL` at its start.
    interval: u32,
}

carried!(Count {
    delay,
    left,
    sum,
    status,
    result,
    interval
});

/// The clock generators: how fast their sources are, and what a program has written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clocks {
    sources: Sources,
    ctrl: [u32; 10],
    div: [u32; 10],
    ref_switch: Switch,
    sys_switch: Switch,
    test_clocks: [u32; 3],
    resus: u32,
    is_revived: bool,
    silence: u64,
    ref_khz: u32,
    min_khz: u32,
    max_khz: u32,
    delay: u32,
    interval: u32,
    src: u32,
    counting: Count,
    wake: [u32; 2],
    sleep: [u32; 2],
    is_asleep: bool,
    inte: u32,
    intf: u32,
    glitches: u64,
    off_map: u64,
}

carried!(Clocks {
    sources,
    ctrl,
    div,
    ref_switch,
    sys_switch,
    test_clocks,
    resus,
    is_revived,
    silence,
    ref_khz,
    min_khz,
    max_khz,
    delay,
    interval,
    src,
    counting,
    wake,
    sleep,
    is_asleep,
    inte,
    intf,
    glitches,
    off_map
});

impl Default for Clocks {
    fn default() -> Self {
        Self::new()
    }
}

impl Clocks {
    /// The block after a power-up. No source runs until [`Clocks::set_sources`] says so.
    #[must_use]
    pub fn new() -> Self {
        Self {
            sources: Sources::default(),
            // The system clock: its auxiliary source, which is the ring oscillator.
            ctrl: [0, 0, 0, 0, 0, 2 << 5 | 1, 0, 0, 0, 0],
            div: [1 << WHOLE; 10],
            ref_switch: Switch::default(),
            sys_switch: Switch { now: 1, left: 0 },
            test_clocks: [0; 3],
            resus: TIMEOUT,
            is_revived: false,
            silence: 0,
            ref_khz: 0,
            min_khz: 0,
            max_khz: 0x1FF_FFFF,
            delay: 1,
            interval: 8,
            src: 0,
            counting: Count::default(),
            wake: [u32::MAX, SECOND],
            sleep: [u32::MAX, SECOND],
            is_asleep: false,
            inte: 0,
            intf: 0,
            glitches: 0,
            off_map: 0,
        }
    }

    /// The reset that the power-on state machine gives to this block (§7.4).
    pub fn reset(&mut self) {
        *self = Self {
            sources: self.sources,
            is_asleep: self.is_asleep,
            glitches: self.glitches,
            off_map: self.off_map,
            ..Self::new()
        };
    }

    /// How fast the sources are from now on.
    pub const fn set_sources(&mut self, sources: Sources) {
        self.sources = sources;
    }

    /// Whether both processors sleep and nothing moves data for them: the system sleep mode.
    pub const fn set_asleep(&mut self, is_asleep: bool) {
        self.is_asleep = is_asleep;
    }

    /// How fast `clock` is, in Hz. `None` if it stands.
    #[must_use]
    pub fn output(&self, clock: Clock) -> Option<u64> {
        let ctrl = self.ctrl[clock as usize];
        let source = match clock {
            Clock::Ref => match self.ref_switch.now {
                0 => self.sources.rosc_ph,
                1 => self.auxiliary(clock),
                2 => self.sources.xosc,
                _ => self.sources.lposc,
            },
            Clock::Sys if self.is_revived => return self.output(Clock::Ref),
            Clock::Sys if self.sys_switch.now == 0 => self.output(Clock::Ref),
            Clock::Sys => self.auxiliary(clock),
            _ if ctrl & (KILL | ENABLE) == ENABLE => self.auxiliary(clock),
            _ => None,
        };
        let mut div = u64::from(self.div[clock as usize]);
        if div >> WHOLE == 0 {
            // One more than the largest value of the field.
            div += (u64::from(Self::masks(clock).1 >> WHOLE) + 1) << WHOLE;
        }
        source.map(|hz| (hz << WHOLE) / div)
    }

    /// How fast the source is that `AUXSRC` of `clock` names.
    fn auxiliary(&self, clock: Clock) -> Option<u64> {
        let from = &self.sources;
        let ctrl = self.ctrl[clock as usize];
        let aux = ctrl >> 5;
        match clock {
            Clock::Gpout0 | Clock::Gpout1 | Clock::Gpout2 | Clock::Gpout3 => match aux & 0xF {
                0 => from.pll_sys,
                1 => from.gpin0,
                2 => from.gpin1,
                3 => from.pll_usb,
                5 => from.rosc,
                6 => from.xosc,
                7 => from.lposc,
                8 => self.output(Clock::Sys),
                9 => self.output(Clock::Usb),
                10 => self.output(Clock::Adc),
                11 => self.output(Clock::Ref),
                12 => self.output(Clock::Peri),
                13 => self.output(Clock::Hstx),
                _ => None,
            },
            Clock::Ref => match aux & 3 {
                0 => from.pll_usb,
                1 => from.gpin0,
                2 => from.gpin1,
                _ => None,
            },
            Clock::Sys => match aux & 7 {
                0 => from.pll_sys,
                1 => from.pll_usb,
                2 => from.rosc,
                3 => from.xosc,
                4 => from.gpin0,
                5 => from.gpin1,
                _ => None,
            },
            Clock::Peri => match aux & 7 {
                0 => self.output(Clock::Sys),
                1 => from.pll_sys,
                2 => from.pll_usb,
                3 => from.rosc_ph,
                4 => from.xosc,
                5 => from.gpin0,
                6 => from.gpin1,
                _ => None,
            },
            Clock::Hstx => match aux & 7 {
                0 => self.output(Clock::Sys),
                1 => from.pll_sys,
                2 => from.pll_usb,
                3 => from.gpin0,
                4 => from.gpin1,
                _ => None,
            },
            Clock::Usb | Clock::Adc => match aux & 7 {
                0 => from.pll_usb,
                1 => from.pll_sys,
                2 => from.rosc_ph,
                3 => from.xosc,
                4 => from.gpin0,
                5 => from.gpin1,
                _ => None,
            },
        }
    }

    /// Which parts of the chip have their clock now, by the bits of `ENABLED0` and `ENABLED1`.
    #[must_use]
    pub const fn enabled(&self) -> [u32; 2] {
        if self.is_asleep {
            self.sleep
        } else {
            [self.wake[0] | ALWAYS, self.wake[1]]
        }
    }

    /// The line to the processors.
    #[must_use]
    pub const fn interrupt(&self) -> bool {
        self.is_revived && self.inte != 0 || self.intf != 0
    }

    /// How often the source of a clock was changed while the clock ran from it, which a guest cannot see.
    #[must_use]
    pub const fn glitches(&self) -> u64 {
        self.glitches
    }

    /// Accesses that reached no register, which a guest cannot see.
    #[must_use]
    pub const fn off_map(&self) -> u64 {
        self.off_map
    }

    /// The cycles of the reference clock until something changes by itself. `None` if nothing will.
    #[must_use]
    pub fn next_event(&self) -> Option<u64> {
        let silence = self
            .is_silent()
            .then(|| u64::from(self.resus & TIMEOUT).saturating_sub(self.silence));
        let count = (self.counting.status & RUNNING != 0).then_some(if self.counting.delay > 0 {
            self.counting.delay
        } else {
            self.counting.left
        });
        let switch = |switch: Switch| (switch.left > 0).then_some(switch.left);
        [
            switch(self.ref_switch),
            switch(self.sys_switch),
            silence,
            count,
        ]
        .into_iter()
        .flatten()
        .min()
        .map(|cycles| cycles.max(1))
    }

    /// `cycles` more cycles of the reference clock have passed. Nothing happens if it stands.
    pub fn advance(&mut self, mut cycles: u64) {
        while cycles > 0 && self.output(Clock::Ref).is_some() {
            let step = self.next_event().map_or(cycles, |event| event.min(cycles));
            self.pass(step);
            cycles -= step;
        }
    }

    /// `cycles` cycles pass, and nothing changes before the last of them.
    fn pass(&mut self, cycles: u64) {
        self.count(cycles);
        if self.is_silent() {
            self.silence += cycles;
            self.is_revived |= self.silence >= u64::from(self.resus & TIMEOUT);
        } else {
            self.silence = 0;
        }
        for (switch, clock, mask) in [
            (&mut self.ref_switch, Clock::Ref, 3),
            (&mut self.sys_switch, Clock::Sys, 1),
        ] {
            if switch.left > 0 {
                switch.left -= cycles;
                if switch.left == 0 {
                    switch.now = self.ctrl[clock as usize] & mask;
                }
            }
        }
    }

    /// Whether the revival is waiting for a cycle of the system clock that does not come.
    fn is_silent(&self) -> bool {
        let is_watching = self.resus & (CLEAR | RESUS_ENABLE) == RESUS_ENABLE && !self.is_revived;
        let timeout = u64::from(self.resus & TIMEOUT);
        is_watching
            && self
                .output(Clock::Sys)
                .is_none_or(|sys| sys * timeout < self.output(Clock::Ref).unwrap_or(0))
    }

    /// The clock that `FC0_SRC` names.
    fn tested(&self) -> Option<u64> {
        let from = &self.sources;
        match self.src {
            1 => from.pll_sys,
            2 => from.pll_usb,
            3 => from.rosc,
            4 => from.rosc_ph,
            5 => from.xosc,
            6 => from.gpin0,
            7 => from.gpin1,
            // The clocks for the pins cannot be measured.
            8 => self.output(Clock::Ref),
            9 => self.output(Clock::Sys),
            10 => self.output(Clock::Peri),
            11 => self.output(Clock::Usb),
            12 => self.output(Clock::Adc),
            13 => self.output(Clock::Hstx),
            14 => from.lposc,
            _ => None,
        }
    }

    /// A write to `FC0_SRC` starts a count.
    fn begin(&mut self) {
        self.counting = Count {
            delay: u64::from(self.delay),
            left: (u64::from(self.ref_khz) << self.interval).div_ceil(1024),
            interval: self.interval,
            status: RUNNING | if self.delay > 0 { WAITING } else { 0 },
            ..Count::default()
        };
    }

    fn count(&mut self, cycles: u64) {
        let tested = self.tested();
        let reference = self.output(Clock::Ref).unwrap_or(1);
        let limits = [self.min_khz, self.max_khz].map(|khz| khz << 5);
        let count = &mut self.counting;
        if count.status & RUNNING == 0 {
            return;
        }
        if count.delay > 0 {
            count.delay -= cycles;
            if count.delay > 0 {
                return;
            }
            count.status &= !WAITING;
        } else {
            count.left = count.left.saturating_sub(cycles);
            count.sum += cycles * tested.unwrap_or(0);
        }
        if tested.is_none() {
            count.status |= DIED;
        }
        if count.left > 0 {
            return;
        }
        let cycles = count.sum / reference;
        // In units of 1/32 kHz.
        count.result = (cycles << 15 >> count.interval) as u32 & 0x3FFF_FFFF;
        count.status = DONE
            | match count.status & DIED {
                0 if count.result > limits[1] => FAST | FAIL,
                0 if count.result < limits[0] => SLOW | FAIL,
                0 => PASS,
                _ => DIED | FAIL,
            };
    }

    /// What a clock's three registers can hold: `CTRL`, `DIV` and the choice in `SRC`.
    const fn masks(clock: Clock) -> (u32, u32, u32) {
        match clock {
            Clock::Gpout0 | Clock::Gpout1 | Clock::Gpout2 | Clock::Gpout3 => {
                (SHAPE | ENABLE | KILL | 0xF << 5, u32::MAX, 0)
            }
            Clock::Ref => (3 << 5 | 3, 0xFF << WHOLE, 3),
            Clock::Sys => (7 << 5 | 1, u32::MAX, 1),
            Clock::Peri => (ENABLE | KILL | 7 << 5, 3 << WHOLE, 0),
            Clock::Hstx => (NUDGE_PHASE | ENABLE | KILL | 7 << 5, 3 << WHOLE, 0),
            Clock::Usb | Clock::Adc => (NUDGE_PHASE | ENABLE | KILL | 7 << 5, 0xF << WHOLE, 0),
        }
    }

    /// `SELECTED` of `clock`: one bit for the source at its output.
    const fn selected(&self, clock: Clock) -> u32 {
        let switch = match clock {
            Clock::Ref => self.ref_switch,
            Clock::Sys => self.sys_switch,
            _ => return 1,
        };
        if switch.left > 0 {
            0
        } else {
            1 << switch.now
        }
    }

    /// `CTRL` of `clock` is written.
    fn control(&mut self, clock: Clock, new: u32) {
        let (mask, _, src) = Self::masks(clock);
        let old = std::mem::replace(&mut self.ctrl[clock as usize], new & mask);
        let new = new & mask;
        let uses_auxiliary = match clock {
            // It drives the clock, or is about to.
            Clock::Ref => self.ref_switch.now == 1 || old & src == 1,
            Clock::Sys => self.sys_switch.now == 1 || old & src == 1,
            _ => old & (KILL | ENABLE) == ENABLE,
        };
        let auxiliary = mask & !(SHAPE | ENABLE | KILL | src);
        self.glitches += u64::from(uses_auxiliary && (old ^ new) & auxiliary != 0);
        let switch = match clock {
            Clock::Ref => &mut self.ref_switch,
            Clock::Sys => &mut self.sys_switch,
            _ => return,
        };
        if (old ^ new) & src != 0 {
            switch.left = SWITCH;
        }
    }
}

impl Block for Clocks {
    fn read(&mut self, offset: u64) -> Option<u32> {
        Some(match offset {
            0..CLOCKS_END => {
                let clock = ALL[(offset / CLOCK) as usize];
                match offset % CLOCK {
                    CTRL => match self.ctrl[clock as usize] {
                        ctrl if ctrl & ENABLE != 0 => ctrl | ENABLED,
                        ctrl => ctrl,
                    },
                    DIV => self.div[clock as usize],
                    _ => self.selected(clock),
                }
            }
            DFTCLK_XOSC_CTRL..DFTCLK_END => {
                self.test_clocks[(offset - DFTCLK_XOSC_CTRL) as usize / 4]
            }
            RESUS_CTRL => self.resus,
            RESUS_STATUS | INTR => u32::from(self.is_revived),
            FC0_REF_KHZ => self.ref_khz,
            FC0_MIN_KHZ => self.min_khz,
            FC0_MAX_KHZ => self.max_khz,
            FC0_DELAY => self.delay,
            FC0_INTERVAL => self.interval,
            FC0_SRC => self.src,
            FC0_STATUS => self.counting.status,
            FC0_RESULT => self.counting.result,
            WAKE_EN0 => self.wake[0],
            WAKE_EN1 => self.wake[1],
            SLEEP_EN0 => self.sleep[0],
            SLEEP_EN1 => self.sleep[1],
            ENABLED0 => self.enabled()[0],
            ENABLED1 => self.enabled()[1],
            INTE => self.inte,
            INTF => self.intf,
            INTS => u32::from(self.interrupt()),
            _ => return None,
        })
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        let to = |old| change.of(old, data);
        match offset {
            0..CLOCKS_END => {
                let clock = ALL[(offset / CLOCK) as usize];
                match offset % CLOCK {
                    CTRL => self.control(clock, to(self.ctrl[clock as usize])),
                    DIV => {
                        let div = &mut self.div[clock as usize];
                        *div = to(*div) & Self::masks(clock).1;
                    }
                    _ => return None,
                }
            }
            DFTCLK_XOSC_CTRL..DFTCLK_END => {
                let test = &mut self.test_clocks[(offset - DFTCLK_XOSC_CTRL) as usize / 4];
                *test = to(*test) & 3;
            }
            RESUS_CTRL => {
                self.resus = to(self.resus) & (CLEAR | FRCE | RESUS_ENABLE | TIMEOUT);
                self.is_revived |= self.resus & FRCE != 0;
                self.is_revived &= self.resus & CLEAR == 0;
                self.silence = 0;
            }
            FC0_REF_KHZ => self.ref_khz = to(self.ref_khz) & 0xF_FFFF,
            FC0_MIN_KHZ => self.min_khz = to(self.min_khz) & 0x1FF_FFFF,
            FC0_MAX_KHZ => self.max_khz = to(self.max_khz) & 0x1FF_FFFF,
            FC0_DELAY => self.delay = to(self.delay) & 7,
            FC0_INTERVAL => self.interval = to(self.interval) & 0xF,
            FC0_SRC => {
                self.src = to(self.src) & 0xFF;
                self.begin();
            }
            WAKE_EN0 => self.wake[0] = to(self.wake[0]),
            WAKE_EN1 => self.wake[1] = to(self.wake[1]) & SECOND,
            SLEEP_EN0 => self.sleep[0] = to(self.sleep[0]),
            SLEEP_EN1 => self.sleep[1] = to(self.sleep[1]) & SECOND,
            INTE => self.inte = to(self.inte) & 1,
            INTF => self.intf = to(self.intf) & 1,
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

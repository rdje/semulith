//! The ring oscillator of the RP2350 (data sheet, §8.3), unit `rp2350-rosc-lab-v0`: a ring of up to eight
//! stages, from which the chip has its first clock.
//!
//! The block has no time of its own. It says with [`Rosc::output`] how fast its clock is, in Hz and rounded down;
//! whoever composes the chip counts the cycles of this clock and gives them to [`Rosc::advance`].
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`;
//! until one does, the model does this:
//!
//! - `ALIAS-READ`, `ACCESS-OTHER`, `RESERVED`: as [`crate::rp2040_bus`] says. [`Rosc::off_map`] counts.
//! - `RESERVED-BITS`: they read 0 and ignore writes.
//! - `FLAG-PLACE`: a 1 clears `BADWRITE` at each of the four places.
//! - `CTRL-READ`, `DIV-READ`: a register reads what was written, valid or not.
//! - `DIV-START`: the divider is 8 after a reset, and `DIV` reads `0xAA08`.
//! - `RANGE-RESET`: `0xAA0`, the range after a reset, may be written too, and is no bad write.
//! - `RING-RATE`: the board says how fast the ring is with eight stages of the lowest drive.
//! - `RANGE-INVALID`: a range without a name has eight stages.
//! - `DRIVE-CURVE`: a stage of the double, triple or quadruple drive has a half, a third or a quarter of the delay.
//! - `RANDOM-DRIVE`: a stage whose drive is random has the mean delay of its eight settings, at any time.
//! - `RANDOM-WORD`: the two bits for that need no `0x9696`.
//! - `SEED`: `RANDOM` reads what was written, and changes nothing that a program sees.
//! - `START-DELAY`: none. The clock is stable as soon as it is started.
//! - `ENABLED-PAUSED`, `WAKE-READ`: `ENABLED` stays set in a pause, and `DORMANT` reads `WAKE` after one.
//! - `COUNT-RATE`, `COUNT-STOPPED`, `COUNT-NEW`: the counter counts cycles of the divided clock, stands without
//!   one, and takes a new value at any time.
//! - `RANDOM-SEQUENCE`, `RANDOM-STOPPED`: the random bits are a fixed sequence, one step for each read, so that a
//!   run can be repeated. Without a clock the bit stays as it is.
use crate::rp2040_bus::{Block, Change};
use crate::rp2040_xosc::{PAUSE, RESUME, START, STOP};

/// Offset of the register that switches the oscillator and chooses its stages.
pub const CTRL: u64 = 0x00;
/// Offset of the register with the drive of the stages 0 to 3.
pub const FREQA: u64 = 0x04;
/// Offset of the register with the drive of the stages 4 to 7.
pub const FREQB: u64 = 0x08;
/// Offset of the register that gives the random drives a beginning.
pub const RANDOM: u64 = 0x0C;
/// Offset of the register that pauses the oscillator.
pub const DORMANT: u64 = 0x10;
/// Offset of the divider.
pub const DIV: u64 = 0x14;
/// Offset of the register of the second output.
pub const PHASE: u64 = 0x18;
/// Offset of the register that says how the oscillator is.
pub const STATUS: u64 = 0x1C;
/// Offset of the random bit.
pub const RANDOMBIT: u64 = 0x20;
/// Offset of the counter.
pub const COUNT: u64 = 0x24;

/// Eight stages.
const LOW: u32 = 0xFA4;
/// The first six stages.
const MEDIUM: u32 = 0xFA5;
/// The first two, which is too fast for the chip.
const TOO_HIGH: u32 = 0xFA6;
/// The first four.
const HIGH: u32 = 0xFA7;

/// The range after a reset, which has no name.
const UNSET: u32 = 0xAA0;

/// The upper half of `FREQA` and `FREQB` with which the lower one counts.
const PASS: u32 = 0x9696;
/// The bits of the drives.
const DRIVES: u32 = 0x7777;
/// The drives of the first two stages are random.
const AT_RANDOM: u32 = 0x88;
/// What `DIV` holds besides the divider.
const DIV_PASS: u32 = 0xAA00;
/// The largest divider, which an invalid value chooses too.
const LARGEST: u32 = 128;
/// The upper bits of `PHASE` with which the lower ones count.
const PHASE_PASS: u32 = 0xAA;
/// The second output is on.
const PHASE_ON: u32 = 1 << 3;

const STABLE: u32 = 1 << 31;
const BADWRITE: u32 = 1 << 24;
const DIV_RUNNING: u32 = 1 << 16;
const ENABLED: u32 = 1 << 12;

/// The delay of a stage by the number of bits that are set in its drive: 96 parts with none, and with `n` bits an
/// `n + 1`th of it.
const DELAYS: [u64; 4] = [96, 48, 32, 24];
/// The mean of its eight settings.
const MEAN: u64 = 45;
/// The delay of eight stages of the lowest drive.
const SLOWEST: u64 = 8 * DELAYS[0];

/// What `RANDOM` holds after a reset.
const FIRST_SEED: u32 = 0x3F04_B16D;
/// Where the sequence of random bits begins.
const SEED: u32 = 0x9E37_79B9;

/// One oscillator: how fast its ring is, and what a program has written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rosc {
    ring: u64,
    ctrl: u32,
    freqa: u32,
    freqb: u32,
    seed: u32,
    div: u32,
    phase: u32,
    bad_write: bool,
    is_paused: bool,
    count: u32,
    random: u32,
    off_map: u64,
}

carried!(Rosc {
    ring,
    ctrl,
    freqa,
    freqb,
    seed,
    div,
    phase,
    bad_write,
    is_paused,
    count,
    random,
    off_map
});

impl Rosc {
    /// The oscillator after a power-up: it runs, and its clock is an eighth of the ring's. `ring` is how fast
    /// the ring is in Hz with eight stages of the lowest drive.
    #[must_use]
    pub const fn new(ring: u64) -> Self {
        Self {
            ring,
            ctrl: START << 12 | UNSET,
            freqa: AT_RANDOM,
            freqb: 0,
            seed: FIRST_SEED,
            div: DIV_PASS + 8,
            phase: PHASE_ON,
            bad_write: false,
            is_paused: false,
            count: 0,
            random: SEED,
            off_map: 0,
        }
    }

    /// The reset that the power-on state machine gives to this block (§7.4).
    pub const fn reset(&mut self) {
        *self = Self {
            random: self.random,
            off_map: self.off_map,
            ..Self::new(self.ring)
        };
    }

    /// Whether it swings.
    #[must_use]
    pub const fn is_running(&self) -> bool {
        self.ctrl >> 12 != STOP && !self.is_paused
    }

    /// How fast its clock is, in Hz. `None` if it stands.
    #[must_use]
    pub fn output(&self) -> Option<u64> {
        let stages = match self.ctrl & 0xFFF {
            MEDIUM => 6,
            HIGH => 4,
            TOO_HIGH => 2,
            _ => 8,
        };
        let delay: u64 = (0..stages).map(|stage| self.delay(stage)).sum();
        let divide = match self.div.wrapping_sub(DIV_PASS) {
            divide @ 1..LARGEST => u64::from(divide),
            _ => u64::from(LARGEST),
        };
        self.is_running()
            .then(|| self.ring * SLOWEST / (delay * divide))
    }

    /// The same for the second output, which can be shifted and switched off.
    #[must_use]
    pub fn second_output(&self) -> Option<u64> {
        let is_off = self.phase >> 4 == PHASE_PASS && self.phase & PHASE_ON == 0;
        self.output().filter(|_| !is_off)
    }

    /// The delay of the stage `stage`, 0 to 7.
    fn delay(&self, stage: usize) -> u64 {
        if self.freqa & AT_RANDOM & 0xF << (4 * stage) != 0 {
            return MEAN;
        }
        let register = if stage < 4 { self.freqa } else { self.freqb };
        let drive = if register >> 16 == PASS {
            register >> (4 * (stage % 4)) & 7
        } else {
            0
        };
        DELAYS[drive.count_ones() as usize]
    }

    /// `cycles` more cycles of its clock have passed. Nothing happens if it stands.
    pub fn advance(&mut self, cycles: u64) {
        if self.is_running() {
            self.count = u64::from(self.count).saturating_sub(cycles) as u32;
        }
    }

    /// An interrupt that a program has chosen for it ends the pause.
    pub const fn wake(&mut self) {
        self.is_paused = false;
    }

    /// Accesses that reached no register, which a guest cannot see.
    #[must_use]
    pub const fn off_map(&self) -> u64 {
        self.off_map
    }

    /// The bit of this read, and one step of the sequence (Marsaglia's xorshift with 13, 17 and 5).
    fn random_bit(&mut self) -> u32 {
        let bit = self.random >> 31;
        if self.is_running() {
            self.random ^= self.random << 13;
            self.random ^= self.random >> 17;
            self.random ^= self.random << 5;
        }
        bit
    }
}

impl Block for Rosc {
    fn read(&mut self, offset: u64) -> Option<u32> {
        let flag = |is_set: bool, bits| if is_set { bits } else { 0 };
        Some(match offset {
            CTRL => self.ctrl,
            FREQA => self.freqa,
            FREQB => self.freqb,
            RANDOM => self.seed,
            DORMANT if self.is_paused => PAUSE,
            DORMANT => RESUME,
            DIV => self.div,
            PHASE => self.phase,
            STATUS => {
                flag(self.is_running(), STABLE | DIV_RUNNING)
                    | flag(self.bad_write, BADWRITE)
                    | flag(self.ctrl >> 12 != STOP, ENABLED)
            }
            RANDOMBIT => self.random_bit(),
            COUNT => self.count,
            _ => return None,
        })
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        let to = |old| change.of(old, data);
        let is_valid = match offset {
            CTRL => {
                self.ctrl = to(self.ctrl) & 0xFF_FFFF;
                matches!(self.ctrl >> 12, STOP | START)
                    && matches!(self.ctrl & 0xFFF, LOW | MEDIUM | HIGH | TOO_HIGH | UNSET)
            }
            FREQA => {
                self.freqa = to(self.freqa) & (0xFFFF << 16 | DRIVES | AT_RANDOM);
                self.freqa >> 16 == PASS
            }
            FREQB => {
                self.freqb = to(self.freqb) & (0xFFFF << 16 | DRIVES);
                self.freqb >> 16 == PASS
            }
            RANDOM => {
                self.seed = to(self.seed);
                true
            }
            DORMANT => {
                let word = to(if self.is_paused { PAUSE } else { RESUME });
                self.is_paused = word == PAUSE;
                matches!(word, PAUSE | RESUME)
            }
            DIV => {
                self.div = to(self.div) & 0xFFFF;
                self.div & !(LARGEST - 1) == DIV_PASS
            }
            PHASE => {
                self.phase = to(self.phase) & 0xFFF;
                self.phase >> 4 == PHASE_PASS
            }
            STATUS => {
                self.bad_write &= data & BADWRITE == 0;
                true
            }
            COUNT => {
                self.count = to(self.count) & 0xFFFF;
                true
            }
            _ => return None,
        };
        self.bad_write |= !is_valid;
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

//! The interrupt controller of the Hazard3, `Xh3irq`, as the RP2350 has it: 52 lines and 16 priorities (RP2350-DS §3.8.6.1).
//!
//! It stands before the architecture's external interrupt: `mip.MEIP` is what this part says, and the rest of an
//! interrupt is the architecture's. Four of its registers are windows into arrays, and the instruction that reads one also
//! says which window, in the value it writes. Reading, choosing and writing are therefore one access here.

/// The lines of the RP2350 (§3.8.6.1.2). The last six have no device behind them.
pub const LINES: usize = 52;
const EXISTING: u64 = (1 << LINES) - 1;
/// A priority that no line has: `preempt` holds it while nothing may interrupt.
const ABOVE_ALL: u8 = 16;

// The addresses of the controller's registers.

/// Which lines may interrupt.
pub const MEIEA: u16 = 0xBE0;
/// Which lines ask for it.
pub const MEIPA: u16 = 0xBE1;
/// Which lines a program has forced.
pub const MEIFA: u16 = 0xBE2;
/// The priority of each line.
pub const MEIPRA: u16 = 0xBE3;
/// The next line that is due.
pub const MEINEXT: u16 = 0xBE4;
/// What a handler saves and gives back.
pub const MEICONTEXT: u16 = 0xBE5;

/// Bits of `mie` that `meicontext` saves, clears and gives back.
const MSIE: u64 = 1 << 3;
const MTIE: u64 = 1 << 7;

/// What an instruction does to a register, with its operand: the source register's value or the immediate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// It only reads.
    Nothing,
    /// It writes the operand.
    Write(u32),
    /// It sets the bits that the operand has set.
    Set(u32),
    /// It clears them.
    Clear(u32),
}

impl Change {
    /// The window that the instruction names: the five lowest bits of its operand, and window 0 if it writes nothing.
    fn window(self) -> usize {
        match self {
            Self::Nothing => 0,
            Self::Write(v) | Self::Set(v) | Self::Clear(v) => (v & 0x1F) as usize,
        }
    }

    /// The register's new value, or `None` if the instruction writes nothing.
    fn applied(self, old: u32) -> Option<u32> {
        match self {
            Self::Nothing => None,
            Self::Write(v) => Some(v),
            Self::Set(v) => Some(old | v),
            Self::Clear(v) => Some(old & !v),
        }
    }
}

/// The controller's stored state. The levels of the lines are the machine's, and every question about them brings them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Xh3irq {
    enabled: u64,
    forced: u64,
    priority: [u8; LINES],
    /// The three priorities of `meicontext`: `preempt`, `ppreempt`, `pppreempt`.
    levels: [u8; 3],
    none: bool,
    current: u16,
    restores: bool,
}

impl Default for Xh3irq {
    fn default() -> Self {
        Self::new()
    }
}

impl Xh3irq {
    /// The controller after a reset: every line disabled, and `meicontext` says that no interrupt is served.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            enabled: 0,
            forced: 0,
            priority: [0; LINES],
            levels: [0; 3],
            none: true,
            current: 0,
            restores: false,
        }
    }

    /// The line that comes first among those that are pending, enabled and of at least the priority `least`: the highest
    /// priority wins, then the lowest number.
    fn first(&self, lines: u64, least: u8) -> Option<usize> {
        let ready = self.pending(lines) & self.enabled;
        (0..LINES)
            .rev()
            .filter(|&n| ready >> n & 1 == 1 && self.priority[n] >= least)
            .max_by_key(|&n| self.priority[n])
    }

    /// `meipa`: a line is pending while its level is high or software forces it.
    fn pending(&self, lines: u64) -> u64 {
        (lines | self.forced) & EXISTING
    }

    /// `mip.MEIP`.
    #[must_use]
    pub fn asserted(&self, lines: u64) -> bool {
        self.first(lines, self.levels[0]).is_some()
    }

    /// The hart takes the external interrupt: the priorities move down one place, and only a higher one than the
    /// cause's can interrupt now.
    pub fn enter(&mut self, lines: u64) {
        let cause = self.first(lines, self.levels[0]);
        let next = cause.map_or(ABOVE_ALL, |n| self.priority[n] + 1);
        self.levels = [next, self.levels[0], self.levels[1]];
        self.restores = true;
    }

    /// The hart takes any other trap: the next `mret` is not the external interrupt's.
    pub fn other_trap(&mut self) {
        self.restores = false;
    }

    /// `mret`: the priorities move back if it ends an external interrupt.
    pub fn leave(&mut self) {
        if self.restores {
            self.levels = [self.levels[1], self.levels[2], 0];
        }
        self.restores = false;
    }

    /// One instruction's access to the register at `address`: its value before, and the change. `reads` is false for an
    /// instruction that does not read (`csrw`), and `mie` is the hart's register, two bits of which `meicontext` reaches.
    /// `None` if the address is none of the controller's.
    pub fn access(
        &mut self,
        address: u16,
        change: Change,
        reads: bool,
        lines: u64,
        mie: &mut u64,
    ) -> Option<u32> {
        let window = change.window();
        match address {
            MEIEA => Some(window_of(&mut self.enabled, window, change)),
            MEIPA => {
                let mut pending = self.pending(lines);
                Some(window_of(&mut pending, window, Change::Nothing))
            }
            MEIFA => Some(window_of(&mut self.forced, window, change)),
            MEIPRA => Some(self.priorities(window, change)),
            MEINEXT => Some(self.next(change, reads, lines)),
            MEICONTEXT => Some(self.context(change, mie)),
            _ => None,
        }
    }

    fn priorities(&mut self, window: usize, change: Change) -> u32 {
        let places = window * 4..window * 4 + 4;
        let old = places.clone().rev().fold(0, |sum, n| {
            sum << 4 | u32::from(self.priority.get(n).copied().unwrap_or(0))
        }) << 16;
        if let Some(new) = change.applied(old) {
            for (place, n) in places.enumerate() {
                if let Some(priority) = self.priority.get_mut(n) {
                    *priority = (new >> (16 + 4 * place) & 0xF) as u8;
                }
            }
        }
        old
    }

    fn next(&mut self, change: Change, reads: bool, lines: u64) -> u32 {
        let first = self.first(lines, self.levels[1]);
        let old = first.map_or(1 << 31, |n| (n as u32) << 2);
        if change.applied(old).is_some_and(|new| new & 1 == 1) {
            self.none = first.is_none();
            self.current = first.unwrap_or(0) as u16;
            self.levels[0] = first.map_or(ABOVE_ALL, |n| self.priority[n] + 1);
        }
        if let (true, Some(n)) = (reads, first) {
            self.forced &= !(1 << n);
        }
        old
    }

    fn context(&mut self, change: Change, mie: &mut u64) -> u32 {
        const CLEARS: u32 = 1 << 1;
        let stored = u32::from(self.levels[2]) << 28
            | u32::from(self.levels[1]) << 24
            | u32::from(self.levels[0]) << 16
            | u32::from(self.none) << 15
            | u32::from(self.current) << 4
            | u32::from(self.restores);
        let clears = change.applied(stored).is_some_and(|new| new & CLEARS != 0);
        let old = if clears {
            stored | u32::from(*mie & MTIE != 0) << 3 | u32::from(*mie & MSIE != 0) << 2
        } else {
            stored
        };
        if let Some(new) = change.applied(old) {
            self.levels = [
                (new >> 16 & 0x1F) as u8,
                (new >> 24 & 0xF) as u8,
                (new >> 28) as u8,
            ];
            self.none = new >> 15 & 1 == 1;
            self.current = (new >> 4 & 0x1FF) as u16;
            self.restores = new & 1 == 1;
            if clears {
                *mie &= !(MTIE | MSIE);
            } else {
                *mie |= (u64::from(new >> 3 & 1) * MTIE) | (u64::from(new >> 2 & 1) * MSIE);
            }
        }
        old
    }
}

/// Sixteen bits of an array, in the upper half of the value: the window before the change, which it then makes.
fn window_of(array: &mut u64, window: usize, change: Change) -> u32 {
    let Some(shift) = (window < 4).then_some(window * 16) else {
        return 0; // no line stands there
    };
    let old = ((*array >> shift & 0xFFFF) as u32) << 16;
    if let Some(new) = change.applied(old) {
        *array = (*array & !(0xFFFF << shift) | u64::from(new >> 16) << shift) & EXISTING;
    }
    old
}

#[cfg(test)]
mod tests;

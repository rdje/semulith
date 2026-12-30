//! The programmable interconnect of the nRF52833 (product specification, §6.15), unit `nrf52833-ppi-lab-v0`: 32
//! channels, and each starts one or two tasks when its event happens, without the processor.
//!
//! An event and a task are named by the addresses of their registers. The chip tells the model of every event with
//! [`Interconnect::notice`]. [`Interconnect::tick`] is one cycle of the 16 MHz clock and says which channels start their
//! tasks now, and [`Interconnect::tasks`] which these are.
//!
//! The product specification leaves these points open. A board that composes the block answers each in its
//! `board.sexp`; until one does, the model does this:
//!
//! - `TASK-OTHER`, `TASK-READ`, `ACCESS-OTHER`, `RESERVED`: as [`crate::nrf52_bus`] says.
//! - `OTHER-ADDRESS`: an end point keeps every value. An address without an event never comes, and what the chip does
//!   with an address that is no task is its own matter.
//! - `DISABLED-WAITING`: an event that a channel has noticed goes on to its task, though the channel is disabled before
//!   the next cycle. The task is that of the moment at which it starts.
use crate::nrf52_bus::{Block, Kind, Signals};

/// How many channels there are.
pub const CHANNELS: u32 = 32;
/// How many of them a program connects. The others have their two ends for good.
pub const FREE: u32 = 20;

/// Offset of the channels that are enabled.
pub const CHEN: u64 = 0x500;
/// Of those that a write enables.
pub const CHENSET: u64 = 0x504;
/// Of those that a write disables.
pub const CHENCLR: u64 = 0x508;
/// Of the event of channel 0. Its task is behind it, and then those of the other channels.
pub const EEP: u64 = 0x510;
/// Of the channels of group 0. The other groups follow.
pub const CHG: u64 = 0x800;
/// Of the second task of channel 0. Those of all other channels follow.
pub const FORK: u64 = 0x910;

/// The event and the task of each channel from [`FREE`] on (Table 65).
const FIXED: [[u32; 2]; 12] = [
    [0x4000_8140, 0x4000_1000], // TIMER0 COMPARE[0] -> RADIO TXEN
    [0x4000_8140, 0x4000_1004], // TIMER0 COMPARE[0] -> RADIO RXEN
    [0x4000_8144, 0x4000_1010], // TIMER0 COMPARE[1] -> RADIO DISABLE
    [0x4000_1128, 0x4000_F000], // RADIO BCMATCH -> AAR START
    [0x4000_1100, 0x4000_F000], // RADIO READY -> CCM KSGEN
    [0x4000_1104, 0x4000_F004], // RADIO ADDRESS -> CCM CRYPT
    [0x4000_1104, 0x4000_8044], // RADIO ADDRESS -> TIMER0 CAPTURE[1]
    [0x4000_110C, 0x4000_8048], // RADIO END -> TIMER0 CAPTURE[2]
    [0x4000_B140, 0x4000_1000], // RTC0 COMPARE[0] -> RADIO TXEN
    [0x4000_B140, 0x4000_1004], // RTC0 COMPARE[0] -> RADIO RXEN
    [0x4000_B140, 0x4000_800C], // RTC0 COMPARE[0] -> TIMER0 CLEAR
    [0x4000_B140, 0x4000_8000], // RTC0 COMPARE[0] -> TIMER0 START
];

/// The interconnect.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Interconnect {
    signals: Signals,
    enabled: u32,
    /// The event and the task of each channel.
    ends: [[u32; 2]; CHANNELS as usize],
    forks: [u32; CHANNELS as usize],
    groups: [u32; 6],
    /// Channels whose event has come since the last cycle.
    waiting: u32,
    /// Channels that a group has enabled since the last cycle.
    just_enabled: u32,
}

impl Default for Interconnect {
    fn default() -> Self {
        Self::new()
    }
}

impl Interconnect {
    /// The interconnect after a reset.
    #[must_use]
    pub const fn new() -> Self {
        let mut ends = [[0; 2]; CHANNELS as usize];
        let mut index = 0;
        while index < FIXED.len() {
            ends[FREE as usize + index] = FIXED[index];
            index += 1;
        }
        Self {
            signals: Signals::new(),
            enabled: 0,
            ends,
            forks: [0; CHANNELS as usize],
            groups: [0; 6],
            waiting: 0,
            just_enabled: 0,
        }
    }

    /// The event with its register at the address `event` has happened.
    pub fn notice(&mut self, event: u32) {
        for channel in 0..CHANNELS {
            if self.enabled >> channel & 1 != 0 && self.ends[channel as usize][0] == event {
                self.waiting |= 1 << channel;
            }
        }
    }

    /// One cycle of the clock of 16 MHz: a bit for each channel that starts its tasks now.
    pub fn tick(&mut self) -> u32 {
        self.just_enabled = 0;
        std::mem::take(&mut self.waiting)
    }

    /// The addresses of the two tasks of a channel. 0 is none.
    #[must_use]
    pub const fn tasks(&self, channel: u32) -> [u32; 2] {
        [self.ends[channel as usize][1], self.forks[channel as usize]]
    }

    /// The channels that are enabled.
    #[must_use]
    pub const fn enabled(&self) -> u32 {
        self.enabled
    }

    /// The register at `offset`, if it is an end point or a group.
    fn cell(&mut self, offset: u64) -> Option<&mut u32> {
        let index = |first: u64| usize::try_from((offset - first) / 4).ok();
        match offset {
            EEP..0x5B0 => index(EEP).map(|index| &mut self.ends[index / 2][index % 2]),
            CHG..0x818 => index(CHG).map(|index| &mut self.groups[index]),
            FORK..0x990 => index(FORK).map(|index| &mut self.forks[index]),
            _ => None,
        }
    }
}

impl Block for Interconnect {
    fn kind(&self) -> &'static Kind {
        &Kind {
            tasks: 0xFFF,
            events: 0,
            shortcuts: &[],
            has_inten: false,
        }
    }

    fn signals(&mut self) -> &mut Signals {
        &mut self.signals
    }

    /// The even tasks enable a group, and the odd ones disable it.
    fn start(&mut self, task: u32) {
        let group = self.groups[task as usize / 2];
        if task.is_multiple_of(2) {
            self.enabled |= group;
            self.just_enabled |= group;
        } else {
            self.enabled &= !group | self.just_enabled;
        }
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        match offset {
            CHEN | CHENSET | CHENCLR => Some(self.enabled),
            _ => self.cell(offset).map(|cell| *cell),
        }
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        match offset {
            CHEN => self.enabled = data,
            CHENSET => self.enabled |= data,
            CHENCLR => self.enabled &= !data,
            _ => *self.cell(offset)? = data,
        }
        Some(())
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;

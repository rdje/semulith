//! What the devices of the nRF52833 have in common (product specification, §6.1): tasks, events, shortcuts and one
//! interrupt.
//!
//! A program starts a task by writing 1 to its register. The device says with an event that something has happened, and
//! the event's register keeps it until a program writes 0 there. A shortcut starts a task of the same device by an event.
//! While an event is kept whose interrupt is enabled, the device requests its interrupt.
//!
//! The numbers follow one scheme in the whole chip. Task `n` has its register at `4 * n` and event `n` at
//! `0x100 + 4 * n`; bit `n` of `INTENSET` belongs to event `n`. The interrupt of a device is the number of its block of
//! 4 KiB (§6.1.1).
//!
//! A device says with [`Block`] what its tasks do and what its own registers are, and the rest is here. What the
//! specification does not say is a rule of each device, and the model does this: a task's register reads 0
//! (`TASK-READ`) and the access is counted, a write of anything but 1 to it starts nothing (`TASK-OTHER`), a write of anything but 0 to an event's
//! register is ignored (`EVENT-OTHER`), an access that is not one of 32 bits is refused (`ACCESS-OTHER`), and an offset
//! without a register reads 0, ignores writes and is counted (`RESERVED`).
use semulith_core::env::{AccessWidth, Failure};

/// The block of a device.
pub const SIZE: u64 = 0x1000;
/// Offset of the register of event 0. That of task 0 is 0.
pub const EVENTS: u64 = 0x100;
/// Of the shortcuts.
pub const SHORTS: u64 = 0x200;
/// Of the interrupts that are enabled. Some devices have only the two behind it.
pub const INTEN: u64 = 0x300;
/// Of those that a write enables.
pub const INTENSET: u64 = 0x304;
/// Of those that a write disables.
pub const INTENCLR: u64 = 0x308;

/// A connection inside a device: an event starts a task.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shortcut {
    /// Its bit in [`SHORTS`].
    pub bit: u32,
    /// The number of the event.
    pub event: u32,
    /// The number of the task.
    pub task: u32,
}

/// Which signals a device has. Two devices of one sort may differ: some timers have six events, and others four.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kind {
    /// A bit for each task.
    pub tasks: u32,
    /// A bit for each event.
    pub events: u32,
    /// The shortcuts.
    pub shortcuts: &'static [Shortcut],
    /// Whether [`INTEN`] is there.
    pub has_inten: bool,
}

impl Kind {
    /// The bits of [`SHORTS`] that mean something.
    #[must_use]
    pub fn shorts(&self) -> u32 {
        self.shortcuts
            .iter()
            .fold(0, |bits, shortcut| bits | 1 << shortcut.bit)
    }
}

/// What a device keeps of its signals.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Signals {
    kept: u32,
    enabled: u32,
    shorts: u32,
    raised: u32,
    strays: u64,
}

impl Signals {
    /// The signals after a reset.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            kept: 0,
            enabled: 0,
            shorts: 0,
            raised: 0,
            strays: 0,
        }
    }

    /// Whether the device requests its interrupt.
    #[must_use]
    pub const fn is_requested(&self) -> bool {
        self.kept & self.enabled != 0
    }

    /// The events that programs still see.
    #[must_use]
    pub const fn kept(&self) -> u32 {
        self.kept
    }

    /// The events that interrupt.
    #[must_use]
    pub const fn enabled(&self) -> u32 {
        self.enabled
    }

    /// The shortcuts that are on.
    #[must_use]
    pub const fn shorts(&self) -> u32 {
        self.shorts
    }

    /// The device has been switched off, or reset by its own register. What was counted stays.
    pub fn clear(&mut self) {
        (self.kept, self.enabled, self.shorts) = (0, 0, 0);
    }

    /// The events since the last call. The interconnect of the chip asks for them.
    pub fn take_raised(&mut self) -> u32 {
        std::mem::take(&mut self.raised)
    }

    /// How many accesses have reached no register, or one that does not go this way. A guest cannot see it.
    #[must_use]
    pub const fn strays(&self) -> u64 {
        self.strays
    }
}

/// A device: its signals, its tasks, and the registers of its own.
pub trait Block {
    /// Which signals it has.
    fn kind(&self) -> &'static Kind;

    /// Where it keeps them.
    fn signals(&mut self) -> &mut Signals;

    /// The task `task` starts. Only tasks of [`Block::kind`] come here.
    fn start(&mut self, task: u32);

    /// What a register of its own at `offset` reads. `None` if there is none that can be read.
    fn read(&mut self, offset: u64) -> Option<u32>;

    /// A store in a register of its own. `None` if there is none that can be written.
    fn write(&mut self, offset: u64, data: u32) -> Option<()>;

    /// The events that go on to the interconnect. In most devices these are all.
    fn routed(&self) -> u32 {
        u32::MAX
    }

    /// The event `event` happens: its register keeps it, and the shortcuts from it start their tasks.
    fn happen(&mut self, event: u32) {
        let raised = self.routed() & 1 << event;
        let signals = self.signals();
        signals.kept |= 1 << event;
        signals.raised |= raised;
        let shorts = signals.shorts;
        for shortcut in self.kind().shortcuts {
            if shortcut.event == event && shorts >> shortcut.bit & 1 != 0 {
                self.start(shortcut.task);
            }
        }
    }

    /// A guest load at `offset`, in raw bits.
    ///
    /// # Errors
    /// [`Failure::Misaligned`] for an offset that is not a multiple of the width, and [`Failure::AccessFault`]
    /// for any width but 32 bits.
    fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        a_word(offset, width)?;
        let signals = *self.signals();
        let word = match place(self.kind(), offset) {
            Place::Task(_) => None,
            Place::Event(event) => Some(signals.kept >> event & 1),
            Place::Shorts => Some(signals.shorts),
            Place::Enabled | Place::Enable | Place::Disable => Some(signals.enabled),
            Place::Own => self.read(offset),
        };
        Ok(word
            .unwrap_or_else(|| {
                self.signals().strays += 1;
                0
            })
            .into())
    }

    /// A guest store of the low 32 bits of `data` at `offset`.
    ///
    /// # Errors
    /// As [`Block::load`]; a refused store changes nothing.
    fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        a_word(offset, width)?;
        let word = data as u32;
        let kind = self.kind();
        let signals = self.signals();
        match place(kind, offset) {
            Place::Task(task) => {
                if word == 1 {
                    self.start(task);
                }
            }
            Place::Event(event) => {
                if word == 0 {
                    signals.kept &= !(1 << event);
                }
            }
            Place::Shorts => signals.shorts = word & kind.shorts(),
            Place::Enabled => signals.enabled = word & kind.events,
            Place::Enable => signals.enabled |= word & kind.events,
            Place::Disable => signals.enabled &= !word,
            Place::Own => {
                if self.write(offset, word).is_none() {
                    self.signals().strays += 1;
                }
            }
        }
        Ok(())
    }
}

/// Whose register an offset is.
enum Place {
    Task(u32),
    Event(u32),
    Shorts,
    Enabled,
    Enable,
    Disable,
    Own,
}

fn place(kind: &Kind, offset: u64) -> Place {
    let signal = (offset % 0x80 / 4) as u32;
    let is_there = |signals: u32| signals >> signal & 1 != 0;
    match offset {
        0..0x80 if is_there(kind.tasks) => Place::Task(signal),
        EVENTS..0x180 if is_there(kind.events) => Place::Event(signal),
        SHORTS if !kind.shortcuts.is_empty() => Place::Shorts,
        INTEN if kind.has_inten => Place::Enabled,
        INTENSET if kind.events != 0 => Place::Enable,
        INTENCLR if kind.events != 0 => Place::Disable,
        _ => Place::Own,
    }
}

/// Whether an access can be made at all.
fn a_word(offset: u64, width: AccessWidth) -> Result<(), Failure> {
    if !offset.is_multiple_of(width.bytes()) {
        Err(Failure::Misaligned)
    } else if width != AccessWidth::W {
        Err(Failure::AccessFault)
    } else {
        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod tests;

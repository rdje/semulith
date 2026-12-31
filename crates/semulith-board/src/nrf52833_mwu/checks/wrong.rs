//! Watch units that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::nrf52_bus::tests::{Bent, Fault, Shape};

/// A unit that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// One of the rules that all devices share is broken.
    Bus(Fault),
    /// `START` reads the last byte of its region, and `END` the first one.
    RegistersExchanged,
    /// The last byte does not belong to a region.
    EndIsOutside,
    /// A store makes the event for reads, and a load that for writes.
    WaysExchanged,
    /// No load makes an event.
    LoadsPassUnseen,
    /// A region that is watched for one way is watched for both.
    WatchesBothWays,
    /// `REGIONENCLR` clears every bit.
    ClearClearsAll,
    /// `REGIONENSET` and `REGIONENCLR` read 0.
    WatchReadsZero,
    /// The first fixed region has the addresses of the second one.
    FixedExchanged,
    /// A part has 8 KiB.
    PartsAreDoubled,
    /// Every part counts, whether it is chosen or not.
    EveryPartCounts,
    /// An event names all parts.
    SourceSaysAll,
    /// A part is named although its region is not watched.
    SourceWithoutAnEvent,
    /// What is written to the register of the parts stands there.
    SourceIsWritten,
    /// Only the first region with the address makes an event.
    FirstRegionAlone,
    /// The flash is watched like the memory.
    WatchesTheFlash,
    /// The accesses of the devices count.
    SeesEasyDma,
    /// Those of a debugger count.
    SeesTheDebugger,
    /// The fetch of an instruction does not count.
    FetchIsNoRead,
    /// An access counts only if all of its bytes are in the region.
    NeedsEveryByte,
    /// The two ends of a region can stand in either order.
    BackwardIsTurned,
    /// An event comes with the access.
    EventAtOnce,
    /// What is no longer watched makes no event any more.
    ForgetsWhatComes,
    /// The NMI is never requested.
    NoNmi,
    /// `NMIENSET` disables the others.
    NmiSetWritesAll,
    /// `NMIENSET` and `NMIENCLR` read 0.
    NmiReadsZero,
    /// An event that has its own interrupt requests no NMI.
    InterruptAlone,
    /// A reset leaves the regions and what is watched.
    WatchSurvives,
}

/// The unit behind the bus.
pub type Port = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    watch: Watch,
    wrong: Option<Wrong>,
}

impl Port {
    pub fn started(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let shape = Shape {
            begins: (0, |_: &mut Odd| false),
            written: &[(NMIEN, EVENTS), (REGIONEN, EVENTS)],
            gaps: &[
                0, 0x7C, 0x80, 0x120, 0x15C, 0x170, 0x200, 0x30C, 0x31C, 0x32C, 0x3FC, 0x410,
                0x50C, 0x51C, 0x5FC, 0x608, 0x60C, 0x63C, 0x640, 0x6BC, 0x6CC, 0x6DC, 0x6E0, 0x6E8,
                0xFFC,
            ],
            read_only: &[
                (0x6C0, u32::MAX),
                (0x6C4, u32::MAX),
                (0x6D0, u32::MAX),
                (0x6D4, u32::MAX),
            ],
        };
        let watch = Watch::new();
        Self::new(Odd { watch, wrong }, shape, fault)
    }
}

impl Odd {
    pub fn reset(&mut self) {
        let old = self.watch.clone();
        self.watch.reset();
        if self.wrong == Some(Wrong::WatchSurvives) {
            (self.watch.watched, self.watch.regions) = (old.watched, old.regions);
        }
    }

    pub fn is_urgent(&self) -> bool {
        let signals = &self.watch.signals;
        match self.wrong {
            Some(Wrong::NoNmi) => false,
            Some(Wrong::InterruptAlone) if signals.is_requested() => false,
            _ => self.watch.is_urgent(),
        }
    }

    pub fn is_busy(&self) -> bool {
        self.watch.is_busy()
    }

    pub fn advance(&mut self, cycles: u64) {
        self.watch.advance(cycles);
        if self.wrong == Some(Wrong::SourceSaysAll) {
            for parts in self.watch.parts.as_flattened_mut() {
                *parts = if *parts == 0 { 0 } else { u32::MAX };
            }
        }
    }

    pub fn sees(&mut self, asker: Asker, access: Access, address: u32, bytes: u32) {
        // The registers as the wrong unit understands them.
        let mut watch = self.watch.clone();
        let (mut asker, mut access, mut place) = (asker, access, address);
        let last = address + bytes - 1;
        let before = watch.coming[1].events;
        match self.wrong {
            Some(Wrong::EndIsOutside) => watch
                .regions
                .iter_mut()
                .for_each(|r| r.last = r.last.saturating_sub(1)),
            Some(Wrong::WaysExchanged) => {
                access = match access {
                    Access::Write => Access::Read,
                    _ => Access::Write,
                };
            }
            Some(Wrong::LoadsPassUnseen) if access == Access::Read => return,
            Some(Wrong::FetchIsNoRead) if access == Access::Fetch => return,
            Some(Wrong::WatchesBothWays) => {
                watch.watched |=
                    (watch.watched & 0x5555_5555) << 1 | (watch.watched >> 1) & 0x5555_5555;
            }
            Some(Wrong::FixedExchanged) => place ^= FIXED_SIZE,
            Some(Wrong::PartsAreDoubled) if address >= DEVICES => {
                let inside = address % FIXED_SIZE;
                place = address - inside + inside / 2;
            }
            Some(Wrong::EveryPartCounts) => watch.subs = [u32::MAX; FIXED],
            Some(Wrong::WatchesTheFlash) if address < MEMORY => {
                place += MEMORY;
                for region in &mut watch.regions {
                    region.first += MEMORY;
                    region.last = region.last.saturating_add(MEMORY);
                }
            }
            Some(Wrong::SeesEasyDma) if asker == Asker::EasyDma => asker = Asker::Processor,
            Some(Wrong::SeesTheDebugger) if asker == Asker::Debugger => asker = Asker::Processor,
            Some(Wrong::NeedsEveryByte) => {
                for region in &mut watch.regions {
                    if region.first > address || region.last < last {
                        *region = Region { first: 1, last: 0 };
                    }
                }
            }
            Some(Wrong::BackwardIsTurned) => {
                for region in &mut watch.regions {
                    let ends = (region.first, region.last);
                    (region.first, region.last) = (ends.0.min(ends.1), ends.0.max(ends.1));
                }
            }
            Some(Wrong::SourceWithoutAnEvent) => watch.watched = EVENTS,
            _ => {}
        }
        watch.sees(asker, access, place, bytes);
        let mut seen = watch.coming[1];
        match self.wrong {
            Some(Wrong::FirstRegionAlone) => {
                let new = seen.events & !before;
                seen.events = before | new & new.wrapping_neg();
            }
            Some(Wrong::SourceWithoutAnEvent) => seen.events &= self.watch.watched,
            _ => {}
        }
        self.watch.coming[1] = seen;
        if self.wrong == Some(Wrong::EventAtOnce) {
            self.watch.advance(2);
        }
    }
}

impl Block for Odd {
    fn kind(&self) -> &'static Kind {
        self.watch.kind()
    }

    fn signals(&mut self) -> &mut Signals {
        self.watch.signals()
    }

    fn start(&mut self, _task: u32) {}

    fn read(&mut self, offset: u64) -> Option<u32> {
        let found = self.watch.read(offset)?;
        Some(match (self.wrong, offset) {
            (Some(Wrong::RegistersExchanged), START..SUBS) => self.watch.read(offset ^ 4)?,
            (Some(Wrong::WatchReadsZero), REGIONENSET | REGIONENCLR) => 0,
            (Some(Wrong::NmiReadsZero), NMIENSET | NMIENCLR) => 0,
            _ => found,
        })
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        match (self.wrong, offset) {
            (Some(Wrong::ClearClearsAll), REGIONENCLR) => self.watch.watched = 0,
            (Some(Wrong::NmiSetWritesAll), NMIENSET) => self.watch.urgent = 0,
            (Some(Wrong::SourceIsWritten), SUBSTAT..REGIONEN) => {
                *self.watch.parts(offset)? = data;
                return Some(());
            }
            _ => {}
        }
        self.watch.write(offset, data)?;
        if self.wrong == Some(Wrong::ForgetsWhatComes) {
            for seen in &mut self.watch.coming {
                seen.events &= self.watch.watched;
            }
        }
        Some(())
    }
}

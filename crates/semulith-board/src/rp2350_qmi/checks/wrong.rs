//! Interfaces that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::rp2040_bus::tests::{Bent, Fault, Shape};
use std::ops::{Deref, DerefMut};

/// An interface that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the bus is broken.
    Bus(Fault),
    /// The registers of the two windows are exchanged.
    RegistersExchanged,
    /// The direct mode hears nothing.
    DirectIsDeaf,
    /// A window answers in the direct mode.
    ReadsInDirectMode,
    /// Of 16 bits the upper byte goes first.
    HighByteFirst,
    /// Two lines are four.
    TwoLinesAreFour,
    /// The width 3 is one line.
    ThreeIsOneLine,
    /// The lines are driven without `OE`.
    AlwaysDrives,
    /// `NOPUSH` does nothing.
    PushesAll,
    /// A divider of 0 is 1 in the direct mode.
    ZeroIsOne,
    /// A new divider waits for the next piece.
    RateIsThatOfTheStart,
    /// A write to a full queue replaces the last piece.
    FullQueueTakesTheLast,
    /// The queue takes a fifth piece.
    QueueTakesMore,
    /// A piece goes out while nobody has room for its answer.
    LosesWhatItHears,
    /// An empty queue gives its last piece again.
    EmptyGivesTheLast,
    /// A write to `DIRECT_TX` at the place that clears sends what it brings.
    ClearingSendsOnes,
    /// `BUSY` waits for the first byte.
    BusyWhenItShifts,
    /// `BUSY` falls with the last bit.
    BusyEndsWithTheLastBit,
    /// `DIRECT_TX` reads what was written last.
    SentReadsBack,
    /// The two bits that hold a select pin low need the direct mode.
    SelectNeedsTheMode,
    /// The other two do nothing.
    AutoIgnored,
    /// Without the direct mode the queue is empty.
    DisablingEmptiesTheQueue,
    /// Both windows are the first memory.
    OneSelectPin,
    /// A read begins with its address.
    PrefixMissing,
    /// An address always goes over one line.
    AddressOnOneLine,
    /// Nothing follows the address.
    SuffixMissing,
    /// A length of the suffix that has no name is 0.
    OddSuffixMissing,
    /// The dummy phase counts in two bits.
    DummyIsHalf,
    /// One line is let go in the dummy phase.
    DummyLetsGo,
    /// The first byte is the highest.
    BigEndian,
    /// A write has the shape and the command of a read.
    WritesLikeReads,
    /// An access takes twice as long.
    AccessTakesTwice,
    /// A window has the clock of the direct mode.
    DirectRateForAll,
    /// With both edges each part takes the same time as with one.
    DtrChangesNothing,
    /// Each access is a transfer of its own.
    NeverGoesOn,
    /// A transfer goes on with a `COOLDOWN` of 0.
    GoesOnWithoutCooldown,
    /// Any address goes on with the last one.
    GoesOnAnywhere,
    /// A transfer waits for its next address for ever.
    WaitsForEver,
    /// `PAGEBREAK` does nothing.
    PagesIgnored,
    /// `MAX_SELECT` does nothing.
    LimitIgnored,
    /// A transfer goes on if the addresses in the window follow each other.
    GoesOnByTheWindow,
    /// The direct mode lets a transfer wait for its next address.
    DirectModeWaits,
    /// Every pane is where it was after a reset.
    PanesIgnored,
    /// Every pane has 4 MiB.
    SizeIgnored,
    /// A size above 4 MiB maps nothing.
    TooLargeIsNothing,
    /// Behind the end of the memory there is an error.
    EndsAtTheTop,
    /// There is no way past the panes.
    TranslatesAll,
    /// It starts in the direct mode.
    StartsInDirectMode,
    /// The flags of an empty queue begin with 0.
    EmptyFlagsStartAtZero,
}

/// The interface behind the bus.
pub type Port = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    qmi: Qmi,
    wrong: Option<Wrong>,
    /// What the queue gave last.
    last: u32,
    /// What was written to `DIRECT_TX` last.
    sent: u32,
    was_used: bool,
    /// The divider with which a piece has begun.
    begun: Option<u32>,
    /// Where an access to a window would go on.
    goes_on: Option<u32>,
}

const SHAPE: Shape = Shape {
    plain: (M0_TIMING, HOLDS[TIMING]),
    written: &[
        (M0_TIMING, HOLDS[TIMING]),
        (M0_TIMING + 4, HOLDS[RFMT]),
        (M0_TIMING + 8, HOLDS[RCMD]),
        (M1_TIMING + 0xC, HOLDS[WFMT]),
        (M1_TIMING + 0x10, HOLDS[WCMD]),
        (ATRANS0, PANE),
        (ATRANS0 + 28, PANE),
    ],
    gaps: &[0x54, 0x58, 0x800, 0xFFC],
    read_only: &[(DIRECT_CSR, 0x001F_7C02)],
};

/// The lines behind an interface that gets a level wrong.
struct Through<'a> {
    wires: &'a mut dyn Wires,
    wrong: Option<Wrong>,
}

impl Wires for Through<'_> {
    fn select(&mut self, levels: u32) {
        self.wires.select(match (self.wrong, levels) {
            (Some(Wrong::OneSelectPin), 1) => 2,
            _ => levels,
        });
    }

    fn transfer(&mut self, frame: Frame) -> u8 {
        let is_low = self.wrong == Some(Wrong::DummyLetsGo) && frame.sent == Some(0);
        self.wires.transfer(Frame {
            sent: frame.sent.filter(|_| !is_low),
            ..frame
        })
    }
}

impl Port {
    pub fn started(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let mut odd = Odd {
            qmi: Qmi::new(),
            wrong,
            last: 0,
            sent: 0,
            was_used: false,
            begun: None,
            goes_on: None,
        };
        odd.begins();
        Self::new(odd, SHAPE, fault)
    }
}

impl Deref for Odd {
    type Target = Qmi;
    fn deref(&self) -> &Qmi {
        &self.qmi
    }
}

impl DerefMut for Odd {
    fn deref_mut(&mut self) -> &mut Qmi {
        &mut self.qmi
    }
}

/// An access to a window: a read of so many bytes, or a write.
enum Access<'a> {
    Read(u32),
    Write(&'a [u8]),
}

impl Odd {
    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    fn begins(&mut self) {
        if self.is(Wrong::StartsInDirectMode) {
            self.qmi.csr |= EN;
        }
    }

    pub fn reset(&mut self) {
        self.qmi.reset();
        self.begins();
    }

    pub fn advance(&mut self, cycles: u64, wires: &mut dyn Wires) {
        // Cycle by cycle, but for a look at the pins.
        for _ in 0..cycles.max(1) {
            self.cycle(cycles.min(1), wires);
        }
    }

    fn cycle(&mut self, cycles: u64, wires: &mut dyn Wires) {
        let (csr, heard) = (self.qmi.csr, self.qmi.rx.clone());
        let was_shifting = self.qmi.shift.is_some();
        let field = csr >> CLKDIV & 0xFF;
        let of = |field: u32| csr & !(0xFF << CLKDIV) | field << CLKDIV;
        match self.wrong {
            Some(Wrong::ZeroIsOne) if field == 0 => self.qmi.csr = of(1),
            Some(Wrong::RateIsThatOfTheStart) if was_shifting => {
                self.qmi.csr = of(self.begun.unwrap_or(field));
            }
            Some(Wrong::SelectNeedsTheMode) if csr & EN == 0 => self.qmi.csr &= !(3 << ASSERT),
            Some(Wrong::AutoIgnored) => self.qmi.csr &= !(3 << AUTO),
            Some(Wrong::DirectModeWaits) if self.qmi.burst.is_some() => self.qmi.csr &= !EN,
            Some(Wrong::LosesWhatItHears) => self.qmi.rx.clear(),
            Some(Wrong::WaitsForEver) => {
                if let Some(burst) = &mut self.qmi.burst {
                    burst.left = u64::MAX;
                }
            }
            _ => {}
        }
        self.qmi.advance(
            cycles,
            &mut Through {
                wires,
                wrong: self.wrong,
            },
        );
        self.qmi.csr = csr;
        if !was_shifting {
            self.begun = self.qmi.shift.map(|_| field);
        }
        match self.wrong {
            Some(Wrong::LosesWhatItHears) => {
                let new = std::mem::replace(&mut self.qmi.rx, heard);
                self.qmi.rx.extend(new);
                self.qmi.rx.truncate(DEPTH);
            }
            Some(Wrong::DirectIsDeaf) => self.qmi.rx.iter_mut().for_each(|heard| *heard = 0),
            Some(Wrong::BusyEndsWithTheLastBit) => self.qmi.tail = 0,
            _ => {}
        }
    }

    pub fn fetch(
        &mut self,
        address: u32,
        bytes: u32,
        is_translated: bool,
        wires: &mut dyn Wires,
    ) -> Result<(u64, u64), Refusal> {
        let (word, cycles) = self.access(address, Access::Read(bytes), is_translated, wires)?;
        Ok(match self.wrong {
            Some(Wrong::BigEndian) => (word.swap_bytes() >> (64 - 8 * bytes), cycles),
            _ => (word, cycles),
        })
    }

    pub fn put(
        &mut self,
        address: u32,
        data: &[u8],
        is_translated: bool,
        wires: &mut dyn Wires,
    ) -> Result<u64, Refusal> {
        self.access(address, Access::Write(data), is_translated, wires)
            .map(|(_, cycles)| cycles)
    }

    fn access(
        &mut self,
        address: u32,
        access: Access<'_>,
        is_translated: bool,
        wires: &mut dyn Wires,
    ) -> Result<(u64, u64), Refusal> {
        let kept = (self.qmi.csr, self.qmi.windows, self.qmi.panes);
        let (window, pane) = ((address >> 24 & 1) as usize, (address >> 22 & 7) as usize);
        let mut is_translated = is_translated;
        let goes_on = self.goes_on == Some(address);
        let registers = &mut self.qmi.windows[window];
        let length = registers[RFMT] >> 14 & 3;
        match self.wrong {
            Some(Wrong::ReadsInDirectMode) => self.qmi.csr &= !EN,
            Some(Wrong::DtrChangesNothing) => registers[RFMT] &= !DTR,
            Some(Wrong::PrefixMissing) => registers[RFMT] &= !PREFIX,
            Some(Wrong::AddressOnOneLine) => registers[RFMT] &= !(3 << 2),
            Some(Wrong::SuffixMissing) => registers[RFMT] &= !(3 << 14),
            Some(Wrong::OddSuffixMissing) if length & 1 != 0 => registers[RFMT] &= !(3 << 14),
            Some(Wrong::DummyIsHalf) => {
                let half = (registers[RFMT] >> 16 & 7) / 2;
                registers[RFMT] = registers[RFMT] & !(7 << 16) | half << 16;
            }
            Some(Wrong::WritesLikeReads) => {
                (registers[WFMT], registers[WCMD]) = (registers[RFMT], registers[RCMD])
            }
            Some(Wrong::DirectRateForAll) => {
                registers[TIMING] = registers[TIMING] & !0xFF | kept.0 >> CLKDIV & 0xFF
            }
            Some(Wrong::NeverGoesOn) => registers[TIMING] &= !(3 << COOLDOWN),
            Some(Wrong::GoesOnWithoutCooldown) if registers[TIMING] >> COOLDOWN == 0 => {
                registers[TIMING] |= 1 << COOLDOWN
            }
            Some(Wrong::PagesIgnored) => registers[TIMING] &= !(3 << PAGEBREAK),
            Some(Wrong::LimitIgnored) => registers[TIMING] &= !(0x3F << MAX_SELECT),
            Some(Wrong::PanesIgnored) => {
                self.qmi.panes[pane] = 0x400 << 16 | (pane as u32 % 4) << 10
            }
            Some(Wrong::SizeIgnored) => self.qmi.panes[pane] |= 0x400 << 16,
            Some(Wrong::TooLargeIsNothing) if self.qmi.panes[pane] >> 16 > 0x400 => {
                self.qmi.panes[pane] = 0
            }
            Some(Wrong::TranslatesAll) => is_translated = true,
            _ => {}
        }
        let at = self.qmi.place(address, is_translated).map(|(_, at)| at);
        if self.is(Wrong::EndsAtTheTop)
            && (self.qmi.panes[pane] & 0xFFF) + (address >> SECTOR & 0x3FF) > 0xFFF
        {
            return Err(Refusal::Unmapped);
        }
        if let (Some(burst), Ok(at)) = (&mut self.qmi.burst, at) {
            if self.wrong == Some(Wrong::GoesOnAnywhere)
                || goes_on && self.wrong == Some(Wrong::GoesOnByTheWindow)
            {
                (burst.next, burst.window) = (at, window);
            }
        }
        let mut lines = Through {
            wires,
            wrong: self.wrong,
        };
        let (bytes, answer) = match access {
            Access::Read(bytes) => (
                bytes,
                self.qmi.fetch(address, bytes, is_translated, &mut lines),
            ),
            Access::Write(data) => (
                data.len() as u32,
                self.qmi
                    .put(address, data, is_translated, &mut lines)
                    .map(|cycles| (0, cycles)),
            ),
        };
        self.goes_on = answer.is_ok().then_some(address + bytes);
        (self.qmi.csr, self.qmi.windows, self.qmi.panes) = kept;
        answer.map(|(word, cycles)| match self.wrong {
            Some(Wrong::AccessTakesTwice) => (word, 2 * cycles),
            _ => (word, cycles),
        })
    }

    fn at(&self, offset: u64) -> u64 {
        match offset {
            M0_TIMING..M1_TIMING if self.is(Wrong::RegistersExchanged) => {
                offset + M1_TIMING - M0_TIMING
            }
            M1_TIMING..ATRANS0 if self.is(Wrong::RegistersExchanged) => {
                offset + M0_TIMING - M1_TIMING
            }
            _ => offset,
        }
    }
}

impl Block for Odd {
    fn read(&mut self, offset: u64) -> Option<u32> {
        let is_empty = self.qmi.rx.is_empty();
        if self.is(Wrong::SentReadsBack) && offset == DIRECT_TX {
            return Some(self.sent);
        }
        let word = self.qmi.read(self.at(offset))?;
        Some(match (self.wrong, offset) {
            (Some(Wrong::EmptyGivesTheLast), DIRECT_RX) => {
                self.last = if is_empty { self.last } else { word };
                self.last
            }
            (Some(Wrong::BusyWhenItShifts), DIRECT_CSR) if self.qmi.shift.is_none() => word & !BUSY,
            (Some(Wrong::EmptyFlagsStartAtZero), DIRECT_CSR) if !self.was_used => {
                word & !(TXEMPTY | RXEMPTY)
            }
            _ => word,
        })
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        let width = data >> 16 & 3;
        let data = match (self.wrong, offset) {
            (Some(Wrong::HighByteFirst), DIRECT_TX) if data & DWIDTH != 0 => {
                data & !0xFFFF | (data & 0xFF) << 8 | data >> 8 & 0xFF
            }
            (Some(Wrong::TwoLinesAreFour), DIRECT_TX) if width == 1 => data ^ 3 << 16,
            (Some(Wrong::ThreeIsOneLine), DIRECT_TX) if width == 3 => data & !(3 << 16),
            (Some(Wrong::AlwaysDrives), DIRECT_TX) => data | OE,
            (Some(Wrong::PushesAll), DIRECT_TX) => data & !NOPUSH,
            _ => data,
        };
        let is_full = self.qmi.tx.len() == DEPTH;
        if offset == DIRECT_TX {
            (self.sent, self.was_used) = (data, true);
        }
        self.qmi.write(self.at(offset), change, data)?;
        match (self.wrong, offset) {
            (Some(Wrong::QueueTakesMore), DIRECT_TX) if is_full => {
                self.qmi.tx.push_back(data & PIECE)
            }
            (Some(Wrong::FullQueueTakesTheLast), DIRECT_TX) if is_full => {
                self.qmi.tx.pop_back();
                self.qmi.tx.push_back(data & PIECE);
            }
            (Some(Wrong::ClearingSendsOnes), DIRECT_TX) if change == Change::Clear => {
                self.qmi.tx.pop_back();
                self.qmi.tx.push_back(data & PIECE);
            }
            (Some(Wrong::DisablingEmptiesTheQueue), DIRECT_CSR) if self.qmi.csr & EN == 0 => {
                self.qmi.tx.clear()
            }
            _ => {}
        }
        Some(())
    }

    fn strays(&mut self) -> &mut u64 {
        self.qmi.strays()
    }
}

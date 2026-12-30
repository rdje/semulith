//! Interfaces that each break one of the contract's obligations, for its negative checks.
use super::super::tests::Lines;
use super::super::*;
use crate::rp2040_bus::tests::{Bent, Fault, Shape};
use std::ops::{Deref, DerefMut};

/// An interface that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule of the bus is broken.
    Bus(Fault),
    /// The levels of the two queues are exchanged.
    RegistersExchanged,
    /// The lowest bit goes out first.
    LowestBitFirst,
    /// The field of four bits says how long a frame is, if it is not 0.
    OldSizeCounts,
    /// No frame has fewer than four bits.
    ShortFramesHaveFour,
    /// A clock takes half as many cycles.
    DividerIsHalved,
    /// An odd divider counts as it is.
    OddCounts,
    /// A divider of 0 is 2.
    ZeroIsTwo,
    /// Phase and polarity are exchanged.
    ModesExchanged,
    /// A transfer needs no memory that is selected.
    StartsUnselected,
    /// It begins with the cycle after the word.
    StartsAtOnce,
    /// `BUSY` is set with the word.
    BusyAtOnce,
    /// The first mode keeps nothing of what comes in.
    FirstModeHearsNothing,
    /// The second mode does.
    SecondModeHears,
    /// As many frames come as `CTRLR1` says.
    CountIsExact,
    /// Each frame that comes in takes a word from the transmit queue.
    TakesAWordForEach,
    /// The fourth mode keeps what comes in from the beginning.
    HearsWhileItSends,
    /// Each word is a transfer of its own.
    EndsAfterOne,
    /// The select pin goes up after each frame.
    SelectsEachFrame,
    /// It never does.
    NeverToggles,
    /// It is up for a clock.
    ToggleTakesAClock,
    /// The data line is high while nothing is sent.
    IdleIsHigh,
    /// The queues stay when the block is turned off.
    OffKeepsTheQueues,
    /// The block goes on until a transfer has ended.
    OffWaitsForTheEnd,
    /// A transfer ends when the memory is deselected.
    DeselectStops,
    /// The controls can be written while the block is on.
    WritesWhileOn,
    /// The transmit queue has 8 places.
    EightPlaces,
    /// The numbers of words are exchanged.
    LevelsExchanged,
    /// The flags of the two queues are exchanged.
    FlagsExchanged,
    /// No flag is set while the block is off.
    StatusIsZeroWhileOff,
    /// Two flags say that there was an error.
    ErrorsAreSet,
    /// The data is only at the first place.
    OnePlaceAlone,
    /// A word waits that was written while the block was off.
    OffWriteStays,
    /// A read while it is off is no cause of an interrupt.
    OffReadIsQuiet,
    /// A word without room takes the place of the last one.
    LastOneIsReplaced,
    /// An empty queue gives its last word again.
    LastOneAgain,
    /// A frame without room takes the place of the last one.
    OverrunReplaces,
    /// The transmit queue has to be below its level.
    SendLevelIsBelow,
    /// Its interrupt is there while the block is off.
    InterruptsWhileOff,
    /// The receive queue has to have as many words as its level says.
    ReceiveLevelIsExact,
    /// The levels have four bits.
    LevelsHaveFourBits,
    /// The overrun goes when a word is read.
    OverrunGoesWithARead,
    /// Each of the registers that clear does so with all causes.
    EachClearsAll,
    /// `ICR` empties the receive queue, so that its interrupt goes.
    ClearEmptiesTheQueue,
    /// These registers read 0.
    ClearReadsZero,
    /// Every cause interrupts.
    MaskIsIgnored,
    /// There is another master.
    ContentionIsThere,
    /// Two lines are four, and four are two.
    TwoAndFourExchanged,
    /// Every instruction has eight bits.
    InstructionHasEightBits,
    /// A transfer does not wait for its address.
    StartsWithTheFirstWord,
    /// The address goes over one line where only the instruction should.
    AddressStaysOnOneLine,
    /// The fourth code for the lines is the first.
    ReservedIsOneLine,
    /// The first word of an address has its lowest bits.
    LowWordFirst,
    /// The pause has a clock more.
    PauseIsLonger,
    /// As many frames come over several lines as `CTRLR1` says.
    FastCountIsExact,
    /// There is a pause before the first frame that is sent.
    WritePausesToo,
    /// The word that begins a transfer without a header goes out.
    DummyIsSent,
    /// The fourth mode sends over several lines.
    FourthModeWrites,
    /// Another protocol is taken for SPI.
    OtherFormatsRun,
    /// Every fetch has the address 0.
    FetchForgetsTheAddress,
    /// The command goes out before the address, though there is no instruction.
    CommandComesFirst,
    /// The first byte is the highest one.
    BytesAreNotSwapped,
    /// There is no fetch over one line.
    OneLineIsRefused,
    /// A fetch takes its bits and no more.
    FetchIsAClockShort,
    /// A fetch reads ones while the block is off.
    OffFetchReadsOnes,
    /// An instruction of four bits is the higher half of the command.
    ShortCommandIsTheHighHalf,
    /// A short frame of a fetch stands at the lower end of the word.
    ShortFramesStandLow,
    /// Four words are asked for only when the queue is empty.
    BurstsNeedAnEmptyQueue,
    /// The block asks though it is not told to.
    AsksAlways,
    /// It asks for a burst with one word more.
    BurstIsOneLater,
    /// Data on both edges takes half the clocks.
    DoubleRateHalvesTheClocks,
    /// The delay of the receiver takes its cycles.
    DelayTakesCycles,
    /// The receiver hears the line though it should hear the block.
    LoopIsIgnored,
    /// The version is 4.00.
    AnOlderVersion,
    /// `DMARDLR` is 0 after a reset.
    LevelIsZeroAfterAReset,
}

/// The interface behind the bus.
pub type Port = Bent<Odd>;

/// The model with one rule broken, and what hangs on its lines.
pub struct Odd {
    ssi: Ssi,
    wrong: Option<Wrong>,
    pub lines: Lines,
    /// What else a broken rule has to remember.
    memory: u32,
    aside: VecDeque<u32>,
    is_to_end: bool,
}

const SHAPE_OF_THE_BUS: Shape = Shape {
    plain: (SPI_CTRLR0, SHAPE),
    written: &[
        (CTRLR0, CONTROLS),
        (CTRLR1, 0xFFFF),
        (MWCR, 7),
        (SER, 1),
        (BAUDR, 0xFFFF),
        (TXFTLR, 0xFF),
        (RXFTLR, 0xFF),
        (IMR, 0x3F),
        (DMACR, 3),
        (DMATDLR, 0xFF),
        (DMARDLR, 0xFF),
        (RX_SAMPLE_DLY, 0xFF),
        (SPI_CTRLR0, SHAPE),
        (TXD_DRIVE_EDGE, 0xFF),
        (SSIENR, 1),
    ],
    gaps: &[0xFC, 0x100, 0xFFC],
    read_only: &[
        (TXFLR, u32::MAX),
        (RXFLR, u32::MAX),
        (SR, u32::MAX),
        (ISR, u32::MAX),
        (RISR, u32::MAX),
        (TXOICR, u32::MAX),
        (ICR, u32::MAX),
        (IDR, u32::MAX),
        (SSI_VERSION_ID, u32::MAX),
    ],
};

impl Port {
    pub fn started(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let mut odd = Odd {
            ssi: Ssi::new(),
            wrong,
            lines: Lines::default(),
            memory: 0,
            aside: VecDeque::new(),
            is_to_end: false,
        };
        odd.is_reset();
        Self::new(odd, SHAPE_OF_THE_BUS, fault)
    }
}

impl Deref for Odd {
    type Target = Ssi;
    fn deref(&self) -> &Ssi {
        &self.ssi
    }
}

impl DerefMut for Odd {
    fn deref_mut(&mut self) -> &mut Ssi {
        &mut self.ssi
    }
}

/// A field of a register with another value.
const fn with(word: u32, at: u32, width: u32, value: u32) -> u32 {
    word & !(((1 << width) - 1) << at) | value << at
}

impl Odd {
    fn is_reset(&mut self) {
        if self.wrong == Some(Wrong::LevelIsZeroAfterAReset) {
            self.ssi.dma_receive = 0;
        }
    }

    pub fn reset(&mut self) {
        self.ssi.reset();
        self.is_reset();
    }

    /// The controls as a broken rule reads them.
    fn bend(&mut self) {
        let ssi = &mut self.ssi;
        let is_fast = ssi.width() > 1;
        let mode = ssi.controls >> TMOD & 3;
        match self.wrong {
            Some(Wrong::DividerIsHalved) => ssi.divider /= 2,
            Some(Wrong::OddCounts) if ssi.divider & 1 != 0 => ssi.divider *= 2,
            Some(Wrong::ZeroIsTwo) if ssi.divider == 0 => ssi.divider = 2,
            Some(Wrong::ModesExchanged) => {
                let swapped = (ssi.controls >> 7 & 1) | (ssi.controls >> 6 & 1) << 1;
                ssi.controls = with(ssi.controls, MODE, 2, swapped);
            }
            Some(Wrong::StartsUnselected) => ssi.selects = 1,
            Some(Wrong::FirstModeHearsNothing) if mode == 0 => ssi.controls |= 1 << TMOD,
            Some(Wrong::SecondModeHears) if mode == 1 => ssi.controls &= !(1 << TMOD),
            Some(Wrong::CountIsExact) => ssi.count = ssi.count.saturating_sub(1),
            Some(Wrong::FastCountIsExact) if is_fast => ssi.count = ssi.count.saturating_sub(1),
            Some(Wrong::SelectsEachFrame) => ssi.controls = ssi.controls & !SCPH | SSTE,
            Some(Wrong::NeverToggles) => ssi.controls &= !SSTE,
            Some(Wrong::TwoAndFourExchanged) if is_fast => ssi.controls ^= 3 << SPI_FRF,
            Some(Wrong::InstructionHasEightBits) if ssi.instruction() > 0 => {
                ssi.shape = with(ssi.shape, INST_L, 2, 2);
            }
            Some(Wrong::AddressStaysOnOneLine) if ssi.shape & 3 == 1 => ssi.shape &= !3,
            Some(Wrong::ReservedIsOneLine) if ssi.shape & 3 == 3 => ssi.shape &= !3,
            Some(Wrong::PauseIsLonger) => ssi.shape += 1 << WAIT_CYCLES,
            Some(Wrong::FourthModeWrites) if is_fast && mode == 3 => ssi.controls &= !(2 << TMOD),
            Some(Wrong::OtherFormatsRun) => {
                ssi.controls = with(ssi.controls, FRF, 2, 0);
                if ssi.width() > 4 {
                    ssi.controls = with(ssi.controls, SPI_FRF, 2, 2);
                }
            }
            Some(Wrong::CommandComesFirst) if ssi.instruction() == 0 => {
                ssi.shape = with(ssi.shape, INST_L, 2, 2) - (2 << ADDR_L);
            }
            Some(Wrong::ShortCommandIsTheHighHalf) if ssi.instruction() == 4 => {
                ssi.shape = with(ssi.shape, XIP_CMD, 8, ssi.shape >> 28);
            }
            Some(Wrong::DoubleRateHalvesTheClocks) if ssi.shape >> 16 & 3 != 0 => ssi.divider /= 2,
            Some(Wrong::LoopIsIgnored) => ssi.controls &= !SRL,
            _ => {}
        }
    }

    /// Do `act` with the controls as a broken rule reads them.
    fn bent<T>(&mut self, act: impl FnOnce(&mut Ssi, &mut Lines) -> T) -> T {
        let Ssi {
            controls,
            count,
            divider,
            selects,
            shape,
            ..
        } = self.ssi;
        self.bend();
        let done = act(&mut self.ssi, &mut self.lines);
        self.ssi.controls = controls;
        self.ssi.count = count;
        self.ssi.divider = divider;
        self.ssi.selects = selects;
        self.ssi.shape = shape;
        done
    }

    /// Let a cycle pass.
    pub fn cycle(&mut self) {
        self.is_to_begin();
        let before = self.ssi.clone();
        let changes = self.lines.selects.len();
        let is_odd = self.wrong == Some(Wrong::OddCounts) && self.ssi.divider & 1 != 0;
        self.bent(|ssi, lines| ssi.advance(1 + u64::from(is_odd), lines));
        self.has_passed(&before, changes);
    }

    /// What a broken rule changes before a cycle.
    fn is_to_begin(&mut self) {
        let is_fast = self.ssi.width() > 1;
        let ssi = &mut self.ssi;
        match (self.wrong, &mut ssi.transfer) {
            (Some(Wrong::HearsWhileItSends), Some(transfer)) if transfer.stage == Stage::Sends => {
                transfer.now.is_heard = true;
            }
            (Some(Wrong::IdleIsHigh), Some(transfer)) if transfer.now.sent == Some(0) => {
                transfer.now.sent = Some(u64::MAX);
            }
            (Some(Wrong::EndsAfterOne), None) if ssi.given.len() > 1 => {
                let rest = ssi.given.split_off(1);
                self.aside.extend(rest);
            }
            (Some(Wrong::StartsWithTheFirstWord), None) if is_fast && !ssi.given.is_empty() => {
                while ssi.given.len() < 4 {
                    ssi.given.push_back(0);
                }
            }
            _ => {}
        }
    }

    /// What it changes after one.
    fn has_passed(&mut self, before: &Ssi, changes: usize) {
        let is_header_free = self.ssi.instruction() + self.ssi.address() == 0;
        let ssi = &mut self.ssi;
        let begins = before.transfer.is_none() && ssi.transfer.is_some();
        match self.wrong {
            Some(Wrong::TakesAWordForEach) if ssi.taken.len() > before.taken.len() => {
                ssi.given.pop_front();
            }
            Some(Wrong::EndsAfterOne) if ssi.transfer.is_none() => {
                ssi.given.append(&mut self.aside)
            }
            Some(Wrong::ToggleTakesAClock) if self.lines.selects.len() == changes + 2 => {
                ssi.transfer.as_mut().unwrap().clocks += 1;
            }
            Some(Wrong::OffWaitsForTheEnd) if self.is_to_end && ssi.transfer.is_none() => {
                self.is_to_end = false;
                ssi.turn(false);
            }
            Some(Wrong::OverrunReplaces) if ssi.raised & !before.raised & RXO != 0 => {
                let from = self.lines.answers.len() - ssi.size() as usize;
                let word = self.lines.answers[from..]
                    .iter()
                    .fold(0, |high, bit| high << 1 | u32::from(*bit));
                *ssi.taken.back_mut().unwrap() = word;
            }
            Some(Wrong::WritePausesToo) if ssi.width() > 1 => {
                let was = before.transfer.map(|transfer| transfer.stage);
                let pause = ssi.pause();
                if let Some(transfer) = &mut ssi.transfer {
                    if was == Some(Stage::Pause) && transfer.stage == Stage::Sends {
                        transfer.clocks += pause;
                    }
                }
            }
            Some(Wrong::DummyIsSent) if begins && is_header_free => {
                let part = Stretch {
                    lanes: ssi.width(),
                    bits: ssi.size(),
                    sent: before.given.front().map(|word| u64::from(*word)),
                    is_heard: false,
                };
                ssi.exchange(part, &mut self.lines);
            }
            _ => {}
        }
    }

    pub fn fetch(&mut self, address: u32) -> Option<(u32, u64)> {
        let (clock, delay) = (self.ssi.clock(), u64::from(self.ssi.delay));
        let address = match self.wrong {
            Some(Wrong::FetchForgetsTheAddress) => 0,
            Some(Wrong::OneLineIsRefused) if self.ssi.width() == 1 => return None,
            _ => address,
        };
        let answer = self.bent(|ssi, lines| ssi.fetch(address, lines));
        match (self.wrong, answer) {
            (Some(Wrong::OffFetchReadsOnes), None) => Some((u32::MAX, 1)),
            (Some(Wrong::BytesAreNotSwapped), Some((word, cycles))) => {
                Some((word.swap_bytes(), cycles))
            }
            (Some(Wrong::ShortFramesStandLow), Some((word, cycles))) => {
                Some((word >> (32 - self.ssi.size()), cycles))
            }
            (Some(Wrong::FetchIsAClockShort), Some((word, cycles))) => Some((word, cycles - clock)),
            (Some(Wrong::DelayTakesCycles), Some((word, cycles))) => Some((word, cycles + delay)),
            _ => answer,
        }
    }

    fn causes(&self) -> u32 {
        let (send, receive) = (
            self.ssi.transmit_level as usize,
            self.ssi.receive_level as usize,
        );
        let (given, taken) = (self.ssi.given.len(), self.ssi.taken.len());
        let causes = self.ssi.causes();
        let set = |bit: u32, is_set: bool| causes & !bit | if is_set { bit } else { 0 };
        match self.wrong {
            Some(Wrong::SendLevelIsBelow) => set(TXE, self.ssi.is_on && given < send),
            Some(Wrong::InterruptsWhileOff) => set(TXE, given <= send),
            Some(Wrong::ReceiveLevelIsExact) => set(RXF, taken >= receive),
            Some(Wrong::LevelsHaveFourBits) => {
                set(TXE, given <= send % 16) & !RXF | if taken > receive % 16 { RXF } else { 0 }
            }
            Some(Wrong::ContentionIsThere) => causes | 1 << 5,
            _ => causes,
        }
    }

    pub fn is_requested(&self) -> bool {
        let mask = if self.wrong == Some(Wrong::MaskIsIgnored) {
            u32::MAX
        } else {
            self.ssi.enabled
        };
        self.causes() & mask != 0
    }

    pub fn requests(&self) -> Requests {
        let mut ssi = self.ssi.clone();
        if self.wrong == Some(Wrong::AsksAlways) {
            ssi.dma = TDMAE | RDMAE;
        }
        let mut asks = ssi.requests();
        match self.wrong {
            Some(Wrong::BurstsNeedAnEmptyQueue) => asks.transmit_burst &= ssi.given.is_empty(),
            Some(Wrong::BurstIsOneLater) => {
                asks.receive_burst &= ssi.taken.len() > ssi.dma_receive as usize
            }
            _ => {}
        }
        asks
    }

    fn has_flags(&self, word: u32) -> u32 {
        let flag = |bit: u32, to: u32| if word & bit != 0 { to } else { 0 };
        match self.wrong {
            Some(Wrong::BusyAtOnce) if !self.ssi.given.is_empty() => word | BUSY,
            Some(Wrong::FlagsExchanged) => {
                word & BUSY | flag(RFF, TFNF) | flag(TFNF, RFF) | flag(RFNE, TFE) | flag(TFE, RFNE)
            }
            Some(Wrong::StatusIsZeroWhileOff) if !self.ssi.is_on => 0,
            Some(Wrong::ErrorsAreSet) => word | 0x60,
            _ => word,
        }
    }
}

impl Block for Odd {
    fn read(&mut self, offset: u64) -> Option<u32> {
        let before = self.ssi.clone();
        let is_data = (DR0..=DR35).contains(&offset);
        if self.wrong == Some(Wrong::OnePlaceAlone) && is_data && offset != DR0 {
            return Some(0);
        }
        let word = self.ssi.read(offset)?;
        let clears = [TXOICR, RXOICR, RXUICR, ICR].contains(&offset);
        Some(match (self.wrong, offset) {
            (Some(Wrong::RegistersExchanged), TXFTLR) => self.ssi.receive_level,
            (Some(Wrong::RegistersExchanged), RXFTLR) => self.ssi.transmit_level,
            (Some(Wrong::LevelsExchanged), TXFLR) => self.ssi.taken.len() as u32,
            (Some(Wrong::LevelsExchanged), RXFLR) => self.ssi.given.len() as u32,
            (_, SR) => self.has_flags(word),
            (Some(Wrong::MaskIsIgnored), ISR) | (_, RISR) => self.causes(),
            (_, ISR) => self.causes() & self.ssi.enabled,
            (Some(Wrong::OffReadIsQuiet), _) if is_data && !self.ssi.is_on => {
                self.ssi.raised = before.raised;
                word
            }
            (Some(Wrong::LastOneAgain), _) if is_data => {
                if !before.taken.is_empty() {
                    self.memory = word;
                }
                self.memory
            }
            (Some(Wrong::OverrunGoesWithARead), _) if is_data => {
                self.ssi.raised &= !RXO;
                word
            }
            (Some(Wrong::EachClearsAll), _) if clears => {
                self.ssi.raised = 0;
                word
            }
            (Some(Wrong::ClearEmptiesTheQueue), ICR) => {
                self.ssi.taken.clear();
                word
            }
            (Some(Wrong::ClearReadsZero), _) if clears => 0,
            (Some(Wrong::AnOlderVersion), SSI_VERSION_ID) => 0x3430_302A,
            _ => word,
        })
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        let before = self.ssi.clone();
        let is_data = (DR0..=DR35).contains(&offset);
        let mut data = data;
        match self.wrong {
            Some(Wrong::OnePlaceAlone) if is_data && offset != DR0 => return Some(()),
            Some(Wrong::LowestBitFirst) if is_data => {
                data = data.reverse_bits() >> (32 - self.ssi.size())
            }
            Some(Wrong::WritesWhileOn) if offset != SSIENR && !is_data => self.ssi.is_on = false,
            _ => {}
        }
        let done = self.ssi.write(offset, change, data);
        let ssi = &mut self.ssi;
        let size = ssi.controls >> DFS_32 & 0x1F;
        match (self.wrong, offset) {
            (Some(Wrong::WritesWhileOn), _) if offset != SSIENR => ssi.is_on = before.is_on,
            (Some(Wrong::OldSizeCounts), CTRLR0) if ssi.controls & 0xF != 0 => {
                ssi.controls = with(ssi.controls, DFS_32, 5, ssi.controls & 0xF);
            }
            (Some(Wrong::ShortFramesHaveFour), CTRLR0) => {
                ssi.controls = with(ssi.controls, DFS_32, 5, size.max(3));
            }
            (Some(Wrong::OffKeepsTheQueues), SSIENR) => {
                ssi.given = before.given;
                ssi.taken = before.taken;
            }
            (Some(Wrong::OffWaitsForTheEnd), SSIENR) if before.transfer.is_some() && !ssi.is_on => {
                self.is_to_end = true;
                *ssi = before;
            }
            (Some(Wrong::DeselectStops), SER) if ssi.selects == 0 => ssi.transfer = None,
            (Some(Wrong::StartsAtOnce), _) if is_data && ssi.transfer.is_none() => {
                ssi.phase = ssi.clock().saturating_sub(1);
            }
            (Some(Wrong::EightPlaces), _) if is_data && ssi.given.len() > 8 => {
                ssi.given.pop_back();
                ssi.raised |= TXO;
            }
            (Some(Wrong::OffWriteStays), _) if is_data && !ssi.is_on => ssi.given.push_back(data),
            (Some(Wrong::LastOneIsReplaced), _) if is_data && before.given.len() == DEPTH => {
                *ssi.given.back_mut().unwrap() = data;
            }
            (Some(Wrong::LowWordFirst), _) if is_data && ssi.given.len() == 4 => {
                ssi.given.swap(1, 3);
            }
            _ => {}
        }
        done
    }

    fn strays(&mut self) -> &mut u64 {
        self.ssi.strays()
    }
}

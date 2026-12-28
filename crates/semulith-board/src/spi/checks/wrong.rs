//! Serial interfaces that each break one of the contract's 54 obligations, for its negative checks.
use super::super::*;

/// An interface that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// The registers lie in reverse order.
    RegistersReversed,
    /// A byte is answered.
    AnswersBytes,
    /// An offset without a register reads all ones.
    OnesInTheGaps,
    /// The reserved bits of `sckdiv` keep what is written.
    KeepsReservedBits,
    /// Every block can show a flash.
    EveryBlockHasAFlash,
    /// `sckdiv` is 0 after a reset.
    ResetsTheDivisorToZero,
    /// A reset leaves the queues as they are.
    ResetKeepsTheQueues,
    /// A queue holds a frame more than it is made for.
    HoldsOneMore,
    /// Half a period is `sckdiv` cycles.
    DividesByTheValue,
    /// Every frame has the mode 0.
    ModeIsLost,
    /// Every pin rests at the high level.
    RestsHighAlways,
    /// The first pin moves, whatever `csid` says.
    AlwaysTheFirstPin,
    /// Mode 0 holds the pin.
    AutoHolds,
    /// Mode 2 does not hold the pin.
    HoldIsAuto,
    /// Another `csid` does not end a hold.
    HoldsWhenTheNumberChanges,
    /// A held pin goes back a cycle late.
    ReleasesLate,
    /// Mode 3 moves the pin.
    OffIsAuto,
    /// `cssck` is nothing.
    NoDelayBefore,
    /// `sckcs` is nothing.
    NoDelayAfter,
    /// `intercs` is nothing.
    NoPauseBetweenSelections,
    /// `interxfr` is nothing.
    NoPauseBetweenFrames,
    /// A frame stays in its queue until it is over.
    LeavesTheQueueAtTheEnd,
    /// `sampledel` reads 0.
    SamplingIsLost,
    /// Every frame uses one line.
    OneLineAlways,
    /// Every frame has 8 bits.
    EightBitsAlways,
    /// The highest bit goes first, whatever `endian` says.
    HighestFirstAlways,
    /// A short frame is at the lower end of the data field in both orders.
    LowerEndAlways,
    /// A frame that only transmits receives too.
    TransmitsAndReceives,
    /// A protocol of 3 uses four lines.
    ThreeIsFourLines,
    /// The bits that do not fill a period are dropped.
    DropsAShortPeriod,
    /// `txdata` reads the last frame.
    TxdataReadsBack,
    /// A write to a full queue takes the place of the last frame.
    OverwritesWhenFull,
    /// A read of `rxdata` leaves the answer in the queue.
    RxdataStays,
    /// An empty queue repeats the last answer.
    RepeatsTheLastAnswer,
    /// A write to `rxdata` goes into the queue.
    RxdataTakesWrites,
    /// A full queue loses its oldest answer.
    LosesTheOldest,
    /// The transmit bit is raised at the mark too.
    TxwmAtTheMark,
    /// The receive bit is raised at the mark too.
    RxwmAtTheMark,
    /// A raised bit stays when its queue is at the mark.
    StaysRaisedAtTheMark,
    /// The enables do nothing.
    InterruptsWithoutLeave,
    /// A setting acts on the transfer that is under way.
    ChangesAtOnce,
    /// A register reads the old value until the new one is in force.
    ReadsWhatIsInForce,
    /// The window shows the flash without `en`.
    WindowIsAlwaysOpen,
    /// The command byte is 0x03 whatever `ffmt` says.
    AlwaysTheSameCommand,
    /// The lowest byte of an address goes first.
    LowestByteFirst,
    /// The first byte of a word is the highest.
    HighestByteFirst,
    /// `pad_code` is not sent.
    PadCodeIsLost,
    /// `pad_code` is sent again after the first 8 bits.
    RepeatsThePadCode,
    /// Every read of the window sends a command.
    CommandsEachTime,
    /// A long command goes on when a register has changed.
    GoesOnAfterAChange,
    /// Frames leave the queue while the flash is shown.
    QueueRunsBesideTheFlash,
    /// With `csmode` 3 a read of the window does not move the pin.
    OffStopsTheWindow,
    /// A read of 64 bits is answered.
    AnswersEightBytes,
    /// A read of the window takes 64 cycles.
    ReadsTakeTime,
}

/// A device that writes down what it sees and answers what it is told to.
#[derive(Default)]
pub struct Bench {
    /// Each frame, with the levels of the pins at that time.
    pub seen: Vec<(u32, Frame)>,
    pub answers: VecDeque<u8>,
    pub levels: u32,
    wrong: Option<Wrong>,
    /// The levels at rest, `pad_code`, and whether the pins are left alone.
    rest: u32,
    pad: u8,
    is_quiet: bool,
}

impl Wires for Bench {
    fn select(&mut self, levels: u32) {
        let moved = levels ^ self.rest;
        self.levels = match self.wrong {
            Some(Wrong::RestsHighAlways) => 0xF ^ moved,
            Some(Wrong::AlwaysTheFirstPin) if moved.is_power_of_two() => self.rest ^ 1,
            Some(Wrong::OffStopsTheWindow) if self.is_quiet => self.levels,
            _ => levels,
        };
    }

    fn transfer(&mut self, mut frame: Frame) -> u8 {
        match self.wrong {
            Some(Wrong::ModeIsLost) => frame.mode = 0,
            Some(Wrong::RepeatsThePadCode) if frame.bits < 8 => {
                frame.sent = Some(self.pad & (0xFF00_u32 >> frame.bits) as u8);
            }
            _ => {}
        }
        self.seen.push((self.levels, frame));
        self.answers.pop_front().unwrap_or(0)
    }
}

/// The block under examination with a device on its lines: the model, or the model with one thing wrong.
pub struct Port {
    spi: Spi,
    pub bench: Bench,
    wrong: Option<Wrong>,
    /// The last word that was stored.
    stored: u32,
    /// The last answer that was loaded.
    answer: u32,
    /// Nothing has passed since the last store.
    is_fresh: bool,
    /// Bits of `ip` that stay raised at the mark.
    raised: u32,
    /// Cycles that a read has taken.
    owed: u64,
}

impl Port {
    pub fn new(mut shape: Shape, wrong: Option<Wrong>) -> Self {
        match wrong {
            Some(Wrong::EveryBlockHasAFlash) => shape.flash = true,
            Some(Wrong::HoldsOneMore) => shape.depth += 1,
            _ => {}
        }
        let spi = Spi::new(shape);
        let levels = spi.levels;
        let bench = Bench {
            levels,
            wrong,
            rest: levels,
            ..Bench::default()
        };
        let mut port = Self {
            spi,
            bench,
            wrong,
            stored: 0,
            answer: 0,
            is_fresh: false,
            raised: 0,
            owed: 0,
        };
        port.after_reset();
        port
    }

    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    pub fn off_map(&self) -> u64 {
        self.spi.off_map()
    }

    pub fn reset(&mut self) {
        let queues = (self.spi.tx.clone(), self.spi.rx.clone());
        self.spi.reset();
        self.after_reset();
        if self.is(Wrong::ResetKeepsTheQueues) {
            (self.spi.tx, self.spi.rx) = queues;
        }
    }

    fn after_reset(&mut self) {
        if self.is(Wrong::ResetsTheDivisorToZero) {
            self.spi.written[SCKDIV as usize / 4] = 0;
        }
    }

    /// Take the settings for others while `act` runs.
    fn misled<T>(&mut self, act: impl FnOnce(&mut Spi, &mut Bench) -> T) -> T {
        let kept = self.spi.written;
        let used = self.spi.used;
        let is_held = self.spi.is_selected && self.spi.goes_on.is_none();
        let mut change = |offset: u64, value: &dyn Fn(u32) -> u32| {
            let word = &mut self.spi.written[offset as usize / 4];
            *word = value(*word);
        };
        let proto = |fmt: u32| fmt & 0b11;
        match self.wrong {
            Some(Wrong::DividesByTheValue) => change(SCKDIV, &|div| div.saturating_sub(1)),
            Some(Wrong::AutoHolds) => change(CSMODE, &|mode| if mode == 0 { HOLD } else { mode }),
            Some(Wrong::HoldIsAuto) => change(CSMODE, &|mode| if mode == HOLD { 0 } else { mode }),
            Some(Wrong::OffIsAuto) => change(CSMODE, &|mode| if mode == OFF { 0 } else { mode }),
            Some(Wrong::HoldsWhenTheNumberChanges) if is_held => {
                change(CSID, &|_| used[CSID as usize / 4]);
            }
            Some(Wrong::ReleasesLate) if self.is_fresh && is_held => self.spi.written = used,
            Some(Wrong::NoDelayBefore) => change(DELAY0, &|delay| delay & !0xFF),
            Some(Wrong::NoDelayAfter) => change(DELAY0, &|delay| delay & 0xFF),
            Some(Wrong::NoPauseBetweenSelections) => change(DELAY1, &|delay| delay & !0xFF),
            Some(Wrong::NoPauseBetweenFrames) => change(DELAY1, &|delay| delay & 0xFF),
            Some(Wrong::OneLineAlways) => change(FMT, &|fmt| fmt & !0b11),
            Some(Wrong::EightBitsAlways) => change(FMT, &|fmt| fmt & 0xFFFF | 8 << 16),
            Some(Wrong::HighestFirstAlways) => change(FMT, &|fmt| fmt & !LSB),
            Some(Wrong::TransmitsAndReceives) => change(FMT, &|fmt| fmt & !TX),
            Some(Wrong::ThreeIsFourLines) => {
                change(FMT, &|fmt| if proto(fmt) == 3 { fmt - 1 } else { fmt });
            }
            Some(Wrong::DropsAShortPeriod) => change(FMT, &|fmt| {
                let bits = fmt >> 16;
                fmt & 0xFFFF | (bits / lanes(fmt) * lanes(fmt)) << 16
            }),
            Some(Wrong::WindowIsAlwaysOpen) => change(FCTRL, &|_| 1),
            Some(Wrong::AlwaysTheSameCommand) => {
                change(FFMT, &|ffmt| ffmt & !(0xFF << 16) | 3 << 16)
            }
            Some(Wrong::PadCodeIsLost) => change(FFMT, &|ffmt| ffmt & !(0xFF << 24)),
            Some(Wrong::QueueRunsBesideTheFlash) => change(FCTRL, &|_| 0),
            _ => {}
        }
        if self.is(Wrong::ChangesAtOnce) {
            self.spi.used = self.spi.written;
        }
        let answer = act(&mut self.spi, &mut self.bench);
        self.spi.written = kept;
        answer
    }

    pub fn advance(&mut self, mut cycles: u64) {
        if self.wrong.is_none() {
            return self.spi.advance(cycles, &mut self.bench);
        }
        let waits = self.owed.min(cycles);
        self.owed -= waits;
        cycles -= waits;
        self.bench.rest = self.spi.written(CSDEF);
        let depth = self.spi.depth;
        if self.is(Wrong::LosesTheOldest) {
            self.spi.depth += 1;
        }
        self.misled(|spi, bench| spi.advance(cycles, bench));
        self.spi.depth = depth;
        while self.is(Wrong::LosesTheOldest) && self.spi.rx.len() > depth {
            self.spi.rx.pop_front();
        }
        self.is_fresh = false;
        self.notice();
    }

    pub fn read(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        match self.wrong {
            None => return self.spi.read(offset, width, &mut self.bench),
            Some(Wrong::AnswersEightBytes) if width == AccessWidth::D => return Ok(0),
            Some(Wrong::CommandsEachTime) => self.spi.goes_on = None,
            Some(Wrong::GoesOnAfterAChange) if self.spi.goes_on.is_some() => {
                self.spi.used = self.spi.written;
            }
            Some(Wrong::ReadsTakeTime) => self.owed = 64,
            _ => {}
        }
        self.bench.rest = self.spi.written(CSDEF);
        self.bench.pad = (self.spi.written(FFMT) >> 24) as u8;
        self.bench.is_quiet = self.spi.written(CSMODE) == OFF;
        let [low, middle, high, _] = (offset as u32).to_le_bytes();
        let place = if self.is(Wrong::LowestByteFirst) {
            u32::from_le_bytes([high, middle, low, 0]).into()
        } else {
            offset
        };
        let value = self.misled(|spi, bench| spi.read(place, width, bench))?;
        self.bench.is_quiet = false;
        Ok(if self.is(Wrong::HighestByteFirst) {
            value.swap_bytes() >> (64 - 8 * width.bytes())
        } else {
            value
        })
    }

    /// Remember which bits of `ip` were raised and are still at their mark.
    fn notice(&mut self) {
        let (tx, rx) = (self.spi.tx.len(), self.spi.rx.len());
        let marks = [TXMARK, RXMARK].map(|mark| self.spi.written(mark) as usize);
        let stays = u32::from(tx == marks[0]) | u32::from(rx == marks[1]) << 1;
        self.raised = self.spi.pending() | self.raised & stays;
    }

    fn pending(&self) -> u32 {
        let spi = &self.spi;
        let tx = spi.tx.len() + usize::from(spi.phase != IDLE);
        let is_low = tx < spi.written(TXMARK) as usize;
        match self.wrong {
            Some(Wrong::LeavesTheQueueAtTheEnd) => spi.pending() & 2 | u32::from(is_low),
            Some(Wrong::TxwmAtTheMark) => {
                spi.pending() | u32::from(spi.tx.len() == spi.written(TXMARK) as usize)
            }
            Some(Wrong::RxwmAtTheMark) => {
                spi.pending() | u32::from(spi.rx.len() == spi.written(RXMARK) as usize) << 1
            }
            Some(Wrong::StaysRaisedAtTheMark) => self.raised,
            _ => spi.pending(),
        }
    }

    pub fn interrupt(&self) -> bool {
        match self.wrong {
            Some(Wrong::InterruptsWithoutLeave) => self.spi.pending() != 0,
            _ => self.spi.interrupt(),
        }
    }

    pub fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        if self.wrong.is_none() {
            return self.spi.load(offset, width);
        }
        let offset = self.at(offset);
        if width == AccessWidth::B && self.is(Wrong::AnswersBytes) {
            return Ok(0);
        }
        let (strays, pending) = (self.spi.off_map(), self.pending());
        let value = self.spi.load(offset, width)? as u32;
        let is_busy = self.spi.phase != IDLE;
        let is_kept = self.spi.fields(offset).is_some();
        let value = match (self.wrong, offset) {
            (Some(Wrong::OnesInTheGaps), _) if self.spi.off_map() > strays => u32::MAX,
            (Some(Wrong::KeepsReservedBits), SCKDIV) => value | self.stored & 0xF000,
            (Some(Wrong::SamplingIsLost), SAMPLEDEL) => 0,
            (Some(Wrong::TxdataReadsBack), TXDATA) => value | self.stored & 0xFF,
            (Some(Wrong::RxdataStays), RXDATA) if value != FULL_OR_EMPTY => {
                self.spi.rx.push_front(value as u8);
                value
            }
            (Some(Wrong::RepeatsTheLastAnswer), RXDATA) if value == FULL_OR_EMPTY => {
                value | self.answer
            }
            (Some(Wrong::ReadsWhatIsInForce), _) if is_busy && is_kept => self.spi.used(offset),
            (_, IP) => pending,
            _ => value,
        };
        if offset == RXDATA {
            self.answer = value & 0xFF;
        }
        self.notice();
        Ok(value.into())
    }

    pub fn store(&mut self, offset: u64, width: AccessWidth, mut data: u64) -> Result<(), Failure> {
        if self.wrong.is_none() {
            return self.spi.store(offset, width, data);
        }
        let offset = self.at(offset);
        let fmt = self.spi.written(FMT);
        let missing = 8 - (fmt >> 16).min(8);
        match (self.wrong, offset) {
            (Some(Wrong::LowerEndAlways), TXDATA) if fmt & LSB == 0 => data <<= missing,
            (Some(Wrong::OverwritesWhenFull), TXDATA) if self.spi.tx.len() == self.spi.depth => {
                self.spi.tx.pop_back();
            }
            (Some(Wrong::RxdataTakesWrites), RXDATA) => self.spi.rx.push_back(data as u8),
            _ => {}
        }
        self.spi.store(offset, width, data)?;
        self.stored = data as u32;
        self.is_fresh = true;
        self.notice();
        Ok(())
    }

    fn at(&self, offset: u64) -> u64 {
        if self.is(Wrong::RegistersReversed) && offset <= IP {
            IP - offset
        } else {
            offset
        }
    }
}

//! The block with one rule broken at a time, each by its own copy.
use super::super::divider::{QUOTIENT, REMAINDER};
use super::super::interpolator::{
    ACCUM0, ACCUM1, ADD0, ADD1, BASE0, BASE1, BOTH, CTRL0, CTRL1, PEEK, POP,
};
use super::super::*;
use crate::rp2040_bus::tests::{Bent, Fault, Shape};
use crate::rp2040_bus::Block;
use std::ops::{Deref, DerefMut};
use AccessWidth::W;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A rule that all devices of the chip share.
    Bus(Fault),
    /// The levels and the drivers stand in each other's place.
    RegistersExchanged,
    /// The registers that set, clear and toggle read what they change.
    SetsReadBack,
    /// Processor 0 is told that it is 1.
    ProcessorsExchanged,
    /// A pin that is driven reads the level that is asked for.
    InputReadsTheOutput,
    /// The register of the levels reads the pins.
    OutReadsThePin,
    /// What sets and what clears are exchanged.
    SetAndClearExchanged,
    /// Of two changes in one cycle the second one is lost.
    TheFirstWins,
    /// Every read of a lock gets it.
    LockIsNeverTaken,
    /// Every lock gives 1.
    LockGivesOne,
    /// Only the processor that has a lock can release it.
    OnlyTheOwnerReleases,
    /// The state has a 1 for a free lock.
    StateReadsFree,
    /// The newest word comes first.
    FifoIsAStack,
    /// A processor reads the words that it has written.
    ReadsItsOwnWords,
    /// A word is there in the next cycle.
    ArrivesLater,
    /// A word for a full mailbox replaces the oldest one.
    FullOverwrites,
    /// A read of an empty mailbox sets no flag.
    EmptyUnnoticed,
    /// It gives the last word again.
    EmptyRepeatsTheLast,
    /// There is room only while the mailbox is empty.
    ReadyMeansEmpty,
    /// The flags stay.
    FlagsStay,
    /// A write of 0 clears them.
    AnyWriteClears,
    /// The flags raise no line.
    FlagsRaiseNoLine,
    /// A signed quotient is rounded down.
    FloorsTheQuotient,
    /// The names for a signed calculation have a register of their own.
    TwoDividends,
    /// The results are there at once.
    ReadyAtOnce,
    /// A result reads 0 during a calculation.
    EarlyReadsZero,
    /// A write to an operand during a calculation is lost.
    GoesOnWithTheOld,
    /// A division by 0 gives 0.
    ZeroGivesZero,
    /// The quotient that is too large becomes the largest one.
    OverflowGivesTheLargest,
    /// The results cannot be written.
    ResultCannotBeWritten,
    /// A write to one result clears the other one.
    CancelClears,
    /// A read of the remainder clears the flag.
    ReadingTheRemainderCleans,
    /// The mask ends a bit early.
    MaskEndsEarly,
    /// A mask whose end lies before its beginning goes round.
    WrapsTheMask,
    /// The full result has only the first lane.
    FullLeavesOutLaneOne,
    /// A read that puts results back changes only its own accumulator.
    PopWritesOneLane,
    /// Each lane works on its own accumulator.
    CrossInputIgnored,
    /// Each lane gets its own result back.
    CrossResultIgnored,
    /// The full result has the raw accumulators.
    RawCountsInTheFull,
    /// The two bits come back into the accumulators.
    ForceReachesTheAccumulator,
    /// They show in the full result.
    ForceShowsInTheFull,
    /// What should be added replaces the accumulator.
    AddReplaces,
    /// What is added has a sign.
    AddsWithASign,
    /// The value of a lane reads 24 bits.
    LaneValueHas24Bits,
    /// The two halves never have a sign.
    HalvesNeverExtend,
    /// While it blends, each half has the sign of its own lane.
    EachLaneDecides,
    /// The way from one base to the other has 255 parts.
    BlendOf255,
    /// It blends numbers with a sign.
    BlendIsAlwaysSigned,
    /// A base is added to the value within the limits.
    ClampAddsTheBase,
    /// The limits are numbers without a sign.
    ClampIsAlwaysUnsigned,
    /// The lower limit counts first.
    LowerLimitFirst,
    /// The flags for the bits that a mask left out are never set.
    OverflowSeesTheMask,
    /// They look at the lane's own accumulator.
    OverflowIgnoresTheCrossing,
    /// Both processors have one divider.
    OneDividerForBoth,
    /// All locks are taken after a reset.
    StartsLocked,
}

const LANE: u32 = 0x1F_FFFF;
const SHAPE: Shape = Shape {
    plain: (INTERP0 + 0x10, u32::MAX),
    written: &[
        (GPIO_OUT, PINS[0]),
        (GPIO_OE, PINS[0]),
        (GPIO_HI_OUT, PINS[1]),
        (GPIO_HI_OE, PINS[1]),
        (INTERP0 + CTRL1, LANE),
        (INTERP1 + CTRL0, 1 << 22 | LANE),
        (INTERP1 + CTRL1, LANE),
        (INTERP0 + CTRL0, 1 << 21 | LANE),
    ],
    gaps: &[0xC, 0x7C, 0x180, 0x1010, 0x3080, 0x0FFF_FFFC],
    // Not the registers whose reads change something: `FIFO_RD` and the six that put results back.
    read_only: &[
        (CPUID, u32::MAX),
        (GPIO_IN, PINS[0]),
        (GPIO_HI_IN, PINS[1]),
        (FIFO_ST, 3),
        (SPINLOCK_ST, u32::MAX),
        (DIV + 0x18, 3),
        (INTERP0 + PEEK, u32::MAX),
        (INTERP0 + PEEK + 4, u32::MAX),
        (INTERP0 + PEEK + 8, u32::MAX),
        (INTERP0 + CTRL0, 7 << 23),
        (INTERP1 + PEEK, u32::MAX),
        (INTERP1 + PEEK + 4, u32::MAX),
        (INTERP1 + PEEK + 8, u32::MAX),
        (INTERP1 + CTRL0, 7 << 23),
    ],
};

/// The block under examination: the model, or the model with one thing wrong.
pub struct Odd {
    pub sio: Sio,
    wrong: Option<Wrong>,
    /// What changed the pins in this cycle.
    changed: Option<(usize, u64)>,
    owners: [Option<usize>; 32],
    /// For each processor whether a word has come in this cycle, and the last one that it read.
    is_fresh: [bool; 2],
    last_word: [u32; 2],
    is_signed: bool,
    unsigned: [u32; 2],
}

/// The same behind the bus, as processor 0 reaches it.
pub struct Port(Bent<Odd>);

impl Deref for Port {
    type Target = Bent<Odd>;
    fn deref(&self) -> &Bent<Odd> {
        &self.0
    }
}

impl DerefMut for Port {
    fn deref_mut(&mut self) -> &mut Bent<Odd> {
        &mut self.0
    }
}

impl Port {
    pub fn started(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let mut odd = Odd {
            sio: Sio::new(),
            wrong,
            changed: None,
            owners: [None; 32],
            is_fresh: [false; 2],
            last_word: [0; 2],
            is_signed: false,
            unsigned: [0; 2],
        };
        odd.begins();
        Self(Bent::new(odd, SHAPE, fault))
    }
}

/// Where the interpolator starts that has the register at `offset`.
const fn interpolator(offset: u64) -> u64 {
    if offset < INTERP1 {
        INTERP0
    } else {
        INTERP1
    }
}

impl Odd {
    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    fn begins(&mut self) {
        if self.is(Wrong::StartsLocked) {
            self.sio.locks = u32::MAX;
        }
    }

    pub fn reset(&mut self) {
        self.sio.reset();
        self.begins();
    }

    pub fn advance(&mut self, cycles: u64) {
        self.sio.advance(cycles);
        (self.changed, self.is_fresh) = (None, [false; 2]);
    }

    pub fn interrupt(&self, processor: usize) -> bool {
        if self.is(Wrong::FlagsRaiseNoLine) {
            return !self.sio.of[processor].inbox.is_empty();
        }
        self.sio.interrupt(processor)
    }

    fn get(&mut self, processor: usize, offset: u64) -> u32 {
        self.sio.load(processor, offset, W).unwrap() as u32
    }

    fn put(&mut self, processor: usize, offset: u64, data: u32) {
        self.sio.store(processor, offset, W, data.into()).unwrap();
    }

    /// The register, and whose, that an access reaches.
    fn place(&self, processor: usize, offset: u64) -> (usize, u64) {
        match self.wrong {
            Some(Wrong::RegistersExchanged) if (GPIO_OUT..GPIO_HI_OUT).contains(&offset) => {
                (processor, offset ^ 0x30)
            }
            Some(Wrong::SetAndClearExchanged)
                if (GPIO_OUT..FIFO_ST).contains(&offset) && matches!(offset % 0x10, 4 | 8) =>
            {
                (processor, offset ^ 0xC)
            }
            Some(Wrong::OneDividerForBoth) if (DIV..INTERP0).contains(&offset) => (0, offset),
            _ => (processor, offset),
        }
    }

    /// Do `act` while the control registers of an interpolator are what `with` makes of them.
    fn with<T>(
        &mut self,
        processor: usize,
        at: u64,
        with: impl Fn(usize, u32) -> u32,
        act: impl FnOnce(&mut Self) -> T,
    ) -> T {
        let old = [CTRL0, CTRL1].map(|ctrl| self.get(processor, at + ctrl));
        for (lane, ctrl) in [CTRL0, CTRL1].into_iter().enumerate() {
            self.put(processor, at + ctrl, with(lane, old[lane]));
        }
        let answer = act(self);
        for (lane, ctrl) in [CTRL0, CTRL1].into_iter().enumerate() {
            self.put(processor, at + ctrl, old[lane]);
        }
        answer
    }

    /// A read of the register at `offset`, which is there.
    fn read(&mut self, processor: usize, offset: u64) -> u32 {
        let wrong = self.wrong.unwrap();
        match offset {
            DIV..INTERP0 => return self.read_divider(processor, offset, wrong),
            INTERP0..SPINLOCK0 => return self.read_interpolator(processor, offset, wrong),
            _ => {}
        }
        let was_empty = self.sio.of[processor].inbox.is_empty();
        if offset == FIFO_RD {
            let own = &mut self.sio.of;
            match wrong {
                Wrong::FifoIsAStack => return own[processor].inbox.pop_back().unwrap_or(0),
                Wrong::ReadsItsOwnWords => {
                    return own[1 - processor].inbox.pop_front().unwrap_or(0)
                }
                Wrong::ArrivesLater if self.is_fresh[processor] => return 0,
                Wrong::EmptyUnnoticed if was_empty => return 0,
                _ => {}
            }
        }
        let value = self.get(processor, offset);
        if offset == FIFO_RD && !was_empty {
            self.last_word[processor] = value;
        }
        match (wrong, offset) {
            (Wrong::SetsReadBack, GPIO_OUT..FIFO_ST) if !offset.is_multiple_of(0x10) => {
                self.get(processor, offset & !0xF)
            }
            (Wrong::ProcessorsExchanged, CPUID) => 1 - value,
            (Wrong::InputReadsTheOutput, GPIO_IN | GPIO_HI_IN) => {
                let [levels, driven] = self.sio.outputs()[(offset == GPIO_HI_IN) as usize];
                value & !driven | levels & driven
            }
            (Wrong::OutReadsThePin, GPIO_OUT) => self.sio.inputs[0],
            (Wrong::OutReadsThePin, GPIO_HI_OUT) => self.sio.inputs[1],
            (Wrong::LockIsNeverTaken, SPINLOCK0..END) => {
                self.put(processor, offset, 0);
                1 << ((offset - SPINLOCK0) / 4)
            }
            (Wrong::LockGivesOne, SPINLOCK0..END) => value.min(1),
            (Wrong::OnlyTheOwnerReleases, SPINLOCK0..END) if value != 0 => {
                self.owners[((offset - SPINLOCK0) / 4) as usize] = Some(processor);
                value
            }
            (Wrong::StateReadsFree, SPINLOCK_ST) => !value,
            (Wrong::ArrivesLater, FIFO_ST) if self.is_fresh[processor] => value & !VLD,
            (Wrong::ReadyMeansEmpty, FIFO_ST) if !self.sio.of[1 - processor].inbox.is_empty() => {
                value & !RDY
            }
            (Wrong::EmptyRepeatsTheLast, FIFO_RD) if was_empty => self.last_word[processor],
            _ => value,
        }
    }

    fn read_divider(&mut self, processor: usize, offset: u64, wrong: Wrong) -> u32 {
        let value = self.get(processor, offset);
        let is_result = offset == DIV + QUOTIENT || offset == DIV + REMAINDER;
        let is_ready = self.get(processor, DIV + 0x18) & 1 != 0;
        let (dividend, divisor) = (self.get(processor, DIV), self.get(processor, DIV + 4));
        match wrong {
            Wrong::FloorsTheQuotient if is_result && self.is_signed => {
                let remainder = self.get(processor, DIV + REMAINDER);
                if remainder == 0 || (dividend ^ divisor) >> 31 == 0 {
                    value
                } else if offset == DIV + QUOTIENT {
                    value.wrapping_sub(1)
                } else {
                    value.wrapping_add(divisor)
                }
            }
            Wrong::TwoDividends if offset < DIV + 8 => self.unsigned[((offset - DIV) / 4) as usize],
            Wrong::EarlyReadsZero if is_result && !is_ready => 0,
            Wrong::ZeroGivesZero if is_result && divisor == 0 => 0,
            Wrong::OverflowGivesTheLargest
                if offset == DIV + QUOTIENT && self.is_signed && value == 1 << 31 =>
            {
                value - 1
            }
            Wrong::ReadingTheRemainderCleans if offset == DIV + REMAINDER => {
                self.get(processor, DIV + QUOTIENT);
                value
            }
            _ => value,
        }
    }

    fn read_interpolator(&mut self, processor: usize, offset: u64, wrong: Wrong) -> u32 {
        let at = interpolator(offset);
        let register = offset - at;
        let value_of = |odd: &mut Self, lane: u64| odd.get(processor, at + ADD0 + 4 * lane);
        let accumulators = [ACCUM0, ACCUM1].map(|accum| self.get(processor, at + accum));
        let bases = [BASE0, BASE1].map(|base| self.get(processor, at + base));
        let ctrl = [CTRL0, CTRL1].map(|ctrl| self.get(processor, at + ctrl));
        let is_result = (POP..CTRL0).contains(&register);
        let is_full = matches!(register, 0x1C | 0x28);
        let is_added = matches!(register, ADD0 | ADD1);
        let (blends, clamps) = (ctrl[0] & 1 << 21 != 0, ctrl[0] & 1 << 22 != 0);
        let changed = |odd: &mut Self, with: &dyn Fn(usize, u32) -> u32| {
            odd.with(processor, at, with, |odd| odd.get(processor, offset))
        };
        match wrong {
            Wrong::MaskEndsEarly if is_result || is_added => {
                let early = |_, ctrl: u32| {
                    if ctrl >> 10 & 31 > ctrl >> 5 & 31 {
                        ctrl - (1 << 10)
                    } else {
                        ctrl
                    }
                };
                return changed(self, &early);
            }
            Wrong::CrossInputIgnored if is_result || is_added => {
                return changed(self, &|_, ctrl| ctrl & !(1 << 16))
            }
            Wrong::CrossResultIgnored if is_result => {
                return changed(self, &|_, ctrl| ctrl & !(1 << 17))
            }
            Wrong::BlendIsAlwaysSigned if is_result && blends => {
                return changed(self, &|_, ctrl| ctrl | 1 << 15)
            }
            Wrong::OverflowIgnoresTheCrossing if register == CTRL0 => {
                return changed(self, &|_, ctrl| ctrl & !(1 << 16)) | ctrl[0] & 1 << 16;
            }
            _ => {}
        }
        let values = [value_of(self, 0), value_of(self, 1)];
        let value = self.get(processor, offset);
        match wrong {
            Wrong::WrapsTheMask if is_added => {
                let ctrl = ctrl[(register != ADD0) as usize];
                let (first, last) = (ctrl >> 5 & 31, ctrl >> 10 & 31);
                if last < first {
                    let input = accumulators[(register != ADD0) as usize] >> (ctrl & 31);
                    return input & (u32::MAX << first | u32::MAX >> (31 - last));
                }
                value
            }
            Wrong::FullLeavesOutLaneOne if is_full && !blends => value.wrapping_sub(values[1]),
            Wrong::PopWritesOneLane if matches!(register, 0x14 | 0x18) => {
                let other = if register == 0x14 { 1 } else { 0 };
                self.put(processor, at + 4 * other as u64, accumulators[other]);
                value
            }
            Wrong::RawCountsInTheFull if is_full => (0..2).fold(value, |sum: u32, lane| {
                let raw = accumulators[lane].wrapping_sub(values[lane]);
                sum.wrapping_add(if ctrl[lane] & 1 << 18 != 0 { raw } else { 0 })
            }),
            Wrong::ForceReachesTheAccumulator if (POP..PEEK).contains(&register) => {
                for (register, ctrl) in [ACCUM0, ACCUM1].into_iter().zip(ctrl) {
                    let accumulator = self.get(processor, at + register) | (ctrl >> 19 & 3) << 28;
                    self.put(processor, at + register, accumulator);
                }
                value
            }
            Wrong::ForceShowsInTheFull if is_full => value | ((ctrl[0] | ctrl[1]) >> 19 & 3) << 28,
            Wrong::LaneValueHas24Bits if is_added => value & 0xFF_FFFF,
            Wrong::BlendOf255 if blends && register == PEEK + 4 => {
                let way = i64::from(bases[1]) - i64::from(bases[0]);
                (i64::from(bases[0]) + way * i64::from(values[1] & 0xFF) / 255) as u32
            }
            Wrong::ClampAddsTheBase if clamps && register == PEEK => value.wrapping_add(bases[0]),
            Wrong::ClampIsAlwaysUnsigned if clamps && register == PEEK => {
                values[0].min(bases[1]).max(bases[0])
            }
            Wrong::LowerLimitFirst if clamps && register == PEEK && values[0] < bases[0] => {
                bases[0]
            }
            Wrong::OverflowSeesTheMask if register == CTRL0 => value & !(7 << 23),
            _ => value,
        }
    }

    /// A write to the register at `offset`, which is there.
    fn write(&mut self, processor: usize, offset: u64, data: u32) {
        let mut data = data;
        let is_busy = self.get(processor, DIV + 0x18) & 1 == 0;
        let at = if offset < INTERP0 {
            0
        } else {
            interpolator(offset)
        };
        match (self.wrong.unwrap(), offset) {
            (Wrong::TheFirstWins, GPIO_OUT..FIFO_ST) => {
                let group = offset / 0x10;
                if self.changed == Some((1 - processor, group)) {
                    return;
                }
                self.changed = Some((processor, group));
            }
            (Wrong::OnlyTheOwnerReleases, SPINLOCK0..END)
                if self.owners[((offset - SPINLOCK0) / 4) as usize] != Some(processor) =>
            {
                return
            }
            (Wrong::ArrivesLater, FIFO_WR) => self.is_fresh[1 - processor] = true,
            (Wrong::FullOverwrites, FIFO_WR) if self.sio.of[1 - processor].inbox.len() == DEPTH => {
                self.sio.of[1 - processor].inbox.pop_front();
                self.sio.of[processor].flags |= WOF;
            }
            (Wrong::FlagsStay, FIFO_ST) => return,
            (Wrong::AnyWriteClears, FIFO_ST) => data = u32::MAX,
            (Wrong::GoesOnWithTheOld, DIV..0x70) if is_busy => return,
            (Wrong::ResultCannotBeWritten, 0x70..0x78) => return,
            (Wrong::CancelClears, 0x70..0x78) if is_busy => self.put(processor, offset ^ 4, 0),
            (Wrong::AddReplaces, INTERP0..SPINLOCK0) if matches!(offset - at, ADD0 | ADD1) => {
                self.put(processor, offset - ADD0, data);
                return;
            }
            (Wrong::AddsWithASign, INTERP0..SPINLOCK0) if matches!(offset - at, ADD0 | ADD1) => {
                let old = self.get(processor, offset - ADD0);
                let added = ((data << 8) as i32 >> 8) as u32;
                self.put(processor, offset - ADD0, old.wrapping_add(added));
                return;
            }
            (Wrong::HalvesNeverExtend, INTERP0..SPINLOCK0) if offset - at == BOTH => {
                let plain = |_, ctrl: u32| ctrl & !(1 << 15);
                self.with(processor, at, plain, |odd| odd.put(processor, offset, data));
                return;
            }
            (Wrong::EachLaneDecides, INTERP0..SPINLOCK0) if offset - at == BOTH => {
                let plain = |_, ctrl: u32| ctrl & !(1 << 21);
                self.with(processor, at, plain, |odd| odd.put(processor, offset, data));
                return;
            }
            _ => {}
        }
        if (DIV..DIV + 8).contains(&offset) {
            self.unsigned[((offset - DIV) / 4) as usize] = data;
        }
        if (DIV..0x70).contains(&offset) {
            self.is_signed = offset >= DIV + 8;
        }
        self.put(processor, offset, data);
        if self.is(Wrong::ReadyAtOnce) && (DIV..0x70).contains(&offset) {
            self.sio.advance(9);
        }
    }

    pub fn ask(
        &mut self,
        processor: usize,
        offset: u64,
        width: AccessWidth,
    ) -> Result<u64, Failure> {
        let is_there = matches!(offset, 0..0xC | 0x10..0x7C | 0x80..END);
        if matches!(self.wrong, None | Some(Wrong::Bus(_))) || width != W || !is_there {
            return self.sio.load(processor, offset, width);
        }
        let (processor, offset) = self.place(processor, offset);
        Ok(self.read(processor, offset).into())
    }

    pub fn tell(
        &mut self,
        processor: usize,
        offset: u64,
        width: AccessWidth,
        data: u64,
    ) -> Result<(), Failure> {
        let is_there = matches!(offset, 0..0xC | 0x10..0x7C | 0x80..END);
        if matches!(self.wrong, None | Some(Wrong::Bus(_))) || width != W || !is_there {
            return self.sio.store(processor, offset, width, data);
        }
        let (processor, offset) = self.place(processor, offset);
        self.write(processor, offset, data as u32);
        Ok(())
    }
}

/// As processor 0 reaches it. The block is there once, so no place changes single bits.
impl Block for Odd {
    fn read(&mut self, offset: u64) -> Option<u32> {
        self.sio.read(0, offset)
    }

    fn write(&mut self, offset: u64, _change: Change, data: u32) -> Option<()> {
        self.sio.write(0, offset, data)
    }

    fn strays(&mut self) -> &mut u64 {
        &mut self.sio.off_map
    }

    fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        self.ask(0, offset, width)
    }

    fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        self.tell(0, offset, width, data)
    }
}

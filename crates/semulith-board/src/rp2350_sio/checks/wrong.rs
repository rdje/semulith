//! The block with one rule broken at a time, each by its own copy.
use super::super::*;
use crate::rp2040_bus::tests::{Bent, Fault, Shape};
use crate::rp2040_bus::Block;
use crate::rp2040_sio::interpolator::{
    ACCUM0, ACCUM1, ADD0, ADD1, BASE0, BASE1, BOTH, CTRL0, CTRL1, PEEK, POP,
};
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
    /// Both processors have one pair of interpolators.
    OneInterpolatorForBoth,
    /// Both sides have the same locks, mailboxes and bells.
    OneBankForBoth,
    /// The other side reaches every pin.
    EveryPinIsOpen,
    /// It has the timer too.
    TimerIsThereTwice,
    /// Both sides reach what one of them has.
    BothSidesReach,
    /// What one processor gives away, the other one has given away too.
    OneListForBoth,
    /// A write above the locks releases none.
    DecodesTheWholeAddress,
    /// A processor rings its own bells instead of the other one's.
    BellRingsAtHome,
    /// The registers for the bells of the other one read its own.
    BellReadsItsOwn,
    /// Only the first bell is heard.
    OneBellIsHeard,
    /// A bell that is rung and stopped in one cycle rings on.
    RingingWins,
    /// The bits that clear a software interrupt read 0.
    ClearBitsReadZero,
    /// Of two writes in one cycle the later one counts.
    TheClearWins,
    /// The timer counts cycles.
    CyclesInsteadOfTicks,
    /// It counts ticks, whatever is chosen.
    FullSpeedIgnored,
    /// It never stops.
    NeverStops,
    /// It runs on while a processor stands under a debugger.
    RunsUnderTheDebugger,
    /// A write to one half of the time clears the other one.
    HalfClearsTheOther,
    /// The line of the timer is raised only while both times are the same.
    OnlyAtTheMoment,
    /// Both processors are interrupted at the same time.
    OneCompareForBoth,
    /// The encoder for video has registers.
    EncoderIsThere,
    /// The bits that leave a lane below are lost.
    BitsAreLost,
    /// The flags look at the bits that have come back above.
    RoundBitsCount,
    /// All locks are taken after a reset.
    StartsLocked,
}

const LANE: u32 = 0x1F_FFFF;
const SHAPE: Shape = Shape {
    plain: (INTERP0 + 0x10, u32::MAX),
    written: &[
        (GPIO_OUT, PINS[0]),
        (GPIO_OUT + 4, PINS[1]),
        (GPIO_OE, PINS[0]),
        (GPIO_OE + 4, PINS[1]),
        (INTERP0 + CTRL1, LANE),
        (INTERP1 + CTRL0, 1 << 22 | LANE),
        (INTERP1 + CTRL1, LANE),
        (INTERP0 + CTRL0, 1 << 21 | LANE),
        (DOORBELL_OUT, BELLS),
        (DOORBELL_IN, BELLS),
        (MTIME_CTRL, CONTROL),
        (MTIMECMP, u32::MAX),
        (MTIMECMP + 4, u32::MAX),
    ],
    gaps: &[
        0xC,
        0x60,
        0x7C,
        0x194,
        0x1A8,
        0x1C0,
        0x1E4,
        0x1FC,
        0x1010,
        0x3080,
        0x0FFF_FFFC,
    ],
    // Not the registers whose reads change something: `FIFO_RD` and the six that put results back.
    read_only: &[
        (CPUID, u32::MAX),
        (GPIO_IN, PINS[0]),
        (GPIO_IN + 4, PINS[1]),
        (FIFO_ST, 3),
        (SPINLOCK_ST, u32::MAX),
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

/// Which processor asks, and from which side.
pub type From = (usize, Side);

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
    /// The bells of each processor that were rung in this cycle.
    rung: [u32; 2],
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
            rung: [0; 2],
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
            self.sio.banks[0].locks = u32::MAX;
        }
        if self.is(Wrong::BitsAreLost) {
            self.sio.interpolators = Default::default();
        }
    }

    pub fn reset(&mut self) {
        self.sio.reset();
        self.begins();
    }

    pub fn advance(&mut self, cycles: u64, ticks: u64) {
        let (cycles_for_it, ticks) = match self.wrong {
            Some(Wrong::CyclesInsteadOfTicks) => (cycles, cycles),
            Some(Wrong::FullSpeedIgnored) => (
                0,
                if self.sio.control & FULLSPEED != 0 {
                    0
                } else {
                    ticks
                },
            ),
            _ => (cycles, ticks),
        };
        let (control, is_halted) = (self.sio.control, self.sio.is_halted);
        match self.wrong {
            Some(Wrong::NeverStops) => self.sio.control |= EN,
            Some(Wrong::RunsUnderTheDebugger) => self.sio.is_halted = [false; 2],
            _ => {}
        }
        self.sio.advance(cycles_for_it, ticks);
        (self.sio.control, self.sio.is_halted) = (control, is_halted);
        (self.changed, self.is_fresh, self.rung) = (None, [false; 2], [0; 2]);
    }

    pub fn interrupts(&self, processor: usize) -> u64 {
        let own = &self.sio.banks[0].of[processor];
        let without = |line: u32| self.sio.interrupts(processor) & !(1 << line);
        match self.wrong {
            Some(Wrong::FlagsRaiseNoLine) => {
                without(IRQ_FIFO) | u64::from(!own.inbox.is_empty()) << IRQ_FIFO
            }
            Some(Wrong::OneBellIsHeard) => {
                without(IRQ_BELL) | u64::from(own.bells & 1 != 0) << IRQ_BELL
            }
            Some(Wrong::OnlyAtTheMoment) => {
                let is_now = self.sio.time == self.sio.compare[processor];
                without(IRQ_MTIMECMP) | u64::from(is_now) << IRQ_MTIMECMP
            }
            _ => self.sio.interrupts(processor),
        }
    }

    fn get(&mut self, from: From, offset: u64) -> u32 {
        self.sio.load(from.0, from.1, offset, W).unwrap() as u32
    }

    fn put(&mut self, from: From, offset: u64, data: u32) {
        self.sio
            .store(from.0, from.1, offset, W, data.into())
            .unwrap();
    }

    /// The register, and whose, that an access reaches.
    fn place(&self, (processor, side): From, offset: u64) -> (From, u64) {
        let is_shared = matches!(offset, FIFO_ST..INTERP0 | SPINLOCK0..PERI_NONSEC);
        match self.wrong {
            Some(Wrong::RegistersExchanged) if (GPIO_OUT..FIFO_ST).contains(&offset) => {
                ((processor, side), ((offset - GPIO_OUT) ^ 0x20) + GPIO_OUT)
            }
            Some(Wrong::SetAndClearExchanged)
                if (GPIO_OUT..FIFO_ST).contains(&offset)
                    && matches!((offset - GPIO_OUT) / 8 % 4, 1 | 2) =>
            {
                ((processor, side), ((offset - GPIO_OUT) ^ 0x18) + GPIO_OUT)
            }
            Some(Wrong::OneInterpolatorForBoth) if (INTERP0..SPINLOCK0).contains(&offset) => {
                ((0, side), offset)
            }
            Some(Wrong::OneCompareForBoth) if (MTIMECMP..TMDS).contains(&offset) => {
                ((0, side), offset)
            }
            Some(Wrong::OneBankForBoth) if is_shared => ((processor, Secure), offset),
            Some(Wrong::TimerIsThereTwice) if (PERI_NONSEC..TMDS).contains(&offset) => {
                ((processor, Secure), offset)
            }
            Some(Wrong::BothSidesReach) if self.sio.belongs(processor, side, offset).is_err() => (
                (processor, if side == Secure { NonSecure } else { Secure }),
                offset,
            ),
            _ => ((processor, side), offset),
        }
    }

    /// Do `act` while the control registers of an interpolator are what `with` makes of them.
    fn with<T>(
        &mut self,
        from: From,
        at: u64,
        with: impl Fn(usize, u32) -> u32,
        act: impl FnOnce(&mut Self) -> T,
    ) -> T {
        let old = [CTRL0, CTRL1].map(|ctrl| self.get(from, at + ctrl));
        for (lane, ctrl) in [CTRL0, CTRL1].into_iter().enumerate() {
            self.put(from, at + ctrl, with(lane, old[lane]));
        }
        let answer = act(self);
        for (lane, ctrl) in [CTRL0, CTRL1].into_iter().enumerate() {
            self.put(from, at + ctrl, old[lane]);
        }
        answer
    }

    /// A read of the register at `offset`, which is there.
    fn read(&mut self, from: From, offset: u64) -> u32 {
        let (wrong, processor) = (self.wrong.unwrap(), from.0);
        if (INTERP0..SPINLOCK0).contains(&offset) {
            return self.read_interpolator(from, offset, wrong);
        }
        let own = &mut self.sio.banks[from.1 as usize].of;
        let was_empty = own[processor].inbox.is_empty();
        if offset == FIFO_RD {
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
        let other_is_empty = own[1 - processor].inbox.is_empty();
        let value = self.get(from, offset);
        if offset == FIFO_RD && !was_empty {
            self.last_word[processor] = value;
        }
        match (wrong, offset) {
            (Wrong::SetsReadBack, GPIO_OUT..FIFO_ST) => self.get(
                from,
                GPIO_OUT + (offset - GPIO_OUT) / 0x20 * 0x20 + offset % 8,
            ),
            (Wrong::ProcessorsExchanged, CPUID) => 1 - value,
            (Wrong::InputReadsTheOutput, GPIO_IN | 0x8) => {
                let high = (offset != GPIO_IN) as usize;
                let [levels, driven] = self.sio.outputs().map(|pair| pair[high]);
                value & !driven | levels & driven
            }
            (Wrong::OutReadsThePin, GPIO_OUT | 0x14) => {
                self.sio.inputs[(offset != GPIO_OUT) as usize]
            }
            (Wrong::EveryPinIsOpen, GPIO_IN | 0x8) => self.sio.inputs[(offset != GPIO_IN) as usize],
            (Wrong::LockIsNeverTaken, SPINLOCK0..DOORBELL_OUT) => {
                self.put(from, offset, 0);
                1 << ((offset - SPINLOCK0) / 4)
            }
            (Wrong::LockGivesOne, SPINLOCK0..DOORBELL_OUT) => value.min(1),
            (Wrong::OnlyTheOwnerReleases, SPINLOCK0..DOORBELL_OUT) if value != 0 => {
                self.owners[((offset - SPINLOCK0) / 4) as usize] = Some(processor);
                value
            }
            (Wrong::StateReadsFree, SPINLOCK_ST) => !value,
            (Wrong::ArrivesLater, FIFO_ST) if self.is_fresh[processor] => value & !VLD,
            (Wrong::ReadyMeansEmpty, FIFO_ST) if !other_is_empty => value & !RDY,
            (Wrong::EmptyRepeatsTheLast, FIFO_RD) if was_empty => self.last_word[processor],
            (Wrong::BellReadsItsOwn, DOORBELL_OUT..DOORBELL_IN) => self.get(from, DOORBELL_IN),
            (Wrong::ClearBitsReadZero, RISCV_SOFTIRQ) => value & 3,
            _ => value,
        }
    }

    fn read_interpolator(&mut self, from: From, offset: u64, wrong: Wrong) -> u32 {
        let at = interpolator(offset);
        let register = offset - at;
        let value_of = |odd: &mut Self, lane: u64| odd.get(from, at + ADD0 + 4 * lane);
        let accumulators = [ACCUM0, ACCUM1].map(|accum| self.get(from, at + accum));
        let bases = [BASE0, BASE1].map(|base| self.get(from, at + base));
        let ctrl = [CTRL0, CTRL1].map(|ctrl| self.get(from, at + ctrl));
        let is_result = (POP..CTRL0).contains(&register);
        let is_full = matches!(register, 0x1C | 0x28);
        let is_added = matches!(register, ADD0 | ADD1);
        let (blends, clamps) = (ctrl[0] & 1 << 21 != 0, ctrl[0] & 1 << 22 != 0);
        let changed = |odd: &mut Self, with: &dyn Fn(usize, u32) -> u32| {
            odd.with(from, at, with, |odd| odd.get(from, offset))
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
        let value = self.get(from, offset);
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
                self.put(from, at + 4 * other as u64, accumulators[other]);
                value
            }
            Wrong::RawCountsInTheFull if is_full => (0..2).fold(value, |sum: u32, lane| {
                let raw = accumulators[lane].wrapping_sub(values[lane]);
                sum.wrapping_add(if ctrl[lane] & 1 << 18 != 0 { raw } else { 0 })
            }),
            Wrong::ForceReachesTheAccumulator if (POP..PEEK).contains(&register) => {
                for (register, ctrl) in [ACCUM0, ACCUM1].into_iter().zip(ctrl) {
                    let accumulator = self.get(from, at + register) | (ctrl >> 19 & 3) << 28;
                    self.put(from, at + register, accumulator);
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
            Wrong::RoundBitsCount if register == CTRL0 => (0..2).fold(value, |flags, lane| {
                let input = accumulators[(ctrl[lane] >> 16 & 1) as usize ^ lane];
                let turned = input.rotate_right(ctrl[lane] & 31);
                let is_over = turned & !(u32::MAX >> (31 - (ctrl[lane] >> 10 & 31))) != 0;
                flags
                    | if is_over {
                        1 << 25 | 1 << (23 + lane)
                    } else {
                        0
                    }
            }),
            _ => value,
        }
    }

    /// A write to the register at `offset`, which is there.
    fn write(&mut self, from: From, offset: u64, data: u32) {
        let (mut data, processor) = (data, from.0);
        let at = if offset < INTERP0 {
            0
        } else {
            interpolator(offset)
        };
        let wrong = self.wrong.unwrap();
        match (wrong, offset) {
            (Wrong::TheFirstWins, GPIO_OUT..FIFO_ST) => {
                let group = (offset - GPIO_OUT) / 0x20;
                if self.changed == Some((1 - processor, group)) {
                    return;
                }
                self.changed = Some((processor, group));
            }
            (Wrong::EveryPinIsOpen, GPIO_OUT..FIFO_ST) => {
                return self.put((processor, Secure), offset, data)
            }
            (Wrong::OnlyTheOwnerReleases, SPINLOCK0..DOORBELL_OUT)
                if self.owners[((offset - SPINLOCK0) / 4) as usize] != Some(processor) =>
            {
                return
            }
            (Wrong::DecodesTheWholeAddress, DOORBELL_OUT..END) => {
                let locks = self.sio.banks[from.1 as usize].locks;
                self.put(from, offset, data);
                self.sio.banks[from.1 as usize].locks = locks;
                return;
            }
            (Wrong::ArrivesLater, FIFO_WR) => self.is_fresh[1 - processor] = true,
            (Wrong::FullOverwrites, FIFO_WR) => {
                let of = &mut self.sio.banks[from.1 as usize].of;
                if of[1 - processor].inbox.len() == DEPTH {
                    of[1 - processor].inbox.pop_front();
                    of[processor].flags |= WOF;
                }
            }
            (Wrong::FlagsStay, FIFO_ST) => return,
            (Wrong::AnyWriteClears, FIFO_ST) => data = u32::MAX,
            (Wrong::BellRingsAtHome, DOORBELL_OUT) => return self.put(from, DOORBELL_IN, data),
            (Wrong::RingingWins, DOORBELL_OUT..PERI_NONSEC) => {
                let whose = if offset < DOORBELL_IN {
                    1 - processor
                } else {
                    processor
                };
                if offset.is_multiple_of(8) {
                    self.rung[whose] |= data;
                } else {
                    data &= !self.rung[whose];
                }
            }
            (Wrong::OneListForBoth, PERI_NONSEC) => self.sio.lent[1 - processor] = data & LENT,
            (Wrong::TheClearWins, RISCV_SOFTIRQ) => self.sio.soft_now &= !(data >> 8),
            (Wrong::HalfClearsTheOther, MTIME..MTIMECMP) => self.sio.time = 0,
            (Wrong::AddReplaces, INTERP0..SPINLOCK0) if matches!(offset - at, ADD0 | ADD1) => {
                return self.put(from, offset - ADD0, data);
            }
            (Wrong::AddsWithASign, INTERP0..SPINLOCK0) if matches!(offset - at, ADD0 | ADD1) => {
                let old = self.get(from, offset - ADD0);
                let added = ((data << 8) as i32 >> 8) as u32;
                return self.put(from, offset - ADD0, old.wrapping_add(added));
            }
            (Wrong::HalvesNeverExtend, INTERP0..SPINLOCK0) if offset - at == BOTH => {
                let plain = |_, ctrl: u32| ctrl & !(1 << 15);
                return self.with(from, at, plain, |odd| odd.put(from, offset, data));
            }
            (Wrong::EachLaneDecides, INTERP0..SPINLOCK0) if offset - at == BOTH => {
                let plain = |_, ctrl: u32| ctrl & !(1 << 21);
                return self.with(from, at, plain, |odd| odd.put(from, offset, data));
            }
            _ => {}
        }
        self.put(from, offset, data);
    }

    pub fn ask(&mut self, from: From, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        if matches!(self.wrong, None | Some(Wrong::Bus(_))) || width != W || !is_there(offset) {
            return match self.wrong {
                Some(Wrong::EncoderIsThere) if (TMDS..TMDS_END).contains(&offset) => Ok(0),
                _ => self.sio.load(from.0, from.1, offset, width),
            };
        }
        let (from, offset) = self.place(from, offset);
        self.sio.belongs(from.0, from.1, offset)?;
        if from.1 == NonSecure && offset >= PERI_NONSEC {
            return self.sio.load(from.0, from.1, offset, width);
        }
        Ok(self.read(from, offset).into())
    }

    pub fn tell(
        &mut self,
        from: From,
        offset: u64,
        width: AccessWidth,
        data: u64,
    ) -> Result<(), Failure> {
        if matches!(self.wrong, None | Some(Wrong::Bus(_))) || width != W || !is_there(offset) {
            return self.sio.store(from.0, from.1, offset, width, data);
        }
        let (from, offset) = self.place(from, offset);
        self.sio.belongs(from.0, from.1, offset)?;
        self.write(from, offset, data as u32);
        Ok(())
    }
}

/// Whether the map names a register at `offset`.
const fn is_there(offset: u64) -> bool {
    matches!(offset, 0..0xC | 0x10..0x60 | 0x80..0x194 | 0x1A0..0x1A8 | 0x1B0..0x1C0)
}

/// As processor 0 reaches it, from the secure side. The block is there once, so no place changes single bits.
impl Block for Odd {
    fn read(&mut self, offset: u64) -> Option<u32> {
        self.sio.read(0, Secure, offset)
    }

    fn write(&mut self, offset: u64, _change: Change, data: u32) -> Option<()> {
        self.sio.write(0, Secure, offset, data)
    }

    fn strays(&mut self) -> &mut u64 {
        &mut self.sio.off_map
    }

    fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        self.ask((0, Secure), offset, width)
    }

    fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        self.tell((0, Secure), offset, width, data)
    }
}

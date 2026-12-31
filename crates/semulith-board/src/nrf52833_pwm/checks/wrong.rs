//! Pulse units that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use crate::nrf52_bus::tests::{Bent, Fault, Shape};

/// A unit that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// One of the rules that all devices share is broken.
    Bus(Fault),
    /// `REFRESH` reads what `ENDDELAY` has, and the other way round.
    RegistersExchanged,
    /// It works whatever `ENABLE` says.
    IsAlwaysOn,
    /// A task that comes while it is off starts when it is turned on.
    TasksWaitForTheSwitch,
    /// A unit that is turned off finishes its period.
    PeriodOutlivesTheSwitch,
    /// The counter makes a step in each cycle.
    PrescalerIsIgnored,
    /// `MODE` and `PRESCALER` count from the next period on.
    ChangesWaitForThePeriod,
    /// A period is a step longer than `COUNTERTOP`.
    PeriodHasAStepMore,
    /// `MODE` does nothing.
    OneWayOnly,
    /// The first edge comes a step late.
    EdgeIsAStepLate,
    /// A value with bit 15 begins low.
    PolarityIsTurned,
    /// On its way down the counter changes nothing.
    SecondEdgeIsMissing,
    /// A pin is low for a step in each period.
    FullPulseHasAGap,
    /// `COUNTERTOP` counts in the period that goes on.
    TopCountsAtOnce,
    /// A top of less than 3 is like 32,768.
    SmallTopsAreLong,
    /// Bit 5 of a pin does not count.
    OnePortOfPins,
    /// A pin keeps its last level when the pulses end.
    PinsAreHeld,
    /// Each task plays the other sequence.
    SequencesExchanged,
    /// The first period comes a microsecond after the start.
    StartTakesAMicrosecond,
    /// A further start waits until the sequence is over.
    StartWaitsForTheEnd,
    /// `SEQSTARTED` happens at the end of the first period.
    StartedComesAPeriodLate,
    /// Another address moves the sequence that plays.
    PointerIsLive,
    /// One value for all is for the first channel alone.
    CommonIsForOne,
    /// The first of two values is for channels 0 and 2.
    GroupsAreMixed,
    /// The first of four values is for channel 3.
    SinglesAreTurned,
    /// The fourth value is not the top.
    TopComesFromTheRegister,
    /// The fourth channel has the top as its value.
    FourthHasTheTop,
    /// Another `DECODER` spreads the values in use anew.
    NewSpreadCountsAtOnce,
    /// Each value has one period.
    RefreshIsIgnored,
    /// `CNT` counts groups.
    CountIsInGroups,
    /// Values that do not fill a group are played with those behind them.
    RestIsPlayed,
    /// Before any value the pins are high.
    FirstPulseIsFull,
    /// A value is read when the period before its own begins.
    FetchesAPeriodAhead,
    /// `SEQEND` happens when the last values are over.
    EndComesAPeriodLate,
    /// A sequence that is played once ends the pulses.
    PulsesEndWithTheSequence,
    /// `ENDDELAY` does nothing.
    DelayIsIgnored,
    /// The sequences take one more turn than `LOOP` says.
    OneLoopTooMany,
    /// A loop that begins with sequence 1 has one more round.
    SecondStartsARoundOfItsOwn,
    /// `LOOPSDONE` happens with each `SEQEND` of sequence 1.
    LoopsDoneAfterEachRound,
    /// A start after the last loop waits for `REFRESH` and `ENDDELAY`.
    DelayHoldsTheNextStart,
    /// `PTR` and `CNT` of both sequences are read at the start.
    ChainIsReadAtTheStart,
    /// The next values come without `NEXTSTEP`.
    StepsByItself,
    /// `NEXTSTEP` waits until `REFRESH` is over.
    StepsWaitForTheRefresh,
    /// `NEXTSTEP` begins to make pulses.
    StepIsAStart,
    /// Each `NEXTSTEP` counts.
    StepsAreCounted,
    /// `STOP` ends the pulses at once.
    StopCutsThePeriod,
    /// `STOP` makes no event if there are no pulses.
    IdleStopIsSilent,
    /// A start after `STOP` is lost.
    StopSwallowsTheStart,
    /// The last period makes no event at its end.
    LastPeriodIsSilent,
    /// The pins are still there after a reset.
    PinsSurvive,
    /// A place without data RAM reads ones.
    OutsideReadsOnes,
}

/// A unit behind the bus of the chip.
pub type Port = Bent<Odd>;

/// Where the memory is, and how large.
pub const RAM: u32 = 0x2000_0000;
pub const SIZE: usize = 64;

/// Cycles in a microsecond.
const MICROSECOND: u32 = 16;

/// The memory as this unit sees it.
struct View {
    memory: [u8; SIZE],
    outside: Option<u8>,
}

impl Ram for View {
    fn get(&mut self, address: u32) -> Option<u8> {
        let place = address.wrapping_sub(RAM) as usize;
        self.memory.get(place).copied().or(self.outside)
    }

    fn put(&mut self, _address: u32, _byte: u8) -> Option<()> {
        unreachable!("a pulse unit only reads")
    }
}

/// The model with one rule broken.
#[derive(Clone)]
pub struct Odd {
    pub pulses: Pulses,
    pub memory: [u8; SIZE],
    wrong: Option<Wrong>,
    /// The memory when the period began.
    seen: [u8; SIZE],
    /// Tasks that wait for something.
    waiting: Vec<u32>,
    /// Cycles until the first of them.
    delay: u32,
    /// Events that wait for the end of the period.
    late: u32,
    /// `NEXTSTEP`s that wait, and the periods since the last one that counted.
    steps: u32,
    age: u32,
    /// `PRESCALER` and `MODE` when the period began.
    clock: (u32, bool),
    /// The registers of the sequences at the start.
    sequences: [Sequence; 2],
    /// The loop began with sequence 1.
    is_second: bool,
    /// The last pins and levels.
    held: [Option<(u32, bool)>; CHANNELS],
}

impl Port {
    /// A unit after a reset.
    pub fn fresh(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let shape = Shape {
            begins: (SEQSTART, |odd: &mut Odd| odd.pulses.next.take().is_some()),
            written: &[
                (ENABLE, 1),
                (MODE, 1),
                (COUNTERTOP, 0x7FFF),
                (PRESCALER, 7),
                (DECODER, 0x103),
                (LOOP, 0xFFFF),
                (SEQ, u32::MAX),
                (SEQ + 0x4, 0x7FFF),
                (SEQ + 0x8, PERIODS),
                (SEQ + 0xC, PERIODS),
                (SEQ + 0x20, u32::MAX),
                (SEQ + 0x24, 0x7FFF),
                (SEQ + 0x28, PERIODS),
                (SEQ + 0x2C, PERIODS),
                (PSEL, u32::MAX),
                (PSEL + 0xC, u32::MAX),
            ],
            gaps: &[
                0x000, 0x014, 0x07C, 0x100, 0x120, 0x1FC, 0x204, 0x2FC, 0x30C, 0x4FC, 0x518, 0x51C,
                0x530, 0x53C, 0x550, 0x55C, 0x570, 0xFFC,
            ],
            read_only: &[],
        };
        let mut pulses = Pulses::new();
        if wrong == Some(Wrong::FirstPulseIsFull) {
            pulses.values = [FALLS | COMPARE; CHANNELS];
        }
        let odd = Odd {
            pulses,
            memory: [0; SIZE],
            wrong,
            seen: [0; SIZE],
            waiting: Vec::new(),
            delay: 0,
            late: 0,
            steps: 0,
            age: 0,
            clock: (0, false),
            sequences: [Sequence::NEW; 2],
            is_second: false,
            held: [None; CHANNELS],
        };
        Self::new(odd, shape, fault)
    }

    /// One that is on, with the pins 2 to 5 and periods of 100 cycles. Each value has one period. Sequence 0 is at the beginning of the memory
    /// and has a value of 25, and sequence 1 is at its half and has one of 70.
    pub fn started(wrong: Option<Wrong>) -> Self {
        let mut port = Self::fresh(wrong);
        let pulses = &mut port.block.pulses;
        (pulses.is_on, pulses.top, pulses.pins) = (true, 100, [2, 3, 4, 5]);
        for (which, sequence) in (0..).zip(&mut pulses.sequences) {
            *sequence = Sequence {
                pointer: RAM + 32 * which,
                count: 1,
                refresh: 0,
                delay: 0,
            };
        }
        port.values(0, &[FALLS | 25]);
        port.values(16, &[FALLS | 70]);
        port
    }

    /// Values in the memory, from this place on.
    pub fn values(&mut self, place: usize, values: &[u16]) {
        for (n, value) in values.iter().enumerate() {
            self.block.memory[2 * (place + n)..][..2].copy_from_slice(&value.to_le_bytes());
        }
    }
}

impl Odd {
    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    pub fn reset(&mut self) {
        let pins = self.pulses.pins;
        self.pulses = Pulses::new();
        if self.is(Wrong::PinsSurvive) {
            self.pulses.pins = pins;
        }
    }

    pub fn advance(&mut self, cycles: u64) {
        if self.wrong.is_none() {
            let mut view = View {
                memory: self.memory,
                outside: None,
            };
            self.pulses.advance(cycles, &mut view);
            return;
        }
        (0..cycles).for_each(|_| self.cycle());
    }

    fn cycle(&mut self) {
        if self.delay > 0 {
            self.delay -= 1;
            if self.delay == 0 {
                self.goes_on();
            }
        }
        let it = &mut self.pulses;
        let steps = match self.wrong {
            Some(Wrong::StepsWaitForTheRefresh) if self.age < it.sequences[0].refresh => 0,
            _ => self.steps,
        };
        if steps > 0 && it.wave.is_some() && !it.is_stepped {
            (it.is_stepped, self.age) = (true, 0);
            self.steps -= 1;
        }
        let top = it.top.max(LOWEST);
        if let (Some(Wrong::TopCountsAtOnce), Some(wave)) = (self.wrong, &mut it.wave) {
            wave.top = top;
        }
        let had_pulses = it.wave.is_some();
        if !had_pulses {
            self.clock = (it.prescaler, it.is_both_ways);
        }
        let mut happened = self.works(|pulses, view| pulses.advance(1, view));
        let has = |event: u32| happened >> event & 1 == 1;
        let it = &mut self.pulses;
        if has(PWMPERIODEND) || !had_pulses {
            (self.seen, self.age) = (self.memory, self.age + 1);
            self.clock = (it.prescaler, it.is_both_ways);
            if let Some(wave) = &mut it.wave {
                match self.wrong {
                    Some(Wrong::PeriodHasAStepMore) if !it.is_both_ways => wave.top += 1,
                    Some(Wrong::SmallTopsAreLong) if it.top < LOWEST => wave.top = 0x8000,
                    Some(Wrong::TopComesFromTheRegister) => wave.top = top,
                    _ => {}
                }
            }
        }
        let is_last = has(PWMPERIODEND) && has(STOPPED);
        let waits = match self.wrong {
            Some(Wrong::StartedComesAPeriodLate) => 0b11 << SEQSTARTED,
            Some(Wrong::EndComesAPeriodLate) => 0b11 << SEQEND,
            _ => 0,
        };
        let before = self.late;
        if has(PWMPERIODEND) {
            self.late = 0;
        }
        self.late |= happened & waits;
        happened &= !waits;
        if happened >> PWMPERIODEND & 1 == 1 {
            happened |= before;
        }
        match self.wrong {
            Some(Wrong::LastPeriodIsSilent) if is_last => happened &= !(1 << PWMPERIODEND),
            Some(Wrong::LoopsDoneAfterEachRound) => happened |= happened >> 5 << 7 & 1 << LOOPSDONE,
            Some(Wrong::PulsesEndWithTheSequence) if it.is_done && it.loops == 0 => {
                it.is_stopping = true;
            }
            _ => {}
        }
        self.tells(happened);
        let can_go_on = match self.wrong {
            Some(Wrong::StartWaitsForTheEnd) => self.pulses.is_done,
            Some(Wrong::DelayHoldsTheNextStart) => self.pulses.left == 0,
            _ => false,
        };
        if can_go_on {
            self.goes_on();
        }
        if self.pulses.wave.is_some() {
            self.held = self.outputs();
        }
    }

    /// The tasks that wait begin.
    fn goes_on(&mut self) {
        for task in std::mem::take(&mut self.waiting) {
            self.pulses.start(task);
        }
    }

    /// The model does something with its settings bent. The answer is what happened; no register keeps it yet, and no shortcut has seen it.
    fn works(&mut self, act: impl FnOnce(&mut Pulses, &mut View)) -> u32 {
        let before = self.pulses.clone();
        self.bends();
        self.pulses.signals = Signals::new();
        let is_ahead = self.is(Wrong::FetchesAPeriodAhead) && before.wave.is_some();
        let mut view = View {
            memory: if is_ahead { self.seen } else { self.memory },
            outside: self.is(Wrong::OutsideReadsOnes).then_some(u8::MAX),
        };
        act(&mut self.pulses, &mut view);
        let happened = self.pulses.signals.take_raised();
        self.pulses = Pulses {
            wave: self.pulses.wave,
            values: self.pulses.values,
            loaded_top: self.pulses.loaded_top,
            part: self.pulses.part,
            left: self.pulses.left,
            played: self.pulses.played,
            is_done: self.pulses.is_done,
            next: self.pulses.next,
            is_stopping: self.pulses.is_stopping,
            is_stepped: self.pulses.is_stepped,
            strays: self.pulses.strays,
            ..before
        };
        happened
    }

    fn tells(&mut self, happened: u32) {
        for event in (0..32).filter(|event| happened >> event & 1 == 1) {
            self.happen(event);
        }
    }

    /// The settings as this unit understands them.
    fn bends(&mut self) {
        let is_second = self.is_second;
        let it = &mut self.pulses;
        let size = [1, 2, 4, 4][(it.decoder & 3) as usize];
        match self.wrong {
            Some(Wrong::IsAlwaysOn) => it.is_on = true,
            Some(Wrong::PrescalerIsIgnored) => it.prescaler = 0,
            Some(Wrong::ChangesWaitForThePeriod) => (it.prescaler, it.is_both_ways) = self.clock,
            Some(Wrong::OneWayOnly) => it.is_both_ways = false,
            Some(Wrong::StepsByItself) => it.decoder &= 3,
            Some(Wrong::OneLoopTooMany) if it.loops > 0 => it.loops += 1,
            Some(Wrong::SecondStartsARoundOfItsOwn) if it.loops > 0 && is_second => it.loops += 1,
            _ => {}
        }
        for (sequence, at_start) in it.sequences.iter_mut().zip(self.sequences) {
            match self.wrong {
                Some(Wrong::RefreshIsIgnored) => sequence.refresh = 0,
                Some(Wrong::DelayIsIgnored) => sequence.delay = 0,
                Some(Wrong::CountIsInGroups) => sequence.count *= size,
                Some(Wrong::RestIsPlayed) => {
                    sequence.count = sequence.count.div_ceil(size) * size;
                }
                Some(Wrong::ChainIsReadAtTheStart) => *sequence = at_start,
                _ => {}
            }
        }
    }

    pub fn outputs(&self) -> [Option<(u32, bool)>; CHANNELS] {
        let mut it = self.pulses.clone();
        let spread = it.decoder & 3;
        let all = |change: fn(u16) -> u16| self.pulses.values.map(change);
        match self.wrong {
            Some(Wrong::PinsAreHeld) if it.wave.is_none() => return self.held,
            Some(Wrong::ChangesWaitForThePeriod) => it.is_both_ways = self.clock.1,
            Some(Wrong::OneWayOnly | Wrong::SecondEdgeIsMissing) => it.is_both_ways = false,
            Some(Wrong::EdgeIsAStepLate) => it.values = all(|value| value + 1),
            Some(Wrong::PolarityIsTurned) => it.values = all(|value| value ^ FALLS),
            Some(Wrong::FullPulseHasAGap) => {
                let most = it.wave.map_or(0, |wave| wave.top - 1);
                it.values = it.values.map(|value| {
                    let compare = u32::from(value & COMPARE).min(most);
                    value & FALLS | compare as u16
                });
            }
            Some(Wrong::OnePortOfPins) => it.pins = it.pins.map(|pin| pin & !0x20),
            Some(Wrong::CommonIsForOne) if spread == 0 => it.values[1..].fill(FALLS),
            Some(Wrong::GroupsAreMixed) if spread == 1 => it.values.swap(1, 2),
            Some(Wrong::SinglesAreTurned) if spread == 2 => it.values.reverse(),
            Some(Wrong::FourthHasTheTop) if spread == 3 => {
                it.values[3] = FALLS | it.loaded_top as u16;
            }
            _ => {}
        }
        it.outputs()
    }
}

impl Block for Odd {
    fn kind(&self) -> &'static Kind {
        self.pulses.kind()
    }

    fn signals(&mut self) -> &mut Signals {
        &mut self.pulses.signals
    }

    fn start(&mut self, task: u32) {
        if self.wrong.is_none() {
            self.pulses.start(task);
            return;
        }
        let it = &mut self.pulses;
        let (is_on, has_pulses) = (it.is_on, it.wave.is_some());
        let is_a_start = task == SEQSTART || task == SEQSTART + 1;
        let mut task = task;
        match self.wrong {
            Some(Wrong::TasksWaitForTheSwitch) if !is_on => return self.waiting.push(task),
            Some(Wrong::SequencesExchanged) if is_a_start => task ^= 1,
            Some(Wrong::StartTakesAMicrosecond) if is_a_start && !has_pulses => {
                self.delay = MICROSECOND;
                return self.waiting.push(task);
            }
            Some(Wrong::StartWaitsForTheEnd) if is_a_start && has_pulses && !it.is_done => {
                return self.waiting.push(task);
            }
            Some(Wrong::DelayHoldsTheNextStart) if is_a_start && has_pulses && it.left > 0 => {
                return self.waiting.push(task);
            }
            Some(Wrong::StepIsAStart) if task == NEXTSTEP && !has_pulses => task = SEQSTART,
            Some(Wrong::StepsAreCounted | Wrong::StepsWaitForTheRefresh) if task == NEXTSTEP => {
                self.steps += 1;
                return;
            }
            Some(Wrong::StopCutsThePeriod) if task == STOP => it.rest(),
            Some(Wrong::IdleStopIsSilent) if task == STOP && !has_pulses => return,
            Some(Wrong::StopSwallowsTheStart) if is_a_start && it.is_stopping => return,
            _ => {}
        }
        if is_a_start {
            (self.sequences, self.is_second) = (it.sequences, task == SEQSTART + 1);
        }
        let happened = self.works(|pulses, _| pulses.start(task));
        self.tells(happened);
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        let is_exchanged = self.is(Wrong::RegistersExchanged);
        self.pulses.read(match of_a_sequence(offset) {
            Some((_, 2 | 3)) if is_exchanged => offset ^ 4,
            _ => offset,
        })
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        let it = &mut self.pulses;
        let is_kept = matches!(
            self.wrong,
            Some(Wrong::IsAlwaysOn | Wrong::PeriodOutlivesTheSwitch)
        );
        if offset == ENABLE && is_kept {
            it.is_on = data & 1 == 1;
            it.is_stopping |=
                !it.is_on && it.wave.is_some() && self.wrong != Some(Wrong::IsAlwaysOn);
            return Some(());
        }
        if let (Some(Wrong::PointerIsLive), Some((which, 0))) = (self.wrong, of_a_sequence(offset))
        {
            let moved = data.wrapping_sub(it.sequences[which].pointer);
            it.part.address = it.part.address.wrapping_add(moved);
        }
        it.write(offset, data)?;
        if offset == DECODER && self.wrong == Some(Wrong::NewSpreadCountsAtOnce) && data & 3 == 0 {
            it.values = [it.values[0]; CHANNELS];
        }
        if it.is_on {
            for task in std::mem::take(&mut self.waiting) {
                self.start(task);
            }
        }
        Some(())
    }
}

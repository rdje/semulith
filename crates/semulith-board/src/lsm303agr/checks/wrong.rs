//! Sensors that each break one of the contract's obligations, for its negative checks.
//!
//! Most of them see a register in another way than the program wrote it: [`Odd::bends`] has these. The others change a set after it has
//! come, or a byte that a program reads.
use super::super::accelerometer::*;
use super::super::magnetometer as field;
use super::super::*;
use crate::two_wire::tests::Listens;

/// A sensor that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// It breaks `ADDRESS`.
    HalvesExchanged,
    /// It breaks `ADDRESS-OTHER`.
    AnswersEverybody,
    /// It breaks `ANSWER`.
    AnswersTheFirstByteOnly,
    /// It breaks `PLACE`.
    PlaceHasEightBits,
    /// It breaks `PLACE-GOES-ON`.
    PlaceNeverGoesOn,
    /// It breaks `PLACE-STAYS`.
    PlaceAlwaysGoesOn,
    /// It breaks `READ`.
    ReadsFromTheStart,
    /// It breaks `READ-ALONE`.
    ReadAloneGivesNothing,
    /// It breaks `OTHER-HALF`.
    BothAddressesReachAll,
    /// It breaks `RESERVED`.
    ReservedKeepsAByte,
    /// It breaks `READ-ONLY`.
    IdentityCanBeWritten,
    /// It breaks `ABSENT-BITS`.
    KeepsAbsentBits,
    /// It breaks `DEFAULTS`.
    BeginsAtOnce,
    /// It breaks `IDENTITY`.
    IdentitiesExchanged,
    /// It breaks `RATE`.
    RatesAreDoubled,
    /// It breaks `RATE-FAST`.
    FastRatesAreEqual,
    /// It breaks `RATE-OTHER`.
    OtherRatesWork,
    /// It breaks `OFF`.
    NeverRests,
    /// It breaks `MODE`.
    AlwaysTwelveBits,
    /// It breaks `MODE-BOTH`.
    BothBitsMeanTwelve,
    /// It breaks `START`.
    StartsAtOnce,
    /// It breaks `CHANGE`.
    ChangesAtOnce,
    /// It breaks `FIRST-SET`.
    FirstSetAPeriodLater,
    /// It breaks `CHANGE-RATE`.
    OldPeriodEndsFirst,
    /// It breaks `SCALE`.
    WidestIsSixteen,
    /// It breaks `ROUNDING`.
    RoundsToTheNearest,
    /// It breaks `OVERLOAD`.
    WrapsAround,
    /// It breaks `AXIS-OFF`.
    OffDirectionsGoOn,
    /// It breaks `BYTES`.
    UpperByteFirst,
    /// It breaks `BYTES-TURNED`.
    TurnsWithFewerBits,
    /// It breaks `STATUS`.
    NewsForAllOnly,
    /// It breaks `STATUS-LOST`.
    NothingIsLost,
    /// It breaks `STATUS-READ`.
    StatusClearsItself,
    /// It breaks `WHOLE`.
    BlockIsIgnored,
    /// It breaks `WHOLE-NOT`.
    AlwaysWaits,
    /// It breaks `SELF-TEST`.
    SelfTestDoesNothing,
    /// It breaks `TEMPERATURE`.
    TemperatureInHalves,
    /// It breaks `TEMPERATURE-ZERO`.
    ZeroIsFreezing,
    /// It breaks `TEMPERATURE-STATUS`.
    TemperatureIsNoNews,
    /// It breaks `COUNTER`.
    CounterCountsSets,
    /// It breaks `BOOT`.
    BootStays,
    /// It breaks `FILTER`.
    FilterTakesAll,
    /// It breaks `CLICK`.
    EverySetClicks,
    /// It breaks `SLEEP`.
    SleepsWhenStill,
    /// It breaks `BUFFER`.
    FullBufferGoesOn,
    /// It breaks `BUFFER-OFF`.
    BufferIsNeverEmptied,
    /// It breaks `BUFFER-STREAM`.
    FullStreamStops,
    /// It breaks `BUFFER-TRIGGER`.
    TriggerIsIgnored,
    /// It breaks `BUFFER-READ`.
    NewestSetFirst,
    /// It breaks `BUFFER-NEXT`.
    SetEndsWithItsFirstByte,
    /// It breaks `BUFFER-ROUND`.
    TransferRunsOut,
    /// It breaks `BUFFER-COUNT`.
    CountsFromZero,
    /// It breaks `BUFFER-COUNT-FULL`.
    FullCountIsZero,
    /// It breaks `WATERMARK`.
    WatermarkIsReached,
    /// It breaks `BUFFER-EMPTY`.
    EmptyBufferGivesZeros,
    /// It breaks `WATCH`.
    EventsAreExchanged,
    /// It breaks `WATCH-SIGN`.
    NegativeIsNeverAbove,
    /// It breaks `WATCH-ALL`.
    OneIsEnough,
    /// It breaks `WATCH-STEP`.
    ThresholdHasOneStep,
    /// It breaks `WATCH-DURATION`.
    DurationIsIgnored,
    /// It breaks `WATCH-POSITION`.
    PositionHasNoSign,
    /// It breaks `WATCH-MOVEMENT`.
    MovementLasts,
    /// It breaks `WATCH-FLAT`.
    FlatHasSixDirections,
    /// It breaks `WATCH-KEPT`.
    NothingIsKept,
    /// It breaks `WATCH-SOURCE`.
    SourceShowsAll,
    /// It breaks `PIN-1`.
    FirstPinIsSilent,
    /// It breaks `PIN-2`.
    SecondPinFollowsTheFirst,
    /// It breaks `PIN-SENSE`.
    PinsAreAlwaysHighActive,
    /// It breaks `PIN-READY`.
    SecondReadyIsNothing,
    /// It breaks `FIELD-MODE`.
    SingleGoesOn,
    /// It breaks `FIELD-RATE`.
    FieldRatesReversed,
    /// It breaks `FIELD-START`.
    FieldStartsAtOnce,
    /// It breaks `FIELD-SCALE`.
    FieldInThousandths,
    /// It breaks `FIELD-OFFSET`.
    OffsetIsAdded,
    /// It breaks `FIELD-BYTES`.
    FieldNeverTurns,
    /// It breaks `FIELD-FORGET`.
    ForgetsNothing,
    /// It breaks `FIELD-DEAF`.
    NeverDeaf,
    /// It breaks `FIELD-WATCH`.
    FieldSignsExchanged,
    /// It breaks `FIELD-WATCH-OFFSET`.
    ComparesTheRest,
    /// It breaks `FIELD-WATCH-KEPT`.
    FieldKeepsNothing,
    /// It breaks `FIELD-WATCH-SENSE`.
    FieldSenseIsFixed,
    /// It breaks `FIELD-OVERFLOW`.
    OverflowIsSilent,
    /// It breaks `FIELD-PIN`.
    FieldPinIsSilent,
    /// It breaks `FIELD-PIN-OFF`.
    FieldPinIsZero,
    /// It breaks `FIELD-QUALITY`.
    FilterHalvesTheField,
}
use Wrong::*;

/// The registers of both halves, as one of the wrong sensors has them.
pub struct Inner {
    pub halves: Halves,
    wrong: Option<Wrong>,
    /// A write has named a register for the next read.
    was_named: bool,
    /// What was written to a reserved register.
    reserved: u8,
}

/// The sensor of an examination.
pub struct Odd {
    wires: Target,
    pub inner: Inner,
    pub around: Surroundings,
}

impl Inner {
    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    /// A register as it is.
    pub fn at(&self, place: u8) -> u8 {
        match place {
            0..=0x3F => self.halves.accelerometer.registers[usize::from(place)],
            _ => self.halves.magnetometer.registers[usize::from(place) - 0x40],
        }
    }

    fn put(&mut self, place: u8, byte: u8) {
        match place {
            0..=0x3F => self.halves.accelerometer.registers[usize::from(place)] = byte,
            _ => self.halves.magnetometer.registers[usize::from(place) - 0x40] = byte,
        }
    }

    /// The registers that this sensor takes for something else, with what it takes them for.
    fn bends(&self) -> Vec<(u8, u8)> {
        let Some(wrong) = self.wrong else {
            return Vec::new();
        };
        let clear = |place: u8, bits: u8| vec![(place, self.at(place) & !bits)];
        let set = |place: u8, bits: u8| vec![(place, self.at(place) | bits)];
        let both = |bend: &dyn Fn(u8) -> u8| {
            [WATCH, WATCH + 4]
                .map(|place| (place, bend(self.at(place))))
                .to_vec()
        };
        let mode = |from: u8, to: u8| {
            let now = self.at(BUFFER_CONTROL);
            let new = if now >> 6 == from {
                now & 0x3F | to << 6
            } else {
                now
            };
            vec![(BUFFER_CONTROL, new)]
        };
        let kind = |from: u8, to: u8| {
            both(&|now| {
                if now >> 6 == from {
                    now & 0x3F | to << 6
                } else {
                    now
                }
            })
        };
        let rate = |is_odd: fn(u8) -> bool| {
            let now = self.at(CONTROL1);
            vec![(
                CONTROL1,
                if is_odd(now >> 4) {
                    now & 0xF | 0x50
                } else {
                    now
                },
            )]
        };
        match wrong {
            NeverRests => rate(|code| code == 0),
            OtherRatesWork => rate(|code| code > 9),
            BlockIsIgnored => [clear(CONTROL4, 0x80), clear(field::CONFIG_C, 0x10)].concat(),
            AlwaysWaits => set(CONTROL4, 0x80),
            FullBufferGoesOn => mode(1, 2),
            FullStreamStops => mode(2, 1),
            TriggerIsIgnored => mode(3, 2),
            EventsAreExchanged => both(&|now| now & 0xC0 | (now & 0x15) << 1 | (now & 0x2A) >> 1),
            OneIsEnough => kind(2, 0),
            PositionHasNoSign => kind(3, 0),
            MovementLasts => kind(1, 3),
            ThresholdHasOneStep => {
                let step = [1, 2, 4, 12][usize::from(self.at(CONTROL4) >> 4 & 3)];
                [WATCH + 2, WATCH + 6]
                    .map(|place| (place, self.at(place) / step))
                    .to_vec()
            }
            DurationIsIgnored => vec![(WATCH + 3, 0), (WATCH + 7, 0)],
            FlatHasSixDirections => clear(CONTROL5, 5),
            NothingIsKept => clear(CONTROL5, 0xA),
            PinsAreAlwaysHighActive => clear(CONTROL6, 2),
            SecondReadyIsNothing => clear(CONTROL3, 8),
            OffsetIsAdded => (0..3)
                .flat_map(|axis| {
                    let place = field::OFFSET + 2 * axis;
                    let offset = i16::from_le_bytes([self.at(place), self.at(place + 1)]);
                    let [low, high] = offset.wrapping_neg().to_le_bytes();
                    [(place, low), (place + 1, high)]
                })
                .collect(),
            FieldNeverTurns => clear(field::CONFIG_C, 8),
            ComparesTheRest => set(field::CONFIG_B, 8),
            FieldKeepsNothing => clear(field::INTERRUPT_CONTROL, 2),
            FieldSenseIsFixed => set(field::INTERRUPT_CONTROL, 4),
            _ => Vec::new(),
        }
    }

    /// Something happens while the registers are as this sensor takes them.
    fn bent<T>(&mut self, act: impl FnOnce(&mut Self) -> T) -> T {
        let bends = self.bends();
        let before: Vec<_> = bends.iter().map(|(at, _)| (*at, self.at(*at))).collect();
        bends.iter().for_each(|(at, byte)| self.put(*at, *byte));
        let answer = act(self);
        before.iter().for_each(|(at, byte)| self.put(*at, *byte));
        answer
    }

    /// The value of a direction in a set of acceleration, as this sensor has it.
    fn value(&self, axis: usize, around: &Surroundings) -> i16 {
        let model = &self.halves.accelerometer;
        let control = self.at(CONTROL4);
        let own = [0, 400, -400, 0][usize::from(control >> 1 & 3)];
        let own = if self.is(SelfTestDoesNothing) { 0 } else { own };
        let wide = if self.is(WidestIsSixteen) {
            16_000
        } else {
            24_000
        };
        let range = [2000, 4000, 8000, wide][usize::from(control >> 4 & 3)];
        let has_both = control & 8 != 0 && self.at(CONTROL1) & 8 != 0;
        let bits = match model.mode() {
            _ if self.is(AlwaysTwelveBits) || self.is(BothBitsMeanTwelve) && has_both => 12,
            Mode::Low => 8,
            Mode::Normal => 10,
            Mode::High => 12,
        };
        let steps = (around.acceleration[axis] + own) * 0x8000;
        let half = if self.is(RoundsToTheNearest) {
            1 << (15 - bits)
        } else {
            0
        };
        let steps = steps.div_euclid(range) + half;
        let steps = if self.is(WrapsAround) {
            steps as i16
        } else {
            steps.clamp(-0x8000, 0x7FFF) as i16
        };
        steps & -1 << (16 - bits)
    }

    /// The model has just taken a set of acceleration.
    fn has_measured(&mut self, around: &Surroundings) {
        let values = std::array::from_fn(|axis| self.value(axis, around));
        let is_on = self.at(CONTROL1);
        let half = &mut self.halves.accelerometer;
        let (rate, mode) = (half.rate(), half.mode());
        let left = &mut half.left;
        match self.wrong {
            Some(RatesAreDoubled) => *left /= 2,
            Some(FastRatesAreEqual) if rate == 5376 && mode == Mode::Low => *left *= 4,
            Some(SleepsWhenStill) if half.registers[0x3E] != 0 => *left = SECOND / 10 * rate,
            Some(TemperatureInHalves) => half.temperature *= 2,
            Some(ZeroIsFreezing) => half.temperature = (around.temperature / 4) as i8,
            Some(TemperatureIsNoNews) => half.temperature_state = 0,
            Some(CounterCountsSets) => half.registers[0x0E] += 1,
            Some(EverySetClicks) if half.registers[0x38] != 0 => half.registers[0x39] = 0x40,
            Some(FilterTakesAll) if half.registers[0x21] & 8 != 0 => half.axes.values = [0; 3],
            Some(OffDirectionsGoOn) => half.axes.values = values,
            Some(
                AlwaysTwelveBits | BothBitsMeanTwelve | WidestIsSixteen | RoundsToTheNearest
                | WrapsAround | SelfTestDoesNothing,
            ) if is_on & 7 == 7 => half.axes.values = values,
            Some(NegativeIsNeverAbove) => {
                for (axis, value) in values.into_iter().enumerate() {
                    if value < 0 {
                        half.watches[0].source &= !(2 << (2 * axis));
                    }
                }
                if half.watches[0].source & 0x3F == 0 {
                    half.watches[0].source = 0;
                }
            }
            _ => {}
        }
    }

    /// The model has just taken a set of the field.
    fn has_measured_the_field(&mut self) {
        let half = &mut self.halves.magnetometer;
        let config = &mut half.registers[0x20];
        match self.wrong {
            Some(SingleGoesOn) if *config & 3 == 3 => {
                *config &= !2;
                half.left = Some(SECOND / 10);
            }
            Some(FieldRatesReversed) if *config & 3 == 0 => {
                half.left = Some(SECOND / [100, 50, 20, 10][usize::from(*config >> 2 & 3)]);
            }
            Some(FilterHalvesTheField) if half.registers[0x21] & 1 != 0 => {
                half.axes.values = half.axes.values.map(|value| value / 2);
            }
            _ => {}
        }
    }

    fn passes(&mut self, picoseconds: u64, around: &Surroundings) {
        let mut felt = *around;
        if self.is(FieldInThousandths) {
            felt.field = felt.field.map(|field| field * 3 / 2);
        }
        let half = &mut self.halves.accelerometer;
        let is_due = picoseconds * half.rate() >= half.left;
        half.passes(picoseconds, &felt);
        if is_due {
            self.has_measured(&felt);
        }
        let half = &mut self.halves.magnetometer;
        let is_due = half.left.is_some_and(|left| picoseconds >= left);
        half.passes(picoseconds, &felt);
        if is_due {
            self.has_measured_the_field();
        }
    }

    /// A program has written a register of the rate or of the mode.
    fn has_started(&mut self, left: u64, rate: u64, mode: Mode) {
        let half = &mut self.halves.accelerometer;
        let (new, now) = (half.rate(), half.mode());
        match self.wrong {
            Some(NeverRests) if rate != 0 && new == 0 => half.left = left,
            Some(OtherRatesWork) if half.registers[0x20] >> 4 > 9 => half.left = SECOND,
            Some(StartsAtOnce) if rate == 0 && new != 0 => half.left = 1,
            Some(FirstSetAPeriodLater) if rate == 0 && new != 0 => half.left += SECOND,
            Some(ChangesAtOnce) if rate != 0 && mode != now => half.left = 1,
            Some(OldPeriodEndsFirst) if rate != 0 && new != 0 && mode == now && rate != new => {
                half.left = left / rate * new;
            }
            _ => {}
        }
    }

    fn pins(&mut self) -> ([bool; 2], Option<bool>) {
        self.bent(|inner| {
            let mut pins = inner.halves.accelerometer.interrupts();
            let mut third = inner.halves.magnetometer.pin();
            match inner.wrong {
                Some(FirstPinIsSilent) => pins[0] = false,
                Some(SecondPinFollowsTheFirst) => pins[1] = pins[0],
                Some(FieldPinIsSilent) => third = third.map(|_| false),
                Some(FieldPinIsZero) => third = third.or(Some(false)),
                _ => {}
            }
            (pins, third)
        })
    }

    /// The events of a generator, enabled or not.
    fn events(&self, n: usize) -> u8 {
        let half = &self.halves.accelerometer;
        let threshold = i32::from(half.registers[usize::from(WATCH) + 4 * n + 2]) * 16 * 0x8000;
        let values = half.axes.values.map(|value| i32::from(value).abs() * 2000);
        (0..3).fold(0, |all, axis| {
            let (low, high) = (values[axis] < threshold, values[axis] > threshold);
            all | (u8::from(high) << 1 | u8::from(low)) << (2 * axis)
        })
    }
}

impl Registers for Inner {
    fn is_called(&mut self, address: u8, is_read: bool) -> bool {
        let address = match (self.wrong, address) {
            (Some(HalvesExchanged), ACCELERATION) => FIELD,
            (Some(HalvesExchanged), FIELD) => ACCELERATION,
            _ => address,
        };
        let answers = self.halves.is_called(address, is_read);
        if is_read {
            match self.wrong {
                Some(ReadsFromTheStart) => self.halves.place = 0,
                Some(ReadAloneGivesNothing) if !self.was_named => self.halves.place = 0,
                _ => {}
            }
            self.was_named = false;
        }
        answers || self.is(AnswersEverybody) || self.is(NeverDeaf) && address == FIELD
    }

    fn takes(&mut self, byte: u8) -> bool {
        let is_name = self.halves.names;
        let place = self.halves.place;
        if !is_name && self.is(BothAddressesReachAll) {
            self.halves.is_field = place >= 0x40;
        }
        let half = &self.halves.accelerometer;
        let (left, rate, mode) = (half.left, half.rate(), half.mode());
        let kept = half.buffer.clone();
        let forgets = place == field::CONFIG_A && self.halves.is_field;
        let mut given = byte;
        if self.is(ForgetsNothing) && forgets && !is_name {
            given &= !0x20;
        }
        let answers = self.halves.takes(given);
        if is_name {
            self.was_named = true;
            match self.wrong {
                // No register has such a number.
                Some(PlaceHasEightBits) if byte > 0x7F => self.halves.place = 0,
                Some(PlaceNeverGoesOn) => self.halves.goes_on = false,
                Some(PlaceAlwaysGoesOn) => self.halves.goes_on = true,
                _ => {}
            }
            return answers;
        }
        match (self.wrong, place) {
            (Some(ReservedKeepsAByte), 0x1E) => self.reserved = byte,
            (Some(IdentityCanBeWritten), WHO) => self.put(WHO, byte),
            (Some(KeepsAbsentBits), TEMPERATURE_CONTROL | CONTROL3 | 0x32) => self.put(place, byte),
            (Some(BootStays), CONTROL5) => self.put(place, byte),
            (Some(BufferIsNeverEmptied), BUFFER_CONTROL) => {
                self.halves.accelerometer.buffer = kept;
            }
            (Some(FieldStartsAtOnce), field::CONFIG_A) if byte & 2 == 0 => {
                self.halves.magnetometer.left = Some(1);
            }
            (_, CONTROL1 | CONTROL4) => self.has_started(left, rate, mode),
            _ => {}
        }
        answers && !self.is(AnswersTheFirstByteOnly)
    }

    fn gives(&mut self) -> u8 {
        let place = self.halves.place;
        if self.is(BothAddressesReachAll) {
            self.halves.is_field = place >= 0x40;
        }
        let is_bent = self.bends().iter().any(|(at, _)| *at == place);
        let half = &self.halves.accelerometer;
        let buffers = half.after(OUT_LAST) == OUT;
        let (count, values) = (half.buffer.len(), half.axes.values);
        let is_first = !self.halves.is_field;
        let newest = half.buffer.back().copied();
        if let (true, Some(set), true) = (is_first, newest, self.is(NewestSetFirst)) {
            self.halves.accelerometer.axes.values = set;
        }
        let byte = if is_bent {
            self.halves.gives()
        } else {
            self.bent(|inner| inner.halves.gives())
        };
        if !is_first {
            return match (self.wrong, place) {
                (Some(IdentitiesExchanged), field::WHO) => 0x33,
                (Some(NewsForAllOnly), field::STATUS) => byte & 0x88,
                (Some(NothingIsLost), field::STATUS) => byte & 0x0F,
                (Some(FieldSignsExchanged), field::INTERRUPT_SOURCE) => {
                    byte & 3 | (byte & 0xE0) >> 3 | (byte & 0x1C) << 3
                }
                (Some(OverflowIsSilent), field::INTERRUPT_SOURCE) => byte & !2,
                _ => byte,
            };
        }
        let turned = || {
            let at = usize::from(place - OUT);
            values[at / 2].to_be_bytes()[at % 2]
        };
        match (self.wrong, place) {
            (Some(IdentitiesExchanged), WHO) => 0x40,
            (Some(ReservedKeepsAByte), 0x1E) => self.reserved,
            (Some(NewsForAllOnly), STATUS) => byte & 0x88,
            (Some(NothingIsLost), STATUS) => byte & 0x0F,
            (Some(StatusClearsItself), STATUS) => {
                let axes = &mut self.halves.accelerometer.axes;
                (axes.fresh, axes.lost) = (0, 0);
                byte
            }
            (Some(UpperByteFirst), OUT..=OUT_LAST) => turned(),
            (Some(TurnsWithFewerBits), OUT..=OUT_LAST) if self.at(CONTROL4) & 0x40 != 0 => turned(),
            (Some(SetEndsWithItsFirstByte), OUT) if buffers && count > 1 => {
                let half = &mut self.halves.accelerometer;
                half.buffer.pop_front();
                half.axes.values = half.buffer[0];
                byte
            }
            (Some(TransferRunsOut), OUT_LAST) if self.halves.goes_on => {
                self.halves.place = OUT_LAST + 1;
                byte
            }
            (Some(CountsFromZero), BUFFER_STATE) if count > 0 => byte - 1,
            (Some(FullCountIsZero), BUFFER_STATE) if count == 32 => byte & 0xE0,
            (Some(WatermarkIsReached), BUFFER_STATE) => {
                let is_reached = count >= usize::from(self.at(BUFFER_CONTROL) & 0x1F);
                byte & 0x7F | u8::from(is_reached) << 7
            }
            (Some(EmptyBufferGivesZeros), OUT..=OUT_LAST) if buffers && count == 0 => 0,
            (Some(SourceShowsAll), 0x31) => byte | self.events(0),
            _ => byte,
        }
    }
}

impl Odd {
    pub fn new(wrong: Option<Wrong>, around: Surroundings) -> Self {
        let mut halves = Lsm303agr::new(around).halves;
        if wrong == Some(BeginsAtOnce) {
            halves.accelerometer.write(CONTROL1, 0x57);
        }
        Self {
            wires: Target::default(),
            inner: Inner {
                halves,
                wrong,
                was_named: false,
                reserved: 0,
            },
            around,
        }
    }

    /// Time goes on, in pieces that are shorter than any period.
    pub fn passes(&mut self, picoseconds: u64) {
        let mut left = picoseconds;
        while left > 0 {
            let piece = left.min(50_000_000);
            left -= piece;
            let around = self.around;
            self.inner.bent(|inner| inner.passes(piece, &around));
        }
    }

    /// The levels of the three pins.
    pub fn pins(&mut self) -> ([bool; 2], Option<bool>) {
        self.inner.pins()
    }
}

impl Listens for Odd {
    fn sees(&mut self, scl: bool, sda: bool) {
        self.wires.sees(scl, sda, &mut self.inner);
    }

    fn sda(&self) -> bool {
        self.wires.sda()
    }
}

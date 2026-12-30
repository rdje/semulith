//! Controllers that each break one rule of the contract, so that every check is seen to refuse one.
use super::*;
use crate::rp2040_bus::tests::{Bent, Shape};
use std::ops::{Deref, DerefMut};

/// Which rule is broken.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// One of the bus.
    Bus(Fault),
    /// `EP_ABORT` and `INT_EP_CTRL` have changed places.
    RegistersExchanged,
    /// A narrow store to the memory writes the whole word.
    MemoryTakesWords,
    /// The memory has zeros when power is applied.
    MemoryStartsEmpty,
    /// The two resistors have the value 0 after a reset.
    TrimIsZero,
    /// The controller hears its host though a program has not turned it on.
    HearsWhileOff,
    /// The resistor is always on.
    PullsAlways,
    /// It is off while `TRANSCEIVER_PD` is set.
    PowerDownLetsGo,
    /// The signals of the pins count, whatever `USB_PWR` says.
    OverrideIsIgnored,
    /// The controller works without the supply of a cable.
    WorksWithoutPower,
    /// Without `SOFTCON` it does not.
    SoftconIsNeeded,
    /// A bus reset is not told.
    ResetIsSilent,
    /// A bus reset counts from its first moment on.
    ResetsAtOnce,
    /// A bus reset takes the address away.
    ResetClearsTheAddress,
    /// The controller is connected as soon as a bus reset begins.
    ConnectsWithTheReset,
    /// It is not told that the state has changed.
    ConnectionIsSilent,
    /// A write to `CONNECTED` disconnects.
    WriteDisconnects,
    /// The bus is never suspended.
    NeverSuspends,
    /// It is suspended after 1 ms.
    SuspendsSooner,
    /// Only the signal of a host wakes the device, and no packet.
    PacketDoesNotResume,
    /// The device does not wake its host.
    NeverWakes,
    /// It does so for 10 ms.
    WakesForTen,
    /// It does so while the bus is awake.
    WakesAwake,
    /// The codes for rest and for the signal to wake up have changed places.
    LinesExchanged,
    /// The number of the frame is counted here.
    FrameIsCounted,
    /// A read of the number leaves the cause.
    FrameStays,
    /// The device answers whoever is asked.
    AnswersForAll,
    /// A bit takes two cycles.
    BitIsShorter,
    /// An answer begins with the end of the packet.
    AnswersAtOnce,
    /// Each byte of ones takes a bit more.
    StuffingTakesTime,
    /// A setup packet needs a buffer like any other.
    SetupNeedsABuffer,
    /// It leaves the permissions to refuse.
    SetupKeepsTheArms,
    /// Its data may be of either kind.
    OddSetupIsFine,
    /// Data of the wrong kind is acknowledged there too.
    OddSetupIsAcknowledged,
    /// A setup packet for any endpoint is taken.
    SetupForEach,
    /// It takes the buffers of endpoint 0 back.
    SetupClearsTheBuffers,
    /// The host is given the whole buffer, however much is in it.
    SendsTheWholeBuffer,
    /// It is not told that there is nothing for it.
    SilentWithoutABuffer,
    /// A buffer is done as soon as it has been sent.
    DoneWithoutTheAnswer,
    /// The word of a buffer keeps all bits but the one that hands it over.
    WordKeepsItsBits,
    /// It is not told that the host has not answered.
    TimeoutIsSilent,
    /// The device gives up after 8 bits.
    GivesUpSooner,
    /// Another packet is as good as an answer.
    OtherPacketIsFine,
    /// The word says how long the buffer was, and not how much came.
    LengthIsTheGivenOne,
    /// The host is not told that there is no room.
    SilentWithoutRoom,
    /// Data of either kind is stored.
    OddDataIsStored,
    /// Data of the wrong kind has no answer.
    OddDataIsNotAcknowledged,
    /// The kind is looked at before the room.
    KindComesFirst,
    /// An endpoint that refuses only puts the host off.
    StallIsNak,
    /// It refuses data only if it has a buffer for it.
    StallNeedsABuffer,
    /// Endpoint 0 needs no second bit for it.
    StallNeedsNoArm,
    /// It is always told that an endpoint has put the host off.
    TellsAlways,
    /// An endpoint works though it is not enabled.
    WorksWhileDisabled,
    /// One that is not enabled puts the host off.
    DisabledIsNak,
    /// The lowest bits of the place of a buffer count.
    LowBitsCount,
    /// The first of two buffers comes each time.
    SecondNeverComes,
    /// Endpoint 0 never has two.
    ZeroIsSingle,
    /// The second buffer is always 64 bytes away.
    SecondIsAlwaysNear,
    /// The bit that goes back to the first buffer does nothing.
    SelectStays,
    /// The program is told of each buffer, asked or not.
    DoneAlways,
    /// It is told of the first of two buffers as well.
    TellsForEach,
    /// It is not told which of the two it was.
    WhichIsZero,
    /// The register for that keeps the last answer.
    WhichStays,
    /// The second buffer that is done meanwhile is lost.
    SecondIsLost,
    /// With both bits set only every two buffers interrupt.
    TwoComesFirst,
    /// A buffer that is done twice is told twice.
    DoneTwiceIsTwo,
    /// It is not told that the last buffer is done.
    LastIsIgnored,
    /// An isochronous endpoint waits for an answer.
    IsochronousWaits,
    /// It looks at the kind of its data.
    IsochronousChecks,
    /// It puts the host off.
    IsochronousRefuses,
    /// `EP_ABORT` does nothing.
    AbortIsIgnored,
    /// An endpoint has stopped at once, even with a packet under way.
    AbortIsAlwaysDone,
    /// An isochronous endpoint that is told to stop puts the host off.
    AbortIsHeard,
    /// It takes the next packet to stop.
    AbortNeedsAPacket,
    /// What does not fit is cut off.
    TooLongIsCut,
    /// Behind the end of the memory are zeros.
    BeyondIsZero,
    /// The two errors have changed places.
    ErrorsExchanged,
    /// A packet that nobody can read is too fast as well.
    OverflowIsSet,
    /// Two causes have changed places.
    CausesExchanged,
    /// What is made to interrupt needs the mask as well.
    ForceNeedsTheMask,
    /// A write clears all that has happened.
    WriteClearsAll,
    /// The bits that clear themselves stay.
    EventsStay,
    /// A buffer that is handed over together with its length has the old one.
    HandoverIsLate,
    /// Of the setup packets every other one is not told.
    LosesEveryOther,
    /// The register for the wires turns the resistor on.
    DirectPulls,
    /// `SIM_TIMING` makes the times shorter.
    SimulationIsFaster,
    /// A host has done its transaction at once.
    HostIsDone,
}

/// The controller behind the bus.
pub type Port = Bent<Odd>;

/// The model with one rule broken, and the host at the other end.
pub struct Odd {
    usb: Usb,
    wrong: Option<Wrong>,
    pub host: Script,
    /// What else a broken rule has to remember.
    kept: u32,
}

const SHAPE_OF_THE_BUS: Shape = Shape {
    plain: (EP_ABORT, u32::MAX),
    written: &[
        (ADDR_ENDP, DEVICE),
        (ADDR_ENDP1, POLLED),
        (0x20, POLLED),
        (ADDR_ENDP15, POLLED),
        (MAIN_CTRL, MAIN),
        (INT_EP_CTRL, POLLS),
        (EP_STALL_ARM, ARMS),
        (NAK_POLL, PAUSES),
        (USB_MUXING, MUXING),
        (USB_PWR, POWER),
        (USBPHY_DIRECT, DIRECT),
        (USBPHY_DIRECT_OVERRIDE, OVERRIDE),
        (USBPHY_TRIM, TRIM),
        (INTE, CAUSES),
        (INTF, CAUSES),
    ],
    gaps: &[0x88, 0x9C, 0xFFC],
    read_only: &[
        (SOF_RD, u32::MAX),
        (SIE_STATUS, 0x40D),
        (BUFF_CPU_SHOULD_HANDLE, u32::MAX),
        (USBPHY_DIRECT, 0x7F_0000),
        (INTR, u32::MAX),
        (INTS, u32::MAX),
    ],
};

impl Port {
    pub fn started(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let mut odd = Odd {
            usb: Usb::new(),
            wrong,
            host: Script::default(),
            kept: 0,
        };
        if wrong == Some(Wrong::MemoryStartsEmpty) {
            odd.usb.memory.fill(0);
        }
        odd.is_reset();
        Self::new(odd, SHAPE_OF_THE_BUS, fault)
    }
}

impl Deref for Odd {
    type Target = Usb;
    fn deref(&self) -> &Usb {
        &self.usb
    }
}

impl DerefMut for Odd {
    fn deref_mut(&mut self) -> &mut Usb {
        &mut self.usb
    }
}

/// What a broken rule changes of the registers while the controller works, and what they were.
struct Bends {
    main: u32,
    sie: u32,
    muxing: u32,
    power: u32,
    arms: u32,
    abort: u32,
}

impl Odd {
    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    fn is_reset(&mut self) {
        if self.is(Wrong::TrimIsZero) {
            self.usb.trim = 0;
        }
    }

    pub fn reset(&mut self) {
        self.usb.reset();
        self.is_reset();
    }

    fn bend(&mut self) -> Bends {
        let usb = &mut self.usb;
        let Usb {
            main,
            sie,
            muxing,
            power,
            arms,
            abort,
            ..
        } = *usb;
        match self.wrong {
            Some(Wrong::HearsWhileOff) => usb.main = 1,
            Some(Wrong::PullsAlways) => usb.sie |= PULLUP_EN,
            Some(Wrong::PowerDownLetsGo) if sie & TRANSCEIVER_PD != 0 => usb.sie &= !PULLUP_EN,
            Some(Wrong::OverrideIsIgnored) => usb.power = 0,
            Some(Wrong::WorksWithoutPower) => usb.power |= 0xC,
            Some(Wrong::SoftconIsNeeded) if muxing & 8 == 0 => usb.muxing = 0,
            Some(Wrong::StallNeedsNoArm) => usb.arms = 3,
            Some(Wrong::AbortIsIgnored) => usb.abort = 0,
            Some(Wrong::ZeroIsSingle) => usb.sie &= !(1 << 30),
            Some(Wrong::DirectPulls) if usb.direct & usb.overrides >> 1 & 2 != 0 => {
                usb.sie |= PULLUP_EN
            }
            _ => {}
        }
        Bends {
            main,
            sie,
            muxing,
            power,
            arms,
            abort,
        }
    }

    fn unbend(&mut self, bends: &Bends, arms: u32) {
        let usb = &mut self.usb;
        (usb.main, usb.sie, usb.muxing) = (bends.main, bends.sie, bends.muxing);
        (usb.power, usb.abort) = (bends.power, bends.abort);
        // A setup packet clears them: only what was bent goes back.
        usb.arms = if usb.arms == arms {
            bends.arms
        } else {
            usb.arms
        };
    }

    pub fn pull(&self) -> Pull {
        self.usb.pull()
    }

    pub fn gives_power(&self) -> bool {
        if self.is(Wrong::OverrideIsIgnored) {
            return self.usb.sie & VBUS_EN != 0;
        }
        self.usb.gives_power()
    }

    pub fn is_requested(&self) -> bool {
        self.interrupts() != 0
    }

    fn interrupts(&self) -> u32 {
        let Usb {
            enabled, forced, ..
        } = self.usb;
        if self.is(Wrong::ForceNeedsTheMask) {
            return (self.causes() | forced) & enabled;
        }
        self.causes() & enabled | forced
    }

    fn causes(&self) -> u32 {
        let causes = self.usb.causes();
        if self.is(Wrong::CausesExchanged) {
            return causes & !(3 << 5) | (causes >> 1 & 1 << 5) | (causes << 1 & 1 << 6);
        }
        causes
    }

    /// Let a cycle pass.
    pub fn cycle(&mut self) {
        self.is_to_begin();
        let is_near = self.usb.left <= 2 || !matches!(self.usb.phase, Phase::Rests);
        let before = is_near.then(|| self.usb.clone());
        let bends = self.bend();
        let arms = self.usb.arms;
        let memory = self.bends_the_memory();
        let cycles = if self.is(Wrong::BitIsShorter) { 2 } else { 1 };
        self.usb.advance(cycles, &mut self.host);
        if let Some((at, word)) = memory {
            if self.usb.word(at) == word | ENABLE {
                self.usb.memory[at..at + 4].copy_from_slice(&word.to_le_bytes());
            }
        }
        self.unbend(&bends, arms);
        self.has_passed();
        if let Some(before) = before {
            self.has_heard(&before);
        }
    }

    /// The word of endpoint 1 for the host is another one while the controller works.
    fn bends_the_memory(&mut self) -> Option<(usize, u32)> {
        let at = 4 * IN_1;
        let word = self.usb.word(at);
        if !self.is(Wrong::WorksWhileDisabled) || word & ENABLE != 0 {
            return None;
        }
        self.usb.memory[at..at + 4].copy_from_slice(&(word | ENABLE).to_le_bytes());
        Some((at, word))
    }

    /// What a broken rule changes before a cycle.
    fn is_to_begin(&mut self) {
        let usb = &mut self.usb;
        // The last cycle of a packet: what it says can still be another thing.
        let is_last = usb.left == 1;
        let waits = usb.waits;
        match (self.wrong, &mut usb.phase) {
            (Some(Wrong::ResetsAtOnce), Phase::Resets) => usb.low = usb.low.max(RESETS_AFTER - 1),
            (Some(Wrong::SuspendsSooner), Phase::Rests) if usb.rest >= MILLISECOND => {
                usb.rest = usb.rest.max(SUSPENDS_AFTER);
            }
            (Some(Wrong::SimulationIsFaster), Phase::Rests)
                if usb.main >> 31 != 0 && usb.rest >= 3_000 =>
            {
                usb.rest = usb.rest.max(SUSPENDS_AFTER);
            }
            (Some(Wrong::GivesUpSooner), Phase::Rests) if usb.rest >= 8 * BIT => {
                usb.rest = usb.rest.max(PATIENCE)
            }
            (
                Some(Wrong::AnswersForAll),
                Phase::Hears(Packet::In(to) | Packet::Out(to) | Packet::Setup(to)),
            ) => {
                to.address = (usb.addresses[0] & 0x7F) as u8;
            }
            (Some(Wrong::FrameIsCounted), Phase::Hears(Packet::Frame(number))) if is_last => {
                *number = usb.frame as u16 + 1;
            }
            (Some(Wrong::SetupForEach), Phase::Hears(Packet::Setup(to))) => to.endpoint = 0,
            (Some(Wrong::OddSetupIsFine), Phase::Hears(Packet::Data(is_odd, _)))
                if waits == Waits::ForSetup =>
            {
                *is_odd = false;
            }
            (Some(Wrong::SetupNeedsABuffer), Phase::Hears(Packet::Data(..)))
                if is_last
                    && waits == Waits::ForSetup
                    && usb.memory[BUFFER_CONTROL + 5] & 4 == 0 =>
            {
                usb.waits = Waits::ForNothing;
            }
            (Some(Wrong::OtherPacketIsFine), Phase::Hears(packet))
                if is_last && *packet != Packet::Ack =>
            {
                if let Waits::ForAck(used) = waits {
                    usb.waits = Waits::ForNothing;
                    usb.status |= ACK_REC;
                    usb.is_used(used);
                }
            }
            (Some(Wrong::ErrorsExchanged), Phase::Hears(Packet::Broken(damage))) if is_last => {
                *damage = if *damage == Damage::Checksum {
                    Damage::Stuffing
                } else {
                    Damage::Checksum
                };
            }
            _ => {}
        }
        if let (Waits::ForData(line), Phase::Hears(Packet::Data(..)), true) =
            (waits, &self.usb.phase, is_last)
        {
            self.is_to_take(line);
        }
    }

    /// The last moment before data for a line is stored.
    fn is_to_take(&mut self, line: usize) {
        let usb = &mut self.usb;
        let at = BUFFER_CONTROL + 4 * line;
        let half = usb.word(at) & 0xFFFF;
        let is_there = half & (AVAILABLE | FULL) == AVAILABLE;
        let is_isochronous = usb.control(line) >> KIND & 3 == ISOCHRONOUS;
        let Phase::Hears(Packet::Data(is_odd, bytes)) = &mut usb.phase else {
            return;
        };
        let is_wrong = *is_odd != (half & IS_ODD != 0);
        match self.wrong {
            Some(Wrong::OddDataIsStored) => *is_odd = half & IS_ODD != 0,
            Some(Wrong::KindComesFirst) if is_wrong && !is_there => usb.status |= DATA_SEQ_ERROR,
            Some(Wrong::StallNeedsABuffer) if half & STALL != 0 && !is_there => {
                usb.memory[at + 1] &= !((STALL >> 8) as u8);
            }
            Some(Wrong::TooLongIsCut) => bytes.truncate((half & LENGTH) as usize),
            Some(Wrong::IsochronousChecks) if is_isochronous && is_wrong => {
                usb.status |= DATA_SEQ_ERROR;
                usb.waits = Waits::ForNothing;
            }
            _ => {}
        }
        self.kept = half & LENGTH;
    }

    /// What a broken rule changes after each cycle.
    fn has_passed(&mut self) {
        let usb = &mut self.usb;
        match self.wrong {
            Some(Wrong::ResetIsSilent) => usb.status &= !BUS_RESET,
            Some(Wrong::ResetClearsTheAddress) if usb.link == Link::Resets => usb.addresses[0] = 0,
            Some(Wrong::ConnectsWithTheReset) if usb.link == Link::Resets => {
                usb.goes_to(Link::Connected)
            }
            Some(Wrong::ConnectionIsSilent) => usb.changes &= !DEV_CONN_DIS,
            Some(Wrong::NeverSuspends) => {
                usb.is_suspended = false;
                usb.changes &= !DEV_SUSPEND;
            }
            Some(Wrong::NeverWakes) => usb.wakes = 0,
            Some(Wrong::TimeoutIsSilent) => usb.status &= !RX_TIMEOUT,
            Some(Wrong::SecondNeverComes) => usb.selects = 0,
            Some(Wrong::LastIsIgnored) => usb.status &= !TRANS_COMPLETE,
            Some(Wrong::SecondIsLost) => usb.both = 0,
            Some(Wrong::HostIsDone) if usb.sie & 1 << 3 != 0 => usb.status |= TRANS_COMPLETE,
            _ => {}
        }
    }

    /// What it changes when a packet has come, or an answer is on its way.
    fn has_heard(&mut self, before: &Usb) {
        let has_answer = !matches!(before.phase, Phase::Answers(_))
            && matches!(self.usb.phase, Phase::Answers(_));
        let has_told = matches!(before.phase, Phase::Answers(_))
            && !matches!(self.usb.phase, Phase::Answers(_));
        let has_come =
            matches!(before.phase, Phase::Hears(_)) && !matches!(self.usb.phase, Phase::Hears(_));
        let line = match (before.waits, &before.phase) {
            (Waits::ForData(line), _) => Some(line),
            (_, Phase::Hears(Packet::In(to))) => Some(2 * usize::from(to.endpoint)),
            _ => None,
        };
        if has_answer {
            self.is_to_answer(before, line);
        }
        if has_come {
            self.has_come(before, line);
        }
        if self.is(Wrong::DoneWithoutTheAnswer) && has_told {
            if let Waits::ForAck(used) = self.usb.waits {
                self.usb.waits = Waits::ForNothing;
                self.usb.is_used(used);
            }
        }
        if self.usb.memory[BUFFER_CONTROL..BUFFER_CONTROLS_END]
            != before.memory[BUFFER_CONTROL..BUFFER_CONTROLS_END]
        {
            self.is_done_with(before);
        }
        if self.is(Wrong::PacketDoesNotResume)
            && before.is_suspended
            && matches!(self.usb.phase, Phase::Hears(_))
        {
            self.usb.is_suspended = true;
            self.usb.status &= !RESUMED;
        }
    }

    /// There is no answer after all.
    fn is_silent(&mut self) {
        self.usb.phase = Phase::Rests;
        self.usb.left = 0;
        self.host.hears(None);
    }

    fn says(&mut self, answer: Packet) {
        self.usb.left = TURN + answer.bits() * BIT;
        self.usb.phase = Phase::Answers(answer);
    }

    /// An answer has just begun, to a packet for `line`.
    fn is_to_answer(&mut self, before: &Usb, line: Option<usize>) {
        let Phase::Answers(answer) = &self.usb.phase else {
            return;
        };
        let answer = answer.clone();
        let is_out = matches!(before.phase, Phase::Hears(Packet::Data(..)));
        let is_wrong = self.usb.status & !before.status & DATA_SEQ_ERROR != 0;
        match (self.wrong, &answer) {
            (Some(Wrong::AnswersAtOnce), _) => self.usb.left -= TURN,
            (Some(Wrong::StuffingTakesTime), Packet::Data(_, bytes)) => {
                let ones = bytes.iter().filter(|byte| **byte == 0xFF).count() as u32;
                self.usb.left += ones * BIT;
            }
            (Some(Wrong::SendsTheWholeBuffer), Packet::Data(is_odd, bytes)) => {
                let mut all = bytes.clone();
                all.resize(64, 0);
                self.says(Packet::Data(*is_odd, all));
            }
            (Some(Wrong::SilentWithoutABuffer), Packet::Nak) if !is_out => self.is_silent(),
            (Some(Wrong::SilentWithoutRoom), Packet::Nak) if is_out => self.is_silent(),
            (Some(Wrong::OddDataIsNotAcknowledged), Packet::Ack) if is_wrong => self.is_silent(),
            (Some(Wrong::StallIsNak), Packet::Stall) => self.says(Packet::Nak),
            (Some(Wrong::TellsAlways), Packet::Nak) => self.usb.refused |= 1 << line.unwrap_or(0),
            (Some(Wrong::LowBitsCount), Packet::Data(is_odd, bytes)) => {
                let line = line.unwrap_or(0);
                if line > 1 {
                    let at = self.usb.word(4 * line) as usize & 0xFFFF;
                    let there = (at..at + bytes.len())
                        .map(|at| self.usb.memory[at % MEMORY])
                        .collect();
                    self.says(Packet::Data(*is_odd, there));
                }
            }
            (Some(Wrong::SelectStays), Packet::Data(is_odd, _)) => {
                // The buffer that would have come without the bit.
                let line = line.unwrap_or(0);
                let was_second = before.selects >> line & 1 != 0;
                if was_second && self.usb.word(BUFFER_CONTROL + 4 * line) & RESET_SELECT != 0 {
                    let there = self.usb.memory[0x1C0..0x1C5].to_vec();
                    self.says(Packet::Data(*is_odd, there));
                }
            }
            (Some(Wrong::SecondIsAlwaysNear), Packet::Data(is_odd, _))
                if before.selects >> line.unwrap_or(0) & 1 != 0 =>
            {
                let there = self.usb.memory[0x1C0..0x1C5].to_vec();
                self.says(Packet::Data(*is_odd, there));
            }
            (Some(Wrong::BeyondIsZero), Packet::Data(is_odd, bytes)) if bytes.len() > 64 => {
                let mut there = bytes.clone();
                there[64..].fill(0);
                self.says(Packet::Data(*is_odd, there));
            }
            (Some(Wrong::IsochronousWaits), Packet::Data(..)) => {
                if let Waits::ToTell(used) = self.usb.waits {
                    self.usb.waits = Waits::ForAck(used);
                }
            }
            _ => {}
        }
    }

    /// A packet has come, and what it says is done.
    fn has_come(&mut self, before: &Usb, line: Option<usize>) {
        let has_no_answer = !matches!(self.usb.phase, Phase::Answers(_));
        let control = line.map_or(0, |line| self.usb.control(line));
        let is_isochronous = control >> KIND & 3 == ISOCHRONOUS;
        let lets_speak = matches!(before.phase, Phase::Hears(Packet::In(_) | Packet::Data(..)));
        let is_setup = self.usb.status & !before.status & SETUP_REC != 0;
        let is_wrong = self.usb.status & !before.status & DATA_SEQ_ERROR != 0;
        let answers = |odd: &mut Self, answer: Packet| {
            odd.host.heard.pop();
            odd.says(answer);
        };
        match self.wrong {
            Some(Wrong::SetupKeepsTheArms) if is_setup => self.usb.arms = before.arms,
            Some(Wrong::LosesEveryOther) if is_setup => {
                self.kept ^= 1;
                if self.kept & 1 == 0 {
                    self.usb.status &= !SETUP_REC;
                }
            }
            Some(Wrong::SetupClearsTheBuffers) if is_setup => {
                self.usb.memory[BUFFER_CONTROL..BUFFER_CONTROL + 8].fill(0);
            }
            Some(Wrong::OddSetupIsAcknowledged) if is_wrong && before.waits == Waits::ForSetup => {
                answers(self, Packet::Ack);
            }
            Some(Wrong::KindComesFirst) if self.usb.phase == Phase::Answers(Packet::Nak) => {}
            Some(Wrong::DisabledIsNak)
                if has_no_answer && lets_speak && line.is_some() && control & ENABLE == 0 =>
            {
                answers(self, Packet::Nak);
            }
            Some(Wrong::IsochronousRefuses) if has_no_answer && lets_speak && is_isochronous => {
                answers(self, Packet::Nak);
            }
            Some(Wrong::AbortIsHeard) if has_no_answer && lets_speak && self.usb.abort != 0 => {
                answers(self, Packet::Nak);
            }
            Some(Wrong::OverflowIsSet)
                if matches!(before.phase, Phase::Hears(Packet::Broken(_))) =>
            {
                self.usb.status |= 1 << 26;
            }
            _ => {}
        }
    }

    /// The controller has written to the word of a buffer.
    fn is_done_with(&mut self, before: &Usb) {
        for line in 0..32 {
            let at = BUFFER_CONTROL + 4 * line;
            let (old, new) = (before.word(at), self.usb.word(at));
            if old == new {
                continue;
            }
            let is_second = old >> 16 != new >> 16;
            let control = self.usb.control(line);
            let bit = 1 << line;
            let word = match self.wrong {
                Some(Wrong::WordKeepsItsBits) => old & !AVAILABLE,
                Some(Wrong::LengthIsTheGivenOne) if line % 2 == 1 => new & !LENGTH | self.kept,
                _ => new,
            };
            self.usb.memory[at..at + 4].copy_from_slice(&word.to_le_bytes());
            match self.wrong {
                Some(Wrong::DoneAlways) => self.usb.is_done(bit, is_second),
                Some(Wrong::TellsForEach) if control & EACH_BUFFER == 0 => {
                    self.usb.is_done(bit, is_second)
                }
                Some(Wrong::TwoComesFirst) if control & EVERY_TWO != 0 && !is_second => {
                    self.usb.done &= !bit
                }
                Some(Wrong::DoneTwiceIsTwo) if before.done & bit != 0 => self.usb.both |= bit,
                _ => {}
            }
        }
    }

    pub fn store_memory(
        &mut self,
        offset: u64,
        width: AccessWidth,
        data: u64,
    ) -> Result<(), Failure> {
        let before = self.usb.word(offset as usize & !3);
        if self.is(Wrong::MemoryTakesWords) && width != W {
            let repeated = if width == B {
                (data & 0xFF) * 0x0101_0101
            } else {
                (data & 0xFFFF) * 0x1_0001
            };
            return self.usb.store_memory(offset & !3, W, repeated);
        }
        let done = self.usb.store_memory(offset, width, data);
        let is_control = (BUFFER_CONTROL as u64..BUFFER_CONTROLS_END as u64).contains(&offset);
        if self.is(Wrong::HandoverIsLate) && is_control && data as u32 & !before & AVAILABLE != 0 {
            let late = data as u32 & !LENGTH | before & LENGTH;
            let at = offset as usize;
            self.usb.memory[at..at + 4].copy_from_slice(&late.to_le_bytes());
        }
        done
    }
}

impl Block for Odd {
    fn read(&mut self, offset: u64) -> Option<u32> {
        let offset = self.other(offset);
        let bends = self.bend();
        let arms = self.usb.arms;
        let changes = self.usb.changes;
        let word = self.usb.read(offset);
        let status = self.usb.status();
        self.unbend(&bends, arms);
        let word = word?;
        Some(match (self.wrong, offset) {
            (Some(Wrong::FrameStays), SOF_RD) => {
                self.usb.changes = changes;
                word
            }
            (Some(Wrong::LinesExchanged), SIE_STATUS) => {
                let line = status >> LINE_STATE & 3;
                status & !(3 << LINE_STATE) | (line >> 1 | (line & 1) << 1) << LINE_STATE
            }
            (Some(Wrong::EventsStay), SIE_CTRL) => word | self.kept,
            (Some(Wrong::WhichIsZero), BUFF_CPU_SHOULD_HANDLE) => 0,
            (Some(Wrong::WhichStays), BUFF_CPU_SHOULD_HANDLE) => self.usb.second,
            (Some(Wrong::AbortIsIgnored), EP_ABORT) => self.usb.abort,
            (
                Some(
                    Wrong::ZeroIsSingle
                    | Wrong::PullsAlways
                    | Wrong::PowerDownLetsGo
                    | Wrong::DirectPulls,
                ),
                SIE_CTRL,
            ) => self.usb.sie,
            (Some(Wrong::OverrideIsIgnored | Wrong::WorksWithoutPower), USB_PWR) => self.usb.power,
            (Some(Wrong::HearsWhileOff), MAIN_CTRL) => self.usb.main,
            (Some(Wrong::SoftconIsNeeded), USB_MUXING) => self.usb.muxing,
            (Some(Wrong::StallNeedsNoArm), EP_STALL_ARM) => self.usb.arms,
            (Some(Wrong::CausesExchanged), INTR) => self.causes(),
            (Some(Wrong::ForceNeedsTheMask), INTS) => self.interrupts(),
            _ => word,
        })
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        let offset = self.other(offset);
        let before = self.usb.clone();
        let done = self.usb.write(offset, change, data);
        let usb = &mut self.usb;
        match (self.wrong, offset) {
            (Some(Wrong::WriteDisconnects), SIE_STATUS) if data & CONNECTED != 0 => {
                usb.link = Link::None
            }
            (Some(Wrong::WriteClearsAll), SIE_STATUS) => usb.status = 0,
            (Some(Wrong::WakesForTen), SIE_CTRL) => usb.wakes *= 10,
            (Some(Wrong::WakesAwake), SIE_CTRL) if data & RESUME != 0 => usb.wakes = WAKES_FOR,
            (Some(Wrong::EventsStay), SIE_CTRL) => self.kept = data & EVENTS,
            (Some(Wrong::AbortIsAlwaysDone), EP_ABORT) => usb.aborted |= usb.abort & !before.abort,
            (Some(Wrong::AbortNeedsAPacket), EP_ABORT) => usb.aborted = before.aborted,
            _ => {}
        }
        done
    }

    fn strays(&mut self) -> &mut u64 {
        self.usb.strays()
    }
}

impl Odd {
    /// The register that an offset leads to.
    const fn other(&self, offset: u64) -> u64 {
        match (self.wrong, offset) {
            (Some(Wrong::RegistersExchanged), EP_ABORT) => INT_EP_CTRL,
            (Some(Wrong::RegistersExchanged), INT_EP_CTRL) => EP_ABORT,
            _ => offset,
        }
    }
}

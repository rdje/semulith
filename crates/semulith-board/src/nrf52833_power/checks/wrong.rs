//! Power controls that each break one of the contract's obligations, for its negative checks.
use super::super::*;
use super::WARNED;
use crate::nrf52_bus::tests::{Bent, Fault, Shape};
use semulith_core::env::AccessWidth::W;

/// A power control that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// One of the rules that all devices share is broken.
    Bus(Fault),
    /// The two bytes that outlive a reset are exchanged.
    RegistersExchanged,
    /// The mode of constant latency does not begin.
    AlwaysLowPower,
    /// Nothing tells that the processor sleeps.
    SleepIsSilent,
    /// The supply is never low.
    NeverWarns,
    /// A store to `POFCON` makes no warning.
    OnlyAFallWarns,
    /// Every store to `POFCON` makes one while the supply is low.
    EveryWriteWarns,
    /// The threshold is 0.1 V higher.
    OneStepHigher,
    /// The values 0 to 3 are like the value 4.
    LowOnesAreEqual,
    /// Nobody looks at VDDH.
    HighOneNeverCounts,
    /// The supply counts as good from the threshold on.
    NoHysteresis,
    /// The levels are at their upper limits.
    HighestLevels,
    /// The flash can always be written.
    FlashStaysOpen,
    /// The comparator works without the fast clock, too.
    AlwaysWatches,
    /// There is no warning when the fast clock comes back.
    ReturnIsSilent,
    /// The chip is not reset by a low supply.
    NeverBrownsOut,
    /// `MAINREGSTATUS` reads 0.
    AlwaysNormal,
    /// There is no event when the USB supply goes.
    RemovalIsSilent,
    /// A USB supply that is there makes an event after a reset.
    ResetDetects,
    /// The regulator is on without a USB device.
    ReadyWithoutADevice,
    /// The regulator is ready one microsecond early.
    OneMicrosecondLess,
    /// It stays ready without its supply.
    ReadyStays,
    /// A lockup is taken for a program's reset, and the other way round.
    ReasonsAreMixedUp,
    /// A reset clears the reasons of the earlier ones.
    LastReasonAlone,
    /// `RESETREAS` takes the value that is written.
    WriteReplacesReasons,
    /// The reasons stay when the supply comes.
    PowerOnKeepsReasons,
    /// A program's reset clears the retained registers.
    SoftResetClears,
    /// Every reset reaches the whole chip.
    ReachesEverything,
    /// The chip cannot be turned off.
    NeverOff,
    /// Any value turns it off.
    AnyValueTurnsOff,
    /// `SYSTEMOFF` reads 1.
    OffReadsOne,
    /// The USB supply does not wake the chip up.
    CableDoesNotWake,
    /// A section that is off loses its content.
    NothingIsKept,
    /// `POWERSET` takes the value that is written.
    SetReplaces,
    /// `POWERSET` and `POWERCLR` read 0.
    SetReadsZero,
    /// The bits of sections that are not there read 0.
    MissingOnesReadZero,
    /// A section comes on a microsecond later.
    ComesALittleLater,
    /// A bit of `RAMSTATUS` needs both of its sections.
    BothHaveToBeOn,
    /// `RAMSTATUS` reads 0 until the first store to a register of the memory.
    StatusBeginsAtZero,
    /// `DCDCEN` reads 0.
    ConverterForgets,
    /// The settings outlive a reset.
    SettingsSurvive,
}

/// The power control behind the bus.
pub type Port = Bent<Odd>;

/// The model with one rule broken.
pub struct Odd {
    power: Power,
    wrong: Option<Wrong>,
    /// A register of the memory has been written: ever, and since the last microsecond.
    is_written: bool,
    is_late: bool,
}

/// The table of what a reset reaches.
pub fn reaches(wrong: Option<Wrong>, why: Reset, part: Part) -> bool {
    wrong == Some(Wrong::ReachesEverything) || why.reaches(part)
}

impl Port {
    /// The power control of a chip that has just got 3 V at VDD.
    pub fn started(wrong: Option<Wrong>) -> Self {
        let fault = match wrong {
            Some(Wrong::Bus(fault)) => Some(fault),
            _ => None,
        };
        let shape = Shape {
            begins: (CONSTLAT, |odd: &mut Odd| {
                std::mem::take(&mut odd.power.has_constant_latency)
            }),
            written: &[
                (POFCON, 0xF1F),
                (GPREGRET, 0xFF),
                (GPREGRET2, 0xFF),
                (DCDCEN, 1),
            ],
            gaps: &[
                0x0, 0x74, 0x100, 0x10C, 0x110, 0x128, 0x200, 0x300, 0x404, 0x42C, 0x504, 0x524,
                0x57C, 0x644, 0x8FC, 0x90C, 0x97C, 0x98C, 0x990, 0xFFC,
            ],
            read_only: &[(RAMSTATUS, 0xF), (USBREGSTATUS, 3), (MAINREGSTATUS, 1)],
        };
        let power = Power::new(Supply {
            vdd: 3000,
            vddh: None,
        });
        let odd = Odd {
            power,
            wrong,
            is_written: false,
            is_late: false,
        };
        Self::new(odd, shape, fault)
    }

    pub fn resets(&mut self, why: Reset) {
        let odd = &mut self.block;
        let before = odd.power.clone();
        let it = &mut odd.power;
        if odd.wrong == Some(Wrong::LastReasonAlone) {
            it.reasons = 0;
        }
        let why = match (odd.wrong, why) {
            (Some(Wrong::ReasonsAreMixedUp), Reset::Soft) => Reset::Lockup,
            (Some(Wrong::ReasonsAreMixedUp), Reset::Lockup) => Reset::Soft,
            _ => why,
        };
        it.reset(why);
        match odd.wrong {
            Some(Wrong::ResetDetects) if it.has_usb => it.happen(USBDETECTED),
            Some(Wrong::PowerOnKeepsReasons) => it.reasons |= before.reasons,
            Some(Wrong::SoftResetClears) if why == Reset::Soft => it.bytes = [0; 2],
            Some(Wrong::SettingsSurvive) => it.warning = before.warning,
            _ => {}
        }
        odd.is_written = false;
    }

    pub fn waits(&mut self, microseconds: u32) {
        for _ in 0..microseconds {
            self.block.power.step();
            self.block.is_late = false;
        }
    }
}

impl Odd {
    /// The threshold for VDD, in millivolts.
    fn level(&self) -> u32 {
        1300 + 100 * (self.power.warning >> 1 & 0xF)
    }

    fn forget_the_warning(&mut self) {
        self.power
            .store(WARNED, W, 0)
            .expect("the register is there");
    }

    pub fn supply(&mut self, mut supply: Supply) -> Option<Reset> {
        let (was_low, level) = (self.power.is_low[0], self.level());
        match self.wrong {
            Some(Wrong::HighOneNeverCounts) => supply.vddh = None,
            Some(Wrong::NoHysteresis) if supply.vdd >= level => self.power.is_low = [false; 2],
            _ => {}
        }
        let answer = self.power.supply(supply);
        match self.wrong {
            Some(Wrong::NeverWarns) => self.forget_the_warning(),
            Some(Wrong::HighestLevels) if was_low => {
                self.power.is_low[0] = supply.vdd < level + 60;
            }
            Some(Wrong::NeverBrownsOut) => return None,
            _ => {}
        }
        answer
    }

    pub fn usb_supply(&mut self, is_there: bool) -> Option<Reset> {
        let it = &mut self.power;
        let before = it.settles;
        match self.wrong {
            Some(Wrong::RemovalIsSilent) if !is_there => it.has_usb = false,
            Some(Wrong::ReadyWithoutADevice) => it.needs_usb = true,
            _ => {}
        }
        let answer = it.usb_supply(is_there);
        self.regulated(before);
        answer.filter(|_| self.wrong != Some(Wrong::CableDoesNotWake))
    }

    pub fn usb_device(&mut self, is_enabled: bool) {
        let before = self.power.settles;
        self.power.usb_device(is_enabled);
        self.regulated(before);
    }

    fn regulated(&mut self, before: Option<u32>) {
        let settles = &mut self.power.settles;
        match self.wrong {
            Some(Wrong::OneMicrosecondLess) if *settles == Some(SETTLING) => {
                *settles = Some(SETTLING - 1);
            }
            Some(Wrong::ReadyStays) if before.is_some() => *settles = before,
            _ => {}
        }
    }

    pub fn has_supply(&self) -> bool {
        self.power.has_usb
    }

    pub fn sleep(&mut self, sleeps: bool) {
        if self.wrong == Some(Wrong::SleepIsSilent) {
            self.power.sleeps = sleeps;
        }
        self.power.sleep(sleeps);
    }

    pub fn fast_clock(&mut self, runs: bool) {
        if self.wrong != Some(Wrong::AlwaysWatches) {
            self.power.fast_clock(runs);
        }
        if self.wrong == Some(Wrong::ReturnIsSilent) {
            self.forget_the_warning();
        }
    }

    pub fn is_off(&self) -> bool {
        self.power.is_off()
    }

    pub fn has_constant_latency(&self) -> bool {
        self.power.has_constant_latency()
    }

    pub fn locks_the_flash(&self) -> bool {
        self.power.locks_the_flash() && self.wrong != Some(Wrong::FlashStaysOpen)
    }

    pub fn section(&self, part: usize, section: u32) -> Section {
        match (self.wrong, self.power.section(part, section)) {
            (Some(Wrong::NothingIsKept), Section::IsKept) => Section::IsOff,
            (Some(Wrong::ComesALittleLater), _) if self.is_late => Section::IsOff,
            (_, state) => state,
        }
    }
}

impl Block for Odd {
    fn kind(&self) -> &'static Kind {
        self.power.kind()
    }

    fn signals(&mut self) -> &mut Signals {
        self.power.signals()
    }

    fn start(&mut self, task: u32) {
        if self.wrong != Some(Wrong::AlwaysLowPower) {
            self.power.start(task);
        }
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        let word = self.power.read(offset);
        let is_ram = ram_place(offset);
        match (self.wrong, offset) {
            (Some(Wrong::AlwaysNormal), MAINREGSTATUS) => Some(0),
            (Some(Wrong::OffReadsOne), SYSTEMOFF) => Some(1),
            (Some(Wrong::ConverterForgets), DCDCEN) => Some(0),
            (Some(Wrong::StatusBeginsAtZero), RAMSTATUS) if !self.is_written => Some(0),
            (Some(Wrong::BothHaveToBeOn), RAMSTATUS) => {
                let on = |part: usize| self.power.parts[part] & 1;
                Some((0..4).fold(0, |bits, pair| {
                    bits | (on(2 * pair) & on(2 * pair + 1)) << pair
                }))
            }
            (Some(Wrong::MissingOnesReadZero), _) if is_ram.is_some() => {
                word.map(|word| word & 0x3_0003)
            }
            (Some(Wrong::SetReadsZero), _) if is_ram.is_some_and(|(_, at)| at != 0) => Some(0),
            _ => word,
        }
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        let is_ram = ram_place(offset);
        let (mut offset, mut data) = (offset, data);
        match (self.wrong, offset) {
            (Some(Wrong::RegistersExchanged), GPREGRET) => offset = GPREGRET2,
            (Some(Wrong::RegistersExchanged), GPREGRET2) => offset = GPREGRET,
            (Some(Wrong::OneStepHigher), POFCON) => data = data & !0x1E | (data + 2) & 0x1E,
            (Some(Wrong::LowOnesAreEqual), POFCON) if data >> 1 & 0xF < 4 => {
                data = data & !0x1E | 4 << 1;
            }
            (Some(Wrong::WriteReplacesReasons), RESETREAS) => {
                self.power.reasons = data & REASONS;
                return Some(());
            }
            (Some(Wrong::NeverOff), SYSTEMOFF) => return Some(()),
            (Some(Wrong::AnyValueTurnsOff), SYSTEMOFF) => data = 1,
            (Some(Wrong::SetReplaces), _) => {
                if let Some((part, 4)) = is_ram {
                    self.power.parts[part] = 0;
                }
            }
            _ => {}
        }
        let answer = self.power.write(offset, data);
        if is_ram.is_some() {
            (self.is_written, self.is_late) = (true, true);
        }
        if offset == POFCON {
            match self.wrong {
                Some(Wrong::NeverWarns | Wrong::OnlyAFallWarns) => self.forget_the_warning(),
                Some(Wrong::EveryWriteWarns) if self.power.locks_the_flash() => {
                    self.power.happen(POFWARN);
                }
                _ => {}
            }
        }
        answer
    }
}

//! The contract checks of the two-wire serial interface, realized (`MCU-AVR.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::atmega328p_bus`] has the rules that all devices of the chip
//! share, and [`wrong`] has the blocks that each break one of the contract's obligations.
//!
//! Where the data sheet leaves a point open, the examination holds the model to its own choice, which is not a
//! fact about the chip: the first line of each says so.
//!
//! The bus has one more chip. As a slave it only gives bits, and as a master it makes the clock too. A group of bits is
//! nine: a byte and the answer, where a one lets SDA go.
use super::*;
use crate::atmega328p_bus::tests::Fault;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};

mod wrong;
use wrong::{Bench, Odd, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-TWI-MAP-POS",
        obligation: "OB-TWI-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-TWI-MAP-NEG",
        obligation: "OB-TWI-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-TWI-ABSENT-BITS-POS",
        obligation: "OB-TWI-ABSENT-BITS",
        evidence: Evidence::Keeps(absent_bits),
    },
    ContractCheck {
        id: "CHK-TWI-ABSENT-BITS-NEG",
        obligation: "OB-TWI-ABSENT-BITS",
        evidence: Evidence::Refuses(absent_bits, Wrong::Bus(Fault::KeepsAbsentBits)),
    },
    ContractCheck {
        id: "CHK-TWI-READ-ONLY-POS",
        obligation: "OB-TWI-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-TWI-READ-ONLY-NEG",
        obligation: "OB-TWI-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-TWI-LINES-POS",
        obligation: "OB-TWI-LINES",
        evidence: Evidence::Keeps(lines),
    },
    ContractCheck {
        id: "CHK-TWI-LINES-NEG",
        obligation: "OB-TWI-LINES",
        evidence: Evidence::Refuses(lines, Wrong::SendsTheOpposite),
    },
    ContractCheck {
        id: "CHK-TWI-PINS-POS",
        obligation: "OB-TWI-PINS",
        evidence: Evidence::Keeps(pins),
    },
    ContractCheck {
        id: "CHK-TWI-PINS-NEG",
        obligation: "OB-TWI-PINS",
        evidence: Evidence::Refuses(pins, Wrong::NeverTakesThePins),
    },
    ContractCheck {
        id: "CHK-TWI-RATE-POS",
        obligation: "OB-TWI-RATE",
        evidence: Evidence::Keeps(rate),
    },
    ContractCheck {
        id: "CHK-TWI-RATE-NEG",
        obligation: "OB-TWI-RATE",
        evidence: Evidence::Refuses(rate, Wrong::ScaleIsLeftOut),
    },
    ContractCheck {
        id: "CHK-TWI-HALVES-POS",
        obligation: "OB-TWI-HALVES",
        evidence: Evidence::Keeps(halves),
    },
    ContractCheck {
        id: "CHK-TWI-HALVES-NEG",
        obligation: "OB-TWI-HALVES",
        evidence: Evidence::Refuses(halves, Wrong::LowIsLonger),
    },
    ContractCheck {
        id: "CHK-TWI-RATE-CHANGE-POS",
        obligation: "OB-TWI-RATE-CHANGE",
        evidence: Evidence::Keeps(rate_change),
    },
    ContractCheck {
        id: "CHK-TWI-RATE-CHANGE-NEG",
        obligation: "OB-TWI-RATE-CHANGE",
        evidence: Evidence::Refuses(rate_change, Wrong::RateChangesAtOnce),
    },
    ContractCheck {
        id: "CHK-TWI-SYNCHRONIZE-POS",
        obligation: "OB-TWI-SYNCHRONIZE",
        evidence: Evidence::Keeps(synchronize),
    },
    ContractCheck {
        id: "CHK-TWI-SYNCHRONIZE-NEG",
        obligation: "OB-TWI-SYNCHRONIZE",
        evidence: Evidence::Refuses(synchronize, Wrong::CountsFromItsOwnEdges),
    },
    ContractCheck {
        id: "CHK-TWI-STRETCH-POS",
        obligation: "OB-TWI-STRETCH",
        evidence: Evidence::Keeps(stretch),
    },
    ContractCheck {
        id: "CHK-TWI-STRETCH-NEG",
        obligation: "OB-TWI-STRETCH",
        evidence: Evidence::Refuses(stretch, Wrong::DoesNotWaitForTheWire),
    },
    ContractCheck {
        id: "CHK-TWI-START-POS",
        obligation: "OB-TWI-START",
        evidence: Evidence::Keeps(start),
    },
    ContractCheck {
        id: "CHK-TWI-START-NEG",
        obligation: "OB-TWI-START",
        evidence: Evidence::Refuses(start, Wrong::StartsOnABusyBus),
    },
    ContractCheck {
        id: "CHK-TWI-START-TIME-POS",
        obligation: "OB-TWI-START-TIME",
        evidence: Evidence::Keeps(start_time),
    },
    ContractCheck {
        id: "CHK-TWI-START-TIME-NEG",
        obligation: "OB-TWI-START-TIME",
        evidence: Evidence::Refuses(start_time, Wrong::StartIsShort),
    },
    ContractCheck {
        id: "CHK-TWI-UNKNOWN-BUS-POS",
        obligation: "OB-TWI-UNKNOWN-BUS",
        evidence: Evidence::Keeps(unknown_bus),
    },
    ContractCheck {
        id: "CHK-TWI-UNKNOWN-BUS-NEG",
        obligation: "OB-TWI-UNKNOWN-BUS",
        evidence: Evidence::Refuses(unknown_bus, Wrong::WaitsForAStopFirst),
    },
    ContractCheck {
        id: "CHK-TWI-STARTED-POS",
        obligation: "OB-TWI-STARTED",
        evidence: Evidence::Keeps(started),
    },
    ContractCheck {
        id: "CHK-TWI-STARTED-NEG",
        obligation: "OB-TWI-STARTED",
        evidence: Evidence::Refuses(started, Wrong::AgainIsTheFirst),
    },
    ContractCheck {
        id: "CHK-TWI-AGAIN-POS",
        obligation: "OB-TWI-AGAIN",
        evidence: Evidence::Keeps(again),
    },
    ContractCheck {
        id: "CHK-TWI-AGAIN-NEG",
        obligation: "OB-TWI-AGAIN",
        evidence: Evidence::Refuses(again, Wrong::StopsBeforeItStarts),
    },
    ContractCheck {
        id: "CHK-TWI-ORDER-POS",
        obligation: "OB-TWI-ORDER",
        evidence: Evidence::Keeps(order),
    },
    ContractCheck {
        id: "CHK-TWI-ORDER-NEG",
        obligation: "OB-TWI-ORDER",
        evidence: Evidence::Refuses(order, Wrong::LowestBitFirst),
    },
    ContractCheck {
        id: "CHK-TWI-ADDRESS-POS",
        obligation: "OB-TWI-ADDRESS",
        evidence: Evidence::Keeps(address),
    },
    ContractCheck {
        id: "CHK-TWI-ADDRESS-NEG",
        obligation: "OB-TWI-ADDRESS",
        evidence: Evidence::Refuses(address, Wrong::NobodyIsSomebody),
    },
    ContractCheck {
        id: "CHK-TWI-SEND-POS",
        obligation: "OB-TWI-SEND",
        evidence: Evidence::Keeps(send),
    },
    ContractCheck {
        id: "CHK-TWI-SEND-NEG",
        obligation: "OB-TWI-SEND",
        evidence: Evidence::Refuses(send, Wrong::TheAnswerIsAlwaysYes),
    },
    ContractCheck {
        id: "CHK-TWI-RECEIVE-POS",
        obligation: "OB-TWI-RECEIVE",
        evidence: Evidence::Keeps(receive),
    },
    ContractCheck {
        id: "CHK-TWI-RECEIVE-NEG",
        obligation: "OB-TWI-RECEIVE",
        evidence: Evidence::Refuses(receive, Wrong::TheMasterSaysNo),
    },
    ContractCheck {
        id: "CHK-TWI-NO-ROW-POS",
        obligation: "OB-TWI-NO-ROW",
        evidence: Evidence::Keeps(no_row),
    },
    ContractCheck {
        id: "CHK-TWI-NO-ROW-NEG",
        obligation: "OB-TWI-NO-ROW",
        evidence: Evidence::Refuses(no_row, Wrong::NoRowIsAStop),
    },
    ContractCheck {
        id: "CHK-TWI-STOP-POS",
        obligation: "OB-TWI-STOP",
        evidence: Evidence::Keeps(stop),
    },
    ContractCheck {
        id: "CHK-TWI-STOP-NEG",
        obligation: "OB-TWI-STOP",
        evidence: Evidence::Refuses(stop, Wrong::StopSetsTheFlag),
    },
    ContractCheck {
        id: "CHK-TWI-STOP-START-POS",
        obligation: "OB-TWI-STOP-START",
        evidence: Evidence::Keeps(stop_start),
    },
    ContractCheck {
        id: "CHK-TWI-STOP-START-NEG",
        obligation: "OB-TWI-STOP-START",
        evidence: Evidence::Refuses(stop_start, Wrong::StopForgetsTheStart),
    },
    ContractCheck {
        id: "CHK-TWI-LOST-POS",
        obligation: "OB-TWI-LOST",
        evidence: Evidence::Keeps(lost),
    },
    ContractCheck {
        id: "CHK-TWI-LOST-NEG",
        obligation: "OB-TWI-LOST",
        evidence: Evidence::Refuses(lost, Wrong::NeverLoses),
    },
    ContractCheck {
        id: "CHK-TWI-LOST-CALLED-POS",
        obligation: "OB-TWI-LOST-CALLED",
        evidence: Evidence::Keeps(lost_called),
    },
    ContractCheck {
        id: "CHK-TWI-LOST-CALLED-NEG",
        obligation: "OB-TWI-LOST-CALLED",
        evidence: Evidence::Refuses(lost_called, Wrong::LoserDoesNotListen),
    },
    ContractCheck {
        id: "CHK-TWI-LOST-CLOCK-POS",
        obligation: "OB-TWI-LOST-CLOCK",
        evidence: Evidence::Keeps(lost_clock),
    },
    ContractCheck {
        id: "CHK-TWI-LOST-CLOCK-NEG",
        obligation: "OB-TWI-LOST-CLOCK",
        evidence: Evidence::Refuses(lost_clock, Wrong::LoserKeepsTheClock),
    },
    ContractCheck {
        id: "CHK-TWI-CALLED-POS",
        obligation: "OB-TWI-CALLED",
        evidence: Evidence::Keeps(called),
    },
    ContractCheck {
        id: "CHK-TWI-CALLED-NEG",
        obligation: "OB-TWI-CALLED",
        evidence: Evidence::Refuses(called, Wrong::AnswersToTheNext),
    },
    ContractCheck {
        id: "CHK-TWI-CALLED-NOT-POS",
        obligation: "OB-TWI-CALLED-NOT",
        evidence: Evidence::Keeps(called_not),
    },
    ContractCheck {
        id: "CHK-TWI-CALLED-NOT-NEG",
        obligation: "OB-TWI-CALLED-NOT",
        evidence: Evidence::Refuses(called_not, Wrong::AlwaysAnswers),
    },
    ContractCheck {
        id: "CHK-TWI-CALLED-ALL-POS",
        obligation: "OB-TWI-CALLED-ALL",
        evidence: Evidence::Keeps(called_all),
    },
    ContractCheck {
        id: "CHK-TWI-CALLED-ALL-NEG",
        obligation: "OB-TWI-CALLED-ALL",
        evidence: Evidence::Refuses(called_all, Wrong::GeneralCallIsIgnored),
    },
    ContractCheck {
        id: "CHK-TWI-CALL-READ-POS",
        obligation: "OB-TWI-CALL-READ",
        evidence: Evidence::Keeps(call_read),
    },
    ContractCheck {
        id: "CHK-TWI-CALL-READ-NEG",
        obligation: "OB-TWI-CALL-READ",
        evidence: Evidence::Refuses(call_read, Wrong::GeneralCallMayRead),
    },
    ContractCheck {
        id: "CHK-TWI-CALL-FIRST-POS",
        obligation: "OB-TWI-CALL-FIRST",
        evidence: Evidence::Keeps(call_first),
    },
    ContractCheck {
        id: "CHK-TWI-CALL-FIRST-NEG",
        obligation: "OB-TWI-CALL-FIRST",
        evidence: Evidence::Refuses(call_first, Wrong::OwnAddressIsFirst),
    },
    ContractCheck {
        id: "CHK-TWI-MASK-POS",
        obligation: "OB-TWI-MASK",
        evidence: Evidence::Keeps(mask),
    },
    ContractCheck {
        id: "CHK-TWI-MASK-NEG",
        obligation: "OB-TWI-MASK",
        evidence: Evidence::Refuses(mask, Wrong::MaskIsIgnored),
    },
    ContractCheck {
        id: "CHK-TWI-TAKE-POS",
        obligation: "OB-TWI-TAKE",
        evidence: Evidence::Keeps(take),
    },
    ContractCheck {
        id: "CHK-TWI-TAKE-NEG",
        obligation: "OB-TWI-TAKE",
        evidence: Evidence::Refuses(take, Wrong::GeneralIsAsOwn),
    },
    ContractCheck {
        id: "CHK-TWI-TAKE-LAST-POS",
        obligation: "OB-TWI-TAKE-LAST",
        evidence: Evidence::Keeps(take_last),
    },
    ContractCheck {
        id: "CHK-TWI-TAKE-LAST-NEG",
        obligation: "OB-TWI-TAKE-LAST",
        evidence: Evidence::Refuses(take_last, Wrong::StaysASlave),
    },
    ContractCheck {
        id: "CHK-TWI-ENDED-POS",
        obligation: "OB-TWI-ENDED",
        evidence: Evidence::Keeps(ended),
    },
    ContractCheck {
        id: "CHK-TWI-ENDED-NEG",
        obligation: "OB-TWI-ENDED",
        evidence: Evidence::Refuses(ended, Wrong::DoesNotSeeTheEnd),
    },
    ContractCheck {
        id: "CHK-TWI-GIVE-POS",
        obligation: "OB-TWI-GIVE",
        evidence: Evidence::Keeps(give),
    },
    ContractCheck {
        id: "CHK-TWI-GIVE-NEG",
        obligation: "OB-TWI-GIVE",
        evidence: Evidence::Refuses(give, Wrong::GivesAnotherByte),
    },
    ContractCheck {
        id: "CHK-TWI-GIVE-LAST-POS",
        obligation: "OB-TWI-GIVE-LAST",
        evidence: Evidence::Keeps(give_last),
    },
    ContractCheck {
        id: "CHK-TWI-GIVE-LAST-NEG",
        obligation: "OB-TWI-GIVE-LAST",
        evidence: Evidence::Refuses(give_last, Wrong::LastIsAsTheOthers),
    },
    ContractCheck {
        id: "CHK-TWI-ENABLE-TIME-POS",
        obligation: "OB-TWI-ENABLE-TIME",
        evidence: Evidence::Keeps(enable_time),
    },
    ContractCheck {
        id: "CHK-TWI-ENABLE-TIME-NEG",
        obligation: "OB-TWI-ENABLE-TIME",
        evidence: Evidence::Refuses(enable_time, Wrong::EnableCountsEarly),
    },
    ContractCheck {
        id: "CHK-TWI-HOLD-POS",
        obligation: "OB-TWI-HOLD",
        evidence: Evidence::Keeps(hold),
    },
    ContractCheck {
        id: "CHK-TWI-HOLD-NEG",
        obligation: "OB-TWI-HOLD",
        evidence: Evidence::Refuses(hold, Wrong::DoesNotHoldTheWire),
    },
    ContractCheck {
        id: "CHK-TWI-RELEASE-POS",
        obligation: "OB-TWI-RELEASE",
        evidence: Evidence::Keeps(release),
    },
    ContractCheck {
        id: "CHK-TWI-RELEASE-NEG",
        obligation: "OB-TWI-RELEASE",
        evidence: Evidence::Refuses(release, Wrong::ReleasesLater),
    },
    ContractCheck {
        id: "CHK-TWI-DATA-TIME-POS",
        obligation: "OB-TWI-DATA-TIME",
        evidence: Evidence::Keeps(data_time),
    },
    ContractCheck {
        id: "CHK-TWI-DATA-TIME-NEG",
        obligation: "OB-TWI-DATA-TIME",
        evidence: Evidence::Refuses(data_time, Wrong::DataComesLater),
    },
    ContractCheck {
        id: "CHK-TWI-FLAG-POS",
        obligation: "OB-TWI-FLAG",
        evidence: Evidence::Keeps(flag),
    },
    ContractCheck {
        id: "CHK-TWI-FLAG-NEG",
        obligation: "OB-TWI-FLAG",
        evidence: Evidence::Refuses(flag, Wrong::ZeroClearsTheFlag),
    },
    ContractCheck {
        id: "CHK-TWI-INTERRUPT-POS",
        obligation: "OB-TWI-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-TWI-INTERRUPT-NEG",
        obligation: "OB-TWI-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::AsksWithoutTwie),
    },
    ContractCheck {
        id: "CHK-TWI-STATUS-POS",
        obligation: "OB-TWI-STATUS",
        evidence: Evidence::Keeps(status),
    },
    ContractCheck {
        id: "CHK-TWI-STATUS-NEG",
        obligation: "OB-TWI-STATUS",
        evidence: Evidence::Refuses(status, Wrong::StatusStays),
    },
    ContractCheck {
        id: "CHK-TWI-STATUS-TIME-POS",
        obligation: "OB-TWI-STATUS-TIME",
        evidence: Evidence::Keeps(status_time),
    },
    ContractCheck {
        id: "CHK-TWI-STATUS-TIME-NEG",
        obligation: "OB-TWI-STATUS-TIME",
        evidence: Evidence::Refuses(status_time, Wrong::StatusIsThereAtOnce),
    },
    ContractCheck {
        id: "CHK-TWI-COLLISION-POS",
        obligation: "OB-TWI-COLLISION",
        evidence: Evidence::Keeps(collision),
    },
    ContractCheck {
        id: "CHK-TWI-COLLISION-NEG",
        obligation: "OB-TWI-COLLISION",
        evidence: Evidence::Refuses(collision, Wrong::WritesAtAnyTime),
    },
    ContractCheck {
        id: "CHK-TWI-LAST-BYTE-POS",
        obligation: "OB-TWI-LAST-BYTE",
        evidence: Evidence::Keeps(last_byte),
    },
    ContractCheck {
        id: "CHK-TWI-LAST-BYTE-NEG",
        obligation: "OB-TWI-LAST-BYTE",
        evidence: Evidence::Refuses(last_byte, Wrong::LoserKeepsItsByte),
    },
    ContractCheck {
        id: "CHK-TWI-ERROR-POS",
        obligation: "OB-TWI-ERROR",
        evidence: Evidence::Keeps(error),
    },
    ContractCheck {
        id: "CHK-TWI-ERROR-NEG",
        obligation: "OB-TWI-ERROR",
        evidence: Evidence::Refuses(error, Wrong::ErrorsAreNotSeen),
    },
    ContractCheck {
        id: "CHK-TWI-ERROR-OTHERS-POS",
        obligation: "OB-TWI-ERROR-OTHERS",
        evidence: Evidence::Keeps(error_others),
    },
    ContractCheck {
        id: "CHK-TWI-ERROR-OTHERS-NEG",
        obligation: "OB-TWI-ERROR-OTHERS",
        evidence: Evidence::Refuses(error_others, Wrong::SeesTheErrorsOfOthers),
    },
    ContractCheck {
        id: "CHK-TWI-ERROR-STOP-POS",
        obligation: "OB-TWI-ERROR-STOP",
        evidence: Evidence::Keeps(error_stop),
    },
    ContractCheck {
        id: "CHK-TWI-ERROR-STOP-NEG",
        obligation: "OB-TWI-ERROR-STOP",
        evidence: Evidence::Refuses(error_stop, Wrong::ErrorMakesAStop),
    },
    ContractCheck {
        id: "CHK-TWI-ERROR-LEAVE-POS",
        obligation: "OB-TWI-ERROR-LEAVE",
        evidence: Evidence::Keeps(error_leave),
    },
    ContractCheck {
        id: "CHK-TWI-ERROR-LEAVE-NEG",
        obligation: "OB-TWI-ERROR-LEAVE",
        evidence: Evidence::Refuses(error_leave, Wrong::ErrorStaysWithoutStop),
    },
    ContractCheck {
        id: "CHK-TWI-SLAVE-STOP-POS",
        obligation: "OB-TWI-SLAVE-STOP",
        evidence: Evidence::Keeps(slave_stop),
    },
    ContractCheck {
        id: "CHK-TWI-SLAVE-STOP-NEG",
        obligation: "OB-TWI-SLAVE-STOP",
        evidence: Evidence::Refuses(slave_stop, Wrong::SlaveKeepsTheStop),
    },
    ContractCheck {
        id: "CHK-TWI-OFF-POS",
        obligation: "OB-TWI-OFF",
        evidence: Evidence::Keeps(off),
    },
    ContractCheck {
        id: "CHK-TWI-OFF-NEG",
        obligation: "OB-TWI-OFF",
        evidence: Evidence::Refuses(off, Wrong::FinishesTheByte),
    },
    ContractCheck {
        id: "CHK-TWI-OFF-FLAG-POS",
        obligation: "OB-TWI-OFF-FLAG",
        evidence: Evidence::Keeps(off_flag),
    },
    ContractCheck {
        id: "CHK-TWI-OFF-FLAG-NEG",
        obligation: "OB-TWI-OFF-FLAG",
        evidence: Evidence::Refuses(off_flag, Wrong::OffKeepsTheFlag),
    },
    ContractCheck {
        id: "CHK-TWI-RESET-POS",
        obligation: "OB-TWI-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-TWI-RESET-NEG",
        obligation: "OB-TWI-RESET",
        evidence: Evidence::Refuses(reset, Wrong::RateSurvivesAReset),
    },
];

/// What a program writes to `TWCR`: go on, and go on with TWEA at 1.
const GO: u8 = FLAG | ENABLE;
const GO_YES: u8 = GO | ANSWERS;
/// The own address in most examinations.
const OWN: u8 = 0x30;

fn same<T: PartialEq + std::fmt::Debug>(found: T, wanted: T, why: &str) -> Result<(), String> {
    held(found == wanted, || {
        format!("{why}: {found:?}, not {wanted:?}")
    })
}

/// A byte and its answer, as nine bits.
fn nine(byte: u8, is_yes: bool) -> u16 {
    u16::from(byte) << 1 | u16::from(!is_yes)
}

impl Bench {
    fn cycles(&mut self, count: u32) {
        (0..count).for_each(|_| self.block.cycle());
    }

    /// The cycles until something is so.
    fn until(&mut self, what: &str, is: impl Fn(&Odd) -> bool) -> Result<u32, String> {
        for count in 0..3000 {
            if is(&self.block) {
                return Ok(count);
            }
            self.block.cycle();
        }
        Err(format!("never: {what}"))
    }

    /// The cycles until SCL is high, or low.
    fn clock(&mut self, is_high: bool) -> Result<u32, String> {
        self.until("SCL changes", |odd| odd.lines().clock == is_high)
    }

    /// The number in `TWSR` when TWINT is 1.
    fn number(&mut self) -> Result<u8, String> {
        let mut count = 0;
        while self.load(TWCR)? & FLAG == 0 {
            count += 1;
            held(count < 3000, || "TWINT stays 0".into())?;
            self.cycles(1);
        }
        self.cycles(1);
        self.load(TWSR)
    }

    fn go(&mut self, control: u8) -> Result<(), String> {
        self.store(TWCR, control)
    }

    /// The other one gives nine bits while this chip makes the clock. The levels of SDA.
    fn clocked(&mut self, gives: u16) -> Result<u16, String> {
        let mut levels = 0;
        for bit in (0..9).rev() {
            self.block.other.data = gives >> bit & 1 == 0;
            self.clock(true)?;
            self.cycles(1);
            levels = levels << 1 | u16::from(self.block.lines().data);
            self.clock(false)?;
            self.cycles(1);
        }
        self.block.other.data = false;
        Ok(levels)
    }

    /// The other one is the master and sends the first of nine bits. SCL is low before and afterwards.
    fn driven_in_part(&mut self, gives: u16, bits: std::ops::Range<u16>) -> Result<u16, String> {
        let mut levels = 0;
        for bit in bits {
            self.block.other.data = gives >> (8 - bit) & 1 == 0;
            self.cycles(10);
            self.block.other.clock = false;
            self.clock(true)?;
            self.cycles(5);
            levels = levels << 1 | u16::from(self.block.lines().data);
            self.cycles(5);
            self.block.other.clock = true;
            self.cycles(2);
        }
        self.block.other.data = false;
        self.cycles(3);
        Ok(levels)
    }

    fn driven(&mut self, gives: u16) -> Result<u16, String> {
        self.driven_in_part(gives, 0..9)
    }

    /// SDA changes while SCL is high: to low for a START, and to high for a STOP.
    fn marks(&mut self, is_start: bool) -> Result<(), String> {
        self.block.other.data = !is_start;
        self.cycles(10);
        self.block.other.clock = false;
        self.clock(true)?;
        self.cycles(10);
        self.block.other.data = is_start;
        self.cycles(10);
        self.block.other.clock = is_start;
        self.cycles(10);
        Ok(())
    }

    /// The other one makes a START and sends an address. The answer, and the number for the program.
    fn called(&mut self, address: u8) -> Result<(bool, u8), String> {
        self.marks(true)?;
        let levels = self.driven(nine(address, false))?;
        Ok((levels & 1 == 0, self.load(TWSR)?))
    }

    /// The program goes on, and the other one sends a byte. The same two.
    fn takes(&mut self, control: u8, byte: u8) -> Result<(bool, u8), String> {
        self.go(control)?;
        let levels = self.driven(nine(byte, false))?;
        Ok((levels & 1 == 0, self.load(TWSR)?))
    }

    /// The program gives a byte, and the other one reads it. What it reads, and the number for the program.
    fn gives(&mut self, control: u8, byte: u8, is_yes: bool) -> Result<(u8, u8), String> {
        self.store(TWDR, byte)?;
        self.go(control)?;
        let levels = self.driven(nine(0xFF, is_yes))?;
        Ok(((levels >> 1) as u8, self.load(TWSR)?))
    }

    /// A slave with this `TWAR`.
    fn slave(wrong: Option<Wrong>, address: u8) -> Result<Self, String> {
        let mut bench = Self::new(wrong);
        bench.store(TWAR, address)?;
        bench.go(ANSWERS | ENABLE)?;
        Ok(bench)
    }

    /// A master that has made its START.
    fn master(wrong: Option<Wrong>) -> Result<Self, String> {
        let mut bench = Self::new(wrong);
        bench.go(GO | START)?;
        same(bench.number()?, 0x08, "a START")?;
        Ok(bench)
    }

    /// It sends a byte, and the other one answers.
    fn sends(&mut self, byte: u8, is_yes: bool) -> Result<u8, String> {
        self.store(TWDR, byte)?;
        self.go(GO)?;
        self.clocked(nine(0xFF, is_yes))?;
        self.number()
    }

    /// Two masters send at once. The levels, and the number for the program.
    fn fights(&mut self, control: u8, byte: u8, other: u16) -> Result<(u16, u8), String> {
        self.block.other.clock = true;
        self.store(TWDR, byte)?;
        self.go(control)?;
        Ok((self.driven(other)?, self.number()?))
    }
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::master(wrong)?;
    for (at, value) in [
        (TWBR, 0x13),
        (TWSR, 0x03),
        (TWAR, 0x57),
        (TWDR, 0x9A),
        (TWAMR, 0x6E),
        (TWCR, 0x45),
    ] {
        bench.store(at, value)?;
    }
    for (at, value) in [
        (TWBR, 0x13),
        (TWSR, 0x0B),
        (TWAR, 0x57),
        (TWDR, 0x9A),
        (TWAMR, 0x6E),
        (TWCR, 0xC5),
    ] {
        bench.reads(at, value, "each at its place")?;
    }
    Ok(())
}

fn absent_bits(wrong: Option<Wrong>) -> Result<(), String> {
    Bench::new(wrong).has_no_absent_bits()
}

fn read_only(wrong: Option<Wrong>) -> Result<(), String> {
    Bench::new(wrong).ignores_a_store_to_what_is_read_only()
}

fn lines(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.go(ENABLE)?;
    same(bench.block.pulls(), Pulls::default(), "nothing to say")?;
    let mut bench = Bench::master(wrong)?;
    bench.store(TWDR, 0xA4)?;
    bench.go(GO)?;
    same(
        bench.clocked(0x1FF)?,
        nine(0xA4, false),
        "low for each zero",
    )
}

fn pins(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    same(bench.block.has_the_pins(), false, "TWEN is 0")?;
    bench.go(ENABLE)?;
    same(bench.block.has_the_pins(), true, "TWEN is 1")
}

/// A master in the middle of a byte, with this rate, and SCL has just gone high.
fn with_the_rate(wrong: Option<Wrong>, rate: u8, scale: u8) -> Result<Bench, String> {
    let mut bench = Bench::master(wrong)?;
    bench.store(TWBR, rate)?;
    bench.store(TWSR, scale)?;
    bench.go(GO)?;
    bench.clock(true)?;
    bench.clock(false)?;
    bench.clock(true)?;
    Ok(bench)
}

fn rate(wrong: Option<Wrong>) -> Result<(), String> {
    for (rate, scale, period) in [
        (0, 0, 16),
        (10, 0, 36),
        (10, 1, 96),
        (3, 2, 112),
        (1, 3, 144),
        (255, 0, 526),
    ] {
        let mut bench = with_the_rate(wrong, rate, scale)?;
        let found = bench.clock(false)? + bench.clock(true)?;
        same(
            found,
            period,
            &format!("the period with TWBR at {rate} and TWPS at {scale}"),
        )?;
    }
    Ok(())
}

/// The choice: two of the same length.
fn halves(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = with_the_rate(wrong, 10, 0)?;
    same(
        (bench.clock(false)?, bench.clock(true)?),
        (18, 18),
        "high and low",
    )
}

/// The choice: from the next half on.
fn rate_change(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = with_the_rate(wrong, 10, 0)?;
    bench.cycles(5);
    bench.store(TWBR, 0)?;
    same(
        (6 + bench.clock(false)?, bench.clock(true)?),
        (18, 8),
        "this half and the next",
    )?;
    let mut bench = Bench::master(wrong)?;
    bench.store(TWBR, 10)?;
    bench.go(GO)?;
    same(bench.clock(true)?, 18, "a whole half after TWINT")
}

fn synchronize(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = with_the_rate(wrong, 10, 0)?;
    bench.cycles(5);
    bench.block.other.clock = true;
    bench.cycles(1);
    bench.block.other.clock = false;
    same(
        (1 + bench.clock(true)?, bench.clock(false)?),
        (18, 18),
        "low since the other one, and high",
    )
}

fn stretch(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = with_the_rate(wrong, 10, 0)?;
    bench.clock(false)?;
    bench.block.other.clock = true;
    bench.cycles(27);
    bench.block.other.clock = false;
    same(bench.block.lines().clock, true, "nobody pulls it")?;
    same(bench.clock(false)?, 18, "a whole high half")
}

fn start(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.go(ENABLE)?;
    bench.marks(true)?;
    bench.go(GO | START)?;
    bench.driven(0x1FF)?;
    same(
        (bench.block.starts, bench.block.pulls()),
        (1, Pulls::default()),
        "the bus is busy",
    )?;
    bench.marks(false)?;
    same(bench.number()?, 0x08, "it is free")?;
    same(
        (bench.block.starts, bench.block.stops),
        (2, 1),
        "on the wires",
    )
}

/// The choice: half a period for each.
fn start_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.go(GO | START)?;
    let data =
        |bench: &mut Bench, is_high| bench.until("SDA changes", |odd| odd.lines().data == is_high);
    same(
        (data(&mut bench, false)?, bench.clock(false)?),
        (8, 8),
        "SDA and then SCL go low",
    )?;
    bench.number()?;
    bench.go(GO | START)?;
    same(
        (
            bench.clock(true)?,
            data(&mut bench, false)?,
            bench.clock(false)?,
        ),
        (8, 8, 8),
        "a second START",
    )?;
    bench.number()?;
    bench.go(GO | STOP)?;
    same(
        (bench.clock(true)?, data(&mut bench, true)?),
        (8, 8),
        "a STOP",
    )?;
    let mut bench = Bench::new(wrong);
    bench.go(GO | START)?;
    bench.cycles(5);
    bench.block.other.data = true;
    bench.cycles(30);
    bench.block.other.data = false;
    same(data(&mut bench, false)?, 8, "after the STOP of another one")
}

/// The choice: it is free if both wires are high.
fn unknown_bus(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.marks(true)?;
    bench.block.other = Pulls {
        clock: true,
        data: false,
    };
    bench.go(GO | START)?;
    bench.cycles(50);
    same(bench.block.pulls(), Pulls::default(), "SCL is low")?;
    bench.block.other = Pulls {
        clock: false,
        data: false,
    };
    bench.cycles(8);
    same(
        bench.block.pulls().data,
        true,
        "both are high for half a period",
    )?;
    let mut bench = Bench::new(wrong);
    bench.go(ENABLE)?;
    bench.marks(true)?;
    bench.go(0)?;
    bench.block.other = Pulls::default();
    bench.go(GO | START)?;
    bench.cycles(8);
    same(
        bench.block.pulls().data,
        true,
        "a START from before TWEN was 0 is forgotten",
    )
}

fn started(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::master(wrong)?;
    bench.sends(0xA0, true)?;
    bench.go(GO | START)?;
    same(bench.number()?, 0x10, "a second START")?;
    bench.sends(0xA0, true)?;
    bench.go(GO | START)?;
    bench.clock(true)?;
    bench.cycles(2);
    bench.block.other.data = true;
    same(bench.number()?, 0x10, "one that another master begins")
}

fn again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::master(wrong)?;
    bench.sends(0xA0, true)?;
    bench.go(GO | START)?;
    bench.number()?;
    same(
        (bench.block.starts, bench.block.stops),
        (2, 0),
        "on the wires",
    )
}

fn order(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::master(wrong)?;
    bench.sends(0xA0, true)?;
    bench.store(TWDR, 0x16)?;
    bench.go(GO)?;
    same(bench.clocked(0x1FF)?, 0b0_0010_1101, "the bits of 0x16")?;
    let mut bench = Bench::slave(wrong, 0xFF)?;
    bench.called(0)?;
    bench.takes(GO_YES, 0x16)?;
    bench.reads(TWDR, 0x16, "and back")
}

fn address(wrong: Option<Wrong>) -> Result<(), String> {
    for (byte, is_yes, wanted) in [
        (0xA0, true, 0x18),
        (0xA0, false, 0x20),
        (0xA1, true, 0x40),
        (0xA1, false, 0x48),
    ] {
        let mut bench = Bench::master(wrong)?;
        same(
            bench.sends(byte, is_yes)?,
            wanted,
            &format!("{byte:#x}, and {is_yes}"),
        )?;
    }
    Ok(())
}

fn send(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::master(wrong)?;
    bench.sends(0xA0, true)?;
    for (is_yes, wanted) in [(true, 0x28), (true, 0x28), (false, 0x30)] {
        same(
            bench.sends(0x55, is_yes)?,
            wanted,
            &format!("the answer {is_yes}"),
        )?;
    }
    Ok(())
}

fn receive(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::master(wrong)?;
    bench.sends(0xA1, true)?;
    for (control, byte, is_yes, wanted) in [
        (GO_YES, 0x5A, true, 0x50),
        (GO_YES, 0xC3, true, 0x50),
        (GO, 0x99, false, 0x58),
    ] {
        bench.go(control)?;
        same(
            bench.clocked(nine(byte, false))?,
            nine(byte, is_yes),
            "the byte and the answer",
        )?;
        same(bench.number()?, wanted, "the number")?;
        bench.reads(TWDR, byte, "the byte")?;
    }
    Ok(())
}

/// The choice: the next byte.
fn no_row(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::master(wrong)?;
    bench.sends(0xA1, false)?;
    for byte in [0x5A, 0x5B] {
        bench.go(GO)?;
        bench.clocked(nine(byte, false))?;
        same(
            (bench.number()?, bench.load(TWDR)?),
            (0x58, byte),
            "one more byte",
        )?;
    }
    Ok(())
}

fn stop(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::master(wrong)?;
    bench.sends(0xA0, true)?;
    bench.go(GO | STOP)?;
    bench.reads(TWCR, ENABLE | STOP, "on its way")?;
    bench.cycles(100);
    bench.reads(TWCR, ENABLE, "over")?;
    same(
        (bench.block.starts, bench.block.stops),
        (1, 1),
        "on the wires",
    )?;
    same(
        bench.block.lines(),
        Lines {
            clock: true,
            data: true,
        },
        "nobody pulls a wire",
    )
}

fn stop_start(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::master(wrong)?;
    bench.sends(0xA0, true)?;
    bench.go(GO | STOP | START)?;
    same(bench.number()?, 0x08, "a START that follows a STOP")?;
    same(
        (bench.block.starts, bench.block.stops),
        (2, 1),
        "on the wires",
    )
}

fn lost(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::master(wrong)?;
    bench.sends(0xA0, true)?;
    let other = nine(0b1011_1111, false);
    same(
        bench.fights(GO, 0b1100_0000, other)?,
        (other, 0x38),
        "in a byte",
    )?;
    let mut bench = Bench::master(wrong)?;
    let other = nine(0b0111_1110, false);
    same(
        bench.fights(GO_YES, 0b1000_0000, other)?,
        (other, 0x38),
        "in an address",
    )?;
    let mut bench = Bench::master(wrong)?;
    bench.sends(0xA1, true)?;
    same(
        bench.fights(GO, 0, nine(0xFF, true))?,
        (nine(0xFF, true), 0x38),
        "in a no",
    )
}

fn lost_called(wrong: Option<Wrong>) -> Result<(), String> {
    let lost = |byte, wanted| {
        let mut bench = Bench::master(wrong)?;
        bench.store(TWAR, OWN | GENERAL)?;
        same(
            bench.fights(GO_YES, 0xFE, nine(byte, false))?,
            (nine(byte, true), wanted),
            "an own address",
        )?;
        Ok::<_, String>(bench)
    };
    same(
        lost(OWN, 0x68)?.takes(GO_YES, 0x99)?,
        (true, 0x80),
        "a byte for this chip",
    )?;
    same(
        lost(0, 0x78)?.takes(GO_YES, 0x99)?,
        (true, 0x90),
        "a byte for all",
    )?;
    same(
        lost(OWN | 1, 0xB0)?.gives(GO_YES, 0x5A, true)?,
        (0x5A, 0xB8),
        "a byte from this chip",
    )
}

/// The choice: it does not.
fn lost_clock(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::master(wrong)?;
    bench.block.other.clock = true;
    bench.store(TWDR, 0xFE)?;
    bench.go(GO)?;
    bench.driven_in_part(0, 0..2)?;
    bench.block.other.clock = false;
    same(
        bench.block.lines().clock,
        true,
        "the other one lets SCL go early",
    )
}

fn called(wrong: Option<Wrong>) -> Result<(), String> {
    let calls = [
        (OWN, (true, 0x60)),
        (OWN | 1, (true, 0xA8)),
        (OWN + 2, (false, NOTHING)),
        (OWN ^ 0x80, (false, NOTHING)),
    ];
    for (byte, wanted) in calls {
        let mut bench = Bench::slave(wrong, OWN)?;
        same(
            bench.called(byte)?,
            wanted,
            &format!("{byte:#x} on the bus"),
        )?;
    }
    Ok(())
}

fn called_not(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::slave(wrong, OWN)?;
    bench.go(ENABLE)?;
    same(bench.called(OWN)?, (false, NOTHING), "TWEA is 0")?;
    bench.go(ENABLE | ANSWERS)?;
    same(bench.called(OWN)?, (true, 0x60), "TWEA is 1")
}

fn called_all(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::slave(wrong, OWN)?;
    same(bench.called(0)?, (false, NOTHING), "TWGCE is 0")?;
    bench.store(TWAR, OWN | GENERAL)?;
    same(bench.called(0)?, (true, 0x70), "TWGCE is 1")
}

/// The choice: nothing.
fn call_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::slave(wrong, OWN | GENERAL)?;
    same(bench.called(1)?, (false, NOTHING), "0x01 on the bus")
}

/// The choice: that of a general call.
fn call_first(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::slave(wrong, OWN | GENERAL)?;
    bench.store(TWAMR, 0xFE)?;
    same(
        bench.called(0)?,
        (true, 0x70),
        "every address is the own one",
    )
}

fn mask(wrong: Option<Wrong>) -> Result<(), String> {
    for (byte, wanted) in [
        (0x30, 0x60),
        (0x32, 0x60),
        (0x38, 0x60),
        (0x3A, 0x60),
        (0x34, NOTHING),
        (0xB0, NOTHING),
    ] {
        let mut bench = Bench::slave(wrong, OWN)?;
        bench.store(TWAMR, 0x0A)?;
        same(
            bench.called(byte)?.1,
            wanted,
            &format!("{byte:#x} on the bus"),
        )?;
    }
    Ok(())
}

fn take(wrong: Option<Wrong>) -> Result<(), String> {
    for (address, wanted) in [(OWN, 0x80), (0, 0x90)] {
        let mut bench = Bench::slave(wrong, OWN | GENERAL)?;
        bench.called(address)?;
        for byte in [0x99, 0x66] {
            same(bench.takes(GO_YES, byte)?, (true, wanted), "a byte")?;
            bench.reads(TWDR, byte, "the byte")?;
        }
    }
    Ok(())
}

fn take_last(wrong: Option<Wrong>) -> Result<(), String> {
    for (address, wanted) in [(0, 0x98), (OWN, 0x88)] {
        let mut bench = Bench::slave(wrong, OWN | GENERAL)?;
        bench.called(address)?;
        same(bench.takes(GO, 0x99)?, (false, wanted), "the last byte")?;
        same(
            bench.takes(GO_YES, 0x99)?,
            (false, NOTHING),
            "not for this chip",
        )?;
    }
    Ok(())
}

fn ended(wrong: Option<Wrong>) -> Result<(), String> {
    for (byte, is_start) in [(OWN, false), (OWN, true), (OWN | 1, true)] {
        let mut bench = Bench::slave(wrong, OWN)?;
        bench.called(byte)?;
        // A slave that gives a zero would keep SDA low.
        bench.store(TWDR, 0xFF)?;
        bench.go(GO_YES)?;
        bench.marks(is_start)?;
        bench.reads(TWCR, GO_YES, "TWINT")?;
        bench.reads(TWSR, 0xA0, &format!("{byte:#x}, and a START: {is_start}"))?;
        if is_start {
            same(
                bench.takes(GO_YES, OWN)?,
                (true, 0x60),
                "the address after it",
            )?;
        } else {
            bench.go(GO_YES)?;
            same(bench.called(OWN)?, (true, 0x60), "the next transfer")?;
        }
    }
    Ok(())
}

fn give(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::slave(wrong, OWN)?;
    bench.called(OWN | 1)?;
    same(bench.gives(GO_YES, 0x5A, true)?, (0x5A, 0xB8), "a yes")?;
    same(bench.gives(GO_YES, 0x43, false)?, (0x43, 0xC0), "a no")?;
    same(
        bench.gives(GO_YES, 0x12, false)?,
        (0xFF, NOTHING),
        "after it",
    )
}

fn give_last(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::slave(wrong, OWN)?;
    bench.called(OWN | 1)?;
    same(
        bench.gives(GO, 0x5A, true)?,
        (0x5A, 0xC8),
        "a yes after the last byte",
    )?;
    same(
        bench.gives(GO_YES, 0x12, true)?,
        (0xFF, NOTHING),
        "after it",
    )
}

/// The choice: at the ninth bit.
fn enable_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::slave(wrong, OWN)?;
    bench.called(OWN)?;
    bench.go(GO)?;
    bench.driven_in_part(0x1FF, 0..5)?;
    bench.go(ENABLE | ANSWERS)?;
    same(
        bench.driven_in_part(0x1FF, 5..9)?,
        0b1110,
        "TWEA becomes 1 within the byte",
    )
}

fn hold(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::slave(wrong, OWN)?;
    bench.called(OWN)?;
    bench.block.other.clock = false;
    let mut master = Bench::master(wrong)?;
    for bench in [&mut bench, &mut master] {
        for _ in 0..100 {
            bench.cycles(1);
            same(
                bench.block.lines(),
                Lines {
                    clock: false,
                    data: true,
                },
                "TWINT is 1",
            )?;
        }
    }
    Ok(())
}

/// The choice: at once.
fn release(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::slave(wrong, OWN)?;
    bench.called(OWN)?;
    bench.block.other.clock = false;
    same(bench.block.lines().clock, false, "before")?;
    bench.go(GO_YES)?;
    same(bench.block.lines().clock, true, "after")
}

/// The choice: in the next cycle, which sees it.
fn data_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::master(wrong)?;
    bench.store(TWDR, 0x80)?;
    bench.go(GO)?;
    bench.clock(true)?;
    bench.clock(false)?;
    same(bench.block.lines().data, true, "the first bit")?;
    bench.cycles(1);
    same(bench.block.lines().data, false, "the second")
}

fn flag(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::master(wrong)?;
    bench.go(ENABLE | INTERRUPTS)?;
    bench.reads(TWCR, FLAG | ENABLE | INTERRUPTS, "a zero leaves it")?;
    bench.cycles(100);
    same(
        bench.block.requests(),
        true,
        "it stays until the program clears it",
    )?;
    bench.go(GO)?;
    bench.reads(TWCR, ENABLE, "a one clears it")
}

fn interrupt(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::master(wrong)?;
    same(bench.block.requests(), false, "TWIE is 0")?;
    bench.go(ENABLE | INTERRUPTS)?;
    same(bench.block.requests(), true, "TWIE is 1")?;
    bench.go(GO | INTERRUPTS)?;
    same(bench.block.requests(), false, "TWINT is 0")
}

fn status(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::master(wrong)?;
    bench.reads(TWSR, 0x08, "TWINT is 1")?;
    bench.go(GO)?;
    for _ in 0..140 {
        bench.reads(TWSR, NOTHING, "TWINT is 0")?;
        bench.cycles(1);
    }
    Ok(())
}

fn status_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.go(GO | START)?;
    bench.until("TWINT", |odd| odd.twi.is_set)?;
    bench.reads(TWSR, NOTHING, "in the same cycle")?;
    bench.cycles(1);
    bench.reads(TWSR, 0x08, "one later")
}

fn collision(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.go(GO | START)?;
    bench.store(TWDR, 0x12)?;
    bench.reads(TWDR, 0xFF, "too early")?;
    bench.reads(TWCR, 0x2C, "TWWC")?;
    bench.number()?;
    bench.reads(TWCR, 0xAC, "it stays")?;
    bench.store(TWDR, 0x12)?;
    bench.reads(TWDR, 0x12, "in time")?;
    bench.reads(TWCR, 0xA4, "no TWWC")
}

fn last_byte(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::master(wrong)?;
    bench.sends(0xA6, true)?;
    bench.reads(TWDR, 0xA6, "sent")?;
    bench.fights(GO, 0xF0, nine(0xC5, true))?;
    bench.reads(TWDR, 0xC5, "lost")
}

/// So many bits of a byte, and then SDA changes while SCL is high.
fn broken_after(bench: &mut Bench, bits: u16, is_start: bool) -> Result<(), String> {
    bench.driven_in_part(0x1FF, 0..bits)?;
    bench.marks(is_start)
}

fn error(wrong: Option<Wrong>) -> Result<(), String> {
    for is_start in [false, true] {
        for bits in [1, 4, 7, 8] {
            let mut bench = Bench::slave(wrong, OWN)?;
            bench.called(OWN)?;
            bench.go(GO)?;
            broken_after(&mut bench, bits, is_start)?;
            bench.reads(TWCR, GO, &format!("TWINT after {bits} bits"))?;
            bench.reads(TWSR, 0, &format!("a START, {is_start}, after {bits} bits"))?;
        }
    }
    let mut bench = Bench::slave(wrong, OWN)?;
    bench.marks(true)?;
    broken_after(&mut bench, 3, false)?;
    bench.reads(TWSR, 0, "in an address")?;
    let mut bench = Bench::master(wrong)?;
    bench.store(TWDR, 0xFF)?;
    bench.go(GO)?;
    bench.clock(true)?;
    bench.cycles(2);
    bench.block.other.data = true;
    bench.cycles(3);
    bench.reads(TWSR, 0, "a START against a master")?;
    for is_start in [false, true] {
        let mut bench = Bench::slave(wrong, OWN)?;
        bench.marks(true)?;
        bench.marks(is_start)?;
        bench.reads(TWCR, ENABLE | ANSWERS, "no bit has come yet")?;
        same(bench.called(OWN)?, (true, 0x60), "the address after it")?;
    }
    Ok(())
}

/// The choice: it does not, and a START begins a new transfer for it.
fn error_others(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::slave(wrong, OWN)?;
    bench.called(0x50)?;
    broken_after(&mut bench, 4, true)?;
    bench.reads(TWCR, ENABLE | ANSWERS, "TWINT stays 0")?;
    same(
        bench.driven(nine(OWN, false))? & 1,
        0,
        "the address after it",
    )
}

/// A slave that has seen an error, on a free bus.
fn after_an_error(wrong: Option<Wrong>) -> Result<Bench, String> {
    let mut bench = Bench::slave(wrong, OWN)?;
    bench.called(OWN)?;
    bench.go(GO)?;
    broken_after(&mut bench, 4, false)?;
    bench.reads(TWSR, 0, "an error")?;
    Ok(bench)
}

fn error_stop(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = after_an_error(wrong)?;
    bench.go(GO_YES | STOP)?;
    bench.reads(TWCR, ENABLE | ANSWERS, "TWSTO is cleared")?;
    for _ in 0..100 {
        same(bench.block.pulls(), Pulls::default(), "both wires are free")?;
        bench.cycles(1);
    }
    same(bench.called(OWN)?, (true, 0x60), "the next transfer")
}

/// The choice: it is over too.
fn error_leave(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = after_an_error(wrong)?;
    bench.go(GO_YES)?;
    bench.reads(TWCR, ENABLE | ANSWERS, "TWINT is cleared")?;
    same(bench.called(OWN)?, (true, 0x60), "the next transfer")
}

fn slave_stop(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::slave(wrong, OWN)?;
    bench.called(OWN)?;
    bench.go(GO_YES | STOP)?;
    bench.reads(TWCR, ENABLE | ANSWERS, "TWSTO is cleared")?;
    same(
        bench.driven(nine(0x99, false))? & 1,
        1,
        "nobody has called it",
    )?;
    let mut bench = Bench::slave(wrong, OWN)?;
    bench.called(OWN | 1)?;
    bench.store(TWDR, 0)?;
    bench.go(GO_YES)?;
    bench.driven_in_part(0x1FF, 0..3)?;
    bench.go(ENABLE | ANSWERS | STOP)?;
    bench.reads(TWCR, ENABLE | ANSWERS, "TWSTO is cleared within a byte")?;
    same(bench.block.pulls(), Pulls::default(), "it lets SDA go")
}

fn off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::master(wrong)?;
    bench.store(TWDR, 0)?;
    bench.go(GO)?;
    bench.cycles(40);
    same(bench.block.pulls().data, true, "a zero on its way")?;
    bench.go(0)?;
    for _ in 0..100 {
        same(bench.block.pulls(), Pulls::default(), "TWEN is 0")?;
        bench.cycles(1);
    }
    Ok(())
}

/// The choice: 0.
fn off_flag(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::master(wrong)?;
    bench.go(0)?;
    bench.reads(TWCR, 0, "TWEN is 0")?;
    bench.go(ENABLE)?;
    bench.reads(TWCR, ENABLE, "and 1 again")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::master(wrong)?;
    for (at, value) in [
        (TWBR, 0x12),
        (TWSR, 0x03),
        (TWAR, 0x57),
        (TWDR, 0x9A),
        (TWAMR, 0x6E),
        (TWCR, 0x65),
    ] {
        bench.store(at, value)?;
    }
    bench.block.reset();
    for (at, value) in [
        (TWBR, 0),
        (TWSR, 0xF8),
        (TWAR, 0xFE),
        (TWDR, 0xFF),
        (TWAMR, 0),
        (TWCR, 0),
    ] {
        bench.reads(at, value, "after a reset")?;
    }
    same(bench.block.pulls(), Pulls::default(), "after a reset")
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/atmega328p-twi-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}

//! The 16550's contract checks, realized (`P5-BOARD.15` slice b).
//!
//! [`crate::contract`] says what a check is, and [`wrong`] has the serial ports that each break one
//! of the contract's 46 obligations.
//!
//! Fourteen obligations record what the data sheet leaves open. Their examinations hold the model
//! to its own choice, which is not a fact about the part: the first line of each says so.
use super::frame::half_bits;
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};

mod wrong;
use wrong::{Port, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-16550-MAP-POS",
        obligation: "OB-16550-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-16550-MAP-NEG",
        obligation: "OB-16550-MAP",
        evidence: Evidence::Refuses(map, Wrong::Swapped),
    },
    ContractCheck {
        id: "CHK-16550-DLAB-POS",
        obligation: "OB-16550-DLAB",
        evidence: Evidence::Keeps(dlab),
    },
    ContractCheck {
        id: "CHK-16550-DLAB-NEG",
        obligation: "OB-16550-DLAB",
        evidence: Evidence::Refuses(dlab, Wrong::IgnoresTheDivisorBit),
    },
    ContractCheck {
        id: "CHK-16550-BUS-POS",
        obligation: "OB-16550-BUS",
        evidence: Evidence::Keeps(bus),
    },
    ContractCheck {
        id: "CHK-16550-BUS-NEG",
        obligation: "OB-16550-BUS",
        evidence: Evidence::Refuses(bus, Wrong::SeesMoreAddressLines),
    },
    ContractCheck {
        id: "CHK-16550-RESET-POS",
        obligation: "OB-16550-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-16550-RESET-NEG",
        obligation: "OB-16550-RESET",
        evidence: Evidence::Refuses(reset, Wrong::KeepsTheEnables),
    },
    ContractCheck {
        id: "CHK-16550-RESET-KEEPS-POS",
        obligation: "OB-16550-RESET-KEEPS",
        evidence: Evidence::Keeps(reset_keeps),
    },
    ContractCheck {
        id: "CHK-16550-RESET-KEEPS-NEG",
        obligation: "OB-16550-RESET-KEEPS",
        evidence: Evidence::Refuses(reset_keeps, Wrong::ClearsTheScratch),
    },
    ContractCheck {
        id: "CHK-16550-IER-POS",
        obligation: "OB-16550-IER",
        evidence: Evidence::Keeps(ier),
    },
    ContractCheck {
        id: "CHK-16550-IER-NEG",
        obligation: "OB-16550-IER",
        evidence: Evidence::Refuses(ier, Wrong::KeepsHighEnables),
    },
    ContractCheck {
        id: "CHK-16550-IIR-POS",
        obligation: "OB-16550-IIR",
        evidence: Evidence::Keeps(iir),
    },
    ContractCheck {
        id: "CHK-16550-IIR-NEG",
        obligation: "OB-16550-IIR",
        evidence: Evidence::Refuses(iir, Wrong::HidesTheFifos),
    },
    ContractCheck {
        id: "CHK-16550-INTERRUPT-CLEAR-POS",
        obligation: "OB-16550-INTERRUPT-CLEAR",
        evidence: Evidence::Keeps(interrupt_clear),
    },
    ContractCheck {
        id: "CHK-16550-INTERRUPT-CLEAR-NEG",
        obligation: "OB-16550-INTERRUPT-CLEAR",
        evidence: Evidence::Refuses(interrupt_clear, Wrong::AnyReadClears),
    },
    ContractCheck {
        id: "CHK-16550-INTRPT-POS",
        obligation: "OB-16550-INTRPT",
        evidence: Evidence::Keeps(intrpt),
    },
    ContractCheck {
        id: "CHK-16550-INTRPT-NEG",
        obligation: "OB-16550-INTRPT",
        evidence: Evidence::Refuses(intrpt, Wrong::PinIgnoresTheEnables),
    },
    ContractCheck {
        id: "CHK-16550-FCR-POS",
        obligation: "OB-16550-FCR",
        evidence: Evidence::Keeps(fcr),
    },
    ContractCheck {
        id: "CHK-16550-FCR-NEG",
        obligation: "OB-16550-FCR",
        evidence: Evidence::Refuses(fcr, Wrong::KeepsCharactersOnChange),
    },
    ContractCheck {
        id: "CHK-16550-TRIGGER-POS",
        obligation: "OB-16550-TRIGGER",
        evidence: Evidence::Keeps(trigger),
    },
    ContractCheck {
        id: "CHK-16550-TRIGGER-NEG",
        obligation: "OB-16550-TRIGGER",
        evidence: Evidence::Refuses(trigger, Wrong::TriggersAtSixteen),
    },
    ContractCheck {
        id: "CHK-16550-FCR-RESERVED-POS",
        obligation: "OB-16550-FCR-RESERVED",
        evidence: Evidence::Keeps(fcr_reserved),
    },
    ContractCheck {
        id: "CHK-16550-FCR-RESERVED-NEG",
        obligation: "OB-16550-FCR-RESERVED",
        evidence: Evidence::Refuses(fcr_reserved, Wrong::ClaimsSixtyFourPlaces),
    },
    ContractCheck {
        id: "CHK-16550-FCR-ERRORS-POS",
        obligation: "OB-16550-FCR-ERRORS",
        evidence: Evidence::Keeps(fcr_errors),
    },
    ContractCheck {
        id: "CHK-16550-FCR-ERRORS-NEG",
        obligation: "OB-16550-FCR-ERRORS",
        evidence: Evidence::Refuses(fcr_errors, Wrong::ClearDropsErrors),
    },
    ContractCheck {
        id: "CHK-16550-RBR-POS",
        obligation: "OB-16550-RBR",
        evidence: Evidence::Keeps(rbr),
    },
    ContractCheck {
        id: "CHK-16550-RBR-NEG",
        obligation: "OB-16550-RBR",
        evidence: Evidence::Refuses(rbr, Wrong::ReadsNewestFirst),
    },
    ContractCheck {
        id: "CHK-16550-RBR-EMPTY-POS",
        obligation: "OB-16550-RBR-EMPTY",
        evidence: Evidence::Keeps(rbr_empty),
    },
    ContractCheck {
        id: "CHK-16550-RBR-EMPTY-NEG",
        obligation: "OB-16550-RBR-EMPTY",
        evidence: Evidence::Refuses(rbr_empty, Wrong::OnesWhenEmpty),
    },
    ContractCheck {
        id: "CHK-16550-RBR-UPPER-POS",
        obligation: "OB-16550-RBR-UPPER",
        evidence: Evidence::Keeps(rbr_upper),
    },
    ContractCheck {
        id: "CHK-16550-RBR-UPPER-NEG",
        obligation: "OB-16550-RBR-UPPER",
        evidence: Evidence::Refuses(rbr_upper, Wrong::OnesAboveTheCharacter),
    },
    ContractCheck {
        id: "CHK-16550-THR-POS",
        obligation: "OB-16550-THR",
        evidence: Evidence::Keeps(thr),
    },
    ContractCheck {
        id: "CHK-16550-THR-NEG",
        obligation: "OB-16550-THR",
        evidence: Evidence::Refuses(thr, Wrong::SendsNewestFirst),
    },
    ContractCheck {
        id: "CHK-16550-THR-FULL-POS",
        obligation: "OB-16550-THR-FULL",
        evidence: Evidence::Keeps(thr_full),
    },
    ContractCheck {
        id: "CHK-16550-THR-FULL-NEG",
        obligation: "OB-16550-THR-FULL",
        evidence: Evidence::Refuses(thr_full, Wrong::ReplacesWhenFull),
    },
    ContractCheck {
        id: "CHK-16550-LCR-FORMAT-POS",
        obligation: "OB-16550-LCR-FORMAT",
        evidence: Evidence::Keeps(lcr_format),
    },
    ContractCheck {
        id: "CHK-16550-LCR-FORMAT-NEG",
        obligation: "OB-16550-LCR-FORMAT",
        evidence: Evidence::Refuses(lcr_format, Wrong::AlwaysEightBits),
    },
    ContractCheck {
        id: "CHK-16550-LCR-BREAK-POS",
        obligation: "OB-16550-LCR-BREAK",
        evidence: Evidence::Keeps(lcr_break),
    },
    ContractCheck {
        id: "CHK-16550-LCR-BREAK-NEG",
        obligation: "OB-16550-LCR-BREAK",
        evidence: Evidence::Refuses(lcr_break, Wrong::BreakStopsTheTransmitter),
    },
    ContractCheck {
        id: "CHK-16550-LSR-DR-POS",
        obligation: "OB-16550-LSR-DR",
        evidence: Evidence::Keeps(lsr_dr),
    },
    ContractCheck {
        id: "CHK-16550-LSR-DR-NEG",
        obligation: "OB-16550-LSR-DR",
        evidence: Evidence::Refuses(lsr_dr, Wrong::ReadyUntilStatusIsRead),
    },
    ContractCheck {
        id: "CHK-16550-LSR-OE-POS",
        obligation: "OB-16550-LSR-OE",
        evidence: Evidence::Keeps(lsr_oe),
    },
    ContractCheck {
        id: "CHK-16550-LSR-OE-NEG",
        obligation: "OB-16550-LSR-OE",
        evidence: Evidence::Refuses(lsr_oe, Wrong::PutsTheOverrunIn),
    },
    ContractCheck {
        id: "CHK-16550-LSR-ERRORS-POS",
        obligation: "OB-16550-LSR-ERRORS",
        evidence: Evidence::Keeps(lsr_errors),
    },
    ContractCheck {
        id: "CHK-16550-LSR-ERRORS-NEG",
        obligation: "OB-16550-LSR-ERRORS",
        evidence: Evidence::Refuses(lsr_errors, Wrong::ShowsErrorsAtOnce),
    },
    ContractCheck {
        id: "CHK-16550-LSR-LINE-STATUS-POS",
        obligation: "OB-16550-LSR-LINE-STATUS",
        evidence: Evidence::Keeps(lsr_line_status),
    },
    ContractCheck {
        id: "CHK-16550-LSR-LINE-STATUS-NEG",
        obligation: "OB-16550-LSR-LINE-STATUS",
        evidence: Evidence::Refuses(lsr_line_status, Wrong::SilentOverrun),
    },
    ContractCheck {
        id: "CHK-16550-LSR-THRE-POS",
        obligation: "OB-16550-LSR-THRE",
        evidence: Evidence::Keeps(lsr_thre),
    },
    ContractCheck {
        id: "CHK-16550-LSR-THRE-NEG",
        obligation: "OB-16550-LSR-THRE",
        evidence: Evidence::Refuses(lsr_thre, Wrong::EmptyWithAPlaceFree),
    },
    ContractCheck {
        id: "CHK-16550-LSR-FIFO-ERROR-POS",
        obligation: "OB-16550-LSR-FIFO-ERROR",
        evidence: Evidence::Keeps(lsr_fifo_error),
    },
    ContractCheck {
        id: "CHK-16550-LSR-FIFO-ERROR-NEG",
        obligation: "OB-16550-LSR-FIFO-ERROR",
        evidence: Evidence::Refuses(lsr_fifo_error, Wrong::NoFifoError),
    },
    ContractCheck {
        id: "CHK-16550-LSR-WRITE-POS",
        obligation: "OB-16550-LSR-WRITE",
        evidence: Evidence::Keeps(lsr_write),
    },
    ContractCheck {
        id: "CHK-16550-LSR-WRITE-NEG",
        obligation: "OB-16550-LSR-WRITE",
        evidence: Evidence::Refuses(lsr_write, Wrong::StatusTakesWrites),
    },
    ContractCheck {
        id: "CHK-16550-RX-INTERRUPT-POS",
        obligation: "OB-16550-RX-INTERRUPT",
        evidence: Evidence::Keeps(rx_interrupt),
    },
    ContractCheck {
        id: "CHK-16550-RX-INTERRUPT-NEG",
        obligation: "OB-16550-RX-INTERRUPT",
        evidence: Evidence::Refuses(rx_interrupt, Wrong::InterruptsAtOne),
    },
    ContractCheck {
        id: "CHK-16550-TIMEOUT-POS",
        obligation: "OB-16550-TIMEOUT",
        evidence: Evidence::Keeps(timeout),
    },
    ContractCheck {
        id: "CHK-16550-TIMEOUT-NEG",
        obligation: "OB-16550-TIMEOUT",
        evidence: Evidence::Refuses(timeout, Wrong::ArrivalKeepsCounting),
    },
    ContractCheck {
        id: "CHK-16550-TIMEOUT-ENABLE-POS",
        obligation: "OB-16550-TIMEOUT-ENABLE",
        evidence: Evidence::Keeps(timeout_enable),
    },
    ContractCheck {
        id: "CHK-16550-TIMEOUT-ENABLE-NEG",
        obligation: "OB-16550-TIMEOUT-ENABLE",
        evidence: Evidence::Refuses(timeout_enable, Wrong::TimeoutByLineStatus),
    },
    ContractCheck {
        id: "CHK-16550-TIMEOUT-TIE-POS",
        obligation: "OB-16550-TIMEOUT-TIE",
        evidence: Evidence::Keeps(timeout_tie),
    },
    ContractCheck {
        id: "CHK-16550-TIMEOUT-TIE-NEG",
        obligation: "OB-16550-TIMEOUT-TIE",
        evidence: Evidence::Refuses(timeout_tie, Wrong::TimeoutFirst),
    },
    ContractCheck {
        id: "CHK-16550-THRE-INTERRUPT-POS",
        obligation: "OB-16550-THRE-INTERRUPT",
        evidence: Evidence::Keeps(thre_interrupt),
    },
    ContractCheck {
        id: "CHK-16550-THRE-INTERRUPT-NEG",
        obligation: "OB-16550-THRE-INTERRUPT",
        evidence: Evidence::Refuses(thre_interrupt, Wrong::SilentWhenEnabled),
    },
    ContractCheck {
        id: "CHK-16550-THRE-DELAY-POS",
        obligation: "OB-16550-THRE-DELAY",
        evidence: Evidence::Keeps(thre_delay),
    },
    ContractCheck {
        id: "CHK-16550-THRE-DELAY-NEG",
        obligation: "OB-16550-THRE-DELAY",
        evidence: Evidence::Refuses(thre_delay, Wrong::NeverDelays),
    },
    ContractCheck {
        id: "CHK-16550-POLLED-POS",
        obligation: "OB-16550-POLLED",
        evidence: Evidence::Keeps(polled),
    },
    ContractCheck {
        id: "CHK-16550-POLLED-NEG",
        obligation: "OB-16550-POLLED",
        evidence: Evidence::Refuses(polled, Wrong::PolledStillNames),
    },
    ContractCheck {
        id: "CHK-16550-MCR-POS",
        obligation: "OB-16550-MCR",
        evidence: Evidence::Keeps(mcr),
    },
    ContractCheck {
        id: "CHK-16550-MCR-NEG",
        obligation: "OB-16550-MCR",
        evidence: Evidence::Refuses(mcr, Wrong::KeepsHighModemBits),
    },
    ContractCheck {
        id: "CHK-16550-LOOP-POS",
        obligation: "OB-16550-LOOP",
        evidence: Evidence::Keeps(loop_back),
    },
    ContractCheck {
        id: "CHK-16550-LOOP-NEG",
        obligation: "OB-16550-LOOP",
        evidence: Evidence::Refuses(loop_back, Wrong::LeaksInLoopBack),
    },
    ContractCheck {
        id: "CHK-16550-AUTOFLOW-POS",
        obligation: "OB-16550-AUTOFLOW",
        evidence: Evidence::Keeps(autoflow),
    },
    ContractCheck {
        id: "CHK-16550-AUTOFLOW-NEG",
        obligation: "OB-16550-AUTOFLOW",
        evidence: Evidence::Refuses(autoflow, Wrong::HoldsWithoutAutoflow),
    },
    ContractCheck {
        id: "CHK-16550-AUTOFLOW-NO-FIFO-POS",
        obligation: "OB-16550-AUTOFLOW-NO-FIFO",
        evidence: Evidence::Keeps(autoflow_no_fifo),
    },
    ContractCheck {
        id: "CHK-16550-AUTOFLOW-NO-FIFO-NEG",
        obligation: "OB-16550-AUTOFLOW-NO-FIFO",
        evidence: Evidence::Refuses(autoflow_no_fifo, Wrong::AutoflowNeedsFifos),
    },
    ContractCheck {
        id: "CHK-16550-AUTO-RTS-POS",
        obligation: "OB-16550-AUTO-RTS",
        evidence: Evidence::Keeps(auto_rts),
    },
    ContractCheck {
        id: "CHK-16550-AUTO-RTS-NEG",
        obligation: "OB-16550-AUTO-RTS",
        evidence: Evidence::Refuses(auto_rts, Wrong::ReturnsRtsEarly),
    },
    ContractCheck {
        id: "CHK-16550-AUTO-CTS-POS",
        obligation: "OB-16550-AUTO-CTS",
        evidence: Evidence::Keeps(auto_cts),
    },
    ContractCheck {
        id: "CHK-16550-AUTO-CTS-NEG",
        obligation: "OB-16550-AUTO-CTS",
        evidence: Evidence::Refuses(auto_cts, Wrong::ReportsCtsUnderAutoflow),
    },
    ContractCheck {
        id: "CHK-16550-MSR-POS",
        obligation: "OB-16550-MSR",
        evidence: Evidence::Keeps(msr),
    },
    ContractCheck {
        id: "CHK-16550-MSR-NEG",
        obligation: "OB-16550-MSR",
        evidence: Evidence::Refuses(msr, Wrong::ReportsBothRingEdges),
    },
    ContractCheck {
        id: "CHK-16550-MSR-WRITE-POS",
        obligation: "OB-16550-MSR-WRITE",
        evidence: Evidence::Keeps(msr_write),
    },
    ContractCheck {
        id: "CHK-16550-MSR-WRITE-NEG",
        obligation: "OB-16550-MSR-WRITE",
        evidence: Evidence::Refuses(msr_write, Wrong::ModemStatusTakesWrites),
    },
    ContractCheck {
        id: "CHK-16550-INPUTS-POS",
        obligation: "OB-16550-INPUTS",
        evidence: Evidence::Keeps(inputs),
    },
    ContractCheck {
        id: "CHK-16550-INPUTS-NEG",
        obligation: "OB-16550-INPUTS",
        evidence: Evidence::Refuses(inputs, Wrong::InputsRestActive),
    },
    ContractCheck {
        id: "CHK-16550-SCR-POS",
        obligation: "OB-16550-SCR",
        evidence: Evidence::Keeps(scr),
    },
    ContractCheck {
        id: "CHK-16550-SCR-NEG",
        obligation: "OB-16550-SCR",
        evidence: Evidence::Refuses(scr, Wrong::SevenBitScratch),
    },
    ContractCheck {
        id: "CHK-16550-DIVISOR-POS",
        obligation: "OB-16550-DIVISOR",
        evidence: Evidence::Keeps(divisor),
    },
    ContractCheck {
        id: "CHK-16550-DIVISOR-NEG",
        obligation: "OB-16550-DIVISOR",
        evidence: Evidence::Refuses(divisor, Wrong::TwelveBitDivisor),
    },
    ContractCheck {
        id: "CHK-16550-DIVISOR-ZERO-POS",
        obligation: "OB-16550-DIVISOR-ZERO",
        evidence: Evidence::Keeps(divisor_zero),
    },
    ContractCheck {
        id: "CHK-16550-DIVISOR-ZERO-NEG",
        obligation: "OB-16550-DIVISOR-ZERO",
        evidence: Evidence::Refuses(divisor_zero, Wrong::StopsWithoutADivisor),
    },
];

/// The four registers' bits that say "sent, and nothing waits": LSR of an idle port.
const IDLE: u8 = THRE | TEMT;

impl Port {
    /// Hold a register to one value, all eight bits.
    fn reads(&mut self, address: u8, wanted: u8, why: &str) -> Result<(), String> {
        let value = self.load(address);
        held(value == wanted, || {
            format!("{why}: address {address} reads {value:#04x}, not {wanted:#04x}")
        })
    }

    fn writes(&mut self, stores: &[(u8, u8)]) {
        for (address, data) in stores {
            self.store(*address, *data);
        }
    }

    /// `count` half bit times pass.
    fn half_bits(&mut self, count: usize) {
        for _ in 0..count * usize::from(HALF_BIT) {
            self.period();
        }
    }

    /// The line to the part shows the levels of a character, and then marks.
    fn arrive(&mut self, frame: Frame) {
        for half in 0..frame.half_bits() {
            self.part.line_in(frame.marks(half));
            self.half_bits(1);
        }
        self.part.line_in(true);
    }

    /// Characters arrive without an error, one directly after another.
    fn receives(&mut self, text: &[u8]) {
        for character in text {
            self.arrives(*character, 0);
        }
    }

    /// A character arrives in the part's own format, with `errors`: its parity bit turned, a space in
    /// the middle of its first stop bit, or a space for a little longer than a whole character.
    fn arrives(&mut self, character: u8, errors: u8) {
        let format = self.part.format();
        let (parity, stop) = Frame::parity_and_stop(format);
        assert!(errors & PE == 0 || parity != 0, "no parity, no error in it");
        let whole = Frame::new(character, format);
        match errors {
            BI => {
                self.part.line_in(false);
                self.half_bits(usize::from(whole.half_bits()) + 1);
                self.part.line_in(true);
                self.half_bits(1);
            }
            PE => self.arrive(whole.turned(parity)),
            // The first half of the stop bit. The receiver looks at its end.
            FE => self.arrive(whole.turned(stop & stop >> 1)),
            _ => self.arrive(whole),
        }
    }

    /// Hold the baud generator to the periods that end within `cycles` of the input clock.
    fn counts(&mut self, cycles: u64, wanted: u64, why: &str) -> Result<(), String> {
        let ended = self.part.clock(cycles);
        held(ended == wanted, || {
            format!("{why}: {ended} periods end in {cycles} cycles, not {wanted}")
        })
    }

    /// Hold the line to the next character, from its start bit on: every half bit time of it. `None`
    /// is a line that marks for as long.
    fn sends(&mut self, wanted: Option<u8>, why: &str) -> Result<(), String> {
        let format = self.part.format();
        let Some(character) = wanted else {
            return self.holds(true, half_bits(format).into(), why);
        };
        for _ in 0..=START {
            if !self.line_out() {
                break;
            }
            self.period();
        }
        let wanted = Frame::new(character, format);
        for half in 0..wanted.half_bits() {
            self.holds(wanted.marks(half), 1, why)
                .map_err(|held| format!("half bit {half} of {character:#04x}: {held}"))?;
        }
        Ok(())
    }

    /// Hold the line to one level for `half_bits`.
    fn holds(&mut self, marks: bool, half_bits: usize, why: &str) -> Result<(), String> {
        for _ in 0..half_bits * usize::from(HALF_BIT) {
            held(self.line_out() == marks, || {
                format!("{why}: the line does not hold {marks}")
            })?;
            self.period();
        }
        Ok(())
    }

    /// Everything written has left.
    fn waits_out(&mut self) {
        while self.part.sends() {
            self.period();
        }
    }

    /// The bit time after which a character written to an idle transmitter begins.
    fn begins(&mut self) {
        self.half_bits(2);
    }

    /// Hold something to be false for the next `periods`, and true when they have passed.
    fn comes_after(
        &mut self,
        periods: u16,
        holds: impl Fn(&Self) -> bool,
        why: &str,
    ) -> Result<(), String> {
        for passed in 0..periods {
            held(!holds(self), || {
                format!("{why}: already after {passed} periods, not {periods}")
            })?;
            self.period();
        }
        held(holds(self), || {
            format!("{why}: not after {periods} periods")
        })
    }

    /// `count` character times pass in which the line marks.
    fn waits(&mut self, count: usize) -> Result<(), String> {
        (0..count).try_for_each(|_| self.sends(None, "a quiet line"))
    }

    fn pin(&self, wanted: bool, why: &str) -> Result<(), String> {
        held(self.interrupt() == wanted, || {
            format!("{why}: INTRPT is not {wanted}")
        })
    }

    fn drives(&self, wanted: u8, why: &str) -> Result<(), String> {
        let outputs = self.outputs();
        held(outputs == wanted, || {
            format!("{why}: the outputs are {outputs:#04x}, not {wanted:#04x}")
        })
    }

    /// Hold one of the notes to its count.
    fn noted(&self, note: impl Fn(Notes) -> u64, wanted: u64, why: &str) -> Result<(), String> {
        let count = note(self.part.notes());
        held(count == wanted, || {
            format!("{why}: noted {count} times, not {wanted}")
        })
    }
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    let written = [(IER, ELSI), (LCR, 0x1B), (MCR, OUT2 | DTR), (SCR, 0xA5)];
    port.writes(&written);
    for (address, data) in written {
        port.reads(address, data, "a register keeps what is written")?;
    }
    port.drives(OUT2 | DTR, "MCR at 4 has the outputs")?;
    port.reads(IIR, NONE, "IIR at 2")?;
    port.reads(LSR, IDLE, "LSR at 5")?;
    port.reads(MSR, 0, "MSR at 6")?;
    port.receives(b"r");
    port.store(DATA, b't');
    port.reads(DATA, b'r', "a read of 0 is RBR")?;
    port.sends(Some(b't'), "a write of 0 is THR")
}

fn dlab(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.writes(&[
        (IER, 0x05),
        (LCR, DLAB | 3),
        (DATA, 0x34),
        (IER, 0x12),
        (SCR, 0x77),
        (FCR, FIFO_ENABLE),
    ]);
    port.reads(DATA, 0x34, "DLL")?;
    port.reads(IER, 0x12, "DLM")?;
    port.reads(SCR, 0x77, "no other address depends on DLAB")?;
    port.reads(IIR, FIFOS_ON | NONE, "FCR and IIR neither")?;
    port.reads(LSR, IDLE, "nothing was sent")?;
    port.store(FCR, 0);
    port.store(DATA, 0x35);
    port.reads(IER, 0x12, "each half is written alone")?;
    port.store(LCR, 3);
    port.receives(b"r");
    port.store(LCR, DLAB | 3);
    port.reads(DATA, 0x35, "a character waits, and address 0 is DLL")?;
    port.store(LCR, 3);
    port.reads(IER, 0x05, "IER is as it was")?;
    port.reads(DATA, b'r', "RBR is as it was")?;
    port.store(IER, 0);
    let divisor = port.part.divisor();
    held(divisor == 0x1235, || {
        format!("the divisor is {divisor:#06x}, not 0x1235")
    })
}

/// The choice: three address lines. The distance between registers is the board's.
fn bus(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    for address in [SCR, 8 + SCR, 0xF8 + SCR] {
        port.store(address, address ^ 0x5A);
        port.reads(SCR, address ^ 0x5A, "only three address lines count")?;
        port.reads(address, address ^ 0x5A, "on a read too")?;
    }
    port.store(8 + LCR, 0x1B);
    port.reads(LCR, 0x1B, "for every register")?;
    port.reads(8 + LCR, 0x1B, "on a read too")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.drive(CTS | DCD);
    port.writes(&[(FCR, 0x01), (IER, 0x0F), (LCR, 0x5F), (MCR, 0x0F)]);
    port.receives(b"abc");
    port.arrives(b'd', PE);
    port.writes(&[(DATA, b'1'), (DATA, b'2')]);
    port.master_reset();
    port.pin(false, "INTRPT is low")?;
    port.drives(0, "the outputs are inactive")?;
    port.reads(IER, 0, "IER")?;
    port.reads(IIR, NONE, "IIR, with the FIFOs off")?;
    port.reads(LCR, 0, "LCR")?;
    port.reads(MCR, 0, "MCR")?;
    port.reads(LSR, IDLE, "LSR")?;
    port.reads(MSR, CTS | DCD, "MSR: no change, and the inputs")?;
    port.waits(3)?;
    port.store(FCR, FIFO_ENABLE);
    port.reads(LSR, IDLE, "both FIFOs are empty")
}

/// The choice: the four hold 0 when power is applied.
fn reset_keeps(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.reads(SCR, 0, "SCR at power-on")?;
    port.reads(DATA, 0, "RBR at power-on")?;
    port.store(LCR, DLAB);
    port.reads(DATA, 0, "DLL at power-on")?;
    port.reads(IER, 0, "DLM at power-on")?;
    port.writes(&[(DATA, 0x0C), (IER, 0x01), (LCR, 3), (SCR, 0x5A)]);
    port.receives(b"j");
    port.reads(DATA, b'j', "received")?;
    port.master_reset();
    port.reads(SCR, 0x5A, "SCR over a reset")?;
    port.reads(DATA, b'j', "RBR over a reset")?;
    port.store(LCR, 3);
    port.receives(b"k");
    port.master_reset();
    port.reads(LSR, IDLE, "nothing waits after a reset")?;
    port.reads(DATA, b'k', "RBR over a reset, with a character nobody read")?;
    port.store(LCR, DLAB);
    port.reads(DATA, 0x0C, "DLL over a reset")?;
    port.reads(IER, 0x01, "DLM over a reset")
}

/// A port on which the condition of every interrupt holds but the time-out's, with `enables`.
fn all_conditions(wrong: Option<Wrong>, enables: u8) -> Port {
    let mut port = Port::new(wrong);
    port.writes(&[(IER, enables), (LCR, PARITY)]);
    port.arrives(b'e', PE);
    port.drive(DSR);
    port
}

fn ier(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.store(IER, 0xFF);
    port.reads(IER, 0x0F, "bits 4 to 7 are always 0")?;
    let enables = [
        (0, NONE),
        (ERBI, RECEIVED),
        (ETBEI, EMPTY),
        (ELSI, LINE_STATUS),
        (EDSSI, MODEM_STATUS),
    ];
    for (enable, name) in enables {
        let mut port = all_conditions(wrong, enable);
        port.reads(IER, enable, "an enable is its own bit")?;
        port.reads(IIR, name, "and enables its own interrupt")?;
    }
    Ok(())
}

fn iir(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = all_conditions(wrong, 0x0F);
    port.reads(IIR, LINE_STATUS, "first the line status")?;
    port.load(LSR);
    port.reads(IIR, RECEIVED, "then the character")?;
    port.load(DATA);
    port.reads(IIR, EMPTY, "then the transmitter")?;
    port.reads(IIR, MODEM_STATUS, "then the modem status")?;
    port.load(MSR);
    port.reads(IIR, NONE, "then none")?;
    port.store(FCR, 0x81);
    port.reads(IIR, FIFOS_ON | NONE, "bits 6 and 7 with the FIFOs on")?;
    port.receives(b"t");
    port.waits(4)?;
    port.reads(IIR, FIFOS_ON | TIMED_OUT, "the time-out")?;
    port.store(FCR, 0);
    port.reads(IIR, NONE, "bits 6 and 7 with the FIFOs off")
}

fn interrupt_clear(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.writes(&[(FCR, 0x41), (IER, 0x0F)]);
    port.receives(b"abc");
    port.arrives(b'd', 0);
    port.drive(DSR);
    port.reads(IIR, FIFOS_ON | RECEIVED, "at the level of 4")?;
    port.reads(IIR, FIFOS_ON | RECEIVED, "a read of IIR does not clear it")?;
    port.load(DATA);
    port.reads(
        IIR,
        FIFOS_ON | EMPTY,
        "under the level; the transmitter's was left pending",
    )?;
    port.reads(
        IIR,
        FIFOS_ON | MODEM_STATUS,
        "the read that reported it cleared it",
    )?;
    port.load(MSR);
    port.reads(IIR, FIFOS_ON | NONE, "a read of MSR clears its own")?;
    port.waits(5)?;
    port.reads(IIR, FIFOS_ON | TIMED_OUT, "three characters wait")?;
    port.load(DATA);
    port.reads(IIR, FIFOS_ON | NONE, "a read of RBR clears the time-out")?;
    port.store(FCR, 0);
    port.arrives(b'e', FE);
    port.reads(IIR, LINE_STATUS, "a framing error")?;
    port.load(LSR);
    port.load(DATA);
    port.reads(IIR, NONE, "a read of LSR clears the line status")?;
    port.store(DATA, b'1');
    port.comes_after(24, Port::interrupt, "THR is empty again")?;
    port.store(DATA, b'2');
    port.reads(IIR, NONE, "a write to THR clears it")
}

fn intrpt(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.receives(b"a");
    port.pin(false, "nothing is enabled")?;
    port.store(IER, ERBI);
    port.pin(true, "enabled and pending")?;
    port.load(DATA);
    port.pin(false, "serviced")?;
    port.receives(b"b");
    port.pin(true, "pending again")?;
    port.master_reset();
    port.pin(false, "a master reset")
}

fn fcr(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.store(LCR, 3);
    port.receives(b"q");
    port.store(FCR, CLEAR_RECEIVER);
    port.reads(LSR, IDLE | DR, "without bit 0 the other bits are not taken")?;
    port.store(DATA, b'1');
    port.begins();
    port.writes(&[(DATA, b'2'), (FCR, CLEAR_TRANSMITTER)]);
    port.reads(LSR, DR, "bit 2 neither")?;
    port.store(FCR, FIFO_ENABLE);
    port.reads(LSR, THRE, "a change of bit 0 clears both")?;
    port.sends(Some(b'1'), "but not the shift register")?;
    port.receives(b"ab");
    port.writes(&[(DATA, b'x'), (DATA, b'y'), (DATA, b'z')]);
    port.begins();
    port.store(FCR, FIFO_ENABLE | CLEAR_TRANSMITTER);
    port.reads(LSR, THRE | DR, "bit 2 clears the transmitter FIFO alone")?;
    port.sends(Some(b'x'), "and not the shift register")?;
    port.waits(1)?;
    port.writes(&[(DATA, b'w'), (DATA, b'v')]);
    port.store(FCR, FIFO_ENABLE | CLEAR_RECEIVER);
    port.reads(LSR, 0, "bit 1 clears the receiver FIFO alone")?;
    port.receives(b"c");
    port.reads(LSR, DR, "the clears do not last")?;
    port.begins();
    port.store(FCR, 0);
    port.reads(LSR, THRE, "turning them off clears both")
}

fn trigger(wrong: Option<Wrong>) -> Result<(), String> {
    for (bits, level) in [(0x00, 1), (0x40, 4), (0x80, 8), (0xC0, 14)] {
        let mut port = Port::new(wrong);
        port.writes(&[(FCR, bits | FIFO_ENABLE), (IER, ERBI)]);
        for _ in 1..level {
            port.receives(b".");
        }
        port.reads(IIR, FIFOS_ON | NONE, "one character under the level")?;
        port.receives(b".");
        port.reads(IIR, FIFOS_ON | RECEIVED, "at the level")?;
    }
    Ok(())
}

/// The choice: the write does nothing, and is noted.
fn fcr_reserved(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.store(FCR, FIFO_ENABLE);
    port.noted(|notes| notes.reserved_bits, 0, "a plain write")?;
    port.store(FCR, FCR_RESERVED | FIFO_ENABLE);
    port.noted(|notes| notes.reserved_bits, 1, "bits 4 and 5")?;
    port.reads(IIR, FIFOS_ON | NONE, "IIR does not show them")?;
    port.receives(&[b'.'; FIFO_DEPTH]);
    port.reads(LSR, IDLE | DR, "16 places")?;
    port.receives(b"x");
    port.reads(LSR, IDLE | DR | OE, "and no more")
}

/// The choice: the errors LSR shows stay until it is read.
fn fcr_errors(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.writes(&[(FCR, FIFO_ENABLE), (LCR, PARITY | 3)]);
    port.arrives(b'a', PE);
    port.arrives(b'b', FE);
    port.store(FCR, FIFO_ENABLE | CLEAR_RECEIVER);
    port.reads(
        LSR,
        IDLE | PE | FIFO_ERROR,
        "the error shown stays, the other goes",
    )?;
    port.reads(LSR, IDLE, "until LSR is read")
}

fn rbr(wrong: Option<Wrong>) -> Result<(), String> {
    let text = b"abcdefghijklmnop";
    let mut port = Port::new(wrong);
    port.store(LCR, 3);
    port.store(FCR, FIFO_ENABLE);
    port.receives(text);
    for character in text {
        port.reads(DATA, *character, "the oldest first, and 16 wait")?;
    }
    port.reads(LSR, IDLE, "all are read")?;
    port.store(FCR, 0);
    port.receives(b"12");
    port.reads(DATA, b'2', "one waits with the FIFOs off")?;
    port.reads(LSR, IDLE | OE, "and the first is lost")
}

/// The choice: the last character again, and a note.
fn rbr_empty(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.store(LCR, 3);
    port.receives(b"z");
    port.reads(DATA, b'z', "the character")?;
    port.noted(|notes| notes.empty_reads, 0, "a character waited")?;
    port.reads(DATA, b'z', "the same one again")?;
    port.noted(|notes| notes.empty_reads, 1, "none waited")
}

/// The choice: they read 0.
fn rbr_upper(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    for (format, wanted) in [(0, 0x1F), (1, 0x3F), (2, 0x7F), (3, 0xFF)] {
        port.store(LCR, format);
        port.arrives(0xFF, 0);
        port.reads(DATA, wanted, "the bits above the character read 0")?;
    }
    Ok(())
}

fn thr(wrong: Option<Wrong>) -> Result<(), String> {
    let text = b"abcdefghijklmnopq";
    let mut port = Port::new(wrong);
    port.writes(&[(LCR, 3), (FCR, FIFO_ENABLE), (DATA, text[0])]);
    port.begins();
    for character in &text[1..] {
        port.store(DATA, *character);
    }
    for character in text {
        port.sends(
            Some(*character),
            "16 wait, one is leaving, the oldest first",
        )?;
    }
    port.waits(1)?;
    port.store(FCR, 0);
    port.store(DATA, b'1');
    port.begins();
    port.store(DATA, b'2');
    port.reads(LSR, 0, "one waits with the FIFOs off")?;
    port.sends(Some(b'1'), "the first")?;
    port.sends(Some(b'2'), "the second")?;
    port.noted(
        |notes| notes.lost_characters,
        0,
        "a place was free each time",
    )
}

/// The choice: the character is lost, and noted.
fn thr_full(wrong: Option<Wrong>) -> Result<(), String> {
    for (fifos, places) in [(0, 1), (FIFO_ENABLE, 16)] {
        let mut port = Port::new(wrong);
        port.writes(&[(LCR, 3), (FCR, fifos), (DATA, b'-')]);
        port.begins();
        for _ in 0..places {
            port.store(DATA, b'.');
        }
        port.noted(|notes| notes.lost_characters, 0, "a place was free")?;
        port.store(DATA, b'X');
        port.noted(|notes| notes.lost_characters, 1, "no place was free")?;
        port.sends(Some(b'-'), "the first")?;
        for _ in 0..places {
            port.sends(Some(b'.'), "those that had a place")?;
        }
        port.waits(1)?;
    }
    Ok(())
}

/// Stop bits and parity are on the line alone: the board says whether a character arrived whole.
/// What the line shows, by hand from Tables 7-6 and 7-7: (LCR, character, one digit for each bit
/// time from the start bit on, and `'` for half of one).
const ON_THE_LINE: [(u8, u8, &str); 15] = [
    (0x03, 0x61, "0 10000110 1"),
    (0x07, 0x61, "0 10000110 11"),
    (0x0B, 0x61, "0 10000110 0 1"),
    (0x1B, 0x61, "0 10000110 1 1"),
    (0x2B, 0x61, "0 10000110 1 1"),
    (0x3B, 0x61, "0 10000110 0 1"),
    (0x0B, 0x63, "0 11000110 1 1"),
    (0x1B, 0x63, "0 11000110 0 1"),
    (0x2B, 0x63, "0 11000110 1 1"),
    (0x3B, 0x63, "0 11000110 0 1"),
    (0x00, 0x61, "0 10000 1"),
    (0x04, 0x61, "0 10000 1'"),
    (0x05, 0x61, "0 100001 11"),
    (0x0A, 0x61, "0 1000011 0 1"),
    (0x1E, 0x61, "0 1000011 1 11"),
];

/// The half bit times of one of [`ON_THE_LINE`]'s patterns: `true` marks.
fn levels(pattern: &str) -> Vec<bool> {
    let mut levels = Vec::new();
    for digit in pattern.chars().filter(|digit| *digit != ' ') {
        let marks = digit != '0';
        levels.extend(vec![marks; if digit == '\'' { 1 } else { 2 }]);
    }
    levels
}

/// Hold the part to what it makes of a frame: the character, and the errors in LSR.
fn hears(port: &mut Port, frame: Frame, wanted: (u8, u8), why: &str) -> Result<(), String> {
    port.arrive(frame);
    port.reads(LSR, IDLE | DR | wanted.1, why)?;
    port.reads(DATA, wanted.0, why)
}

fn lcr_format(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    for (format, character, wanted) in ON_THE_LINE {
        // Two of them, so that the second start bit shows where the first character ends.
        port.writes(&[(LCR, format), (FCR, FIFO_ENABLE)]);
        port.writes(&[(DATA, character), (DATA, character)]);
        while port.line_out() {
            port.period();
        }
        for (half, marks) in levels(wanted).repeat(2).into_iter().enumerate() {
            let why = format!("format {format:#04x}, half bit {half} of {wanted} twice");
            port.holds(marks, 1, &why)?;
        }
        port.waits(1)?;
        port.store(FCR, 0);
    }
    for format in 0..=0x3F {
        port.store(LCR, format);
        let word = 0x61 & (0xFF >> (3 - (format & 3)));
        let whole = Frame::new(0x61, format);
        let (parity, stop) = Frame::parity_and_stop(format);
        hears(&mut port, whole, (word, 0), "the part's own format")?;
        if parity != 0 {
            hears(
                &mut port,
                whole.turned(parity),
                (word, PE),
                "parity is checked",
            )?;
        }
        hears(
            &mut port,
            whole.turned(stop & stop >> 1),
            (word, FE),
            "the first stop bit is",
        )?;
        // A space in a later stop bit is no error of this character. It begins the next one.
        let after = u32::BITS - stop.leading_zeros();
        let later = (after..whole.half_bits().into()).fold(0, |all, half| all | 1 << half);
        let mut port = Port::new(wrong);
        port.store(LCR, format);
        hears(
            &mut port,
            whole.turned(later),
            (word, 0),
            "a later one is not",
        )?;
    }
    // A sender with eight data bits and no parity, a part that wants seven and even parity: the
    // eighth bit is taken for the parity.
    port.store(LCR, 0x1A);
    hears(
        &mut port,
        Frame::new(0xE1, 0x03),
        (0x61, 0),
        "another format, by luck",
    )?;
    hears(
        &mut port,
        Frame::new(0x61, 0x03),
        (0x61, PE),
        "another format",
    )?;
    for format in 0..=0x3F {
        port.store(LCR, format);
        port.reads(LCR, format, "LCR can be read back")?;
        port.store(DATA, 0xFF);
        let wanted = [0x1F, 0x3F, 0x7F, 0xFF][usize::from(format & 3)];
        port.sends(Some(wanted), "5 to 8 data bits")?;
    }
    Ok(())
}

fn lcr_break(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.writes(&[(LCR, BREAK | 3), (DATA, b'A')]);
    port.reads(LSR, 0, "a character waits")?;
    port.holds(false, 2, "a break, with nothing to send")?;
    port.reads(LSR, THRE, "the character is leaving")?;
    port.holds(false, 20, "the line does not show it")?;
    port.reads(LSR, IDLE, "and it has left")?;
    port.writes(&[(LCR, 3), (DATA, b'B')]);
    port.sends(Some(b'B'), "the break is over")
}

fn lsr_dr(wrong: Option<Wrong>) -> Result<(), String> {
    for fifos in [0, FIFO_ENABLE] {
        let mut port = Port::new(wrong);
        port.store(FCR, fifos);
        port.reads(LSR, IDLE, "nothing has arrived")?;
        port.receives(b"a");
        port.reads(LSR, IDLE | DR, "a character waits")?;
        port.reads(LSR, IDLE | DR, "a read of LSR leaves it")?;
        port.receives(if fifos == 0 { b"" } else { b"b" });
        for _ in 0..=fifos {
            port.load(DATA);
        }
        port.reads(LSR, IDLE, "all are read")?;
    }
    Ok(())
}

fn lsr_oe(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.store(LCR, 3);
    port.receives(b"12");
    port.reads(LSR, IDLE | DR | OE, "FIFOs off: the first was not read")?;
    port.reads(LSR, IDLE | DR, "a read of LSR clears it")?;
    port.reads(DATA, b'2', "the second took its place")?;
    port.store(LCR, PARITY | 3);
    port.arrives(b'3', PE);
    port.receives(b"4");
    port.reads(
        LSR,
        IDLE | DR | PE | OE,
        "an overrun takes no other error away",
    )?;
    port.reads(DATA, b'4', "the last one")?;
    port.store(FCR, FIFO_ENABLE);
    port.receives(b"abcdefghijklmnop");
    port.reads(LSR, IDLE | DR, "a full FIFO is no overrun")?;
    port.receives(b"X");
    port.reads(LSR, IDLE | DR | OE, "one more is, at once")?;
    for character in b"abcdefghijklmnop" {
        port.reads(DATA, *character, "the FIFO is as it was")?;
    }
    port.reads(LSR, IDLE, "and the one more is lost")
}

fn lsr_errors(wrong: Option<Wrong>) -> Result<(), String> {
    let waits = IDLE | DR | FIFO_ERROR;
    let mut port = Port::new(wrong);
    // Even parity: a break's parity bit is right, and its stop bit is missing.
    port.writes(&[(LCR, 0x1B), (FCR, FIFO_ENABLE)]);
    for (character, errors) in [(b'a', 0), (b'b', PE), (b'c', FE), (b'x', BI)] {
        port.arrives(character, errors);
    }
    port.reads(LSR, waits, "the oldest has no error")?;
    port.reads(DATA, b'a', "the oldest")?;
    port.reads(LSR, waits | PE, "a parity error")?;
    port.reads(DATA, b'b', "with its character")?;
    port.reads(LSR, waits | FE, "a framing error")?;
    port.reads(LSR, waits, "a read of LSR clears it")?;
    port.reads(DATA, b'c', "with its character")?;
    port.reads(LSR, waits | BI | FE, "a break")?;
    port.reads(DATA, 0, "is one character of value 0")?;
    port.reads(LSR, IDLE, "and no more")?;
    // The break goes on: a sender's format has nothing to say in it.
    port.part.line_in(false);
    port.half_bits(23);
    port.reads(LSR, waits | BI | FE, "another break")?;
    port.load(DATA);
    port.half_bits(200);
    port.reads(LSR, IDLE, "is one character, however long it lasts")?;
    for _ in 0..2 {
        port.part.line_in(true);
        port.period();
        port.part.line_in(false);
        port.half_bits(30);
        port.reads(LSR, IDLE, "one sample that marks does not end it")?;
    }
    port.part.line_in(true);
    port.period();
    port.period();
    port.arrives(b'd', PE);
    port.reads(LSR, waits | PE, "two do, and a character can come")?;
    port.arrives(b'e', FE);
    port.load(DATA);
    port.arrives(b'f', FE);
    port.load(DATA);
    port.reads(LSR, waits | FE, "an error stays until LSR is read")?;
    port.load(DATA);
    // Longer than a whole character: 11 bit times are not.
    port.part.line_in(false);
    port.half_bits(22);
    port.part.line_in(true);
    port.period();
    port.reads(
        LSR,
        waits | FE,
        "a space as long as a character is no break",
    )?;
    port.reads(DATA, 0, "and a character of 0")?;
    // With a second stop bit that is longer by a bit time.
    port.half_bits(1);
    for (half_bits, wanted) in [(24, FE), (25, BI | FE)] {
        port.store(LCR, STOP | 0x1B);
        port.part.line_in(false);
        port.half_bits(half_bits);
        port.part.line_in(true);
        port.half_bits(1);
        port.reads(LSR, waits | wanted, "the second stop bit is part of it")?;
        port.load(DATA);
    }
    port.store(LCR, 0x1B);
    // "It is assumed that the framing error is due to the next start bit."
    port.half_bits(1);
    for half in 0..20 {
        port.part.line_in(Frame::new(b'g', 0x1B).marks(half));
        port.half_bits(1);
    }
    port.arrives(b'h', 0);
    port.reads(LSR, waits | FE, "its stop bit is the next start bit")?;
    port.reads(DATA, b'g', "the character")?;
    port.reads(LSR, IDLE | DR, "which is the only one with an error")?;
    port.reads(DATA, b'h', "and the next character")?;
    // Less than half a start bit is none.
    port.part.line_in(false);
    (0..HALF_BIT - 1).for_each(|_| port.period());
    port.part.line_in(true);
    port.waits(2)?;
    port.reads(LSR, IDLE, "a short space is no start bit")
}

fn lsr_line_status(wrong: Option<Wrong>) -> Result<(), String> {
    for errors in [PE, FE, BI] {
        let mut port = Port::new(wrong);
        port.writes(&[(IER, ELSI), (LCR, PARITY)]);
        port.arrives(b'e', errors);
        port.reads(IIR, LINE_STATUS, "an error of the character")?;
        port.load(LSR);
        port.pin(false, "cleared")?;
    }
    let mut port = Port::new(wrong);
    port.store(IER, ELSI);
    port.receives(b"1");
    port.pin(false, "no error")?;
    port.receives(b"2");
    port.reads(IIR, LINE_STATUS, "an overrun")
}

fn lsr_thre(wrong: Option<Wrong>) -> Result<(), String> {
    for fifos in [0, FIFO_ENABLE] {
        let mut port = Port::new(wrong);
        port.writes(&[(LCR, 3), (FCR, fifos), (DATA, b'a')]);
        port.reads(LSR, 0, "a write clears it")?;
        port.begins();
        port.reads(LSR, THRE, "one is leaving, none waits")?;
        port.store(DATA, b'b');
        port.reads(LSR, 0, "one waits")?;
        port.sends(Some(b'a'), "the first")?;
        port.reads(LSR, THRE, "none waits")?;
        port.sends(Some(b'b'), "the second")?;
        port.reads(LSR, IDLE, "all have left")?;
    }
    Ok(())
}

fn lsr_fifo_error(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.store(LCR, PARITY);
    port.arrives(b'e', PE);
    port.reads(LSR, IDLE | DR | PE, "always 0 with the FIFOs off")?;
    port.store(FCR, FIFO_ENABLE);
    port.receives(b"a");
    port.reads(LSR, IDLE | DR, "no error in the FIFO")?;
    port.arrives(b'b', FE);
    port.reads(LSR, IDLE | DR | FIFO_ERROR, "a later character has one")?;
    port.load(DATA);
    port.reads(LSR, IDLE | DR | FE | FIFO_ERROR, "now the oldest has it")?;
    port.reads(LSR, IDLE | DR, "read, and no later one")
}

/// The choice: the write does nothing, and is noted.
fn lsr_write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.store(LSR, 0xFF);
    port.reads(LSR, IDLE, "LSR is as it was")?;
    port.store(LSR, 0x00);
    port.reads(LSR, IDLE, "and again")?;
    port.noted(|notes| notes.status_writes, 2, "two writes")
}

fn rx_interrupt(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.store(IER, ERBI);
    port.reads(IIR, NONE, "nothing waits")?;
    port.receives(b"a");
    port.reads(IIR, RECEIVED, "FIFOs off: a character waits")?;
    port.store(FCR, 0x81);
    port.receives(b"1234567");
    port.reads(IIR, FIFOS_ON | NONE, "seven wait, the level is 8")?;
    port.receives(b"89");
    port.reads(IIR, FIFOS_ON | RECEIVED, "nine wait")?;
    port.load(DATA);
    port.reads(IIR, FIFOS_ON | RECEIVED, "eight wait")?;
    port.load(DATA);
    port.reads(IIR, FIFOS_ON | NONE, "seven wait")?;
    port.store(FCR, 0);
    port.receives(b"z");
    port.reads(IIR, RECEIVED, "FIFOs off again: there is no level")
}

/// "More than four continuous character times", with a second stop bit in each: 176 periods. The
/// character is there in the middle of its first stop bit, 24 periods before its end.
fn timeout(wrong: Option<Wrong>) -> Result<(), String> {
    let (quiet, late) = (FIFOS_ON | NONE, FIFOS_ON | TIMED_OUT);
    let after = 4 * 11 * BIT + 1;
    let mut port = Port::new(wrong);
    port.writes(&[(FCR, 0x81), (IER, ERBI), (LCR, STOP | 3)]);
    port.waits(9)?;
    port.reads(IIR, quiet, "an empty FIFO has no time-out")?;
    port.receives(b"a");
    port.comes_after(after - 24, Port::interrupt, "after an arrival")?;
    port.reads(IIR, late, "it is the time-out")?;
    port.waits(9)?;
    port.reads(IIR, late, "and it lasts")?;
    port.receives(b"bc");
    port.reads(IIR, late, "a later character does not clear it")?;
    port.load(DATA);
    port.reads(IIR, quiet, "a read of RBR does")?;
    port.comes_after(after, Port::interrupt, "after a read")?;
    port.load(DATA);
    port.waits(3)?;
    port.receives(b"d");
    port.comes_after(
        after - 24,
        Port::interrupt,
        "a character restarts the count",
    )?;
    port.load(DATA);
    port.waits(3)?;
    port.load(DATA);
    port.receives(b"ef");
    port.load(DATA);
    port.waits(3)?;
    port.reads(IIR, quiet, "and so does a read")?;
    // A read in the middle of a period: the first one to end is not a whole one.
    port.writes(&[(LCR, DLAB | STOP | 3), (DATA, 100), (LCR, STOP | 3)]);
    port.receives(b"g");
    port.part.clock(99);
    port.load(DATA);
    let early = (u64::from(after) - 1) * 100;
    port.part.clock(early);
    port.pin(false, "four character times exactly")?;
    port.part.clock(1);
    port.pin(true, "and more than four")
}

/// The choice: bit 0.
fn timeout_enable(wrong: Option<Wrong>) -> Result<(), String> {
    for (enables, wanted) in [(ERBI, TIMED_OUT), (ELSI | EDSSI, NONE), (0, NONE)] {
        let mut port = Port::new(wrong);
        port.writes(&[(FCR, 0x81), (IER, enables)]);
        port.receives(b"a");
        port.waits(4)?;
        port.reads(IIR, FIFOS_ON | wanted, "IER bit 0 enables the time-out")?;
    }
    Ok(())
}

/// The choice: the received data interrupt.
fn timeout_tie(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.writes(&[(FCR, 0x41), (IER, ERBI)]);
    port.receives(b"abcd");
    port.waits(4)?;
    port.reads(IIR, FIFOS_ON | RECEIVED, "at the level, and quiet")?;
    port.load(DATA);
    port.reads(IIR, FIFOS_ON | NONE, "one read ends both")
}

fn thre_interrupt(wrong: Option<Wrong>) -> Result<(), String> {
    for (fifos, bits) in [(0, 0), (FIFO_ENABLE, FIFOS_ON)] {
        let mut port = Port::new(wrong);
        port.writes(&[(LCR, 3), (FCR, fifos), (IER, ETBEI)]);
        port.reads(IIR, bits | EMPTY, "enabled while it is empty")?;
        port.reads(IIR, bits | NONE, "reported once")?;
        port.waits(2)?;
        port.store(IER, ETBEI | ERBI);
        port.reads(IIR, bits | NONE, "it was empty and enabled before")?;
        port.store(DATA, b'a');
        port.begins();
        port.store(DATA, b'b');
        port.reads(IIR, bits | NONE, "one waits")?;
        port.sends(Some(b'a'), "the first")?;
        port.comes_after(
            if fifos == 0 { 8 } else { 9 * BIT + 8 },
            Port::interrupt,
            "it has become empty",
        )?;
        port.reads(IIR, bits | EMPTY, "and IIR says so")?;
        port.writes(&[(IER, 0), (IER, ETBEI)]);
        port.reads(IIR, bits | EMPTY, "enabled again while it is empty")?;
        port.writes(&[(DATA, b'c'), (IER, 0), (IER, ETBEI)]);
        port.reads(IIR, bits | NONE, "enabled while one waits")?;
        port.store(FCR, FIFO_ENABLE | CLEAR_TRANSMITTER);
        port.half_bits(20);
        port.reads(IIR, FIFOS_ON | EMPTY, "emptied by a clear")?;
    }
    Ok(())
}

/// The interrupt follows the start bit by 8 periods, and that comes 16 after the write. A character
/// that was alone in the FIFO delays it by its own time but for the last stop bit.
fn thre_delay(wrong: Option<Wrong>) -> Result<(), String> {
    for (format, delay) in [(3, 9 * BIT), (STOP | 3, 10 * BIT), (STOP, 7 * BIT)] {
        let mut port = Port::new(wrong);
        port.writes(&[(LCR, format), (IER, ETBEI)]);
        port.load(IIR);
        port.store(DATA, b'-');
        port.comes_after(24, Port::interrupt, "the FIFOs are off")?;
        port.waits_out();
        port.load(IIR);
        port.writes(&[(FCR, FIFO_ENABLE), (DATA, b'a')]);
        port.comes_after(24, Port::interrupt, "the first after a change of FCR bit 0")?;
        port.waits_out();
        port.load(IIR);
        port.store(DATA, b'b');
        port.comes_after(24 + delay, Port::interrupt, "after a single character")?;
        port.reads(IIR, FIFOS_ON | EMPTY, "it is the transmitter's")?;
        port.waits_out();
        port.pin(false, "and it comes once")?;
        port.writes(&[(DATA, b'c'), (DATA, b'd')]);
        let whole = character_periods(format);
        port.comes_after(24 + whole, Port::interrupt, "two were there at once")?;
        port.waits_out();
        port.load(IIR);
        port.store(DATA, b'e');
        port.comes_after(24 + delay, Port::interrupt, "and one alone waits again")?;
        port.waits_out();
        port.load(IIR);
        port.store(DATA, b'f');
        port.begins();
        port.writes(&[(IER, 0), (IER, ETBEI)]);
        port.reads(IIR, FIFOS_ON | EMPTY, "enabled in the delay")?;
        port.waits_out();
        port.pin(false, "it does not come again")?;
    }
    Ok(())
}

fn polled(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.store(LCR, 3);
    port.store(FCR, FIFO_ENABLE);
    port.receives(b"ab");
    port.waits(5)?;
    port.reads(IIR, FIFOS_ON | NONE, "neither the level nor the time-out")?;
    port.pin(false, "nothing is enabled")?;
    port.reads(LSR, IDLE | DR, "LSR says that a character waits")?;
    port.reads(DATA, b'a', "the first")?;
    port.reads(DATA, b'b', "the second")?;
    port.reads(LSR, IDLE, "LSR says that none does")
}

fn mcr(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    for outputs in 0..=0x0F {
        port.store(MCR, outputs);
        port.drives(outputs, "a set bit is an active output")?;
    }
    port.store(MCR, 0xFF);
    port.reads(MCR, 0x3F, "bits 6 and 7 are always 0")
}

fn loop_back(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.writes(&[(LCR, 3), (MCR, LOOP)]);
    for (output, input) in [(RTS, CTS), (DTR, DSR), (OUT1, RI), (OUT2, DCD)] {
        port.store(MCR, LOOP | output);
        port.drives(0, "the outputs are inactive")?;
        let levels = port.load(MSR) & 0xF0;
        held(levels == input, || {
            format!("MCR bit {output:#04x} shows as {levels:#04x}, not {input:#04x}")
        })?;
    }
    port.drive(CTS | DSR);
    port.reads(MSR, DCD, "the inputs are disconnected")?;
    port.receives(b"s");
    port.reads(LSR, IDLE, "SIN is disconnected")?;
    port.store(IER, ERBI | EDSSI);
    port.store(DATA, 0xAE);
    port.holds(true, 22, "SOUT stays high")?;
    port.reads(IIR, RECEIVED, "the character came back, with its interrupt")?;
    port.reads(DATA, 0xAE, "the character")?;
    port.store(MCR, LOOP);
    port.reads(
        IIR,
        MODEM_STATUS,
        "a change of MCR is a change of the modem status",
    )?;
    port.reads(MSR, 0x08, "of DCD")?;
    port.writes(&[(MCR, LOOP | OUT1), (MSR, 0)]);
    port.load(MSR);
    port.store(MCR, LOOP);
    port.reads(MSR, 0x04, "the end of OUT1 is the end of a ring")?;
    port.writes(&[(LCR, BREAK | 3), (DATA, 0x5A)]);
    port.holds(true, 22, "a break does not reach SOUT")?;
    port.reads(LSR, IDLE | DR, "nor the receiver")?;
    port.reads(DATA, 0x5A, "which hears the character")?;
    // The transmitter's CTS is the output RTS, and auto-RTS holds that at the level.
    port.writes(&[(LCR, 3), (FCR, 0x41), (MCR, LOOP | AUTOFLOW | RTS)]);
    for character in b"abcdefgh" {
        port.store(DATA, *character);
    }
    port.half_bits(400);
    port.reads(MSR, CTS, "MSR shows MCR bit 1")?;
    port.reads(LSR, DR, "the FIFO has its fill, and the rest waits")?;
    for character in b"abcd" {
        port.reads(DATA, *character, "nothing is lost")?;
    }
    port.reads(LSR, 0, "the level was 4")?;
    port.half_bits(400);
    port.reads(LSR, IDLE | DR, "an empty FIFO lets it go on")?;
    port.reads(DATA, b'e', "with the next")
}

fn autoflow(wrong: Option<Wrong>) -> Result<(), String> {
    for (control, holds) in [
        (0, false),
        (RTS, false),
        (AUTOFLOW, true),
        (AUTOFLOW | RTS, true),
    ] {
        let mut port = Port::new(wrong);
        port.writes(&[(LCR, 3), (FCR, FIFO_ENABLE), (MCR, control), (DATA, b'a')]);
        let sent = if holds { None } else { Some(b'a') };
        port.sends(sent, "auto-CTS works with bit 5, whatever bit 1 is")?;
        port.receives(b"r");
        let stopped = control == AUTOFLOW | RTS;
        let output = if stopped { 0 } else { control & RTS };
        port.drives(output, "auto-RTS works with both bits")?;
    }
    Ok(())
}

/// The choice: auto-CTS works without the FIFOs, auto-RTS does not.
fn autoflow_no_fifo(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.writes(&[(LCR, 3), (MCR, AUTOFLOW | RTS), (DATA, b'a')]);
    port.sends(None, "CTS is inactive")?;
    port.reads(LSR, 0, "the character waits in THR")?;
    port.receives(b"r");
    port.drives(RTS, "RTS is active with a character waiting")?;
    port.drive(CTS);
    port.sends(Some(b'a'), "CTS is active")
}

fn auto_rts(wrong: Option<Wrong>) -> Result<(), String> {
    for (bits, level) in [(0x00, 1), (0x40, 4), (0x80, 8)] {
        let mut port = Port::new(wrong);
        port.writes(&[(FCR, bits | FIFO_ENABLE), (MCR, AUTOFLOW | RTS)]);
        for _ in 0..level {
            port.drives(RTS, "under the level")?;
            port.receives(b".");
        }
        for _ in 0..level {
            port.drives(0, "from the level until the FIFO is empty")?;
            port.load(DATA);
        }
        port.drives(RTS, "the FIFO is empty")?;
    }
    let mut port = Port::new(wrong);
    port.writes(&[(FCR, 0xC1), (MCR, AUTOFLOW | RTS)]);
    port.receives(b"123456789012345");
    port.drives(RTS, "level 14: fifteen wait")?;
    let stopped = |port: &Port| port.outputs() == 0;
    port.part.line_in(false);
    port.comes_after(24, stopped, "the first data bit of the sixteenth")?;
    port.half_bits(9);
    port.part.line_in(true);
    port.half_bits(4);
    port.drives(0, "sixteen wait")?;
    port.load(DATA);
    port.drives(RTS, "a place is free, and nothing arrives")?;
    port.receives(b"7");
    port.part.line_in(false);
    port.half_bits(1);
    port.load(DATA);
    port.drives(0, "a place is free, and a character is arriving")?;
    port.load(DATA);
    port.drives(RTS, "two are free")?;
    port.part.line_in(true);
    port.waits(2)?;
    port.writes(&[(FCR, 0x43), (MCR, AUTOFLOW | RTS)]);
    port.receives(b"1234");
    port.drives(0, "at a level of 4")?;
    port.store(FCR, 0x43);
    port.drives(RTS, "emptied by a clear")
}

fn auto_cts(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.drive(CTS);
    port.load(MSR);
    port.writes(&[
        (LCR, 3),
        (FCR, FIFO_ENABLE),
        (MCR, AUTOFLOW | RTS),
        (IER, EDSSI),
    ]);
    port.writes(&[(DATA, b'a'), (DATA, b'b')]);
    port.begins();
    port.drive(0);
    port.sends(Some(b'a'), "a character already begun is finished")?;
    port.sends(None, "the next one waits")?;
    port.pin(false, "no modem status interrupt")?;
    port.reads(MSR, 0, "and no change of CTS")?;
    port.drive(CTS);
    port.sends(Some(b'b'), "CTS is active again")?;
    // CTS counts in the middle of the last stop bit, 8 periods before the character's end.
    for (released, follows) in [(9, false), (7, true)] {
        port.drive(CTS);
        port.writes(&[(DATA, b'c'), (DATA, b'd')]);
        port.begins();
        (0..10 * BIT - released).for_each(|_| port.period());
        port.drive(0);
        (0..released).for_each(|_| port.period());
        held(port.line_out() != follows, || {
            format!("CTS released {released} periods before the end")
        })?;
        port.drive(CTS);
        port.waits_out();
    }
    port.writes(&[(MCR, 0)]);
    port.drive(0);
    port.store(MCR, AUTOFLOW);
    port.reads(MSR, 0, "a change from before is not reported either")
}

fn msr(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    for (input, change) in [(CTS, 1), (DSR, 2), (DCD, 8)] {
        port.drive(input);
        port.reads(MSR, input | change, "an input has become active")?;
        port.reads(MSR, input, "a read clears the change")?;
        port.drive(0);
        port.reads(MSR, change, "it has become inactive")?;
    }
    port.drive(CTS);
    port.drive(CTS | DSR);
    port.reads(MSR, CTS | DSR | 3, "two changes since the last read")?;
    port.drive(0);
    port.load(MSR);
    port.drive(RI);
    port.reads(MSR, RI, "the start of a ring is no change")?;
    port.drive(0);
    port.reads(MSR, 4, "its end is")?;
    port.store(IER, EDSSI);
    port.pin(false, "no change")?;
    port.drive(DSR);
    port.reads(IIR, MODEM_STATUS, "a change is the interrupt's condition")?;
    port.load(MSR);
    port.pin(false, "a read of MSR ends it")
}

/// The choice: the write does nothing, and is noted.
fn msr_write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.drive(DSR);
    port.store(MSR, 0x01);
    port.reads(MSR, DSR | 2, "MSR is as it was")?;
    port.noted(|notes| notes.status_writes, 1, "one write")
}

/// The choice: the board drives them, and until then they rest inactive and the line is idle.
fn inputs(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.store(LCR, 3);
    port.waits(20)?;
    port.reads(MSR, 0, "nothing drives the modem inputs")?;
    port.reads(LSR, IDLE, "nothing arrives")?;
    port.drive(CTS | RI);
    port.receives(b"w");
    port.reads(MSR, CTS | RI | 1, "the board drives two")?;
    port.reads(DATA, b'w', "and sends a character")?;
    port.drive(0xFF);
    port.reads(
        MSR,
        0xFA,
        "there are four modem inputs, and two were active",
    )?;
    port.arrives(b'v', FE);
    port.reads(LSR, IDLE | DR | FE, "and one that is damaged on the way")
}

fn scr(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    let before = port.part.clone();
    for byte in 0..=0xFF {
        port.store(SCR, byte);
        port.reads(SCR, byte, "SCR holds any byte")?;
    }
    port.store(SCR, 0);
    held(port.part == before, || {
        "a write to SCR changed the port".to_owned()
    })
}

fn divisor(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.store(LCR, DLAB);
    for wanted in [1, 0x000C, 0x1234, 0xFFFF_u16] {
        let [low, high] = wanted.to_le_bytes();
        port.writes(&[(DATA, low), (IER, high)]);
        let divisor = port.part.divisor();
        held(divisor == wanted, || {
            format!("the divisor is {divisor}, not {wanted}")
        })?;
        let cycles = u64::from(wanted);
        port.counts(3 * cycles - 1, 2, "one cycle short of three periods")?;
        port.counts(1, 1, "the third")?;
    }
    // A load of either latch begins the count anew, and no other write does.
    port.writes(&[(DATA, 0x02), (IER, 0x01)]);
    port.counts(0x101, 0, "one cycle short")?;
    port.store(DATA, 0x02);
    port.counts(0x101, 0, "DLL is loaded, so the count begins anew")?;
    port.store(IER, 0x01);
    port.counts(0x101, 0, "and so with DLM")?;
    port.writes(&[(LCR, 3), (DATA, 0x02), (IER, 0x01), (SCR, 0)]);
    port.counts(1, 1, "a write to THR or IER does not load it")?;
    port.counts(0x100, 0, "the next period has begun")?;
    let left = port.part.cycles_to(16);
    held(left == 16 * 0x102 - 0x100, || {
        format!("a bit time ends in {left} cycles")
    })
}

/// The choice: characters move all the same, and are noted.
fn divisor_zero(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(wrong);
    port.writes(&[(LCR, 3), (DATA, b'a')]);
    port.sends(Some(b'a'), "with a divisor of 0")?;
    port.noted(|notes| notes.without_a_divisor, 1, "it is noted")?;
    port.writes(&[(LCR, DLAB | 3), (DATA, 1), (LCR, 3), (DATA, b'b')]);
    port.sends(Some(b'b'), "with a divisor of 1")?;
    port.noted(|notes| notes.without_a_divisor, 1, "it is not")
}

#[test]
fn every_declared_check_holds() {
    run(CHECKS);
}

/// The registry is the contract's list: every declared check, under its own obligation, and no other.
#[test]
fn the_registry_is_what_the_contract_declares() {
    let contract = include_str!("../../../../profiles/tl16c550c-lab-v0/contract-obligations.sexp");
    assert_eq!(declared(contract), realized(CHECKS));
    assert_eq!(CHECKS.len(), 92);
}

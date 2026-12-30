//! The contract checks of the serial port, realized (`MCU-AVR.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::atmega328p_bus`] has the rules that all devices of the chip
//! share, and [`wrong`] has the ports that each break one of the contract's obligations.
//!
//! Where the data sheet leaves a point open, the examination holds the model to its own choice, which is not a
//! fact about the chip: the first line of each says so.
use super::{Inputs, Pins, UBRR0H, UBRR0L, UCSR0A, UCSR0B, UCSR0C, UDR0};
use crate::atmega328p_bus::tests::Fault;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};

mod wrong;
use wrong::{Bench, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-USART-MAP-POS",
        obligation: "OB-USART-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-USART-MAP-NEG",
        obligation: "OB-USART-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-USART-ABSENT-BITS-POS",
        obligation: "OB-USART-ABSENT-BITS",
        evidence: Evidence::Keeps(absent_bits),
    },
    ContractCheck {
        id: "CHK-USART-ABSENT-BITS-NEG",
        obligation: "OB-USART-ABSENT-BITS",
        evidence: Evidence::Refuses(absent_bits, Wrong::Bus(Fault::KeepsAbsentBits)),
    },
    ContractCheck {
        id: "CHK-USART-READ-ONLY-POS",
        obligation: "OB-USART-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-USART-READ-ONLY-NEG",
        obligation: "OB-USART-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-USART-FRAME-POS",
        obligation: "OB-USART-FRAME",
        evidence: Evidence::Keeps(frame),
    },
    ContractCheck {
        id: "CHK-USART-FRAME-NEG",
        obligation: "OB-USART-FRAME",
        evidence: Evidence::Refuses(frame, Wrong::HighestFirst),
    },
    ContractCheck {
        id: "CHK-USART-SIZE-POS",
        obligation: "OB-USART-SIZE",
        evidence: Evidence::Keeps(size),
    },
    ContractCheck {
        id: "CHK-USART-SIZE-NEG",
        obligation: "OB-USART-SIZE",
        evidence: Evidence::Refuses(size, Wrong::AlwaysEightBits),
    },
    ContractCheck {
        id: "CHK-USART-PARITY-POS",
        obligation: "OB-USART-PARITY",
        evidence: Evidence::Keeps(parity),
    },
    ContractCheck {
        id: "CHK-USART-PARITY-NEG",
        obligation: "OB-USART-PARITY",
        evidence: Evidence::Refuses(parity, Wrong::ParitiesExchanged),
    },
    ContractCheck {
        id: "CHK-USART-STOPS-POS",
        obligation: "OB-USART-STOPS",
        evidence: Evidence::Keeps(stops),
    },
    ContractCheck {
        id: "CHK-USART-STOPS-NEG",
        obligation: "OB-USART-STOPS",
        evidence: Evidence::Refuses(stops, Wrong::OneStopBit),
    },
    ContractCheck {
        id: "CHK-USART-RATE-POS",
        obligation: "OB-USART-RATE",
        evidence: Evidence::Keeps(rate),
    },
    ContractCheck {
        id: "CHK-USART-RATE-NEG",
        obligation: "OB-USART-RATE",
        evidence: Evidence::Refuses(rate, Wrong::DividesByTheRegister),
    },
    ContractCheck {
        id: "CHK-USART-DOUBLE-POS",
        obligation: "OB-USART-DOUBLE",
        evidence: Evidence::Keeps(double),
    },
    ContractCheck {
        id: "CHK-USART-DOUBLE-NEG",
        obligation: "OB-USART-DOUBLE",
        evidence: Evidence::Refuses(double, Wrong::NeverDoubles),
    },
    ContractCheck {
        id: "CHK-USART-RELOAD-POS",
        obligation: "OB-USART-RELOAD",
        evidence: Evidence::Keeps(reload),
    },
    ContractCheck {
        id: "CHK-USART-RELOAD-NEG",
        obligation: "OB-USART-RELOAD",
        evidence: Evidence::Refuses(reload, Wrong::WaitsForTheOldCount),
    },
    ContractCheck {
        id: "CHK-USART-PHASE-POS",
        obligation: "OB-USART-PHASE",
        evidence: Evidence::Keeps(phase),
    },
    ContractCheck {
        id: "CHK-USART-PHASE-NEG",
        obligation: "OB-USART-PHASE",
        evidence: Evidence::Refuses(phase, Wrong::BeginsAtOnce),
    },
    ContractCheck {
        id: "CHK-USART-BUFFER-POS",
        obligation: "OB-USART-BUFFER",
        evidence: Evidence::Keeps(buffer),
    },
    ContractCheck {
        id: "CHK-USART-BUFFER-NEG",
        obligation: "OB-USART-BUFFER",
        evidence: Evidence::Refuses(buffer, Wrong::Pauses),
    },
    ContractCheck {
        id: "CHK-USART-LOAD-POS",
        obligation: "OB-USART-LOAD",
        evidence: Evidence::Keeps(load),
    },
    ContractCheck {
        id: "CHK-USART-LOAD-NEG",
        obligation: "OB-USART-LOAD",
        evidence: Evidence::Refuses(load, Wrong::LeavesWithTheStartBit),
    },
    ContractCheck {
        id: "CHK-USART-FULL-POS",
        obligation: "OB-USART-FULL",
        evidence: Evidence::Keeps(full),
    },
    ContractCheck {
        id: "CHK-USART-FULL-NEG",
        obligation: "OB-USART-FULL",
        evidence: Evidence::Refuses(full, Wrong::TakesAnotherWhenFull),
    },
    ContractCheck {
        id: "CHK-USART-SENT-POS",
        obligation: "OB-USART-SENT",
        evidence: Evidence::Keeps(sent),
    },
    ContractCheck {
        id: "CHK-USART-SENT-NEG",
        obligation: "OB-USART-SENT",
        evidence: Evidence::Refuses(sent, Wrong::SentWithTheBuffer),
    },
    ContractCheck {
        id: "CHK-USART-SET-AND-CLEAR-POS",
        obligation: "OB-USART-SET-AND-CLEAR",
        evidence: Evidence::Keeps(set_and_clear),
    },
    ContractCheck {
        id: "CHK-USART-SET-AND-CLEAR-NEG",
        obligation: "OB-USART-SET-AND-CLEAR",
        evidence: Evidence::Refuses(set_and_clear, Wrong::ClearingWins),
    },
    ContractCheck {
        id: "CHK-USART-INTERRUPT-POS",
        obligation: "OB-USART-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-USART-INTERRUPT-NEG",
        obligation: "OB-USART-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::TakingLeavesTheFlag),
    },
    ContractCheck {
        id: "CHK-USART-TRANSMITTER-OFF-POS",
        obligation: "OB-USART-TRANSMITTER-OFF",
        evidence: Evidence::Keeps(transmitter_off),
    },
    ContractCheck {
        id: "CHK-USART-TRANSMITTER-OFF-NEG",
        obligation: "OB-USART-TRANSMITTER-OFF",
        evidence: Evidence::Refuses(transmitter_off, Wrong::StopsAtOnce),
    },
    ContractCheck {
        id: "CHK-USART-OFF-WRITE-POS",
        obligation: "OB-USART-OFF-WRITE",
        evidence: Evidence::Keeps(off_write),
    },
    ContractCheck {
        id: "CHK-USART-OFF-WRITE-NEG",
        obligation: "OB-USART-OFF-WRITE",
        evidence: Evidence::Refuses(off_write, Wrong::LosesWhatIsWrittenWhileOff),
    },
    ContractCheck {
        id: "CHK-USART-NINTH-OUT-POS",
        obligation: "OB-USART-NINTH-OUT",
        evidence: Evidence::Keeps(ninth_out),
    },
    ContractCheck {
        id: "CHK-USART-NINTH-OUT-NEG",
        obligation: "OB-USART-NINTH-OUT",
        evidence: Evidence::Refuses(ninth_out, Wrong::TakesTheNinthBitLater),
    },
    ContractCheck {
        id: "CHK-USART-START-POS",
        obligation: "OB-USART-START",
        evidence: Evidence::Keeps(start),
    },
    ContractCheck {
        id: "CHK-USART-START-NEG",
        obligation: "OB-USART-START",
        evidence: Evidence::Refuses(start, Wrong::TakesEverySpike),
    },
    ContractCheck {
        id: "CHK-USART-VOTE-POS",
        obligation: "OB-USART-VOTE",
        evidence: Evidence::Keeps(vote),
    },
    ContractCheck {
        id: "CHK-USART-VOTE-NEG",
        obligation: "OB-USART-VOTE",
        evidence: Evidence::Refuses(vote, Wrong::TakesTheMiddleSample),
    },
    ContractCheck {
        id: "CHK-USART-NEXT-START-POS",
        obligation: "OB-USART-NEXT-START",
        evidence: Evidence::Keeps(next_start),
    },
    ContractCheck {
        id: "CHK-USART-NEXT-START-NEG",
        obligation: "OB-USART-NEXT-START",
        evidence: Evidence::Refuses(next_start, Wrong::HearsAWholeStopBit),
    },
    ContractCheck {
        id: "CHK-USART-FIRST-LOW-POS",
        obligation: "OB-USART-FIRST-LOW",
        evidence: Evidence::Keeps(first_low),
    },
    ContractCheck {
        id: "CHK-USART-FIRST-LOW-NEG",
        obligation: "OB-USART-FIRST-LOW",
        evidence: Evidence::Refuses(first_low, Wrong::TakesALowLine),
    },
    ContractCheck {
        id: "CHK-USART-FRAME-ERROR-POS",
        obligation: "OB-USART-FRAME-ERROR",
        evidence: Evidence::Keeps(frame_error),
    },
    ContractCheck {
        id: "CHK-USART-FRAME-ERROR-NEG",
        obligation: "OB-USART-FRAME-ERROR",
        evidence: Evidence::Refuses(frame_error, Wrong::HasNoFrameErrors),
    },
    ContractCheck {
        id: "CHK-USART-PARITY-ERROR-POS",
        obligation: "OB-USART-PARITY-ERROR",
        evidence: Evidence::Keeps(parity_error),
    },
    ContractCheck {
        id: "CHK-USART-PARITY-ERROR-NEG",
        obligation: "OB-USART-PARITY-ERROR",
        evidence: Evidence::Refuses(parity_error, Wrong::HasNoParityErrors),
    },
    ContractCheck {
        id: "CHK-USART-ONE-STOP-POS",
        obligation: "OB-USART-ONE-STOP",
        evidence: Evidence::Keeps(one_stop),
    },
    ContractCheck {
        id: "CHK-USART-ONE-STOP-NEG",
        obligation: "OB-USART-ONE-STOP",
        evidence: Evidence::Refuses(one_stop, Wrong::WaitsForTwoStops),
    },
    ContractCheck {
        id: "CHK-USART-TWO-CHARACTERS-POS",
        obligation: "OB-USART-TWO-CHARACTERS",
        evidence: Evidence::Keeps(two_characters),
    },
    ContractCheck {
        id: "CHK-USART-TWO-CHARACTERS-NEG",
        obligation: "OB-USART-TWO-CHARACTERS",
        evidence: Evidence::Refuses(two_characters, Wrong::HoldsOneCharacter),
    },
    ContractCheck {
        id: "CHK-USART-THIRD-POS",
        obligation: "OB-USART-THIRD",
        evidence: Evidence::Keeps(third),
    },
    ContractCheck {
        id: "CHK-USART-THIRD-NEG",
        obligation: "OB-USART-THIRD",
        evidence: Evidence::Refuses(third, Wrong::LosesTheThird),
    },
    ContractCheck {
        id: "CHK-USART-OVERRUN-POS",
        obligation: "OB-USART-OVERRUN",
        evidence: Evidence::Keeps(overrun),
    },
    ContractCheck {
        id: "CHK-USART-OVERRUN-NEG",
        obligation: "OB-USART-OVERRUN",
        evidence: Evidence::Refuses(overrun, Wrong::SaysNothingOfALoss),
    },
    ContractCheck {
        id: "CHK-USART-OVERRUN-WHEN-POS",
        obligation: "OB-USART-OVERRUN-WHEN",
        evidence: Evidence::Keeps(overrun_when),
    },
    ContractCheck {
        id: "CHK-USART-OVERRUN-WHEN-NEG",
        obligation: "OB-USART-OVERRUN-WHEN",
        evidence: Evidence::Refuses(overrun_when, Wrong::SaysItAtOnce),
    },
    ContractCheck {
        id: "CHK-USART-EMPTY-READ-POS",
        obligation: "OB-USART-EMPTY-READ",
        evidence: Evidence::Keeps(empty_read),
    },
    ContractCheck {
        id: "CHK-USART-EMPTY-READ-NEG",
        obligation: "OB-USART-EMPTY-READ",
        evidence: Evidence::Refuses(empty_read, Wrong::ReadsTheLastOne),
    },
    ContractCheck {
        id: "CHK-USART-NINTH-IN-POS",
        obligation: "OB-USART-NINTH-IN",
        evidence: Evidence::Keeps(ninth_in),
    },
    ContractCheck {
        id: "CHK-USART-NINTH-IN-NEG",
        obligation: "OB-USART-NINTH-IN",
        evidence: Evidence::Refuses(ninth_in, Wrong::ForgetsTheNinthBit),
    },
    ContractCheck {
        id: "CHK-USART-RECEIVER-OFF-POS",
        obligation: "OB-USART-RECEIVER-OFF",
        evidence: Evidence::Keeps(receiver_off),
    },
    ContractCheck {
        id: "CHK-USART-RECEIVER-OFF-NEG",
        obligation: "OB-USART-RECEIVER-OFF",
        evidence: Evidence::Refuses(receiver_off, Wrong::KeepsTheBuffer),
    },
    ContractCheck {
        id: "CHK-USART-ADDRESSES-POS",
        obligation: "OB-USART-ADDRESSES",
        evidence: Evidence::Keeps(addresses),
    },
    ContractCheck {
        id: "CHK-USART-ADDRESSES-NEG",
        obligation: "OB-USART-ADDRESSES",
        evidence: Evidence::Refuses(addresses, Wrong::HearsEverything),
    },
    ContractCheck {
        id: "CHK-USART-CHANGE-POS",
        obligation: "OB-USART-CHANGE",
        evidence: Evidence::Keeps(change),
    },
    ContractCheck {
        id: "CHK-USART-CHANGE-NEG",
        obligation: "OB-USART-CHANGE",
        evidence: Evidence::Refuses(change, Wrong::ChangesAFrame),
    },
    ContractCheck {
        id: "CHK-USART-RESERVED-POS",
        obligation: "OB-USART-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-USART-RESERVED-NEG",
        obligation: "OB-USART-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::ReservedModeStops),
    },
    ContractCheck {
        id: "CHK-USART-COMMON-RATE-POS",
        obligation: "OB-USART-COMMON-RATE",
        evidence: Evidence::Keeps(common_rate),
    },
    ContractCheck {
        id: "CHK-USART-COMMON-RATE-NEG",
        obligation: "OB-USART-COMMON-RATE",
        evidence: Evidence::Refuses(common_rate, Wrong::HalvesTheCommonRate),
    },
    ContractCheck {
        id: "CHK-USART-CLOCK-EDGES-POS",
        obligation: "OB-USART-CLOCK-EDGES",
        evidence: Evidence::Keeps(clock_edges),
    },
    ContractCheck {
        id: "CHK-USART-CLOCK-EDGES-NEG",
        obligation: "OB-USART-CLOCK-EDGES",
        evidence: Evidence::Refuses(clock_edges, Wrong::EdgesExchanged),
    },
    ContractCheck {
        id: "CHK-USART-OUTER-CLOCK-POS",
        obligation: "OB-USART-OUTER-CLOCK",
        evidence: Evidence::Keeps(outer_clock),
    },
    ContractCheck {
        id: "CHK-USART-OUTER-CLOCK-NEG",
        obligation: "OB-USART-OUTER-CLOCK",
        evidence: Evidence::Refuses(outer_clock, Wrong::SeesTheClockEarly),
    },
    ContractCheck {
        id: "CHK-USART-CLOCK-RUNS-POS",
        obligation: "OB-USART-CLOCK-RUNS",
        evidence: Evidence::Keeps(clock_runs),
    },
    ContractCheck {
        id: "CHK-USART-CLOCK-RUNS-NEG",
        obligation: "OB-USART-CLOCK-RUNS",
        evidence: Evidence::Refuses(clock_runs, Wrong::ClockStopsWhenIdle),
    },
    ContractCheck {
        id: "CHK-USART-PINS-POS",
        obligation: "OB-USART-PINS",
        evidence: Evidence::Keeps(pins),
    },
    ContractCheck {
        id: "CHK-USART-PINS-NEG",
        obligation: "OB-USART-PINS",
        evidence: Evidence::Refuses(pins, Wrong::LeavesThePin),
    },
    ContractCheck {
        id: "CHK-USART-SPI-ORDER-POS",
        obligation: "OB-USART-SPI-ORDER",
        evidence: Evidence::Keeps(spi_order),
    },
    ContractCheck {
        id: "CHK-USART-SPI-ORDER-NEG",
        obligation: "OB-USART-SPI-ORDER",
        evidence: Evidence::Refuses(spi_order, Wrong::OrdersExchanged),
    },
    ContractCheck {
        id: "CHK-USART-SPI-MODES-POS",
        obligation: "OB-USART-SPI-MODES",
        evidence: Evidence::Keeps(spi_modes),
    },
    ContractCheck {
        id: "CHK-USART-SPI-MODES-NEG",
        obligation: "OB-USART-SPI-MODES",
        evidence: Evidence::Refuses(spi_modes, Wrong::PhasesExchanged),
    },
    ContractCheck {
        id: "CHK-USART-SPI-ERRORS-POS",
        obligation: "OB-USART-SPI-ERRORS",
        evidence: Evidence::Keeps(spi_errors),
    },
    ContractCheck {
        id: "CHK-USART-SPI-ERRORS-NEG",
        obligation: "OB-USART-SPI-ERRORS",
        evidence: Evidence::Refuses(spi_errors, Wrong::SpiHasErrors),
    },
    ContractCheck {
        id: "CHK-USART-SPI-RECEIVER-POS",
        obligation: "OB-USART-SPI-RECEIVER",
        evidence: Evidence::Keeps(spi_receiver),
    },
    ContractCheck {
        id: "CHK-USART-SPI-RECEIVER-NEG",
        obligation: "OB-USART-SPI-RECEIVER",
        evidence: Evidence::Refuses(spi_receiver, Wrong::ReceiverMakesAClock),
    },
    ContractCheck {
        id: "CHK-USART-SPI-RESERVED-POS",
        obligation: "OB-USART-SPI-RESERVED",
        evidence: Evidence::Keeps(spi_reserved),
    },
    ContractCheck {
        id: "CHK-USART-SPI-RESERVED-NEG",
        obligation: "OB-USART-SPI-RESERVED",
        evidence: Evidence::Refuses(spi_reserved, Wrong::SpiClearsTheRest),
    },
    ContractCheck {
        id: "CHK-USART-RESET-POS",
        obligation: "OB-USART-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-USART-RESET-NEG",
        obligation: "OB-USART-RESET",
        evidence: Evidence::Refuses(reset, Wrong::KeepsTheFormat),
    },
];

/// The bits of `UCSR0A`.
const RXC: u8 = 1 << 7;
const TXC: u8 = 1 << 6;
const UDRE: u8 = 1 << 5;
const FE: u8 = 1 << 4;
const DOR: u8 = 1 << 3;
const UPE: u8 = 1 << 2;
const U2X: u8 = 1 << 1;
const MPCM: u8 = 1;
/// Those of `UCSR0B`.
const RXEN: u8 = 1 << 4;
const TXEN: u8 = 1 << 3;
const UCSZ2: u8 = 1 << 2;
const RXB8: u8 = 1 << 1;
const TXB8: u8 = 1;
/// And of `UCSR0C`: a common clock, the SPI mode, and the usual 8 bits without parity.
const COMMON: u8 = 1 << 6;
const SPI: u8 = 0b11 << 6;
const EIGHT: u8 = 0b110;
/// Cycles of a bit when `UBRR0` is 0.
const BIT: u32 = 16;

/// Pins at rest: RXD is high, and nothing gives a clock.
const REST: Inputs = Inputs {
    receive: true,
    clock: false,
    gives_clock: true,
};

/// A frame of 8 bits without parity, the first bit in front.
fn plain(data: u8) -> Vec<bool> {
    let bits = (0..8).map(|bit| data >> bit & 1 != 0);
    std::iter::once(false).chain(bits).chain([true]).collect()
}

impl Bench {
    /// A port with these `UCSR0B` and `UCSR0C`. Its rate is that of the clock.
    fn with(wrong: Option<Wrong>, control: u8, format: u8) -> Result<Self, String> {
        let mut bench = Self::new(wrong);
        bench.puts(UCSR0C, format)?;
        bench.puts(UCSR0B, control)?;
        // The receiver hears a line at rest.
        bench.cycles(BIT);
        Ok(bench)
    }

    /// A store and its cycle.
    fn puts(&mut self, at: u16, data: u8) -> Result<(), String> {
        self.store(at, data)?;
        self.block.cycle(REST);
        Ok(())
    }

    fn cycles(&mut self, count: u32) {
        (0..count).for_each(|_| self.block.cycle(REST));
    }

    /// RXD has these levels, each for so many cycles.
    fn hears(&mut self, levels: &[bool], every: u32) {
        for receive in levels {
            (0..every).for_each(|_| {
                self.block.cycle(Inputs {
                    receive: *receive,
                    ..REST
                })
            });
        }
    }

    fn line(&self) -> Result<bool, String> {
        self.block
            .pins()
            .transmit
            .ok_or("TXD belongs to the port".into())
    }

    /// Wait for a start bit, and hold TXD to these levels, each for so many cycles.
    fn sends(&mut self, levels: &[bool], every: u32, why: &str) -> Result<(), String> {
        for _ in 0..40 * every {
            if !self.line()? {
                break;
            }
            self.cycles(1);
        }
        self.goes_on(levels, every, why)
    }

    /// The same without waiting: the first level is there now.
    fn goes_on(&mut self, levels: &[bool], every: u32, why: &str) -> Result<(), String> {
        for (n, wanted) in levels.iter().enumerate() {
            for cycle in 0..every {
                let found = self.line()?;
                held(found == *wanted, || {
                    format!("{why}: bit {n} is {found} in its cycle {cycle}")
                })?;
                self.cycles(1);
            }
        }
        Ok(())
    }

    /// Hold some bits of `UCSR0A`.
    fn status(&mut self, bits: u8, wanted: u8, why: &str) -> Result<(), String> {
        let found = self.load(UCSR0A)? & bits;
        held(found == wanted, || {
            format!("{why}: of {bits:#010b} are set {found:#010b}, not {wanted:#010b}")
        })
    }

    fn clock(&self) -> bool {
        self.block.pins().clock.unwrap_or_default()
    }
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    for (at, value) in [
        (0xC0, 0x22),
        (0xC1, 0x84),
        (0xC2, 0x3E),
        (0xC4, 0x67),
        (0xC5, 0x03),
    ] {
        bench.puts(at, value)?;
        bench.reads(at, value, "what was written")?;
    }
    let mut bench = Bench::with(wrong, RXEN, EIGHT)?;
    bench.hears(&plain(0x5A), BIT);
    bench.reads(0xC6, 0x5A, "what was received")
}

fn absent_bits(wrong: Option<Wrong>) -> Result<(), String> {
    Bench::new(wrong).has_no_absent_bits()
}

fn read_only(wrong: Option<Wrong>) -> Result<(), String> {
    Bench::new(wrong).ignores_a_store_to_what_is_read_only()
}

fn frame(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, TXEN, EIGHT)?;
    held(bench.line()?, || "the line rests low".into())?;
    bench.puts(UDR0, 0x16)?;
    let (low, high) = (false, true);
    bench.sends(
        &[
            low, low, high, high, low, high, low, low, low, high, high, high,
        ],
        BIT,
        "0x16",
    )
}

fn size(wrong: Option<Wrong>) -> Result<(), String> {
    for (size, code) in [(5, 0b000), (6, 0b010), (7, 0b100), (8, 0b110)] {
        let mut bench = Bench::with(wrong, TXEN | RXEN, code)?;
        bench.puts(UDR0, 0xAA)?;
        let bits = &plain(0xAA)[..=size];
        bench.sends(&[bits, &[true; 6]].concat(), BIT, "a short character")?;
        // The unused bits read 0.
        bench.hears(
            &[&[false][..], &vec![true; size + 1], &[true; 4]].concat(),
            BIT,
        );
        bench.reads(UDR0, (0xFF_u16 >> (8 - size)) as u8, "a short character")?;
    }
    Ok(())
}

fn parity(wrong: Option<Wrong>) -> Result<(), String> {
    for (mode, data, wanted) in [
        (2, 0x16, true),
        (2, 0x17, false),
        (3, 0x16, false),
        (3, 0x17, true),
    ] {
        let mut bench = Bench::with(wrong, TXEN, mode << 4 | EIGHT)?;
        bench.puts(UDR0, data)?;
        let bits = plain(data);
        bench.sends(&[&bits[..9], &[wanted, true]].concat(), BIT, "with parity")?;
    }
    Ok(())
}

fn stops(wrong: Option<Wrong>) -> Result<(), String> {
    for (format, count) in [(EIGHT, 1), (1 << 3 | EIGHT, 2)] {
        let mut bench = Bench::with(wrong, TXEN, format)?;
        bench.puts(UDR0, 0)?;
        bench.puts(UDR0, 0)?;
        let bits = [&[false; 9][..], &vec![true; count], &[false]].concat();
        bench.sends(&bits, BIT, "two characters")?;
    }
    Ok(())
}

fn rate(wrong: Option<Wrong>) -> Result<(), String> {
    for divisor in [1, 3, 103, 0x123] {
        let mut bench = Bench::with(wrong, TXEN, EIGHT)?;
        bench.puts(UBRR0H, (divisor >> 8) as u8)?;
        bench.puts(UBRR0L, divisor as u8)?;
        bench.puts(UDR0, 0x55)?;
        bench.sends(&plain(0x55), 16 * (divisor + 1), "sixteen times one more")?;
    }
    Ok(())
}

fn double(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, TXEN | RXEN, EIGHT)?;
    bench.puts(UCSR0A, U2X)?;
    bench.puts(UBRR0L, 2)?;
    bench.puts(UDR0, 0x55)?;
    bench.sends(&plain(0x55), 24, "eight times three")?;
    bench.hears(&plain(0xC5), 24);
    bench.reads(UDR0, 0xC5, "received at the same rate")
}

fn reload(wrong: Option<Wrong>) -> Result<(), String> {
    // The common clock shows every clock of the generator.
    let mut bench = Bench::with(wrong, TXEN, COMMON | EIGHT)?;
    bench.puts(UBRR0L, 200)?;
    bench.cycles(3);
    bench.puts(UBRR0H, 0)?;
    bench.cycles(3);
    let before = bench.clock();
    bench.puts(UBRR0L, 9)?;
    bench.cycles(9);
    held(bench.clock() == before, || "a clock too early".into())?;
    bench.cycles(1);
    held(bench.clock() != before, || {
        "no clock ten cycles after the store".into()
    })
}

/// The choice: with the next clock of a counter that runs all the time.
fn phase(wrong: Option<Wrong>) -> Result<(), String> {
    let mut starts = Vec::new();
    for later in 0..20 {
        let mut bench = Bench::with(wrong, TXEN, EIGHT)?;
        bench.cycles(later);
        bench.puts(UDR0, 0)?;
        let mut waited = 0;
        while bench.line()? {
            bench.cycles(1);
            waited += 1;
        }
        starts.push((later + waited) % BIT);
    }
    held(starts.iter().all(|start| *start == starts[0]), || {
        format!("{starts:?}")
    })
}

fn buffer(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, TXEN, EIGHT)?;
    bench.puts(UDR0, 0x31)?;
    bench.puts(UDR0, 0x32)?;
    bench.status(UDRE, 0, "one waits")?;
    bench.sends(&plain(0x31), BIT, "the first one")?;
    bench.status(UDRE, UDRE, "there is room")?;
    bench.goes_on(&plain(0x32), BIT, "the second one, at once")
}

/// The choice: at once.
fn load(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, TXEN, EIGHT)?;
    bench.puts(UDR0, 0x31)?;
    held(bench.line()?, || "it begins at once".into())?;
    bench.status(UDRE, UDRE, "before the start bit")
}

fn full(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, TXEN, EIGHT)?;
    for data in [0x31, 0x32, 0x33] {
        bench.puts(UDR0, data)?;
    }
    bench.sends(&plain(0x31), BIT, "the first one")?;
    bench.goes_on(&plain(0x32), BIT, "the second one")?;
    bench.goes_on(&[true; 12], BIT, "the third one is lost")
}

fn sent(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, TXEN, EIGHT)?;
    bench.puts(UDR0, 0x31)?;
    bench.puts(UDR0, 0x32)?;
    bench.status(TXC, 0, "nothing has left")?;
    bench.sends(&plain(0x31), BIT, "the first one")?;
    bench.status(TXC, 0, "one more waits")?;
    bench.goes_on(&plain(0x32)[..9], BIT, "the second one")?;
    bench.cycles(BIT - 1);
    bench.status(TXC, 0, "in the stop bit")?;
    bench.cycles(1);
    bench.status(TXC, TXC, "after it")?;
    bench.puts(UCSR0A, 0)?;
    bench.status(TXC, TXC, "a zero")?;
    bench.puts(UCSR0A, TXC)?;
    bench.status(TXC, 0, "a one")
}

/// The choice: the frame wins.
fn set_and_clear(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, TXEN, EIGHT)?;
    bench.puts(UDR0, 0x31)?;
    bench.sends(&plain(0x31)[..9], BIT, "a character")?;
    bench.cycles(BIT - 2);
    bench.puts(UCSR0A, TXC)?;
    bench.status(TXC, 0, "before the end")?;
    bench.puts(UCSR0A, TXC)?;
    bench.status(TXC, TXC, "at the end")
}

fn interrupt(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, TXEN | RXEN, EIGHT)?;
    bench.puts(UDR0, 0)?;
    bench.hears(&plain(0x31), BIT);
    bench.cycles(2 * BIT);
    for mask in 0..8 {
        bench.puts(UCSR0B, mask << 5 | TXEN | RXEN)?;
        let found = bench.block.requests();
        held(found == mask << 5, || {
            format!("{found:#010b} asks, not {mask:#05b} from bit 5 on")
        })?;
    }
    bench.block.taken(RXC | TXC | UDRE);
    bench.status(RXC | TXC | UDRE, RXC | UDRE, "all three were taken")?;
    bench.reads(UDR0, 0x31, "the character")?;
    bench.status(RXC, 0, "it was read")
}

fn transmitter_off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, TXEN, EIGHT)?;
    bench.puts(UDR0, 0x31)?;
    bench.puts(UDR0, 0x32)?;
    bench.puts(UCSR0B, 0)?;
    bench.sends(&plain(0x31), BIT, "the first one")?;
    bench.goes_on(&plain(0x32), BIT, "the second one")?;
    held(bench.block.pins().transmit.is_none(), || {
        "it keeps its pin".into()
    })
}

/// The choice: it waits.
fn off_write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 0, EIGHT)?;
    bench.puts(UDR0, 0x31)?;
    bench.cycles(100);
    bench.status(UDRE, 0, "it waits")?;
    held(bench.block.pins().transmit.is_none(), || {
        "a pin without a transmitter".into()
    })?;
    bench.puts(UCSR0B, TXEN)?;
    bench.sends(&plain(0x31), BIT, "now")
}

fn ninth_out(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, TXEN | UCSZ2, EIGHT)?;
    bench.puts(UDR0, 0)?;
    for (ninth, data) in [(TXB8, 0x31), (0, 0)] {
        bench.puts(UCSR0B, TXEN | UCSZ2 | ninth)?;
        bench.puts(UDR0, data)?;
    }
    bench.sends(&[&[false; 10][..], &[true]].concat(), BIT, "nine zeros")?;
    bench.goes_on(
        &[&plain(0x31)[..9], &[true, true]].concat(),
        BIT,
        "the ninth bit as it was",
    )
}

fn start(wrong: Option<Wrong>) -> Result<(), String> {
    // Seven low samples do not reach the middle, eight reach one of the three, and nine reach two.
    for (low, is_start) in [(1, false), (7, false), (8, false), (9, true)] {
        let mut bench = Bench::with(wrong, RXEN, EIGHT)?;
        bench.hears(&[false], low);
        bench.hears(&[true], 12 * BIT);
        bench.status(RXC, if is_start { RXC } else { 0 }, "a low line")?;
    }
    Ok(())
}

fn vote(wrong: Option<Wrong>) -> Result<(), String> {
    // One of the samples 8, 9 and 10 of the first bit is wrong, or two.
    for (flipped, data) in [
        (&[8][..], 0x00),
        (&[9], 0x00),
        (&[10], 0x00),
        (&[8, 9], 0x01),
        (&[9, 10], 0x01),
        (&[8, 10], 0x01),
        (&[1, 2, 3, 4, 5, 6, 7, 11, 12, 13, 14, 15, 16], 0),
    ] {
        let mut bench = Bench::with(wrong, RXEN, EIGHT)?;
        bench.hears(&[false], BIT);
        for sample in 1..=16 {
            bench.hears(&[flipped.contains(&sample)], 1);
        }
        bench.hears(&plain(0)[2..], BIT);
        bench.reads(UDR0, data, "two of three")?;
    }
    Ok(())
}

fn next_start(wrong: Option<Wrong>) -> Result<(), String> {
    // The stop bit ends after its tenth sample.
    for (double, enough) in [(0, 10), (U2X, 6)] {
        let every = if double == 0 { 16 } else { 8 };
        let mut bench = Bench::with(wrong, RXEN, EIGHT)?;
        bench.puts(UCSR0A, double)?;
        for data in [0x31, 0x32] {
            bench.hears(&plain(data)[..9], every);
            bench.hears(&[true], enough);
        }
        for data in [0x31, 0x32] {
            bench.status(RXC | FE, RXC, "a short stop bit")?;
            bench.reads(UDR0, data, "a short stop bit")?;
        }
    }
    Ok(())
}

/// The choice: it is none.
fn first_low(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 0, EIGHT)?;
    bench.store(UCSR0B, RXEN)?;
    bench.hears(&[false], 20 * BIT);
    bench.status(RXC, 0, "a line that was low before")
}

fn frame_error(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, RXEN, EIGHT)?;
    // A line that stays low is one character, and no second one.
    bench.hears(&[false], 40 * BIT);
    bench.hears(&[true], BIT);
    bench.hears(&plain(0x31), BIT);
    bench.status(RXC | FE, RXC | FE, "without a stop bit")?;
    bench.reads(UDR0, 0, "a low line")?;
    bench.status(RXC | FE, RXC, "with one")?;
    bench.reads(UDR0, 0x31, "after it")
}

fn parity_error(wrong: Option<Wrong>) -> Result<(), String> {
    for (mode, right) in [(2, true), (3, false), (0, true)] {
        let mut bench = Bench::with(wrong, RXEN, mode << 4 | EIGHT)?;
        for bit in [right, !right] {
            let bits = plain(0x16);
            let parity: &[bool] = if mode == 0 { &[] } else { &[bit] };
            bench.hears(&[&bits[..9], parity, &[true]].concat(), BIT);
        }
        bench.status(RXC | UPE, RXC, "the right parity")?;
        bench.reads(UDR0, 0x16, "the first one")?;
        bench.status(
            RXC | UPE,
            if mode == 0 { RXC } else { RXC | UPE },
            "the wrong one",
        )?;
        bench.reads(UDR0, 0x16, "the second one")?;
    }
    Ok(())
}

fn one_stop(wrong: Option<Wrong>) -> Result<(), String> {
    // With two stop bits chosen the second one can be low, or the next start bit.
    let mut bench = Bench::with(wrong, RXEN, 1 << 3 | EIGHT)?;
    bench.hears(&plain(0x31), BIT);
    bench.status(RXC | FE, RXC, "after the first stop bit")?;
    bench.hears(&plain(0x32), BIT);
    for data in [0x31, 0x32] {
        bench.status(RXC | FE, RXC, "one stop bit is enough")?;
        bench.reads(UDR0, data, "in order")?;
    }
    Ok(())
}

fn two_characters(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, RXEN, EIGHT)?;
    bench.hears(&plain(0x31), BIT);
    bench.hears(&plain(0x32), BIT);
    bench.hears(&[false], BIT);
    for data in [0x31, 0x32] {
        bench.status(RXC | DOR, RXC, "nothing is lost")?;
        bench.reads(UDR0, data, "in order")?;
    }
    bench.status(RXC, 0, "no more")
}

fn third(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, RXEN, EIGHT)?;
    for data in [0x31, 0x32, 0x33] {
        bench.hears(&plain(data), BIT);
    }
    bench.cycles(100);
    for data in [0x31, 0x32, 0x33] {
        bench.status(RXC | DOR, RXC, "nothing is lost")?;
        bench.reads(UDR0, data, "in order")?;
    }
    Ok(())
}

fn overrun(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, RXEN, EIGHT)?;
    for data in [0x31, 0x32, 0x33] {
        bench.hears(&plain(data), BIT);
    }
    // The third one is lost with the next start bit, and not with a spike.
    bench.hears(&[false], 5);
    bench.hears(&[true], BIT);
    bench.reads(UDR0, 0x31, "the first one")?;
    bench.hears(&plain(0x34), BIT);
    bench.hears(&plain(0x35), BIT);
    for (data, lost) in [(0x32, 0), (0x33, 0), (0x35, DOR)] {
        // When the flag comes is a rule of its own.
        bench.status(RXC, RXC, "a character")?;
        if lost != 0 {
            bench.status(DOR, DOR, "0x34 was lost")?;
        }
        bench.reads(UDR0, data, "all but the lost one")?;
    }
    bench.hears(&plain(0x36), BIT);
    bench.status(RXC | DOR, RXC, "the next one")
}

/// The choice: with the character after the lost one.
fn overrun_when(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, RXEN, EIGHT)?;
    for data in [0x31, 0x32, 0x33, 0x34] {
        bench.hears(&plain(data), BIT);
    }
    for (data, status) in [(0x31, 0), (0x32, 0), (0x34, DOR)] {
        bench.status(DOR, status, "between them")?;
        bench.reads(UDR0, data, "in order")?;
    }
    Ok(())
}

/// The choice: zeros.
fn empty_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, RXEN, EIGHT)?;
    bench.hears(&plain(0x31)[..9], BIT);
    bench.hears(&[false], BIT);
    bench.cycles(BIT);
    bench.status(FE, FE, "a character with an error")?;
    bench.reads(UDR0, 0x31, "the character")?;
    bench.reads(UDR0, 0, "no character")?;
    bench.status(RXC | FE | DOR | UPE, 0, "no errors")?;
    bench.reads(UCSR0B, RXEN, "no ninth bit")
}

fn ninth_in(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, RXEN | UCSZ2, EIGHT)?;
    for ninth in [true, false] {
        bench.hears(&[&plain(0x31)[..9], &[ninth, true]].concat(), BIT);
    }
    for ninth in [RXB8, 0] {
        bench.reads(UCSR0B, RXEN | UCSZ2 | ninth, "the ninth bit")?;
        bench.reads(UDR0, 0x31, "the others")?;
    }
    Ok(())
}

fn receiver_off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, RXEN, EIGHT)?;
    bench.hears(&plain(0x31), BIT);
    bench.hears(&plain(0x32)[..5], BIT);
    bench.puts(UCSR0B, 0)?;
    bench.status(RXC, 0, "the buffer is empty")?;
    held(!bench.block.pins().receives, || "it keeps its pin".into())?;
    bench.puts(UCSR0B, RXEN)?;
    bench.hears(&[true], 12 * BIT);
    bench.status(RXC, 0, "the rest of a frame is none")
}

fn addresses(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, RXEN | UCSZ2, EIGHT)?;
    bench.puts(UCSR0A, MPCM)?;
    for (ninth, data) in [(false, 0x31), (true, 0x32), (false, 0x33)] {
        bench.hears(&[&plain(data)[..9], &[ninth, true]].concat(), BIT);
    }
    bench.reads(UDR0, 0x32, "the address")?;
    bench.status(RXC, 0, "no data")?;
    // Shorter characters have it in the stop bit.
    let mut bench = Bench::with(wrong, RXEN, EIGHT)?;
    bench.puts(UCSR0A, MPCM)?;
    for (stop, data) in [(false, 0x31), (true, 0x32)] {
        bench.hears(&[&plain(data)[..9], &[stop, true]].concat(), BIT);
    }
    bench.reads(UDR0, 0x32, "the address")?;
    bench.status(RXC, 0, "no data")
}

/// The choice: the format stays, and the rate changes.
fn change(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, RXEN | TXEN, EIGHT)?;
    bench.puts(UDR0, 0x16)?;
    bench.sends(&plain(0x16)[..3], BIT, "a character")?;
    bench.puts(UCSR0C, 0b10_1000)?;
    bench.cycles(BIT - 1);
    bench.goes_on(&plain(0x16)[4..], BIT, "its rest")?;
    let mut bench = Bench::with(wrong, RXEN, EIGHT)?;
    bench.hears(&plain(0xF6)[..3], BIT);
    bench.puts(UCSR0C, 0)?;
    bench.cycles(BIT - 1);
    bench.hears(&plain(0xF6)[4..], BIT);
    bench.reads(UDR0, 0xF6, "all eight bits")
}

/// The choice: 8 bits, no parity, and the asynchronous mode.
fn reserved(wrong: Option<Wrong>) -> Result<(), String> {
    for (control, format) in [
        (UCSZ2, 0),
        (UCSZ2, 0b010),
        (UCSZ2, 0b100),
        (0, 1 << 4 | EIGHT),
        (0, 2 << 6 | EIGHT),
    ] {
        let mut bench = Bench::with(wrong, TXEN | control, format)?;
        bench.puts(UDR0, 0xD6)?;
        bench.sends(&[&plain(0xD6)[..], &[true]].concat(), BIT, "as usual")?;
        held(bench.block.pins().clock.is_none(), || "with a clock".into())?;
    }
    Ok(())
}

fn common_rate(wrong: Option<Wrong>) -> Result<(), String> {
    for (double, divisor) in [(0, 0), (0, 4), (U2X, 4)] {
        let mut bench = Bench::with(wrong, TXEN, COMMON | EIGHT)?;
        bench.puts(UCSR0A, double)?;
        bench.puts(UBRR0L, divisor)?;
        bench.puts(UDR0, 0x55)?;
        bench.sends(&plain(0x55), 2 * (u32::from(divisor) + 1), "twice one more")?;
    }
    Ok(())
}

fn clock_edges(wrong: Option<Wrong>) -> Result<(), String> {
    for polarity in [0, 1] {
        let mut bench = Bench::with(wrong, TXEN | RXEN, COMMON | EIGHT | polarity)?;
        bench.puts(UBRR0L, 4)?;
        bench.puts(UDR0, 0x55)?;
        let mut was = (bench.clock(), bench.line()?);
        let mut changes = 0;
        for _ in 0..120 {
            bench.cycles(1);
            let now = (bench.clock(), bench.line()?);
            if now.1 != was.1 {
                changes += 1;
                held(was.0 != now.0 && now.0 == (polarity == 0), || {
                    format!("TXD changes while XCK goes from {} to {}", was.0, now.0)
                })?;
            }
            was = now;
        }
        held(changes == 10, || format!("{changes} changes"))?;
        // An edge comes every five cycles. RXD is right for the cycle of the other edge only.
        while bench.clock() == (polarity == 0) {
            bench.cycles(1);
        }
        while bench.clock() != (polarity == 0) {
            bench.cycles(1);
        }
        for bit in plain(0xC5) {
            bench.hears(&[!bit], 4);
            bench.hears(&[bit], 1);
            bench.hears(&[!bit], 5);
        }
        bench.reads(UDR0, 0xC5, "sampled with the other edge")?;
    }
    Ok(())
}

fn outer_clock(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, TXEN | RXEN, COMMON | EIGHT)?;
    let give = |bench: &mut Bench, clock: bool, receive: bool, cycles: u32| {
        (0..cycles).for_each(|_| {
            bench.block.cycle(Inputs {
                receive,
                clock,
                gives_clock: false,
            })
        });
    };
    give(&mut bench, false, true, 8);
    bench.store(UDR0, 0x16)?;
    give(&mut bench, false, true, 40);
    held(bench.line()?, || "a bit without a clock".into())?;
    for (n, (mine, other)) in plain(0x16).into_iter().zip(plain(0xC5)).enumerate() {
        give(&mut bench, true, other, 2);
        let before = bench.line()?;
        held(n == 0 || before == plain(0x16)[n - 1], || {
            format!("bit {n} comes too early")
        })?;
        give(&mut bench, true, other, 1);
        held(bench.line()? == mine, || {
            format!("bit {n} is not there after two cycles")
        })?;
        give(&mut bench, true, other, 2);
        give(&mut bench, false, other, 5);
    }
    bench.reads(UDR0, 0xC5, "with the falling edges")
}

/// The choice: it runs.
fn clock_runs(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, TXEN, COMMON | EIGHT)?;
    let mut seen = Vec::new();
    for _ in 0..6 {
        seen.push(bench.clock());
        bench.cycles(1);
    }
    held(seen.windows(2).all(|pair| pair[0] != pair[1]), || {
        format!("nothing is sent, and XCK is {seen:?}")
    })
}

fn pins(wrong: Option<Wrong>) -> Result<(), String> {
    for (control, format, wanted) in [
        (0, EIGHT, (false, false, false)),
        (TXEN, EIGHT, (true, false, false)),
        (RXEN, EIGHT, (false, true, false)),
        (TXEN | RXEN, COMMON | EIGHT, (true, true, true)),
        (0, SPI, (false, false, true)),
    ] {
        let bench = Bench::with(wrong, control, format)?;
        let Pins {
            transmit,
            receives,
            clock,
        } = bench.block.pins();
        let found = (transmit.is_some(), receives, clock.is_some());
        held(found == wanted, || {
            format!("{control:#x} and {format:#x} decide for {found:?}, not {wanted:?}")
        })?;
    }
    Ok(())
}

impl Bench {
    /// Send a byte in the SPI mode, with TXD at RXD, while `UBRR0` is 3. The levels of XCK and TXD in the eight clocks,
    /// four cycles each.
    fn turns(&mut self, data: u8) -> Result<Vec<(bool, bool)>, String> {
        self.puts(UDR0, data)?;
        let mut seen = Vec::new();
        for _ in 0..90 {
            seen.push((self.clock(), self.line()?));
            let receive = self.line()?;
            self.block.cycle(Inputs { receive, ..REST });
        }
        Ok(seen)
    }
}

fn spi_order(wrong: Option<Wrong>) -> Result<(), String> {
    for (order, wanted) in [(0, 0x16_u8), (1 << 2, 0x68)] {
        let mut bench = Bench::with(wrong, TXEN | RXEN, SPI | order)?;
        bench.puts(UBRR0L, 3)?;
        let seen = bench.turns(0x16)?;
        // TXD at the rising edges, as a slave reads it: the first one is the highest.
        let read = seen
            .windows(2)
            .filter(|pair| !pair[0].0 && pair[1].0)
            .fold((0, 0), |(byte, count), pair| {
                (byte << 1 | u8::from(pair[1].1), count + 1)
            });
        held(read == (wanted, 8), || format!("{read:x?}"))?;
        bench.reads(UDR0, 0x16, "its own data")?;
    }
    Ok(())
}

fn spi_modes(wrong: Option<Wrong>) -> Result<(), String> {
    for (mode, idle, reads_rising) in [
        (0, false, true),
        (0b10, false, false),
        (0b01, true, false),
        (0b11, true, true),
    ] {
        let mut bench = Bench::with(wrong, TXEN | RXEN, SPI | mode)?;
        bench.puts(UBRR0L, 3)?;
        held(bench.clock() == idle, || {
            format!("mode {mode}: XCK rests at the wrong level")
        })?;
        let seen = bench.turns(0x55)?;
        held(seen.last() == Some(&(idle, true)), || {
            format!("mode {mode}: {:?} at the end", seen.last())
        })?;
        let mut edges = 0;
        for pair in seen.windows(2) {
            let (was, now) = (pair[0], pair[1]);
            edges += u32::from(was.0 != now.0);
            // The data never change with the edge that reads them.
            let is_read = was.0 != now.0 && now.0 == reads_rising;
            held(!is_read || was.1 == now.1, || {
                format!("mode {mode}: TXD changes with the wrong edge")
            })?;
        }
        held(edges == 16, || format!("mode {mode}: {edges} edges"))?;
    }
    Ok(())
}

fn spi_errors(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, TXEN | RXEN, SPI)?;
    bench.puts(UBRR0L, 3)?;
    for data in [0x31, 0x32, 0x33, 0x34] {
        bench.turns(data)?;
    }
    for data in [0x31, 0x32, 0x34] {
        bench.status(RXC | FE | DOR | UPE, RXC, "no errors")?;
        bench.reads(UDR0, data, "the third one is lost")?;
    }
    Ok(())
}

fn spi_receiver(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, RXEN, SPI)?;
    bench.cycles(200);
    bench.status(RXC, 0, "without a transmitter")?;
    let mut bench = Bench::with(wrong, TXEN, SPI)?;
    bench.puts(UDR0, 0x31)?;
    bench.cycles(200);
    bench.status(RXC | TXC, TXC, "without a receiver")
}

/// The choice: they keep what is written.
fn spi_reserved(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, UCSZ2 | TXB8, SPI | 0b11_1000)?;
    bench.puts(UCSR0A, U2X | MPCM)?;
    bench.reads(UCSR0A, UDRE | U2X | MPCM, "U2X0 and MPCM0")?;
    bench.reads(UCSR0B, UCSZ2 | TXB8, "a size and a ninth bit")?;
    bench.reads(UCSR0C, SPI | 0b11_1000, "parity and stop bits")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, RXEN | TXEN, 0b11_1001)?;
    bench.puts(UBRR0H, 1)?;
    bench.puts(UBRR0L, 1)?;
    bench.puts(UCSR0A, U2X | MPCM)?;
    bench.puts(UDR0, 0)?;
    bench.puts(UDR0, 0)?;
    bench.block.reset();
    for (at, value) in [
        (UCSR0A, UDRE),
        (UCSR0B, 0),
        (UCSR0C, EIGHT),
        (UBRR0L, 0),
        (UBRR0H, 0),
        (UDR0, 0),
    ] {
        bench.reads(at, value, "after a reset")?;
    }
    let (transmit, receives, clock) = (None, false, None);
    let found = bench.block.pins();
    held(
        found
            == Pins {
                transmit,
                receives,
                clock,
            },
        || format!("{found:?}"),
    )
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/atmega328p-usart-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}

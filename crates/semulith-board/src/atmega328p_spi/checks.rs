//! The contract checks of the SPI port, realized (`MCU-AVR.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::atmega328p_bus`] has the rules that all devices of the chip
//! share, and [`wrong`] has the blocks that each break one of the contract's obligations.
//!
//! Where the data sheet leaves a point open, the examination holds the model to its own choice, which is not a
//! fact about the chip: the first line of each says so.
use super::*;
use crate::atmega328p_bus::tests::Fault;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};

mod wrong;
use wrong::{Bench, Wrong, REST};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-SPI-MAP-POS",
        obligation: "OB-SPI-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-SPI-MAP-NEG",
        obligation: "OB-SPI-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-SPI-ABSENT-BITS-POS",
        obligation: "OB-SPI-ABSENT-BITS",
        evidence: Evidence::Keeps(absent_bits),
    },
    ContractCheck {
        id: "CHK-SPI-ABSENT-BITS-NEG",
        obligation: "OB-SPI-ABSENT-BITS",
        evidence: Evidence::Refuses(absent_bits, Wrong::Bus(Fault::KeepsAbsentBits)),
    },
    ContractCheck {
        id: "CHK-SPI-READ-ONLY-POS",
        obligation: "OB-SPI-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-SPI-READ-ONLY-NEG",
        obligation: "OB-SPI-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-SPI-OFF-POS",
        obligation: "OB-SPI-OFF",
        evidence: Evidence::Keeps(off),
    },
    ContractCheck {
        id: "CHK-SPI-OFF-NEG",
        obligation: "OB-SPI-OFF",
        evidence: Evidence::Refuses(off, Wrong::WorksWhileOff),
    },
    ContractCheck {
        id: "CHK-SPI-PINS-MASTER-POS",
        obligation: "OB-SPI-PINS-MASTER",
        evidence: Evidence::Keeps(pins_master),
    },
    ContractCheck {
        id: "CHK-SPI-PINS-MASTER-NEG",
        obligation: "OB-SPI-PINS-MASTER",
        evidence: Evidence::Refuses(pins_master, Wrong::MasterDrivesMiso),
    },
    ContractCheck {
        id: "CHK-SPI-PINS-SLAVE-POS",
        obligation: "OB-SPI-PINS-SLAVE",
        evidence: Evidence::Keeps(pins_slave),
    },
    ContractCheck {
        id: "CHK-SPI-PINS-SLAVE-NEG",
        obligation: "OB-SPI-PINS-SLAVE",
        evidence: Evidence::Refuses(pins_slave, Wrong::SlaveAlwaysAnswers),
    },
    ContractCheck {
        id: "CHK-SPI-MASTER-POS",
        obligation: "OB-SPI-MASTER",
        evidence: Evidence::Keeps(master),
    },
    ContractCheck {
        id: "CHK-SPI-MASTER-NEG",
        obligation: "OB-SPI-MASTER",
        evidence: Evidence::Refuses(master, Wrong::HearsItself),
    },
    ContractCheck {
        id: "CHK-SPI-START-POS",
        obligation: "OB-SPI-START",
        evidence: Evidence::Keeps(start),
    },
    ContractCheck {
        id: "CHK-SPI-START-NEG",
        obligation: "OB-SPI-START",
        evidence: Evidence::Refuses(start, Wrong::FirstEdgeAtOnce),
    },
    ContractCheck {
        id: "CHK-SPI-RATE-POS",
        obligation: "OB-SPI-RATE",
        evidence: Evidence::Keeps(rate),
    },
    ContractCheck {
        id: "CHK-SPI-RATE-NEG",
        obligation: "OB-SPI-RATE",
        evidence: Evidence::Refuses(rate, Wrong::DoubleDoesNothing),
    },
    ContractCheck {
        id: "CHK-SPI-ORDER-POS",
        obligation: "OB-SPI-ORDER",
        evidence: Evidence::Keeps(order),
    },
    ContractCheck {
        id: "CHK-SPI-ORDER-NEG",
        obligation: "OB-SPI-ORDER",
        evidence: Evidence::Refuses(order, Wrong::OrderIsReversed),
    },
    ContractCheck {
        id: "CHK-SPI-POLARITY-POS",
        obligation: "OB-SPI-POLARITY",
        evidence: Evidence::Keeps(polarity),
    },
    ContractCheck {
        id: "CHK-SPI-POLARITY-NEG",
        obligation: "OB-SPI-POLARITY",
        evidence: Evidence::Refuses(polarity, Wrong::RestIsAlwaysLow),
    },
    ContractCheck {
        id: "CHK-SPI-PHASE-POS",
        obligation: "OB-SPI-PHASE",
        evidence: Evidence::Keeps(phase),
    },
    ContractCheck {
        id: "CHK-SPI-PHASE-NEG",
        obligation: "OB-SPI-PHASE",
        evidence: Evidence::Refuses(phase, Wrong::TakesWithTheOtherEdge),
    },
    ContractCheck {
        id: "CHK-SPI-SLAVE-POS",
        obligation: "OB-SPI-SLAVE",
        evidence: Evidence::Keeps(slave),
    },
    ContractCheck {
        id: "CHK-SPI-SLAVE-NEG",
        obligation: "OB-SPI-SLAVE",
        evidence: Evidence::Refuses(slave, Wrong::SlaveIsDeaf),
    },
    ContractCheck {
        id: "CHK-SPI-SLAVE-SELECT-POS",
        obligation: "OB-SPI-SLAVE-SELECT",
        evidence: Evidence::Keeps(slave_select),
    },
    ContractCheck {
        id: "CHK-SPI-SLAVE-SELECT-NEG",
        obligation: "OB-SPI-SLAVE-SELECT",
        evidence: Evidence::Refuses(slave_select, Wrong::KeepsAPart),
    },
    ContractCheck {
        id: "CHK-SPI-SLAVE-DELAY-POS",
        obligation: "OB-SPI-SLAVE-DELAY",
        evidence: Evidence::Keeps(slave_delay),
    },
    ContractCheck {
        id: "CHK-SPI-SLAVE-DELAY-NEG",
        obligation: "OB-SPI-SLAVE-DELAY",
        evidence: Evidence::Refuses(slave_delay, Wrong::SlaveSeesItLater),
    },
    ContractCheck {
        id: "CHK-SPI-SLAVE-IDLE-POS",
        obligation: "OB-SPI-SLAVE-IDLE",
        evidence: Evidence::Keeps(slave_idle),
    },
    ContractCheck {
        id: "CHK-SPI-SLAVE-IDLE-NEG",
        obligation: "OB-SPI-SLAVE-IDLE",
        evidence: Evidence::Refuses(slave_idle, Wrong::CountsAWrongEdge),
    },
    ContractCheck {
        id: "CHK-SPI-RING-POS",
        obligation: "OB-SPI-RING",
        evidence: Evidence::Keeps(ring),
    },
    ContractCheck {
        id: "CHK-SPI-RING-NEG",
        obligation: "OB-SPI-RING",
        evidence: Evidence::Refuses(ring, Wrong::SendsZeros),
    },
    ContractCheck {
        id: "CHK-SPI-IDLE-LEVEL-POS",
        obligation: "OB-SPI-IDLE-LEVEL",
        evidence: Evidence::Keeps(idle_level),
    },
    ContractCheck {
        id: "CHK-SPI-IDLE-LEVEL-NEG",
        obligation: "OB-SPI-IDLE-LEVEL",
        evidence: Evidence::Refuses(idle_level, Wrong::LineRestsHigh),
    },
    ContractCheck {
        id: "CHK-SPI-FLAG-POS",
        obligation: "OB-SPI-FLAG",
        evidence: Evidence::Keeps(flag),
    },
    ContractCheck {
        id: "CHK-SPI-FLAG-NEG",
        obligation: "OB-SPI-FLAG",
        evidence: Evidence::Refuses(flag, Wrong::NoFlagAtTheEnd),
    },
    ContractCheck {
        id: "CHK-SPI-END-POS",
        obligation: "OB-SPI-END",
        evidence: Evidence::Keeps(end),
    },
    ContractCheck {
        id: "CHK-SPI-END-NEG",
        obligation: "OB-SPI-END",
        evidence: Evidence::Refuses(end, Wrong::CompleteWithTheLastBit),
    },
    ContractCheck {
        id: "CHK-SPI-FLAG-CLEAR-POS",
        obligation: "OB-SPI-FLAG-CLEAR",
        evidence: Evidence::Keeps(flag_clear),
    },
    ContractCheck {
        id: "CHK-SPI-FLAG-CLEAR-NEG",
        obligation: "OB-SPI-FLAG-CLEAR",
        evidence: Evidence::Refuses(flag_clear, Wrong::ReadingTheStatusClears),
    },
    ContractCheck {
        id: "CHK-SPI-FLAG-LATER-POS",
        obligation: "OB-SPI-FLAG-LATER",
        evidence: Evidence::Keeps(flag_later),
    },
    ContractCheck {
        id: "CHK-SPI-FLAG-LATER-NEG",
        obligation: "OB-SPI-FLAG-LATER",
        evidence: Evidence::Refuses(flag_later, Wrong::LaterFlagsGoToo),
    },
    ContractCheck {
        id: "CHK-SPI-BUFFER-POS",
        obligation: "OB-SPI-BUFFER",
        evidence: Evidence::Keeps(buffer),
    },
    ContractCheck {
        id: "CHK-SPI-BUFFER-NEG",
        obligation: "OB-SPI-BUFFER",
        evidence: Evidence::Refuses(buffer, Wrong::ReadsTheShiftRegister),
    },
    ContractCheck {
        id: "CHK-SPI-COLLISION-POS",
        obligation: "OB-SPI-COLLISION",
        evidence: Evidence::Keeps(collision),
    },
    ContractCheck {
        id: "CHK-SPI-COLLISION-NEG",
        obligation: "OB-SPI-COLLISION",
        evidence: Evidence::Refuses(collision, Wrong::CollisionChangesTheByte),
    },
    ContractCheck {
        id: "CHK-SPI-COLLISION-CLEAR-POS",
        obligation: "OB-SPI-COLLISION-CLEAR",
        evidence: Evidence::Keeps(collision_clear),
    },
    ContractCheck {
        id: "CHK-SPI-COLLISION-CLEAR-NEG",
        obligation: "OB-SPI-COLLISION-CLEAR",
        evidence: Evidence::Refuses(collision_clear, Wrong::CollisionStays),
    },
    ContractCheck {
        id: "CHK-SPI-COLLISION-SLAVE-POS",
        obligation: "OB-SPI-COLLISION-SLAVE",
        evidence: Evidence::Keeps(collision_slave),
    },
    ContractCheck {
        id: "CHK-SPI-COLLISION-SLAVE-NEG",
        obligation: "OB-SPI-COLLISION-SLAVE",
        evidence: Evidence::Refuses(collision_slave, Wrong::CollisionSinceTheSelect),
    },
    ContractCheck {
        id: "CHK-SPI-FAULT-POS",
        obligation: "OB-SPI-FAULT",
        evidence: Evidence::Keeps(fault),
    },
    ContractCheck {
        id: "CHK-SPI-FAULT-NEG",
        obligation: "OB-SPI-FAULT",
        evidence: Evidence::Refuses(fault, Wrong::IgnoresAnotherMaster),
    },
    ContractCheck {
        id: "CHK-SPI-FAULT-OUTPUT-POS",
        obligation: "OB-SPI-FAULT-OUTPUT",
        evidence: Evidence::Keeps(fault_output),
    },
    ContractCheck {
        id: "CHK-SPI-FAULT-OUTPUT-NEG",
        obligation: "OB-SPI-FAULT-OUTPUT",
        evidence: Evidence::Refuses(fault_output, Wrong::ItsOwnSelectIsAFault),
    },
    ContractCheck {
        id: "CHK-SPI-FAULT-OFF-POS",
        obligation: "OB-SPI-FAULT-OFF",
        evidence: Evidence::Keeps(fault_off),
    },
    ContractCheck {
        id: "CHK-SPI-FAULT-OFF-NEG",
        obligation: "OB-SPI-FAULT-OFF",
        evidence: Evidence::Refuses(fault_off, Wrong::FaultWhileOff),
    },
    ContractCheck {
        id: "CHK-SPI-GIVEN-UP-POS",
        obligation: "OB-SPI-GIVEN-UP",
        evidence: Evidence::Keeps(given_up),
    },
    ContractCheck {
        id: "CHK-SPI-GIVEN-UP-NEG",
        obligation: "OB-SPI-GIVEN-UP",
        evidence: Evidence::Refuses(given_up, Wrong::GoesOnAfterwards),
    },
    ContractCheck {
        id: "CHK-SPI-CHANGE-POS",
        obligation: "OB-SPI-CHANGE",
        evidence: Evidence::Keeps(change),
    },
    ContractCheck {
        id: "CHK-SPI-CHANGE-NEG",
        obligation: "OB-SPI-CHANGE",
        evidence: Evidence::Refuses(change, Wrong::RateWaits),
    },
    ContractCheck {
        id: "CHK-SPI-STORE-OFF-POS",
        obligation: "OB-SPI-STORE-OFF",
        evidence: Evidence::Keeps(store_off),
    },
    ContractCheck {
        id: "CHK-SPI-STORE-OFF-NEG",
        obligation: "OB-SPI-STORE-OFF",
        evidence: Evidence::Refuses(store_off, Wrong::OffForgetsTheByte),
    },
    ContractCheck {
        id: "CHK-SPI-INTERRUPT-POS",
        obligation: "OB-SPI-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-SPI-INTERRUPT-NEG",
        obligation: "OB-SPI-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::AsksWithoutSpie),
    },
    ContractCheck {
        id: "CHK-SPI-RESET-POS",
        obligation: "OB-SPI-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-SPI-RESET-NEG",
        obligation: "OB-SPI-RESET",
        evidence: Evidence::Refuses(reset, Wrong::ControlSurvivesAReset),
    },
    ContractCheck {
        id: "CHK-SPI-DATA-START-POS",
        obligation: "OB-SPI-DATA-START",
        evidence: Evidence::Keeps(data_start),
    },
    ContractCheck {
        id: "CHK-SPI-DATA-START-NEG",
        obligation: "OB-SPI-DATA-START",
        evidence: Evidence::Refuses(data_start, Wrong::DataSurvivesAReset),
    },
];

fn same<T: PartialEq + std::fmt::Debug>(found: T, wanted: T, why: &str) -> Result<(), String> {
    held(found == wanted, || {
        format!("{why}: {found:?}, not {wanted:?}")
    })
}

/// SPE and MSTR, and a slave.
const GIVES: u8 = ENABLE | MASTER;
const TAKES: u8 = ENABLE;

/// The pins of a slave that is chosen.
const CHOSEN: Inputs = Inputs {
    select: false,
    ..REST
};

impl Bench {
    fn with(wrong: Option<Wrong>, control: u8) -> Result<Self, String> {
        let mut bench = Self::new(wrong);
        bench.store(SPCR, control)?;
        Ok(bench)
    }

    fn cycles(&mut self, count: u32, inputs: Inputs) {
        (0..count).for_each(|_| self.block.cycle(inputs));
    }

    /// The level of a pin that has one.
    fn level(&self, of: impl Fn(Pins) -> Drive, why: &str) -> Result<bool, String> {
        match of(self.block.pins()) {
            Drive::Level(level) => Ok(level),
            other => Err(format!("{why}: {other:?} has no level")),
        }
    }

    fn sck(&self) -> Result<bool, String> {
        self.level(|pins| pins.clock, "SCK")
    }

    /// Send a byte as a master to one that answers with `answer`, for whom SCK rises in the middle of a bit or falls
    /// there. What came out, and how many cycles it took.
    fn send(&mut self, data: u8, answer: u8, takes_when: bool) -> Result<(u8, u32), String> {
        self.store(SPDR, data)?;
        let (mut heard, mut bits, mut cycles, mut was) = (0, 0, 0, self.sck()?);
        let mut last = 0;
        while cycles < 1200 {
            let to_master = u64::from(answer) << bits & 0x80 != 0;
            self.block.cycle(Inputs { to_master, ..REST });
            cycles += 1;
            let clock = self.sck()?;
            if clock == was {
                continue;
            }
            (was, last) = (clock, cycles);
            if clock == takes_when {
                heard = heard << 1 | u8::from(self.level(|pins| pins.to_slave, "MOSI")?);
            }
            // The other side changes its bit with the edges between.
            bits +=
                u32::from(clock != takes_when && cycles > self.cycles_of_a_bit() / 2 && bits < 8);
        }
        Ok((heard, last))
    }

    fn cycles_of_a_bit(&self) -> u32 {
        2 * u32::from(self.block.spi.half())
    }

    /// Drive a slave with CPOL and CPHA at 0 through these bits of a byte, four cycles for each level. What it sends.
    fn drive(&mut self, data: u8, bits: u32) -> Result<u8, String> {
        let mut heard = 0;
        for bit in 0..bits {
            let to_slave = data << bit & 0x80 != 0;
            self.cycles(4, Inputs { to_slave, ..CHOSEN });
            heard = heard << 1 | u8::from(self.level(|pins| pins.to_master, "MISO")?);
            self.cycles(
                4,
                Inputs {
                    to_slave,
                    clock: true,
                    ..CHOSEN
                },
            );
        }
        self.cycles(4, CHOSEN);
        Ok(heard)
    }

    fn has(&mut self, flag: u8) -> Result<bool, String> {
        Ok(self.load(SPSR)? & flag != 0)
    }
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 0x8F)?;
    bench.store(SPSR, 1)?;
    bench.reads(SPCR, 0x8F, "SPCR")?;
    bench.reads(SPSR, 1, "SPSR")?;
    bench.reads(SPDR, 0, "nothing was received")
}

fn absent_bits(wrong: Option<Wrong>) -> Result<(), String> {
    Bench::new(wrong).has_no_absent_bits()
}

fn read_only(wrong: Option<Wrong>) -> Result<(), String> {
    Bench::new(wrong).ignores_a_store_to_what_is_read_only()
}

fn off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, MASTER)?;
    let free = Pins {
        select: Drive::Free,
        clock: Drive::Free,
        to_slave: Drive::Free,
        to_master: Drive::Free,
    };
    same(bench.block.pins(), free, "a master")?;
    bench.store(SPDR, 0x55)?;
    bench.cycles(100, REST);
    bench.store(SPCR, 0)?;
    same(bench.block.pins(), free, "a slave")?;
    for clock in [true, false].repeat(8) {
        bench.cycles(4, Inputs { clock, ..CHOSEN });
    }
    bench.reads(SPSR, 0, "no byte")
}

fn pins_master(wrong: Option<Wrong>) -> Result<(), String> {
    let bench = Bench::with(wrong, GIVES)?;
    let pins = bench.block.pins();
    same(
        (pins.select, pins.to_master),
        (Drive::Free, Drive::Input),
        "SS and MISO",
    )?;
    same(pins.clock, Drive::Level(false), "SCK")?;
    held(matches!(pins.to_slave, Drive::Level(_)), || {
        format!("MOSI: {pins:?}")
    })
}

fn pins_slave(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, TAKES)?;
    let input = Pins {
        select: Drive::Input,
        clock: Drive::Input,
        to_slave: Drive::Input,
        to_master: Drive::Input,
    };
    same(bench.block.pins(), input, "SS is high")?;
    bench.block.cycle(CHOSEN);
    let pins = bench.block.pins();
    held(matches!(pins.to_master, Drive::Level(_)), || {
        format!("MISO: {pins:?}")
    })?;
    same(
        Pins {
            to_master: Drive::Input,
            ..pins
        },
        input,
        "the others stay inputs",
    )?;
    bench.block.cycle(REST);
    same(bench.block.pins(), input, "SS is high again")
}

fn master(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, GIVES)?;
    same(
        bench.send(0xB2, 0x6D, true)?,
        (0xB2, 32),
        "the byte and its time",
    )?;
    bench.reads(SPDR, 0x6D, "the other byte")?;
    same(bench.send(0x4D, 0x92, true)?, (0x4D, 32), "one more")?;
    bench.reads(SPDR, 0x92, "the other one")
}

/// The choice: half a period after the store.
fn start(wrong: Option<Wrong>) -> Result<(), String> {
    for (rate, half) in [(0, 2), (1, 8), (2, 32), (3, 64)] {
        let mut bench = Bench::with(wrong, GIVES | rate)?;
        bench.store(SPDR, 0)?;
        bench.cycles(half - 1, REST);
        same(bench.sck()?, false, "a cycle before")?;
        bench.cycles(1, REST);
        same(bench.sck()?, true, "the first edge")?;
    }
    Ok(())
}

fn rate(wrong: Option<Wrong>) -> Result<(), String> {
    for (double, periods) in [(0, [4, 16, 64, 128]), (1, [2, 8, 32, 64])] {
        for (select, period) in (0..).zip(periods) {
            let mut bench = Bench::with(wrong, GIVES | select)?;
            bench.store(SPSR, double)?;
            let (_, cycles) = bench.send(0, 0, true)?;
            same(
                cycles,
                8 * period,
                &format!("SPR at {select}, SPI2X at {double}"),
            )?;
        }
    }
    Ok(())
}

fn order(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, GIVES)?;
    same(bench.send(0x13, 0x2F, true)?.0, 0x13, "the highest first")?;
    bench.reads(SPDR, 0x2F, "the highest came first")?;
    bench.store(SPCR, GIVES | LOWEST_FIRST)?;
    same(bench.send(0x13, 0x2F, true)?.0, 0xC8, "the lowest first")?;
    bench.reads(SPDR, 0xF4, "the lowest came first")
}

fn polarity(wrong: Option<Wrong>) -> Result<(), String> {
    for (control, rest) in [(GIVES, false), (GIVES | POLARITY, true)] {
        let mut bench = Bench::with(wrong, control)?;
        same(bench.sck()?, rest, "before")?;
        bench.store(SPDR, 0)?;
        bench.cycles(2, REST);
        same(bench.sck()?, !rest, "the first edge")?;
        bench.cycles(40, REST);
        same(bench.sck()?, rest, "afterwards")?;
    }
    Ok(())
}

fn phase(wrong: Option<Wrong>) -> Result<(), String> {
    for (control, takes_when) in [
        (0, true),
        (PHASE, false),
        (POLARITY, false),
        (POLARITY | PHASE, true),
    ] {
        let mut bench = Bench::with(wrong, GIVES | control)?;
        bench.store(SPDR, 0xA5)?;
        let mut was = bench.sck()?;
        let mut bits = 0_u32;
        for _ in 0..32 {
            let bit = |byte: u8| u64::from(byte) << bits & 0x80 != 0;
            // MISO is right only in the cycle before the edge with which it must be taken.
            let level = |bench: &Bench| bench.level(|pins| pins.to_slave, "MOSI");
            let before = level(&bench)?;
            let will_take = bench.block.spi.down == 1 && was != takes_when;
            bench.block.cycle(Inputs {
                to_master: bit(0x3C) == will_take,
                ..REST
            });
            let clock = bench.sck()?;
            if clock != was && clock == takes_when {
                same(
                    before,
                    bit(0xA5),
                    &format!("{control:#x}, bit {bits} at the edge"),
                )?;
                same(
                    level(&bench)?,
                    before,
                    &format!("{control:#x}, bit {bits} stays"),
                )?;
                bits += 1;
            }
            was = clock;
        }
        bench.reads(SPDR, 0x3C, &format!("{control:#x}, what came in"))?;
    }
    Ok(())
}

fn slave(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, TAKES)?;
    bench.store(SPDR, 0x9C)?;
    same(bench.drive(0x37, 8)?, 0x9C, "what it sends")?;
    bench.reads(SPSR, COMPLETE, "SPIF")?;
    bench.reads(SPDR, 0x37, "what it gets")
}

fn slave_select(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, TAKES)?;
    bench.drive(0xFF, 5)?;
    bench.cycles(4, REST);
    bench.store(SPDR, 0x71)?;
    same(
        bench.drive(0x2E, 7)?,
        0x71 >> 1,
        "seven bits from the beginning",
    )?;
    bench.reads(SPSR, 0, "not complete")?;
    bench.cycles(4, REST);
    bench.drive(0x2E, 8)?;
    bench.reads(SPDR, 0x2E, "a whole one")
}

/// The choice: in the same cycle.
fn slave_delay(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, TAKES)?;
    bench.store(SPDR, 0x40)?;
    let miso = |bench: &Bench| bench.level(|pins| pins.to_master, "MISO");
    bench.cycles(4, CHOSEN);
    bench.cycles(
        4,
        Inputs {
            clock: true,
            ..CHOSEN
        },
    );
    same(miso(&bench)?, false, "the first bit")?;
    bench.cycles(1, CHOSEN);
    same(
        miso(&bench)?,
        true,
        "the second one, a cycle after the edge",
    )
}

/// The choice: it waits.
fn slave_idle(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, TAKES)?;
    bench.cycles(
        4,
        Inputs {
            clock: true,
            ..REST
        },
    );
    bench.cycles(
        4,
        Inputs {
            clock: true,
            ..CHOSEN
        },
    );
    bench.drive(0x5B, 8)?;
    bench.reads(SPSR, COMPLETE, "eight whole periods")?;
    bench.reads(SPDR, 0x5B, "the byte")
}

/// The choice: the byte that it received last.
fn ring(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, TAKES)?;
    bench.drive(0xE6, 8)?;
    same(bench.drive(0x01, 8)?, 0xE6, "it comes back")
}

/// The choice: the next bit with CPHA at 0, and the last one with CPHA at 1.
fn idle_level(wrong: Option<Wrong>) -> Result<(), String> {
    for (phase, wanted) in [(0, false), (PHASE, false)] {
        let mut bench = Bench::with(wrong, GIVES | phase)?;
        bench.send(0xFE, 0x7F, phase == 0)?;
        same(
            bench.level(|pins| pins.to_slave, "MOSI")?,
            wanted,
            &format!("CPHA {phase:#x}"),
        )?;
    }
    Ok(())
}

fn flag(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, GIVES)?;
    bench.store(SPDR, 0)?;
    bench.cycles(28, REST);
    bench.reads(SPSR, 0, "not yet")?;
    bench.cycles(4, REST);
    bench.reads(SPSR, COMPLETE, "SPIF")?;
    bench.reads(SPDR, 0xFF, "MISO was high")
}

/// The choice: with the last one.
fn end(wrong: Option<Wrong>) -> Result<(), String> {
    for control in [GIVES, GIVES | PHASE] {
        let mut bench = Bench::with(wrong, control)?;
        bench.store(SPDR, 0)?;
        bench.cycles(31, REST);
        same(bench.has(COMPLETE)?, false, "a cycle before the last edge")?;
        bench.cycles(1, REST);
        same(bench.has(COMPLETE)?, true, "with the last edge")?;
    }
    Ok(())
}

fn flag_clear(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, GIVES)?;
    let complete = |bench: &mut Bench| {
        bench.store(SPDR, 0)?;
        bench.cycles(32, REST);
        Ok::<(), String>(())
    };
    complete(&mut bench)?;
    bench.load(SPDR)?;
    bench.reads(SPSR, COMPLETE, "SPDR alone does not clear it")?;
    bench.reads(SPSR, COMPLETE, "nor does SPSR alone")?;
    bench.load(SPDR)?;
    bench.reads(SPSR, 0, "one after the other")?;
    complete(&mut bench)?;
    bench.load(SPSR)?;
    bench.store(SPDR, 0)?;
    bench.reads(SPSR, 0, "a store to SPDR does it too")?;
    bench.cycles(32, REST);
    bench.block.spi.taken();
    bench.reads(SPSR, 0, "the interrupt")
}

/// The choice: it stays.
fn flag_later(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, GIVES)?;
    bench.store(SPDR, 0)?;
    bench.store(SPDR, 0)?;
    bench.reads(SPSR, COLLISION, "WCOL")?;
    bench.cycles(40, REST);
    bench.load(SPDR)?;
    bench.reads(SPSR, COMPLETE, "SPIF came later")?;
    let mut bench = Bench::with(wrong, TAKES)?;
    bench.drive(0, 8)?;
    bench.reads(SPSR, COMPLETE, "the first byte")?;
    bench.drive(0, 8)?;
    bench.load(SPDR)?;
    bench.reads(SPSR, COMPLETE, "the second one came later")
}

fn buffer(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, TAKES)?;
    bench.drive(0x81, 8)?;
    bench.store(SPDR, 0x42)?;
    bench.reads(SPDR, 0x81, "a new byte to send")?;
    bench.drive(0xFF, 7)?;
    bench.reads(SPDR, 0x81, "almost one more")?;
    bench.drive(0x80, 1)?;
    bench.reads(SPDR, 0xFF, "it is complete")
}

fn collision(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, GIVES)?;
    bench.store(SPDR, 0xF0)?;
    bench.cycles(1, REST);
    bench.store(SPDR, 0x0F)?;
    bench.reads(SPSR, COLLISION, "WCOL")?;
    let mut heard = 0;
    for _ in 0..8 {
        heard = heard << 1 | u8::from(bench.level(|pins| pins.to_slave, "MOSI")?);
        bench.cycles(4, REST);
    }
    same(heard, 0xF0, "the byte on its way")
}

fn collision_clear(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, GIVES)?;
    bench.store(SPDR, 0)?;
    bench.store(SPDR, 0)?;
    bench.cycles(40, REST);
    bench.block.spi.taken();
    bench.reads(SPSR, COLLISION, "the interrupt leaves it")?;
    bench.load(SPDR)?;
    bench.reads(SPSR, 0, "it is gone")
}

/// The choice: from the first edge on.
fn collision_slave(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, TAKES)?;
    bench.cycles(4, CHOSEN);
    bench.store(SPDR, 0x66)?;
    bench.reads(SPSR, 0, "SS is low, and SCK at rest")?;
    bench.cycles(
        4,
        Inputs {
            clock: true,
            ..CHOSEN
        },
    );
    bench.store(SPDR, 0x77)?;
    bench.reads(SPSR, COLLISION, "after the first edge")
}

fn fault(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, GIVES)?;
    bench.cycles(1, CHOSEN);
    bench.reads(SPCR, TAKES, "MSTR")?;
    bench.reads(SPSR, COMPLETE, "SPIF")?;
    same(bench.block.pins().clock, Drive::Input, "SCK")?;
    let mut bench = Bench::with(wrong, GIVES)?;
    bench.store(SPDR, 0x55)?;
    bench.cycles(10, REST);
    bench.drive(0x3A, 8)?;
    bench.reads(
        SPDR,
        0x3A,
        "a slave from the beginning of the other one's byte",
    )
}

fn fault_output(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, GIVES)?;
    bench.cycles(
        3,
        Inputs {
            is_select_input: false,
            ..CHOSEN
        },
    );
    bench.reads(SPCR, GIVES, "MSTR")?;
    bench.reads(SPSR, 0, "SPIF")
}

/// The choice: it does not.
fn fault_off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, MASTER)?;
    bench.cycles(3, CHOSEN);
    bench.reads(SPCR, MASTER, "MSTR")?;
    bench.reads(SPSR, 0, "SPIF")
}

/// The choice: it is lost.
fn given_up(wrong: Option<Wrong>) -> Result<(), String> {
    for between in [MASTER, ENABLE] {
        let mut bench = Bench::with(wrong, GIVES)?;
        bench.store(SPDR, 0x99)?;
        bench.cycles(10, REST);
        bench.store(SPCR, between)?;
        bench.store(SPCR, GIVES)?;
        same(bench.sck()?, false, "SCK is at rest")?;
        bench.cycles(100, REST);
        bench.reads(SPSR, 0, "no byte is complete")?;
    }
    Ok(())
}

/// The choice: at once.
fn change(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, GIVES)?;
    bench.store(SPDR, 0)?;
    bench.cycles(3, REST);
    bench.store(SPCR, GIVES | 1)?;
    // The second edge has just come. The third one still has the old time, and thirteen more the new one.
    bench.cycles(2 + 13 * 8 - 1, REST);
    bench.reads(SPSR, 0, "a cycle before")?;
    bench.cycles(1, REST);
    bench.reads(SPSR, COMPLETE, "the slower end")
}

/// The choice: it waits.
fn store_off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(SPDR, 0xD4)?;
    bench.store(SPCR, TAKES)?;
    same(bench.drive(0, 8)?, 0xD4, "the first byte")
}

fn interrupt(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, TAKES)?;
    bench.drive(0, 8)?;
    same(bench.block.requests(), false, "SPIE is 0")?;
    bench.store(SPCR, TAKES | INTERRUPTS)?;
    same(bench.block.requests(), true, "SPIE is 1")?;
    bench.block.spi.taken();
    same(bench.block.requests(), false, "SPIF is 0")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, !MASTER)?;
    bench.store(SPSR, 1)?;
    bench.block.spi.set(COMPLETE | COLLISION);
    bench.block.reset();
    bench.reads(SPCR, 0, "SPCR")?;
    bench.reads(SPSR, 0, "SPSR")
}

/// The choice: 0.
fn data_start(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, TAKES)?;
    bench.drive(0xAB, 8)?;
    bench.block.reset();
    bench.reads(SPDR, 0, "SPDR")
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/atmega328p-spi-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}

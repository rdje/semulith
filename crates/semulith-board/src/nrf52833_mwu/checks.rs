//! The contract checks of the memory watch unit, realized (`MCU-NRF52833.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::nrf52_bus`] has the rules that all devices of the chip share, and
//! [`wrong`] has the units that each break one of the contract's obligations.
//!
//! Where the product specification leaves a point open, the examination holds the model to its own choice, which is
//! not a fact about the chip: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::nrf52_bus::tests::Fault;
use crate::nrf52_bus::{INTEN, INTENSET};
use Access::{Fetch, Read, Write};
use Asker::{Debugger, EasyDma, Processor};

mod wrong;
use wrong::{Port, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-MWU-MAP-POS",
        obligation: "OB-MWU-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-MWU-MAP-NEG",
        obligation: "OB-MWU-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-MWU-EVENT-POS",
        obligation: "OB-MWU-EVENT",
        evidence: Evidence::Keeps(event),
    },
    ContractCheck {
        id: "CHK-MWU-EVENT-NEG",
        obligation: "OB-MWU-EVENT",
        evidence: Evidence::Refuses(event, Wrong::Bus(Fault::EventsFade)),
    },
    ContractCheck {
        id: "CHK-MWU-EVENT-OTHER-POS",
        obligation: "OB-MWU-EVENT-OTHER",
        evidence: Evidence::Keeps(event_other),
    },
    ContractCheck {
        id: "CHK-MWU-EVENT-OTHER-NEG",
        obligation: "OB-MWU-EVENT-OTHER",
        evidence: Evidence::Refuses(event_other, Wrong::Bus(Fault::AnyValueClears)),
    },
    ContractCheck {
        id: "CHK-MWU-EVENT-AGAIN-POS",
        obligation: "OB-MWU-EVENT-AGAIN",
        evidence: Evidence::Keeps(event_again),
    },
    ContractCheck {
        id: "CHK-MWU-EVENT-AGAIN-NEG",
        obligation: "OB-MWU-EVENT-AGAIN",
        evidence: Evidence::Refuses(event_again, Wrong::Bus(Fault::KeptEventsAreSilent)),
    },
    ContractCheck {
        id: "CHK-MWU-INTERRUPT-POS",
        obligation: "OB-MWU-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-MWU-INTERRUPT-NEG",
        obligation: "OB-MWU-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::Bus(Fault::EveryEventInterrupts)),
    },
    ContractCheck {
        id: "CHK-MWU-INTERRUPT-END-POS",
        obligation: "OB-MWU-INTERRUPT-END",
        evidence: Evidence::Keeps(interrupt_end),
    },
    ContractCheck {
        id: "CHK-MWU-INTERRUPT-END-NEG",
        obligation: "OB-MWU-INTERRUPT-END",
        evidence: Evidence::Refuses(interrupt_end, Wrong::Bus(Fault::InterruptsLinger)),
    },
    ContractCheck {
        id: "CHK-MWU-ENABLE-POS",
        obligation: "OB-MWU-ENABLE",
        evidence: Evidence::Keeps(enable),
    },
    ContractCheck {
        id: "CHK-MWU-ENABLE-NEG",
        obligation: "OB-MWU-ENABLE",
        evidence: Evidence::Refuses(enable, Wrong::Bus(Fault::SetWritesAll)),
    },
    ContractCheck {
        id: "CHK-MWU-ENABLE-READ-POS",
        obligation: "OB-MWU-ENABLE-READ",
        evidence: Evidence::Keeps(enable_read),
    },
    ContractCheck {
        id: "CHK-MWU-ENABLE-READ-NEG",
        obligation: "OB-MWU-ENABLE-READ",
        evidence: Evidence::Refuses(enable_read, Wrong::Bus(Fault::EnabledReadsZero)),
    },
    ContractCheck {
        id: "CHK-MWU-ACCESS-OTHER-POS",
        obligation: "OB-MWU-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-MWU-ACCESS-OTHER-NEG",
        obligation: "OB-MWU-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-MWU-RESERVED-POS",
        obligation: "OB-MWU-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-MWU-RESERVED-NEG",
        obligation: "OB-MWU-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-MWU-RESERVED-BITS-POS",
        obligation: "OB-MWU-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-MWU-RESERVED-BITS-NEG",
        obligation: "OB-MWU-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-MWU-READ-ONLY-POS",
        obligation: "OB-MWU-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-MWU-READ-ONLY-NEG",
        obligation: "OB-MWU-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-MWU-REGION-POS",
        obligation: "OB-MWU-REGION",
        evidence: Evidence::Keeps(region),
    },
    ContractCheck {
        id: "CHK-MWU-REGION-NEG",
        obligation: "OB-MWU-REGION",
        evidence: Evidence::Refuses(region, Wrong::EndIsOutside),
    },
    ContractCheck {
        id: "CHK-MWU-WRITE-POS",
        obligation: "OB-MWU-WRITE",
        evidence: Evidence::Keeps(write),
    },
    ContractCheck {
        id: "CHK-MWU-WRITE-NEG",
        obligation: "OB-MWU-WRITE",
        evidence: Evidence::Refuses(write, Wrong::WaysExchanged),
    },
    ContractCheck {
        id: "CHK-MWU-READ-POS",
        obligation: "OB-MWU-READ",
        evidence: Evidence::Keeps(read),
    },
    ContractCheck {
        id: "CHK-MWU-READ-NEG",
        obligation: "OB-MWU-READ",
        evidence: Evidence::Refuses(read, Wrong::LoadsPassUnseen),
    },
    ContractCheck {
        id: "CHK-MWU-WATCH-POS",
        obligation: "OB-MWU-WATCH",
        evidence: Evidence::Keeps(watch),
    },
    ContractCheck {
        id: "CHK-MWU-WATCH-NEG",
        obligation: "OB-MWU-WATCH",
        evidence: Evidence::Refuses(watch, Wrong::WatchesBothWays),
    },
    ContractCheck {
        id: "CHK-MWU-WATCH-SET-POS",
        obligation: "OB-MWU-WATCH-SET",
        evidence: Evidence::Keeps(watch_set),
    },
    ContractCheck {
        id: "CHK-MWU-WATCH-SET-NEG",
        obligation: "OB-MWU-WATCH-SET",
        evidence: Evidence::Refuses(watch_set, Wrong::ClearClearsAll),
    },
    ContractCheck {
        id: "CHK-MWU-WATCH-READ-POS",
        obligation: "OB-MWU-WATCH-READ",
        evidence: Evidence::Keeps(watch_read),
    },
    ContractCheck {
        id: "CHK-MWU-WATCH-READ-NEG",
        obligation: "OB-MWU-WATCH-READ",
        evidence: Evidence::Refuses(watch_read, Wrong::WatchReadsZero),
    },
    ContractCheck {
        id: "CHK-MWU-FIXED-POS",
        obligation: "OB-MWU-FIXED",
        evidence: Evidence::Keeps(fixed),
    },
    ContractCheck {
        id: "CHK-MWU-FIXED-NEG",
        obligation: "OB-MWU-FIXED",
        evidence: Evidence::Refuses(fixed, Wrong::FixedExchanged),
    },
    ContractCheck {
        id: "CHK-MWU-PART-POS",
        obligation: "OB-MWU-PART",
        evidence: Evidence::Keeps(part),
    },
    ContractCheck {
        id: "CHK-MWU-PART-NEG",
        obligation: "OB-MWU-PART",
        evidence: Evidence::Refuses(part, Wrong::PartsAreDoubled),
    },
    ContractCheck {
        id: "CHK-MWU-SUBS-POS",
        obligation: "OB-MWU-SUBS",
        evidence: Evidence::Keeps(subs),
    },
    ContractCheck {
        id: "CHK-MWU-SUBS-NEG",
        obligation: "OB-MWU-SUBS",
        evidence: Evidence::Refuses(subs, Wrong::EveryPartCounts),
    },
    ContractCheck {
        id: "CHK-MWU-SOURCE-POS",
        obligation: "OB-MWU-SOURCE",
        evidence: Evidence::Keeps(source),
    },
    ContractCheck {
        id: "CHK-MWU-SOURCE-NEG",
        obligation: "OB-MWU-SOURCE",
        evidence: Evidence::Refuses(source, Wrong::SourceSaysAll),
    },
    ContractCheck {
        id: "CHK-MWU-SOURCE-CAUSE-POS",
        obligation: "OB-MWU-SOURCE-CAUSE",
        evidence: Evidence::Keeps(source_cause),
    },
    ContractCheck {
        id: "CHK-MWU-SOURCE-CAUSE-NEG",
        obligation: "OB-MWU-SOURCE-CAUSE",
        evidence: Evidence::Refuses(source_cause, Wrong::SourceWithoutAnEvent),
    },
    ContractCheck {
        id: "CHK-MWU-SOURCE-CLEAR-POS",
        obligation: "OB-MWU-SOURCE-CLEAR",
        evidence: Evidence::Keeps(source_clear),
    },
    ContractCheck {
        id: "CHK-MWU-SOURCE-CLEAR-NEG",
        obligation: "OB-MWU-SOURCE-CLEAR",
        evidence: Evidence::Refuses(source_clear, Wrong::SourceIsWritten),
    },
    ContractCheck {
        id: "CHK-MWU-EACH-POS",
        obligation: "OB-MWU-EACH",
        evidence: Evidence::Keeps(each),
    },
    ContractCheck {
        id: "CHK-MWU-EACH-NEG",
        obligation: "OB-MWU-EACH",
        evidence: Evidence::Refuses(each, Wrong::FirstRegionAlone),
    },
    ContractCheck {
        id: "CHK-MWU-SEGMENTS-POS",
        obligation: "OB-MWU-SEGMENTS",
        evidence: Evidence::Keeps(segments),
    },
    ContractCheck {
        id: "CHK-MWU-SEGMENTS-NEG",
        obligation: "OB-MWU-SEGMENTS",
        evidence: Evidence::Refuses(segments, Wrong::WatchesTheFlash),
    },
    ContractCheck {
        id: "CHK-MWU-PROCESSOR-POS",
        obligation: "OB-MWU-PROCESSOR",
        evidence: Evidence::Keeps(processor),
    },
    ContractCheck {
        id: "CHK-MWU-PROCESSOR-NEG",
        obligation: "OB-MWU-PROCESSOR",
        evidence: Evidence::Refuses(processor, Wrong::SeesEasyDma),
    },
    ContractCheck {
        id: "CHK-MWU-DEBUGGER-POS",
        obligation: "OB-MWU-DEBUGGER",
        evidence: Evidence::Keeps(debugger),
    },
    ContractCheck {
        id: "CHK-MWU-DEBUGGER-NEG",
        obligation: "OB-MWU-DEBUGGER",
        evidence: Evidence::Refuses(debugger, Wrong::SeesTheDebugger),
    },
    ContractCheck {
        id: "CHK-MWU-FETCH-POS",
        obligation: "OB-MWU-FETCH",
        evidence: Evidence::Keeps(fetch),
    },
    ContractCheck {
        id: "CHK-MWU-FETCH-NEG",
        obligation: "OB-MWU-FETCH",
        evidence: Evidence::Refuses(fetch, Wrong::FetchIsNoRead),
    },
    ContractCheck {
        id: "CHK-MWU-PARTLY-POS",
        obligation: "OB-MWU-PARTLY",
        evidence: Evidence::Keeps(partly),
    },
    ContractCheck {
        id: "CHK-MWU-PARTLY-NEG",
        obligation: "OB-MWU-PARTLY",
        evidence: Evidence::Refuses(partly, Wrong::NeedsEveryByte),
    },
    ContractCheck {
        id: "CHK-MWU-BACKWARD-POS",
        obligation: "OB-MWU-BACKWARD",
        evidence: Evidence::Keeps(backward),
    },
    ContractCheck {
        id: "CHK-MWU-BACKWARD-NEG",
        obligation: "OB-MWU-BACKWARD",
        evidence: Evidence::Refuses(backward, Wrong::BackwardIsTurned),
    },
    ContractCheck {
        id: "CHK-MWU-DELAY-POS",
        obligation: "OB-MWU-DELAY",
        evidence: Evidence::Keeps(delay),
    },
    ContractCheck {
        id: "CHK-MWU-DELAY-NEG",
        obligation: "OB-MWU-DELAY",
        evidence: Evidence::Refuses(delay, Wrong::EventAtOnce),
    },
    ContractCheck {
        id: "CHK-MWU-LATE-POS",
        obligation: "OB-MWU-LATE",
        evidence: Evidence::Keeps(late),
    },
    ContractCheck {
        id: "CHK-MWU-LATE-NEG",
        obligation: "OB-MWU-LATE",
        evidence: Evidence::Refuses(late, Wrong::ForgetsWhatComes),
    },
    ContractCheck {
        id: "CHK-MWU-NMI-POS",
        obligation: "OB-MWU-NMI",
        evidence: Evidence::Keeps(nmi),
    },
    ContractCheck {
        id: "CHK-MWU-NMI-NEG",
        obligation: "OB-MWU-NMI",
        evidence: Evidence::Refuses(nmi, Wrong::NoNmi),
    },
    ContractCheck {
        id: "CHK-MWU-NMI-SET-POS",
        obligation: "OB-MWU-NMI-SET",
        evidence: Evidence::Keeps(nmi_set),
    },
    ContractCheck {
        id: "CHK-MWU-NMI-SET-NEG",
        obligation: "OB-MWU-NMI-SET",
        evidence: Evidence::Refuses(nmi_set, Wrong::NmiSetWritesAll),
    },
    ContractCheck {
        id: "CHK-MWU-NMI-READ-POS",
        obligation: "OB-MWU-NMI-READ",
        evidence: Evidence::Keeps(nmi_read),
    },
    ContractCheck {
        id: "CHK-MWU-NMI-READ-NEG",
        obligation: "OB-MWU-NMI-READ",
        evidence: Evidence::Refuses(nmi_read, Wrong::NmiReadsZero),
    },
    ContractCheck {
        id: "CHK-MWU-NMI-BOTH-POS",
        obligation: "OB-MWU-NMI-BOTH",
        evidence: Evidence::Keeps(nmi_both),
    },
    ContractCheck {
        id: "CHK-MWU-NMI-BOTH-NEG",
        obligation: "OB-MWU-NMI-BOTH",
        evidence: Evidence::Refuses(nmi_both, Wrong::InterruptAlone),
    },
    ContractCheck {
        id: "CHK-MWU-RESET-POS",
        obligation: "OB-MWU-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-MWU-RESET-NEG",
        obligation: "OB-MWU-RESET",
        evidence: Evidence::Refuses(reset, Wrong::WatchSurvives),
    },
];

/// Where the regions of most examinations begin.
const PLACE: u32 = 0x2000_4000;
/// The bits of the events of the first fixed region.
const FIXED_WRITE: u32 = 1 << 24;
const FIXED_READ: u32 = 1 << 25;

fn at(register: u64, region: u64) -> u64 {
    register + APART * region
}

impl Port {
    /// A region has the bytes from `first` to `last` and is watched as the bits of `ways` say: 1 for writes, 2 for reads.
    fn watches(&mut self, region: u64, first: u32, last: u32, ways: u32) -> Result<(), String> {
        self.writes(at(START, region), first)?;
        self.writes(at(END, region), last)?;
        self.writes(REGIONENSET, ways << (2 * region))
    }

    /// Parts of a fixed region are watched.
    fn watches_parts(&mut self, region: u64, parts: u32, ways: u32) -> Result<(), String> {
        self.writes(at(SUBS, region), parts)?;
        self.writes(REGIONENSET, ways << (24 + 2 * region))
    }

    /// An access, the two cycles, and the events that it makes.
    fn makes(&mut self, access: Access, address: u32, bytes: u32) -> u32 {
        self.block.sees(Processor, access, address, bytes);
        self.block.advance(2);
        self.passed_on(0)
    }

    fn answers(
        &mut self,
        access: Access,
        address: u32,
        bytes: u32,
        wanted: u32,
        why: &str,
    ) -> Result<(), String> {
        let found = self.makes(access, address, bytes);
        held(found == wanted, || {
            format!("{why}: {access:?} at {address:#x} makes {found:#x}, not {wanted:#x}")
        })
    }

    fn is_nmi(&self, wanted: bool, why: &str) -> Result<(), String> {
        let found = self.block.is_urgent();
        held(found == wanted, || format!("{why}: the NMI is {found}"))
    }
}

fn event(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).keeps_an_event()
}

/// The choice: nothing changes.
fn event_other(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).ignores_another_value_for_an_event()
}

fn event_again(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).passes_on_every_event()
}

fn interrupt(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).requests_its_interrupt()
}

/// The choice: the request ends with the store.
fn interrupt_end(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).ends_its_interrupt_at_once()
}

fn enable(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).enables_single_interrupts()
}

fn enable_read(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).reads_what_is_enabled()
}

/// The choice: refused, by the reason.
fn access_other(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).refuses_the_rest()
}

/// The choice: 0, nothing kept, and counted.
fn reserved(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).has_nothing_in_the_gaps()
}

/// The choice: they read 0 and keep nothing.
fn reserved_bits(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).has_no_reserved_bits()
}

fn read_only(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).ignores_a_store_to_what_is_read_only()
}
fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let mut registers = vec![(INTEN, 0x81), (NMIEN, 0x0800_0042), (REGIONEN, 0x0400_0018)];
    for region in 0..4 {
        let data = region as u32 + 1;
        registers.extend([
            (at(START, region), data << 12),
            (at(END, region), data << 20),
        ]);
    }
    registers.extend([(SUBS, 0x1234_5678), (at(SUBS, 1), 0x9ABC_DEF0)]);
    for (offset, data) in &registers {
        port.writes(*offset, *data)?;
    }
    for (offset, data) in registers {
        port.reads(offset, data, "each one has its own")?;
    }
    // The registers of the parts, each with one access of its own.
    port.writes(SUBS, u32::MAX)?;
    port.writes(at(SUBS, 1), u32::MAX)?;
    port.writes(REGIONEN, EVENTS)?;
    for (n, (access, address)) in [
        (Write, 0x4000_3000),
        (Read, 0x4000_4000),
        (Write, 0x4002_5000),
        (Read, 0x4002_6000),
    ]
    .into_iter()
    .enumerate()
    {
        port.answers(access, address, 4, 1 << (24 + n), "a fixed region")?;
        port.reads(SUBSTAT + 4 * n as u64, 8 << n, "its part")?;
    }
    Ok(())
}

fn region(wrong: Option<Wrong>) -> Result<(), String> {
    for number in 0..4 {
        let mut port = Port::started(wrong);
        let event = 1 << (2 * number);
        port.watches(number, PLACE + 3, PLACE + 8, 1)?;
        port.answers(Write, PLACE + 2, 1, 0, "the byte before it")?;
        port.answers(Write, PLACE + 3, 1, event, "its first byte")?;
        port.answers(Write, PLACE + 4, 4, event, "inside")?;
        port.answers(Write, PLACE + 8, 1, event, "its last byte")?;
        port.answers(Write, PLACE + 9, 1, 0, "the byte behind it")?;
        port.watches(number, PLACE, PLACE, 1)?;
        port.answers(Write, PLACE, 1, event, "a region of one byte")?;
    }
    Ok(())
}

fn write(wrong: Option<Wrong>) -> Result<(), String> {
    for number in 0..4 {
        let mut port = Port::started(wrong);
        port.watches(number, PLACE, PLACE + 0xFF, 3)?;
        port.answers(Write, PLACE + 0x10, 4, 1 << (2 * number), "a store")?;
    }
    let mut port = Port::started(wrong);
    port.watches_parts(0, 1, 3)?;
    port.answers(Write, DEVICES, 4, FIXED_WRITE, "a store in a device")
}

fn read(wrong: Option<Wrong>) -> Result<(), String> {
    for number in 0..4 {
        let mut port = Port::started(wrong);
        port.watches(number, PLACE, PLACE + 0xFF, 3)?;
        port.answers(Read, PLACE + 0x10, 4, 2 << (2 * number), "a load")?;
    }
    let mut port = Port::started(wrong);
    port.watches_parts(0, 1, 3)?;
    port.answers(Read, DEVICES, 4, FIXED_READ, "a load of a device")
}

fn watch(wrong: Option<Wrong>) -> Result<(), String> {
    for ways in 0..4 {
        let mut port = Port::started(wrong);
        port.watches(2, PLACE, PLACE + 0xFF, ways)?;
        port.answers(Write, PLACE, 4, (ways & 1) << 4, "a store")?;
        port.answers(Read, PLACE, 4, (ways & 2) << 4, "a load")?;
        port.watches_parts(1, u32::MAX, ways)?;
        port.answers(
            Write,
            0x4002_0000,
            4,
            (ways & 1) << 26,
            "a store in a device",
        )?;
        port.answers(Read, 0x4002_0000, 4, (ways & 2) << 26, "a load of a device")?;
    }
    Ok(())
}

fn watch_set(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(REGIONENSET, 0x21)?;
    port.writes(REGIONENSET, 0x0100_0002)?;
    port.writes(REGIONENSET, 0)?;
    port.reads(REGIONEN, 0x0100_0023, "both writes count")?;
    port.writes(REGIONENCLR, 0)?;
    port.reads(REGIONEN, 0x0100_0023, "a 0 has no effect")?;
    port.writes(REGIONENCLR, 0x0100_0001)?;
    port.reads(REGIONEN, 0x22, "the others stay")
}

fn watch_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(REGIONEN, 0x0800_0081)?;
    for offset in [REGIONEN, REGIONENSET, REGIONENCLR] {
        port.reads(offset, 0x0800_0081, "what is watched")?;
    }
    Ok(())
}

fn fixed(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.watches_parts(0, u32::MAX, 1)?;
    port.watches_parts(1, u32::MAX, 1)?;
    port.answers(Write, 0x3FFF_FFFC, 4, 0, "before the first one")?;
    port.answers(Write, 0x4000_0000, 4, FIXED_WRITE, "its first word")?;
    port.answers(Write, 0x4001_FFFC, 4, FIXED_WRITE, "its last word")?;
    port.answers(
        Write,
        0x4002_0000,
        4,
        FIXED_WRITE << 2,
        "the first word of the second one",
    )?;
    port.answers(Write, 0x4003_FFFC, 4, FIXED_WRITE << 2, "its last word")?;
    port.answers(Write, 0x4004_0000, 4, 0, "behind it")
}

fn part(wrong: Option<Wrong>) -> Result<(), String> {
    for (region, base) in [(0, 0x4000_0000), (1, 0x4002_0000)] {
        for part in 0..32 {
            let mut port = Port::started(wrong);
            port.watches_parts(region, 1 << part, 1)?;
            let (first, event) = (base + part * 0x1000, FIXED_WRITE << (2 * region));
            port.answers(Write, first, 4, event, "its first word")?;
            port.answers(Write, first + 0xFFC, 4, event, "its last word")?;
            port.answers(Write, first - 4, 4, 0, "the word before it")?;
            port.answers(Write, first + 0x1000, 4, 0, "the word behind it")?;
        }
    }
    Ok(())
}

fn subs(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.watches_parts(0, 0, 3)?;
    port.answers(Write, 0x4000_2000, 4, 0, "no part is chosen")?;
    port.watches_parts(0, 0b1010, 3)?;
    for part in 0..5 {
        let wanted = if part == 1 || part == 3 {
            FIXED_READ
        } else {
            0
        };
        port.answers(
            Read,
            DEVICES + 0x1000 * part,
            4,
            wanted,
            "two parts are chosen",
        )?;
    }
    Ok(())
}

fn source(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.watches_parts(0, u32::MAX, 3)?;
    port.makes(Write, 0x4000_2000, 4);
    port.reads(SUBSTAT, 1 << 2, "a store in part 2")?;
    port.reads(SUBSTAT + 4, 0, "no load")?;
    port.makes(Read, 0x4001_F000, 4);
    port.makes(Read, 0x4000_0000, 4);
    port.reads(SUBSTAT, 1 << 2, "it stays")?;
    port.reads(SUBSTAT + 4, 1 << 31 | 1, "both loads")
}

fn source_cause(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.watches_parts(0, 1 << 2, 1)?;
    port.makes(Read, 0x4000_2000, 4);
    port.reads(SUBSTAT + 4, 0, "loads are not watched")?;
    port.makes(Write, 0x4000_3000, 4);
    port.reads(SUBSTAT, 0, "the part is not chosen")?;
    // No event of a region that a program names has a part.
    port.watches(0, 0x4000_3000, 0x4000_3FFF, 3)?;
    port.makes(Write, 0x4000_3000, 4);
    port.reads(SUBSTAT, 0, "another region")
}

fn source_clear(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.watches_parts(1, u32::MAX, 1)?;
    for part in [1, 4, 9] {
        port.makes(Write, 0x4002_0000 + part * 0x1000, 4);
    }
    port.writes(EVENTS_FIXED, 0)?;
    port.reads(
        SUBSTAT + 8,
        0x212,
        "the register of the event is another one",
    )?;
    port.writes(SUBSTAT + 8, 0)?;
    port.reads(SUBSTAT + 8, 0x212, "a 0 has no effect")?;
    port.writes(SUBSTAT + 8, 0x211)?;
    port.reads(SUBSTAT + 8, 0x002, "a 1 clears its own bit")
}

fn each(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.watches(0, PLACE, PLACE + 0xFF, 1)?;
    port.watches(1, PLACE + 0x80, PLACE + 0x1FF, 1)?;
    port.watches(3, PLACE + 0x90, PLACE + 0x93, 1)?;
    port.answers(Write, PLACE + 0x80, 4, 0b101, "two regions")?;
    port.answers(Write, PLACE + 0x90, 4, 0b100_0101, "three regions")?;
    port.watches(2, 0x4000_2000, 0x4000_2FFF, 1)?;
    port.watches_parts(0, u32::MAX, 1)?;
    port.answers(
        Write,
        0x4000_2544,
        4,
        FIXED_WRITE | 1 << 4,
        "a fixed one and another one",
    )
}

fn segments(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.watches(0, 0, u32::MAX, 3)?;
    for address in [
        0,
        0x7_FFFC,
        0x80_0000,
        0x1000_0000,
        0x1FFF_FFFC,
        0x6000_0000,
        0xE000_E010,
    ] {
        port.answers(Read, address, 4, 0, "not watched")?;
        port.answers(Write, address, 4, 0, "not watched")?;
    }
    for address in [
        0x2000_0000,
        0x3FFF_FFFC,
        0x4000_0000,
        0x5000_0504,
        0x5FFF_FFFC,
    ] {
        port.answers(Read, address, 4, 2, "the memory and the devices")?;
        port.answers(Write, address, 4, 1, "the memory and the devices")?;
    }
    Ok(())
}

/// Nobody but the processor is seen.
fn unseen(wrong: Option<Wrong>, asker: Asker) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.watches(0, PLACE, PLACE + 0xFF, 3)?;
    port.watches_parts(0, u32::MAX, 3)?;
    for (access, address) in [
        (Write, PLACE),
        (Read, PLACE),
        (Write, DEVICES),
        (Read, DEVICES),
    ] {
        port.block.sees(asker, access, address, 4);
        port.block.advance(2);
        let found = port.passed_on(0);
        held(found == 0, || format!("{asker:?} makes {found:#x}"))?;
    }
    Ok(())
}

fn processor(wrong: Option<Wrong>) -> Result<(), String> {
    unseen(wrong, EasyDma)
}

/// The choice: it is not seen.
fn debugger(wrong: Option<Wrong>) -> Result<(), String> {
    unseen(wrong, Debugger)
}

/// The choice: it is a read.
fn fetch(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.watches(1, PLACE, PLACE + 0xFF, 3)?;
    port.answers(Fetch, PLACE + 2, 2, 8, "an instruction")
}

/// The choice: one byte is enough.
fn partly(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.watches(0, PLACE + 3, PLACE + 5, 1)?;
    port.answers(Write, PLACE, 4, 1, "its last byte")?;
    port.answers(Write, PLACE + 4, 4, 1, "its first two bytes")?;
    port.answers(Write, PLACE, 2, 0, "none of its bytes")?;
    port.answers(Write, PLACE + 6, 2, 0, "none of its bytes")?;
    port.watches(0, PLACE + 1, PLACE + 1, 1)?;
    port.answers(Write, PLACE, 4, 1, "a region inside of it")
}

/// The choice: such a region has no byte.
fn backward(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.watches(0, PLACE + 2, PLACE + 1, 1)?;
    port.answers(Write, PLACE, 4, 0, "both ends are in the word")?;
    port.watches(0, PLACE + 0xFF, PLACE, 1)?;
    port.answers(Write, PLACE + 0x10, 4, 0, "between the ends")
}

fn delay(wrong: Option<Wrong>) -> Result<(), String> {
    for steps in [&[1, 1][..], &[2], &[0, 1, 0, 1], &[100]] {
        let mut port = Port::started(wrong);
        port.watches(0, PLACE, PLACE + 3, 1)?;
        port.block.sees(Processor, Write, PLACE, 4);
        for cycles in steps {
            let found = port.passed_on(0);
            held(found == 0 && port.block.is_busy(), || {
                "it comes too early".to_owned()
            })?;
            port.block.advance(*cycles);
        }
        let found = port.passed_on(0);
        held(found == 1 && !port.block.is_busy(), || {
            format!("after {steps:?}: {found}")
        })?;
        port.block.advance(5);
        let found = port.passed_on(0);
        held(found == 0, || "it comes a second time".to_owned())?;
    }
    Ok(())
}

/// The choice: the event still comes.
fn late(wrong: Option<Wrong>) -> Result<(), String> {
    for register in [REGIONEN, REGIONENCLR] {
        let mut port = Port::started(wrong);
        port.watches(0, PLACE, PLACE + 3, 1)?;
        port.block.sees(Processor, Write, PLACE, 4);
        port.block.advance(1);
        port.writes(register, u32::from(register == REGIONENCLR))?;
        port.reads(REGIONEN, 0, "nothing is watched")?;
        port.block.advance(1);
        let found = port.passed_on(0);
        held(found == 1, || format!("{found:#x} comes"))?;
    }
    Ok(())
}

fn nmi(wrong: Option<Wrong>) -> Result<(), String> {
    for event in (0..32).filter(|event| EVENTS >> event & 1 != 0) {
        let mut port = Port::started(wrong);
        port.happens(event);
        port.is_nmi(false, "it is not enabled")?;
        port.writes(NMIEN, EVENTS & !(1 << event))?;
        port.is_nmi(false, "the others are enabled")?;
        port.writes(NMIEN, 1 << event)?;
        port.is_nmi(true, "it is enabled")?;
        port.writes(crate::nrf52_bus::EVENTS + u64::from(4 * event), 0)?;
        port.is_nmi(false, "it is cleared")?;
        let is_requested = port.is_requested();
        held(!is_requested, || "the other interrupt".to_owned())?;
    }
    Ok(())
}

fn nmi_set(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(NMIENSET, 0x21)?;
    port.writes(NMIENSET, 0x0100_0002)?;
    port.writes(NMIENSET, 0)?;
    port.reads(NMIEN, 0x0100_0023, "both writes count")?;
    port.writes(NMIENCLR, 0)?;
    port.reads(NMIEN, 0x0100_0023, "a 0 has no effect")?;
    port.writes(NMIENCLR, 0x0100_0001)?;
    port.reads(NMIEN, 0x22, "the others stay")
}

fn nmi_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(NMIEN, 0x0800_0081)?;
    for offset in [NMIEN, NMIENSET, NMIENCLR] {
        port.reads(offset, 0x0800_0081, "what requests the NMI")?;
    }
    port.reads(INTEN, 0, "the other interrupt has its own")
}

/// The choice: both are requested.
fn nmi_both(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(NMIENSET, 1)?;
    port.writes(INTENSET, 1)?;
    port.happens(0);
    port.is_nmi(true, "it is enabled for both")?;
    let is_requested = port.is_requested();
    held(is_requested, || "the unit's own interrupt".to_owned())
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.watches(0, PLACE, PLACE + 0xFF, 3)?;
    port.watches_parts(0, u32::MAX, 3)?;
    port.writes(NMIEN, EVENTS)?;
    port.writes(INTEN, EVENTS)?;
    port.makes(Write, DEVICES, 4);
    port.block.sees(Processor, Write, PLACE, 4);
    port.block.reset();
    let fixed = [0x6C0, 0x6C4, 0x6D0, 0x6D4];
    let ours = [
        INTEN,
        NMIEN,
        SUBSTAT,
        REGIONEN,
        START,
        END,
        SUBS,
        EVENTS_FIXED - 8,
    ];
    for offset in ours.into_iter().chain(fixed) {
        port.reads(offset, 0, "after a reset")?;
    }
    port.block.advance(2);
    let found = port.passed_on(0);
    held(found == 0, || "an event outlives the reset".to_owned())?;
    port.answers(Write, PLACE, 4, 0, "nothing is watched")
}

/// The register of the event for writes in the second fixed region.
const EVENTS_FIXED: u64 = 0x168;

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/nrf52833-mwu-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}

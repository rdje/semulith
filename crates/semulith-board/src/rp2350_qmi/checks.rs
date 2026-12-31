//! The flash interface's contract checks, realized (`MCU-RP2350.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::rp2040_bus`] has the rules that all devices of the chip
//! share, and [`wrong`] has the interfaces that each break one of the contract's obligations.
//!
//! Where the data sheet leaves a point open, the examination holds the model to its own choice, which is not a
//! fact about the chip: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::rp2040_bus::tests::Fault;
use crate::rp2040_bus::PLACE;
use semulith_core::env::AccessWidth::W;

mod wrong;
use wrong::{Port, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-QMI-MAP-POS",
        obligation: "OB-QMI-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-QMI-MAP-NEG",
        obligation: "OB-QMI-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-QMI-ALIAS-POS",
        obligation: "OB-QMI-ALIAS",
        evidence: Evidence::Keeps(alias),
    },
    ContractCheck {
        id: "CHK-QMI-ALIAS-NEG",
        obligation: "OB-QMI-ALIAS",
        evidence: Evidence::Refuses(alias, Wrong::Bus(Fault::PlacesExchanged)),
    },
    ContractCheck {
        id: "CHK-QMI-ALIAS-READ-POS",
        obligation: "OB-QMI-ALIAS-READ",
        evidence: Evidence::Keeps(alias_read),
    },
    ContractCheck {
        id: "CHK-QMI-ALIAS-READ-NEG",
        obligation: "OB-QMI-ALIAS-READ",
        evidence: Evidence::Refuses(alias_read, Wrong::Bus(Fault::OtherPlacesReadZero)),
    },
    ContractCheck {
        id: "CHK-QMI-NARROW-WRITE-POS",
        obligation: "OB-QMI-NARROW-WRITE",
        evidence: Evidence::Keeps(narrow_write),
    },
    ContractCheck {
        id: "CHK-QMI-NARROW-WRITE-NEG",
        obligation: "OB-QMI-NARROW-WRITE",
        evidence: Evidence::Refuses(narrow_write, Wrong::Bus(Fault::NarrowWritesItsBytes)),
    },
    ContractCheck {
        id: "CHK-QMI-NARROW-READ-POS",
        obligation: "OB-QMI-NARROW-READ",
        evidence: Evidence::Keeps(narrow_read),
    },
    ContractCheck {
        id: "CHK-QMI-NARROW-READ-NEG",
        obligation: "OB-QMI-NARROW-READ",
        evidence: Evidence::Refuses(narrow_read, Wrong::Bus(Fault::NarrowReadsTheLowest)),
    },
    ContractCheck {
        id: "CHK-QMI-ACCESS-OTHER-POS",
        obligation: "OB-QMI-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-QMI-ACCESS-OTHER-NEG",
        obligation: "OB-QMI-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::Bus(Fault::AnswersEverything)),
    },
    ContractCheck {
        id: "CHK-QMI-RESERVED-POS",
        obligation: "OB-QMI-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-QMI-RESERVED-NEG",
        obligation: "OB-QMI-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::Bus(Fault::OnesInTheGaps)),
    },
    ContractCheck {
        id: "CHK-QMI-RESERVED-BITS-POS",
        obligation: "OB-QMI-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-QMI-RESERVED-BITS-NEG",
        obligation: "OB-QMI-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::Bus(Fault::KeepsReservedBits)),
    },
    ContractCheck {
        id: "CHK-QMI-READ-ONLY-POS",
        obligation: "OB-QMI-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-QMI-READ-ONLY-NEG",
        obligation: "OB-QMI-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-QMI-WRITE-ONLY-POS",
        obligation: "OB-QMI-WRITE-ONLY",
        evidence: Evidence::Keeps(write_only),
    },
    ContractCheck {
        id: "CHK-QMI-WRITE-ONLY-NEG",
        obligation: "OB-QMI-WRITE-ONLY",
        evidence: Evidence::Refuses(write_only, Wrong::SentReadsBack),
    },
    ContractCheck {
        id: "CHK-QMI-DIRECT-POS",
        obligation: "OB-QMI-DIRECT",
        evidence: Evidence::Keeps(direct),
    },
    ContractCheck {
        id: "CHK-QMI-DIRECT-NEG",
        obligation: "OB-QMI-DIRECT",
        evidence: Evidence::Refuses(direct, Wrong::DirectIsDeaf),
    },
    ContractCheck {
        id: "CHK-QMI-DIRECT-BLOCKS-POS",
        obligation: "OB-QMI-DIRECT-BLOCKS",
        evidence: Evidence::Keeps(direct_blocks),
    },
    ContractCheck {
        id: "CHK-QMI-DIRECT-BLOCKS-NEG",
        obligation: "OB-QMI-DIRECT-BLOCKS",
        evidence: Evidence::Refuses(direct_blocks, Wrong::ReadsInDirectMode),
    },
    ContractCheck {
        id: "CHK-QMI-PIECE-POS",
        obligation: "OB-QMI-PIECE",
        evidence: Evidence::Keeps(piece),
    },
    ContractCheck {
        id: "CHK-QMI-PIECE-NEG",
        obligation: "OB-QMI-PIECE",
        evidence: Evidence::Refuses(piece, Wrong::HighByteFirst),
    },
    ContractCheck {
        id: "CHK-QMI-WIDTH-POS",
        obligation: "OB-QMI-WIDTH",
        evidence: Evidence::Keeps(width),
    },
    ContractCheck {
        id: "CHK-QMI-WIDTH-NEG",
        obligation: "OB-QMI-WIDTH",
        evidence: Evidence::Refuses(width, Wrong::TwoLinesAreFour),
    },
    ContractCheck {
        id: "CHK-QMI-WIDTH-INVALID-POS",
        obligation: "OB-QMI-WIDTH-INVALID",
        evidence: Evidence::Keeps(width_invalid),
    },
    ContractCheck {
        id: "CHK-QMI-WIDTH-INVALID-NEG",
        obligation: "OB-QMI-WIDTH-INVALID",
        evidence: Evidence::Refuses(width_invalid, Wrong::ThreeIsOneLine),
    },
    ContractCheck {
        id: "CHK-QMI-OUTPUT-POS",
        obligation: "OB-QMI-OUTPUT",
        evidence: Evidence::Keeps(output),
    },
    ContractCheck {
        id: "CHK-QMI-OUTPUT-NEG",
        obligation: "OB-QMI-OUTPUT",
        evidence: Evidence::Refuses(output, Wrong::AlwaysDrives),
    },
    ContractCheck {
        id: "CHK-QMI-NO-PUSH-POS",
        obligation: "OB-QMI-NO-PUSH",
        evidence: Evidence::Keeps(no_push),
    },
    ContractCheck {
        id: "CHK-QMI-NO-PUSH-NEG",
        obligation: "OB-QMI-NO-PUSH",
        evidence: Evidence::Refuses(no_push, Wrong::PushesAll),
    },
    ContractCheck {
        id: "CHK-QMI-RATE-POS",
        obligation: "OB-QMI-RATE",
        evidence: Evidence::Keeps(rate),
    },
    ContractCheck {
        id: "CHK-QMI-RATE-NEG",
        obligation: "OB-QMI-RATE",
        evidence: Evidence::Refuses(rate, Wrong::ZeroIsOne),
    },
    ContractCheck {
        id: "CHK-QMI-RATE-NEW-POS",
        obligation: "OB-QMI-RATE-NEW",
        evidence: Evidence::Keeps(rate_new),
    },
    ContractCheck {
        id: "CHK-QMI-RATE-NEW-NEG",
        obligation: "OB-QMI-RATE-NEW",
        evidence: Evidence::Refuses(rate_new, Wrong::RateIsThatOfTheStart),
    },
    ContractCheck {
        id: "CHK-QMI-QUEUE-POS",
        obligation: "OB-QMI-QUEUE",
        evidence: Evidence::Keeps(queue),
    },
    ContractCheck {
        id: "CHK-QMI-QUEUE-NEG",
        obligation: "OB-QMI-QUEUE",
        evidence: Evidence::Refuses(queue, Wrong::FullQueueTakesTheLast),
    },
    ContractCheck {
        id: "CHK-QMI-QUEUE-DEPTH-POS",
        obligation: "OB-QMI-QUEUE-DEPTH",
        evidence: Evidence::Keeps(queue_depth),
    },
    ContractCheck {
        id: "CHK-QMI-QUEUE-DEPTH-NEG",
        obligation: "OB-QMI-QUEUE-DEPTH",
        evidence: Evidence::Refuses(queue_depth, Wrong::QueueTakesMore),
    },
    ContractCheck {
        id: "CHK-QMI-RX-FULL-POS",
        obligation: "OB-QMI-RX-FULL",
        evidence: Evidence::Keeps(rx_full),
    },
    ContractCheck {
        id: "CHK-QMI-RX-FULL-NEG",
        obligation: "OB-QMI-RX-FULL",
        evidence: Evidence::Refuses(rx_full, Wrong::LosesWhatItHears),
    },
    ContractCheck {
        id: "CHK-QMI-RX-EMPTY-POS",
        obligation: "OB-QMI-RX-EMPTY",
        evidence: Evidence::Keeps(rx_empty),
    },
    ContractCheck {
        id: "CHK-QMI-RX-EMPTY-NEG",
        obligation: "OB-QMI-RX-EMPTY",
        evidence: Evidence::Refuses(rx_empty, Wrong::EmptyGivesTheLast),
    },
    ContractCheck {
        id: "CHK-QMI-QUEUE-PLACE-POS",
        obligation: "OB-QMI-QUEUE-PLACE",
        evidence: Evidence::Keeps(queue_place),
    },
    ContractCheck {
        id: "CHK-QMI-QUEUE-PLACE-NEG",
        obligation: "OB-QMI-QUEUE-PLACE",
        evidence: Evidence::Refuses(queue_place, Wrong::ClearingSendsOnes),
    },
    ContractCheck {
        id: "CHK-QMI-BUSY-POS",
        obligation: "OB-QMI-BUSY",
        evidence: Evidence::Keeps(busy),
    },
    ContractCheck {
        id: "CHK-QMI-BUSY-NEG",
        obligation: "OB-QMI-BUSY",
        evidence: Evidence::Refuses(busy, Wrong::BusyWhenItShifts),
    },
    ContractCheck {
        id: "CHK-QMI-BUSY-TAIL-POS",
        obligation: "OB-QMI-BUSY-TAIL",
        evidence: Evidence::Keeps(busy_tail),
    },
    ContractCheck {
        id: "CHK-QMI-BUSY-TAIL-NEG",
        obligation: "OB-QMI-BUSY-TAIL",
        evidence: Evidence::Refuses(busy_tail, Wrong::BusyEndsWithTheLastBit),
    },
    ContractCheck {
        id: "CHK-QMI-SELECT-POS",
        obligation: "OB-QMI-SELECT",
        evidence: Evidence::Keeps(select),
    },
    ContractCheck {
        id: "CHK-QMI-SELECT-NEG",
        obligation: "OB-QMI-SELECT",
        evidence: Evidence::Refuses(select, Wrong::SelectNeedsTheMode),
    },
    ContractCheck {
        id: "CHK-QMI-SELECT-AUTO-POS",
        obligation: "OB-QMI-SELECT-AUTO",
        evidence: Evidence::Keeps(select_auto),
    },
    ContractCheck {
        id: "CHK-QMI-SELECT-AUTO-NEG",
        obligation: "OB-QMI-SELECT-AUTO",
        evidence: Evidence::Refuses(select_auto, Wrong::AutoIgnored),
    },
    ContractCheck {
        id: "CHK-QMI-DISABLE-POS",
        obligation: "OB-QMI-DISABLE",
        evidence: Evidence::Keeps(disable),
    },
    ContractCheck {
        id: "CHK-QMI-DISABLE-NEG",
        obligation: "OB-QMI-DISABLE",
        evidence: Evidence::Refuses(disable, Wrong::DisablingEmptiesTheQueue),
    },
    ContractCheck {
        id: "CHK-QMI-WINDOW-POS",
        obligation: "OB-QMI-WINDOW",
        evidence: Evidence::Keeps(window),
    },
    ContractCheck {
        id: "CHK-QMI-WINDOW-NEG",
        obligation: "OB-QMI-WINDOW",
        evidence: Evidence::Refuses(window, Wrong::OneSelectPin),
    },
    ContractCheck {
        id: "CHK-QMI-PREFIX-POS",
        obligation: "OB-QMI-PREFIX",
        evidence: Evidence::Keeps(prefix),
    },
    ContractCheck {
        id: "CHK-QMI-PREFIX-NEG",
        obligation: "OB-QMI-PREFIX",
        evidence: Evidence::Refuses(prefix, Wrong::PrefixMissing),
    },
    ContractCheck {
        id: "CHK-QMI-FORMAT-POS",
        obligation: "OB-QMI-FORMAT",
        evidence: Evidence::Keeps(format),
    },
    ContractCheck {
        id: "CHK-QMI-FORMAT-NEG",
        obligation: "OB-QMI-FORMAT",
        evidence: Evidence::Refuses(format, Wrong::AddressOnOneLine),
    },
    ContractCheck {
        id: "CHK-QMI-SUFFIX-POS",
        obligation: "OB-QMI-SUFFIX",
        evidence: Evidence::Keeps(suffix),
    },
    ContractCheck {
        id: "CHK-QMI-SUFFIX-NEG",
        obligation: "OB-QMI-SUFFIX",
        evidence: Evidence::Refuses(suffix, Wrong::SuffixMissing),
    },
    ContractCheck {
        id: "CHK-QMI-SUFFIX-LENGTH-POS",
        obligation: "OB-QMI-SUFFIX-LENGTH",
        evidence: Evidence::Keeps(suffix_length),
    },
    ContractCheck {
        id: "CHK-QMI-SUFFIX-LENGTH-NEG",
        obligation: "OB-QMI-SUFFIX-LENGTH",
        evidence: Evidence::Refuses(suffix_length, Wrong::OddSuffixMissing),
    },
    ContractCheck {
        id: "CHK-QMI-DUMMY-POS",
        obligation: "OB-QMI-DUMMY",
        evidence: Evidence::Keeps(dummy),
    },
    ContractCheck {
        id: "CHK-QMI-DUMMY-NEG",
        obligation: "OB-QMI-DUMMY",
        evidence: Evidence::Refuses(dummy, Wrong::DummyIsHalf),
    },
    ContractCheck {
        id: "CHK-QMI-DUMMY-LINE-POS",
        obligation: "OB-QMI-DUMMY-LINE",
        evidence: Evidence::Keeps(dummy_line),
    },
    ContractCheck {
        id: "CHK-QMI-DUMMY-LINE-NEG",
        obligation: "OB-QMI-DUMMY-LINE",
        evidence: Evidence::Refuses(dummy_line, Wrong::DummyLetsGo),
    },
    ContractCheck {
        id: "CHK-QMI-ORDER-POS",
        obligation: "OB-QMI-ORDER",
        evidence: Evidence::Keeps(order),
    },
    ContractCheck {
        id: "CHK-QMI-ORDER-NEG",
        obligation: "OB-QMI-ORDER",
        evidence: Evidence::Refuses(order, Wrong::BigEndian),
    },
    ContractCheck {
        id: "CHK-QMI-WRITE-POS",
        obligation: "OB-QMI-WRITE",
        evidence: Evidence::Keeps(write),
    },
    ContractCheck {
        id: "CHK-QMI-WRITE-NEG",
        obligation: "OB-QMI-WRITE",
        evidence: Evidence::Refuses(write, Wrong::WritesLikeReads),
    },
    ContractCheck {
        id: "CHK-QMI-WINDOW-RATE-POS",
        obligation: "OB-QMI-WINDOW-RATE",
        evidence: Evidence::Keeps(window_rate),
    },
    ContractCheck {
        id: "CHK-QMI-WINDOW-RATE-NEG",
        obligation: "OB-QMI-WINDOW-RATE",
        evidence: Evidence::Refuses(window_rate, Wrong::DirectRateForAll),
    },
    ContractCheck {
        id: "CHK-QMI-ACCESS-TIME-POS",
        obligation: "OB-QMI-ACCESS-TIME",
        evidence: Evidence::Keeps(access_time),
    },
    ContractCheck {
        id: "CHK-QMI-ACCESS-TIME-NEG",
        obligation: "OB-QMI-ACCESS-TIME",
        evidence: Evidence::Refuses(access_time, Wrong::AccessTakesTwice),
    },
    ContractCheck {
        id: "CHK-QMI-DTR-POS",
        obligation: "OB-QMI-DTR",
        evidence: Evidence::Keeps(dtr),
    },
    ContractCheck {
        id: "CHK-QMI-DTR-NEG",
        obligation: "OB-QMI-DTR",
        evidence: Evidence::Refuses(dtr, Wrong::DtrChangesNothing),
    },
    ContractCheck {
        id: "CHK-QMI-CHAIN-POS",
        obligation: "OB-QMI-CHAIN",
        evidence: Evidence::Keeps(chain),
    },
    ContractCheck {
        id: "CHK-QMI-CHAIN-NEG",
        obligation: "OB-QMI-CHAIN",
        evidence: Evidence::Refuses(chain, Wrong::NeverGoesOn),
    },
    ContractCheck {
        id: "CHK-QMI-CHAIN-OFF-POS",
        obligation: "OB-QMI-CHAIN-OFF",
        evidence: Evidence::Keeps(chain_off),
    },
    ContractCheck {
        id: "CHK-QMI-CHAIN-OFF-NEG",
        obligation: "OB-QMI-CHAIN-OFF",
        evidence: Evidence::Refuses(chain_off, Wrong::GoesOnWithoutCooldown),
    },
    ContractCheck {
        id: "CHK-QMI-CHAIN-OTHER-POS",
        obligation: "OB-QMI-CHAIN-OTHER",
        evidence: Evidence::Keeps(chain_other),
    },
    ContractCheck {
        id: "CHK-QMI-CHAIN-OTHER-NEG",
        obligation: "OB-QMI-CHAIN-OTHER",
        evidence: Evidence::Refuses(chain_other, Wrong::GoesOnAnywhere),
    },
    ContractCheck {
        id: "CHK-QMI-CHAIN-TIME-POS",
        obligation: "OB-QMI-CHAIN-TIME",
        evidence: Evidence::Keeps(chain_time),
    },
    ContractCheck {
        id: "CHK-QMI-CHAIN-TIME-NEG",
        obligation: "OB-QMI-CHAIN-TIME",
        evidence: Evidence::Refuses(chain_time, Wrong::WaitsForEver),
    },
    ContractCheck {
        id: "CHK-QMI-PAGE-POS",
        obligation: "OB-QMI-PAGE",
        evidence: Evidence::Keeps(page),
    },
    ContractCheck {
        id: "CHK-QMI-PAGE-NEG",
        obligation: "OB-QMI-PAGE",
        evidence: Evidence::Refuses(page, Wrong::PagesIgnored),
    },
    ContractCheck {
        id: "CHK-QMI-LIMIT-POS",
        obligation: "OB-QMI-LIMIT",
        evidence: Evidence::Keeps(limit),
    },
    ContractCheck {
        id: "CHK-QMI-LIMIT-NEG",
        obligation: "OB-QMI-LIMIT",
        evidence: Evidence::Refuses(limit, Wrong::LimitIgnored),
    },
    ContractCheck {
        id: "CHK-QMI-CHAIN-ADDRESS-POS",
        obligation: "OB-QMI-CHAIN-ADDRESS",
        evidence: Evidence::Keeps(chain_address),
    },
    ContractCheck {
        id: "CHK-QMI-CHAIN-ADDRESS-NEG",
        obligation: "OB-QMI-CHAIN-ADDRESS",
        evidence: Evidence::Refuses(chain_address, Wrong::GoesOnByTheWindow),
    },
    ContractCheck {
        id: "CHK-QMI-DIRECT-COOLDOWN-POS",
        obligation: "OB-QMI-DIRECT-COOLDOWN",
        evidence: Evidence::Keeps(direct_cooldown),
    },
    ContractCheck {
        id: "CHK-QMI-DIRECT-COOLDOWN-NEG",
        obligation: "OB-QMI-DIRECT-COOLDOWN",
        evidence: Evidence::Refuses(direct_cooldown, Wrong::DirectModeWaits),
    },
    ContractCheck {
        id: "CHK-QMI-PANE-POS",
        obligation: "OB-QMI-PANE",
        evidence: Evidence::Keeps(pane),
    },
    ContractCheck {
        id: "CHK-QMI-PANE-NEG",
        obligation: "OB-QMI-PANE",
        evidence: Evidence::Refuses(pane, Wrong::PanesIgnored),
    },
    ContractCheck {
        id: "CHK-QMI-SIZE-POS",
        obligation: "OB-QMI-SIZE",
        evidence: Evidence::Keeps(size),
    },
    ContractCheck {
        id: "CHK-QMI-SIZE-NEG",
        obligation: "OB-QMI-SIZE",
        evidence: Evidence::Refuses(size, Wrong::SizeIgnored),
    },
    ContractCheck {
        id: "CHK-QMI-SIZE-LARGE-POS",
        obligation: "OB-QMI-SIZE-LARGE",
        evidence: Evidence::Keeps(size_large),
    },
    ContractCheck {
        id: "CHK-QMI-SIZE-LARGE-NEG",
        obligation: "OB-QMI-SIZE-LARGE",
        evidence: Evidence::Refuses(size_large, Wrong::TooLargeIsNothing),
    },
    ContractCheck {
        id: "CHK-QMI-WRAP-POS",
        obligation: "OB-QMI-WRAP",
        evidence: Evidence::Keeps(wrap),
    },
    ContractCheck {
        id: "CHK-QMI-WRAP-NEG",
        obligation: "OB-QMI-WRAP",
        evidence: Evidence::Refuses(wrap, Wrong::EndsAtTheTop),
    },
    ContractCheck {
        id: "CHK-QMI-UNTRANSLATED-POS",
        obligation: "OB-QMI-UNTRANSLATED",
        evidence: Evidence::Keeps(untranslated),
    },
    ContractCheck {
        id: "CHK-QMI-UNTRANSLATED-NEG",
        obligation: "OB-QMI-UNTRANSLATED",
        evidence: Evidence::Refuses(untranslated, Wrong::TranslatesAll),
    },
    ContractCheck {
        id: "CHK-QMI-RESET-POS",
        obligation: "OB-QMI-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-QMI-RESET-NEG",
        obligation: "OB-QMI-RESET",
        evidence: Evidence::Refuses(reset, Wrong::StartsInDirectMode),
    },
    ContractCheck {
        id: "CHK-QMI-FLAGS-RESET-POS",
        obligation: "OB-QMI-FLAGS-RESET",
        evidence: Evidence::Keeps(flags_reset),
    },
    ContractCheck {
        id: "CHK-QMI-FLAGS-RESET-NEG",
        obligation: "OB-QMI-FLAGS-RESET",
        evidence: Evidence::Refuses(flags_reset, Wrong::EmptyFlagsStartAtZero),
    },
];

/// `DIRECT_CSR` with the direct mode on, and a clock of two cycles.
const ON: u32 = EN | 2 << CLKDIV;
/// `DIRECT_TX`: two lines, and four.
const TWO: u32 = 1 << 16;
const FOUR: u32 = 2 << 16;
/// The shape of the command EBh: one line for it, and four for the rest, with a byte behind the address and four
/// clocks without data.
const QUAD: u32 = 4 << 16 | 2 << 14 | PREFIX | 2 << 8 | 2 << 6 | 2 << 4 | 2 << 2;

/// What goes over the lines, as a text: `/` and the levels of the select pins, or the number of lines, `:` and what
/// is sent in 8 bits, `--` for nothing. The answers are A0, A1 and so on.
#[derive(Default)]
pub(super) struct Tape {
    pub(super) text: Vec<String>,
    answers: u8,
}

impl Wires for Tape {
    fn select(&mut self, levels: u32) {
        self.text.push(format!("/{levels}"));
    }

    fn transfer(&mut self, frame: Frame) -> u8 {
        assert_eq!(frame.mode, 0, "it has one mode only");
        let sent = frame
            .sent
            .map_or("--".to_string(), |sent| format!("{sent:02x}"));
        let bits = if frame.bits == 8 {
            String::new()
        } else {
            format!(".{}", frame.bits)
        };
        self.text.push(format!("{}:{sent}{bits}", frame.lanes));
        self.answers += 1;
        0x9F + self.answers
    }
}

impl Tape {
    /// What has gone over the lines since the last look.
    pub(super) fn cut(&mut self) -> String {
        std::mem::take(&mut self.text).join(" ")
    }

    fn says(&mut self, wanted: &str, why: &str) -> Result<(), String> {
        let found = self.cut();
        held(found == wanted, || format!("{why}: {found}, not {wanted}"))
    }
}

impl Port {
    /// The direct mode with a clock of two cycles.
    fn direct(wrong: Option<Wrong>) -> Result<Self, String> {
        let mut port = Self::started(wrong);
        port.writes(DIRECT_CSR, ON)?;
        Ok(port)
    }

    /// Bits of `DIRECT_CSR`.
    fn status(&mut self, bits: u32, wanted: u32, why: &str) -> Result<(), String> {
        let found = self.load(DIRECT_CSR, W).map(|word| word as u32 & bits);
        held(found == Ok(wanted), || {
            format!("{why}: {found:x?}, not {wanted:#x}")
        })
    }

    /// An access to a window that has to read `wanted`.
    fn fetches(
        &mut self,
        tape: &mut Tape,
        address: u32,
        bytes: u32,
        wanted: u64,
    ) -> Result<u64, String> {
        match self.block.fetch(address, bytes, true, tape) {
            Ok((word, cycles)) if word == wanted => Ok(cycles),
            answer => Err(format!("{address:#x}: {answer:x?}, not {wanted:#x}")),
        }
    }
}

fn alias(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).changes_single_bits()
}

/// The choice: an ordinary load.
fn alias_read(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).reads_at_every_place()
}

fn narrow_write(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).takes_a_narrow_store_whole()
}

fn narrow_read(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).gives_a_narrow_load_its_part()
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

/// The choice: they are set.
fn flags_reset(wrong: Option<Wrong>) -> Result<(), String> {
    Port::started(wrong).status(
        TXEMPTY | RXEMPTY,
        TXEMPTY | RXEMPTY,
        "both queues are empty",
    )
}

fn write_only(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    port.writes(DIRECT_TX, 0x5A)?;
    port.reads(DIRECT_TX, 0, "it takes a piece")
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    let shape = |lines: u32| PREFIX | lines << 8;
    for (at, data) in [
        (0x0C, 1),
        (0x10, shape(1)),
        (0x14, 0x5511),
        (0x18, shape(2)),
        (0x1C, 0x5522),
        (0x20, 3),
        (0x24, shape(2)),
        (0x28, 0x5533),
        (0x2C, shape(1)),
        (0x30, 0x5544),
        (0x34, 0x400_0001),
        (0x50, 0x400_0002),
    ] {
        port.writes(at, data)?;
    }
    let mut tape = Tape::default();
    port.block.fetch(0, 1, true, &mut tape).ok();
    tape.says(
        "/2 1:11 1:00 1:10 1:00 2:-- /3",
        "a read of the first window",
    )?;
    port.block.put(0, &[7], true, &mut tape).ok();
    tape.says("/2 1:22 1:00 1:10 1:00 4:07 /3", "a write of it")?;
    port.block.fetch(0x1C0_0000, 1, true, &mut tape).ok();
    tape.says("/1 1:33 1:00 1:20 1:00 4:-- /3", "a read of the last pane")?;
    port.block.put(0x1C0_0000, &[8], true, &mut tape).ok();
    tape.says("/1 1:44 1:00 1:20 1:00 2:08 /3", "a write of it")?;
    port.writes(0x00, ON)?;
    port.writes(0x04, 0x5A)?;
    port.block.advance(16, &mut tape);
    tape.says("1:5a", "the direct mode")?;
    port.reads(0x08, 0xB4, "what it has heard")
}

fn direct(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (Port::started(wrong), Tape::default());
    port.writes(DIRECT_TX, 0x9F)?;
    port.block.advance(1_000, &mut tape);
    tape.says("", "the mode is off")?;
    port.writes(DIRECT_CSR, ON)?;
    port.writes(DIRECT_TX, 0x03)?;
    port.block.advance(1_000, &mut tape);
    tape.says("1:9f 1:03", "both pieces")?;
    port.reads(DIRECT_RX, 0xA0, "what came with the first")?;
    port.reads(DIRECT_RX, 0xA1, "and with the second")
}

fn direct_blocks(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (Port::direct(wrong)?, Tape::default());
    let answer = port.block.fetch(0, 4, true, &mut tape);
    held(answer == Err(Refusal::Direct), || {
        format!("a read: {answer:x?}")
    })?;
    let answer = port.block.put(0, &[1], false, &mut tape);
    held(answer == Err(Refusal::Direct), || {
        format!("a write: {answer:x?}")
    })?;
    tape.says("", "nothing goes out")?;
    port.writes(DIRECT_CSR, 0)?;
    let answer = port.block.fetch(0, 4, true, &mut tape);
    held(answer.is_ok(), || format!("afterwards: {answer:x?}"))
}

fn piece(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (Port::direct(wrong)?, Tape::default());
    port.writes(DIRECT_TX, DWIDTH | 0x1234)?;
    port.writes(DIRECT_TX, 0x1256)?;
    port.block.advance(1_000, &mut tape);
    tape.says("1:34 1:12 1:56", "the lower byte first")?;
    port.reads(DIRECT_RX, 0xA1A0, "the lower one came first")?;
    port.reads(DIRECT_RX, 0xA2, "a byte alone")
}

fn width(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (Port::direct(wrong)?, Tape::default());
    for (piece, wanted, cycles) in [
        (0x11, "1:11", 16),
        (TWO | OE | 0x22, "2:22", 8),
        (FOUR | OE | 0x33, "4:33", 4),
    ] {
        port.writes(DIRECT_TX, piece | NOPUSH)?;
        port.block.advance(cycles - 1, &mut tape);
        port.status(TXEMPTY | BUSY, TXEMPTY | BUSY, "a cycle before the end")?;
        port.block.advance(2, &mut tape);
        port.status(BUSY, 0, "and one after it")?;
        tape.says(wanted, "a piece")?;
    }
    Ok(())
}

/// The choice: four lines.
fn width_invalid(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (Port::direct(wrong)?, Tape::default());
    port.writes(DIRECT_TX, 3 << 16 | OE | 0x44)?;
    port.block.advance(4, &mut tape);
    tape.says("4:44", "the width 3")
}

fn output(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (Port::direct(wrong)?, Tape::default());
    for (piece, wanted) in [
        (TWO | 0x55, "2:--"),
        (FOUR | 0x55, "4:--"),
        (FOUR | OE | 0x55, "4:55"),
        (0x55, "1:55"),
    ] {
        port.writes(DIRECT_TX, piece)?;
        port.block.advance(100, &mut tape);
        tape.says(wanted, "a piece")?;
    }
    Ok(())
}

fn no_push(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (Port::direct(wrong)?, Tape::default());
    port.writes(DIRECT_TX, NOPUSH | 0x9F)?;
    port.writes(DIRECT_TX, 0)?;
    port.block.advance(100, &mut tape);
    port.status(7 << RXLEVEL, 1 << RXLEVEL, "one of the two")?;
    port.reads(DIRECT_RX, 0xA1, "the second one")
}

fn rate(wrong: Option<Wrong>) -> Result<(), String> {
    for (field, cycles) in [(1, 8), (5, 40), (255, 2_040), (0, 2_048)] {
        let (mut port, mut tape) = (Port::started(wrong), Tape::default());
        port.writes(DIRECT_CSR, EN | field << CLKDIV)?;
        port.writes(DIRECT_TX, 1)?;
        port.block.advance(cycles - 1, &mut tape);
        port.status(RXEMPTY, RXEMPTY, "a cycle before the end")?;
        port.block.advance(1, &mut tape);
        port.status(RXEMPTY, 0, "eight clocks")?;
    }
    Ok(())
}

fn rate_new(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (Port::direct(wrong)?, Tape::default());
    port.writes(DIRECT_TX, DWIDTH)?;
    port.block.advance(4, &mut tape);
    port.writes(DIRECT_CSR, EN | 4 << CLKDIV)?;
    port.block.advance(12 + 31, &mut tape);
    port.status(
        RXEMPTY,
        RXEMPTY,
        "16 cycles for the first byte, and 32 for the second",
    )?;
    port.block.advance(1, &mut tape);
    port.status(RXEMPTY, 0, "the end")
}

fn queue(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (Port::started(wrong), Tape::default());
    let all = TXEMPTY | TXFULL | 7 << TXLEVEL;
    port.status(all, TXEMPTY, "nothing is in it")?;
    let mut wanted = Vec::new();
    while port
        .load(DIRECT_CSR, W)
        .is_ok_and(|word| word as u32 & TXFULL == 0)
        && wanted.len() < 8
    {
        wanted.push(format!("1:{:02x}", 0x10 + wanted.len()));
        port.writes(DIRECT_TX, 0x0F + wanted.len() as u32)?;
        port.status(
            TXEMPTY | 7 << TXLEVEL,
            (wanted.len() as u32) << TXLEVEL,
            "so many are in it",
        )?;
    }
    port.writes(DIRECT_TX, 0x77)?;
    port.writes(DIRECT_CSR, ON)?;
    port.block.advance(16 * wanted.len() as u64, &mut tape);
    tape.says(&wanted.join(" "), "the last one is lost")?;
    port.status(
        RXEMPTY | 7 << RXLEVEL,
        (wanted.len() as u32) << RXLEVEL,
        "so many have come",
    )
}

/// The choice: four.
fn queue_depth(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::started(wrong);
    for n in 1..=5_u32 {
        port.writes(DIRECT_TX, n)?;
        let full = if n >= 4 { TXFULL } else { 0 };
        port.status(
            TXFULL | 7 << TXLEVEL,
            full | n.min(4) << TXLEVEL,
            "so many are in it",
        )?;
    }
    Ok(())
}

fn rx_full(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (Port::direct(wrong)?, Tape::default());
    let all = RXEMPTY | RXFULL | 7 << RXLEVEL;
    port.status(all, RXEMPTY, "nothing has come")?;
    for n in 1..=6 {
        port.writes(DIRECT_TX, n)?;
        port.block.advance(100, &mut tape);
    }
    port.status(all | BUSY, RXFULL | 4 << RXLEVEL | BUSY, "it waits")?;
    tape.says("1:01 1:02 1:03 1:04", "two are held back")?;
    port.reads(DIRECT_RX, 0xA0, "the first one")?;
    port.block.advance(100, &mut tape);
    tape.says("1:05", "one more has room")?;
    for wanted in 0xA1..=0xA4 {
        port.reads(DIRECT_RX, wanted, "none is lost")?;
    }
    Ok(())
}

/// The choice: 0.
fn rx_empty(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (Port::direct(wrong)?, Tape::default());
    port.writes(DIRECT_TX, 1)?;
    port.block.advance(100, &mut tape);
    port.reads(DIRECT_RX, 0xA0, "the only one")?;
    port.reads(DIRECT_RX, 0, "none")?;
    port.status(RXEMPTY | 7 << RXLEVEL, RXEMPTY, "it is still empty")
}

/// The choice: 0 at the place that clears bits, and at the other two what it brings.
fn queue_place(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (Port::direct(wrong)?, Tape::default());
    for place in 1..4 {
        port.writes(DIRECT_TX + place * PLACE, 0x40 + place as u32)?;
    }
    port.block.advance(100, &mut tape);
    tape.says("1:41 1:42 1:00", "toggles, sets, and clears")
}

fn busy(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (Port::direct(wrong)?, Tape::default());
    port.status(BUSY, 0, "nothing to do")?;
    port.writes(DIRECT_TX, NOPUSH)?;
    port.status(BUSY, BUSY, "at once")?;
    port.block.advance(15, &mut tape);
    port.status(BUSY, BUSY, "to the last bit")?;
    port.block.advance(1_000, &mut tape);
    port.status(BUSY, 0, "it is over")
}

fn busy_tail(wrong: Option<Wrong>) -> Result<(), String> {
    for (field, half) in [(2, 1), (6, 3), (7, 4)] {
        let (mut port, mut tape) = (Port::started(wrong), Tape::default());
        port.writes(DIRECT_CSR, EN | field << CLKDIV)?;
        port.writes(DIRECT_TX, 0)?;
        port.block.advance(8 * u64::from(field), &mut tape);
        port.block.advance(half - 1, &mut tape);
        port.status(BUSY, BUSY, "within half a clock")?;
        port.block.advance(1, &mut tape);
        port.status(BUSY, 0, "half a clock later")?;
    }
    Ok(())
}

fn select(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (Port::started(wrong), Tape::default());
    for (bits, wanted) in [
        (1 << 2, "/2"),
        (3 << 2, "/0"),
        (1 << 3, "/1"),
        (EN | 1 << 3, ""),
        (EN, "/3"),
    ] {
        port.writes(DIRECT_CSR, bits)?;
        port.block.advance(0, &mut tape);
        tape.says(wanted, "as the program says")?;
    }
    Ok(())
}

fn select_auto(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (Port::started(wrong), Tape::default());
    for (bits, low) in [(1 << 6, "/2"), (1 << 7, "/1")] {
        port.writes(DIRECT_CSR, ON | bits)?;
        port.block.advance(5, &mut tape);
        tape.says("", "nothing to do")?;
        port.writes(DIRECT_TX, 1)?;
        port.writes(DIRECT_TX, 2)?;
        port.block.advance(32, &mut tape);
        tape.says(&format!("{low} 1:01 1:02"), "low for both")?;
        port.block.advance(1, &mut tape);
        tape.says("/3", "when it is no longer busy")?;
    }
    Ok(())
}

/// The choice: a byte on its way ends, and the others wait.
fn disable(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (Port::direct(wrong)?, Tape::default());
    port.writes(DIRECT_TX, 1)?;
    port.writes(DIRECT_TX, 2)?;
    port.block.advance(3, &mut tape);
    port.writes(DIRECT_CSR, 2 << CLKDIV)?;
    port.block.advance(100, &mut tape);
    tape.says("1:01", "one was on its way")?;
    port.status(
        BUSY | 7 << TXLEVEL | 7 << RXLEVEL,
        1 << TXLEVEL | 1 << RXLEVEL,
        "the other waits",
    )?;
    port.writes(DIRECT_CSR, ON)?;
    port.block.advance(100, &mut tape);
    tape.says("1:02", "it goes on")
}

fn window(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (plain(wrong)?, Tape::default());
    port.fetches(&mut tape, 0x12_3456, 1, 0xA4)?;
    tape.says("/2 1:03 1:12 1:34 1:56 1:-- /3", "the first memory")?;
    port.fetches(&mut tape, 0x112_3456, 1, 0xA9)?;
    tape.says("/1 1:03 1:12 1:34 1:56 1:-- /3", "the second one")
}

fn prefix(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (plain(wrong)?, Tape::default());
    port.writes(M0_TIMING + 8, 0x550B)?;
    port.fetches(&mut tape, 1, 1, 0xA4)?;
    tape.says("/2 1:0b 1:00 1:00 1:01 1:-- /3", "with a command")?;
    port.writes(M0_TIMING + 4, 0)?;
    port.fetches(&mut tape, 1, 1, 0xA8)?;
    tape.says("/2 1:00 1:00 1:01 1:-- /3", "without one")
}

fn format(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (plain(wrong)?, Tape::default());
    port.writes(M0_TIMING + 8, 0x55EB)?;
    for (shape, wanted) in [
        (PREFIX | 1, "/2 2:eb 1:00 1:00 1:01 1:-- /3"),
        (PREFIX | 2 << 2, "/2 1:eb 4:00 4:00 4:01 1:-- /3"),
        (
            PREFIX | 2 << 14 | 1 << 4,
            "/2 1:eb 1:00 1:00 1:01 2:55 1:-- /3",
        ),
        (
            PREFIX | 2 << 16 | 2 << 6,
            "/2 1:eb 1:00 1:00 1:01 4:-- 1:-- /3",
        ),
        (PREFIX | 1 << 8, "/2 1:eb 1:00 1:00 1:01 2:-- /3"),
    ] {
        port.writes(M0_TIMING + 4, shape)?;
        port.block.fetch(1, 1, true, &mut tape).ok();
        tape.says(wanted, "each part has lines of its own")?;
    }
    Ok(())
}

fn suffix(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (plain(wrong)?, Tape::default());
    port.writes(M0_TIMING + 8, 0xA0EB)?;
    port.writes(M0_TIMING + 4, QUAD)?;
    port.fetches(&mut tape, 0x01_0203, 1, 0xA7)?;
    tape.says(
        "/2 1:eb 4:01 4:02 4:03 4:a0 4:-- 4:-- 4:-- /3",
        "behind the address",
    )
}

/// The choice: every length but 0 is 8 bits.
fn suffix_length(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (plain(wrong)?, Tape::default());
    for length in 1..4 {
        port.writes(M0_TIMING + 4, length << 14)?;
        port.block.fetch(0, 1, true, &mut tape).ok();
        tape.says("/2 1:00 1:00 1:00 1:a0 1:-- /3", "a length")?;
    }
    Ok(())
}

fn dummy(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (plain(wrong)?, Tape::default());
    for (length, wanted) in [
        (1, "2:--.4"),
        (2, "2:--"),
        (5, "2:-- 2:-- 2:--.4"),
        (7, "2:-- 2:-- 2:-- 2:--.4"),
    ] {
        port.writes(M0_TIMING + 4, length << 16 | 1 << 6)?;
        port.block.fetch(0, 1, true, &mut tape).ok();
        tape.says(
            &format!("/2 1:00 1:00 1:00 {wanted} 1:-- /3"),
            "four bits for each",
        )?;
    }
    Ok(())
}

fn dummy_line(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (plain(wrong)?, Tape::default());
    for (lines, wanted) in [(0, "1:00"), (1, "2:--"), (2, "4:--")] {
        port.writes(M0_TIMING + 4, 2 << 16 | lines << 6)?;
        port.block.fetch(0x01_0101, 1, true, &mut tape).ok();
        tape.says(
            &format!("/2 1:01 1:01 1:01 {wanted} 1:-- /3"),
            "one line is held low",
        )?;
    }
    Ok(())
}

fn order(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (plain(wrong)?, Tape::default());
    port.fetches(&mut tape, 0, 4, 0xA7A6_A5A4)?;
    port.fetches(&mut tape, 0, 2, 0xADAC)?;
    port.fetches(&mut tape, 0, 8, 0xB9B8_B7B6_B5B4_B3B2)?;
    Ok(())
}

fn write(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (plain(wrong)?, Tape::default());
    port.writes(M0_TIMING + 0xC, PREFIX | 2 << 8 | 2 << 2 | 2)?;
    port.writes(M0_TIMING + 0x10, 0x5538)?;
    let cycles = port
        .block
        .put(0x00_1000, &[0x11, 0x22, 0x33], true, &mut tape);
    tape.says(
        "/2 4:38 4:00 4:10 4:00 4:11 4:22 4:33 /3",
        "over four lines",
    )?;
    held(cycles == Ok(14 * 4), || format!("{cycles:?} cycles"))
}

/// The choice: the clocks of its parts, and nothing for the select pin.
fn access_time(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (Port::started(wrong), Tape::default());
    port.writes(M0_TIMING, 2)?;
    let cycles = port.fetches(&mut tape, 0, 4, 0xA7A6_A5A4)?;
    held(cycles == 2 * 64, || {
        format!("{cycles} cycles for 64 clocks")
    })?;
    port.writes(M0_TIMING + 4, QUAD)?;
    let cycles = port
        .block
        .fetch(0, 4, true, &mut tape)
        .map(|(_, cycles)| cycles);
    held(cycles == Ok(2 * 28), || {
        format!("{cycles:?} cycles for 28 clocks")
    })
}

fn window_rate(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (Port::started(wrong), Tape::default());
    port.writes(M1_TIMING, 0)?;
    for (field, clock) in [(1, 1), (3, 3), (255, 255), (0, 256)] {
        port.writes(M0_TIMING, field)?;
        for (address, clock) in [(0, clock), (0x100_0000, 256)] {
            let cycles = port
                .block
                .fetch(address, 1, true, &mut tape)
                .map(|(_, cycles)| cycles);
            held(cycles == Ok(40 * clock), || {
                format!("{cycles:?} cycles for 40 clocks of {clock}")
            })?;
        }
    }
    Ok(())
}

fn dtr(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (plain(wrong)?, Tape::default());
    // the command has 8 clocks, address and suffix 8, the pause 4, and the data 8
    for (dtr, clocks) in [(0, 8 + 8 + 4 + 8), (DTR, 2 * 8 + 8 + 2 * 4 + 8)] {
        port.writes(M0_TIMING + 4, QUAD | dtr)?;
        let cycles = port
            .block
            .fetch(0, 4, true, &mut tape)
            .map(|(_, cycles)| cycles);
        held(cycles == Ok(4 * clocks), || {
            format!("{cycles:?} cycles, not 4 times {clocks}")
        })?;
    }
    Ok(())
}

/// Windows whose transfers wait for nobody.
fn plain(wrong: Option<Wrong>) -> Result<Port, String> {
    let mut port = Port::started(wrong);
    port.writes(M0_TIMING, 4)?;
    port.writes(M1_TIMING, 4)?;
    Ok(port)
}

/// A window whose transfers wait for the next address for 64 cycles, and half a clock.
fn chained(wrong: Option<Wrong>, more: u32) -> Result<Port, String> {
    let mut port = Port::started(wrong);
    port.writes(M0_TIMING, 1 << COOLDOWN | more | 4)?;
    port.writes(M1_TIMING, 1 << COOLDOWN | more | 4)?;
    Ok(port)
}

fn chain(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (chained(wrong, 0)?, Tape::default());
    port.fetches(&mut tape, 0x10, 2, 0xA5A4)?;
    let cycles = port.fetches(&mut tape, 0x12, 1, 0xA6)?;
    held(cycles == 32, || {
        format!("{cycles} cycles for the data alone")
    })?;
    port.fetches(&mut tape, 0x13, 4, 0xAAA9_A8A7)?;
    tape.says(
        "/2 1:03 1:00 1:00 1:10 1:-- 1:-- 1:-- 1:-- 1:-- 1:-- 1:--",
        "one transfer",
    )?;
    // behind the last address of a memory there is none that follows
    port.fetches(&mut tape, 0xFF_FFFE, 2, 0xB0AF)?;
    port.fetches(&mut tape, 0, 1, 0xB5)?;
    tape.says(
        "/3 /2 1:03 1:ff 1:ff 1:fe 1:-- 1:-- /3 /2 1:03 1:00 1:00 1:00 1:--",
        "a new one at the beginning",
    )
}

fn chain_off(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (Port::started(wrong), Tape::default());
    port.writes(M0_TIMING, 4)?;
    port.fetches(&mut tape, 0, 1, 0xA4)?;
    port.fetches(&mut tape, 1, 1, 0xA9)?;
    tape.says(
        "/2 1:03 1:00 1:00 1:00 1:-- /3 /2 1:03 1:00 1:00 1:01 1:-- /3",
        "two transfers",
    )
}

fn chain_other(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (chained(wrong, 0)?, Tape::default());
    port.fetches(&mut tape, 0, 1, 0xA4)?;
    port.fetches(&mut tape, 2, 1, 0xA9)?;
    tape.says(
        "/2 1:03 1:00 1:00 1:00 1:-- /3 /2 1:03 1:00 1:00 1:02 1:--",
        "another address",
    )?;
    port.block.put(3, &[9], true, &mut tape).ok();
    tape.says("/3 /2 1:02 1:00 1:00 1:03 1:09", "another direction")?;
    port.block.put(0x100_0004, &[9], true, &mut tape).ok();
    tape.says("/3 /1 1:02 1:00 1:00 1:04 1:09", "another memory")
}

fn chain_time(wrong: Option<Wrong>) -> Result<(), String> {
    for (field, clock, wanted) in [(1, 4, 66), (2, 5, 131), (3, 1, 193)] {
        let (mut port, mut tape) = (Port::started(wrong), Tape::default());
        port.writes(M0_TIMING, field << COOLDOWN | clock)?;
        port.block.fetch(0, 1, true, &mut tape).ok();
        tape.cut();
        port.block.advance(wanted - 1, &mut tape);
        tape.says("", "a cycle before its end")?;
        port.block.advance(1, &mut tape);
        tape.says("/3", "64 cycles for each, and half a clock")?;
    }
    Ok(())
}

fn page(wrong: Option<Wrong>) -> Result<(), String> {
    for (code, size) in [(1, 256), (2, 1_024), (3, 4_096)] {
        let (mut port, mut tape) = (chained(wrong, code << PAGEBREAK)?, Tape::default());
        for (address, wanted) in [(size - 8, ""), (size - 4, " /3")] {
            tape.cut();
            port.block.fetch(address, 4, true, &mut tape).ok();
            let text = tape.cut();
            held(text.ends_with(&format!("1:--{wanted}")), || {
                format!("{address:#x}: {text}")
            })?;
        }
        port.block.fetch(size, 4, true, &mut tape).ok();
        let text = tape.cut();
        held(text.starts_with("/2 1:03"), || {
            format!("the next page: {text}")
        })?;
    }
    Ok(())
}

fn limit(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (chained(wrong, 4 << MAX_SELECT)?, Tape::default());
    // the first read takes 160 cycles, and each of the next ones 32
    for address in 0..4 {
        port.block.fetch(address, 1, true, &mut tape).ok();
        let text = tape.cut();
        held(text.ends_with("/3") == (address == 3), || {
            format!("{address}: {text}")
        })?;
    }
    port.block.fetch(0, 5, true, &mut tape).ok();
    let text = tape.cut();
    held(text.ends_with("1:-- 1:-- /3"), || {
        format!("288 cycles, and it is completed: {text}")
    })?;
    port.block.fetch(0, 2, true, &mut tape).ok();
    tape.cut();
    port.block.advance(63, &mut tape);
    tape.says("", "255 cycles")?;
    port.block.advance(1, &mut tape);
    tape.says("/3", "256 of them, before the time to wait is over")
}

/// The choice: the addresses of the memory.
fn chain_address(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (chained(wrong, 0)?, Tape::default());
    port.writes(ATRANS0 + 4, 0x400_0800)?;
    port.block.fetch(0x3F_FFFF, 1, true, &mut tape).ok();
    tape.cut();
    port.block.fetch(0x40_0000, 1, true, &mut tape).ok();
    tape.says(
        "/3 /2 1:03 1:80 1:00 1:00 1:--",
        "the next pane is somewhere else",
    )
}

/// The choice: it ends the transfer.
fn direct_cooldown(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (chained(wrong, 0)?, Tape::default());
    port.block.fetch(0, 1, true, &mut tape).ok();
    tape.cut();
    port.writes(DIRECT_CSR, ON)?;
    port.block.advance(0, &mut tape);
    tape.says("/3", "the direct mode begins")
}

fn pane(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (plain(wrong)?, Tape::default());
    for (pane, base) in [(0, 0x123), (3, 0x456), (4, 0x789), (7, 0xABC)] {
        port.writes(ATRANS0 + 4 * pane, 0x400_0000 | base)?;
        port.block
            .fetch((pane as u32) << 22 | 0x1002, 1, true, &mut tape)
            .ok();
        let (pin, at) = (if pane < 4 { 2 } else { 1 }, (base + 1) << 12 | 2);
        let [_, high, middle, low] = at.to_be_bytes();
        tape.says(
            &format!("/{pin} 1:03 1:{high:02x} 1:{middle:02x} 1:{low:02x} 1:-- /3"),
            "a pane",
        )?;
    }
    Ok(())
}

fn size(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (plain(wrong)?, Tape::default());
    for (size, last) in [
        (0, None),
        (1, Some(0xFFF)),
        (0x100, Some(0xF_FFFF)),
        (0x3FF, Some(0x3F_EFFF)),
    ] {
        port.writes(ATRANS0 + 4, size << 16)?;
        if let Some(last) = last {
            let answer = port.block.fetch(0x40_0000 + last, 1, true, &mut tape);
            held(answer.is_ok(), || {
                format!("the last byte of {size:#x} sectors: {answer:x?}")
            })?;
        }
        tape.cut();
        let after = last.map_or(0, |last| last + 1);
        let answer = port.block.fetch(0x40_0000 + after, 1, true, &mut tape);
        held(answer == Err(Refusal::Unmapped), || {
            format!("behind {size:#x} sectors: {answer:x?}")
        })?;
        let answer = port.block.put(0x40_0000 + after, &[1], true, &mut tape);
        held(answer == Err(Refusal::Unmapped), || {
            format!("a write there: {answer:x?}")
        })?;
        tape.says("", "nothing goes out")?;
    }
    Ok(())
}

/// The choice: as 4 MiB.
fn size_large(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (plain(wrong)?, Tape::default());
    port.writes(ATRANS0, 0x7FF_0000)?;
    port.block.fetch(0x3F_FFFF, 1, true, &mut tape).ok();
    tape.says("/2 1:03 1:3f 1:ff 1:ff 1:-- /3", "the end of the pane")
}

fn wrap(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (plain(wrong)?, Tape::default());
    port.writes(ATRANS0, 0x400_0FFF)?;
    port.block.fetch(0x1005, 1, true, &mut tape).ok();
    tape.says("/2 1:03 1:00 1:00 1:05 1:-- /3", "the memory begins again")
}

fn untranslated(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (plain(wrong)?, Tape::default());
    port.writes(ATRANS0, 0)?;
    port.writes(ATRANS0 + 16, 0x400_0100)?;
    port.block.fetch(0x3000, 1, false, &mut tape).ok();
    tape.says("/2 1:03 1:00 1:30 1:00 1:-- /3", "past an empty pane")?;
    port.block.put(0x100_4000, &[5], false, &mut tape).ok();
    tape.says(
        "/1 1:02 1:00 1:40 1:00 1:05 /3",
        "past one that is somewhere else",
    )
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let (mut port, mut tape) = (Port::started(wrong), Tape::default());
    for why in ["after a power-up", "after a reset"] {
        port.status(!(TXEMPTY | RXEMPTY), 6 << CLKDIV, why)?;
        for window in [M0_TIMING, M1_TIMING] {
            for (register, word) in [
                (0, 0x4000_0004),
                (4, 0x1000),
                (8, 0xA003),
                (0xC, 0x1000),
                (0x10, 0xA002),
            ] {
                port.reads(window + register, word, why)?;
            }
        }
        for pane in 0..8 {
            port.reads(
                ATRANS0 + 4 * pane,
                0x400_0000 | (pane as u32 % 4) << 10,
                why,
            )?;
            port.writes(ATRANS0 + 4 * pane, 0)?;
        }
        for at in (M0_TIMING..ATRANS0).step_by(4) {
            port.writes(at, 0)?;
        }
        port.writes(DIRECT_CSR, 1 << 2)?;
        port.writes(DIRECT_TX, 1)?;
        port.block.advance(0, &mut tape);
        port.block.reset();
        port.block.advance(0, &mut tape);
        tape.says("/2 /3", "the pins follow")?;
    }
    Ok(())
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract = include_str!("../../../../profiles/rp2350-qmi-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}

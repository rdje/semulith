//! The contract checks of timer 0, realized (`MCU-AVR.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::atmega328p_bus`] has the rules that all devices of the chip
//! share, and [`wrong`] has the timers that each break one of the contract's obligations.
//!
//! Where the data sheet leaves a point open, the examination holds the model to its own choice, which is not a
//! fact about the chip: the first line of each says so.
use crate::atmega328p_bus::tests::Fault;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};

mod wrong;
use wrong::{Bench, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-TIMER0-MAP-POS",
        obligation: "OB-TIMER0-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-TIMER0-MAP-NEG",
        obligation: "OB-TIMER0-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-TIMER0-ONE-BIT-POS",
        obligation: "OB-TIMER0-ONE-BIT",
        evidence: Evidence::Keeps(one_bit),
    },
    ContractCheck {
        id: "CHK-TIMER0-ONE-BIT-NEG",
        obligation: "OB-TIMER0-ONE-BIT",
        evidence: Evidence::Refuses(one_bit, Wrong::Bus(Fault::SingleBitsWriteAll)),
    },
    ContractCheck {
        id: "CHK-TIMER0-ABSENT-BITS-POS",
        obligation: "OB-TIMER0-ABSENT-BITS",
        evidence: Evidence::Keeps(absent_bits),
    },
    ContractCheck {
        id: "CHK-TIMER0-ABSENT-BITS-NEG",
        obligation: "OB-TIMER0-ABSENT-BITS",
        evidence: Evidence::Refuses(absent_bits, Wrong::Bus(Fault::KeepsAbsentBits)),
    },
    ContractCheck {
        id: "CHK-TIMER0-CLOCK-POS",
        obligation: "OB-TIMER0-CLOCK",
        evidence: Evidence::Keeps(clock),
    },
    ContractCheck {
        id: "CHK-TIMER0-CLOCK-NEG",
        obligation: "OB-TIMER0-CLOCK",
        evidence: Evidence::Refuses(clock, Wrong::ChoosesEveryCycle),
    },
    ContractCheck {
        id: "CHK-TIMER0-WRITE-WINS-POS",
        obligation: "OB-TIMER0-WRITE-WINS",
        evidence: Evidence::Keeps(write_wins),
    },
    ContractCheck {
        id: "CHK-TIMER0-WRITE-WINS-NEG",
        obligation: "OB-TIMER0-WRITE-WINS",
        evidence: Evidence::Refuses(write_wins, Wrong::CountsWhatIsWritten),
    },
    ContractCheck {
        id: "CHK-TIMER0-NORMAL-POS",
        obligation: "OB-TIMER0-NORMAL",
        evidence: Evidence::Keeps(normal),
    },
    ContractCheck {
        id: "CHK-TIMER0-NORMAL-NEG",
        obligation: "OB-TIMER0-NORMAL",
        evidence: Evidence::Refuses(normal, Wrong::OverflowsOneEarly),
    },
    ContractCheck {
        id: "CHK-TIMER0-CTC-POS",
        obligation: "OB-TIMER0-CTC",
        evidence: Evidence::Keeps(ctc),
    },
    ContractCheck {
        id: "CHK-TIMER0-CTC-NEG",
        obligation: "OB-TIMER0-CTC",
        evidence: Evidence::Refuses(ctc, Wrong::ClearsOneLate),
    },
    ContractCheck {
        id: "CHK-TIMER0-CTC-MISSED-POS",
        obligation: "OB-TIMER0-CTC-MISSED",
        evidence: Evidence::Keeps(ctc_missed),
    },
    ContractCheck {
        id: "CHK-TIMER0-CTC-MISSED-NEG",
        obligation: "OB-TIMER0-CTC-MISSED",
        evidence: Evidence::Refuses(ctc_missed, Wrong::ClearsAbove),
    },
    ContractCheck {
        id: "CHK-TIMER0-FAST-POS",
        obligation: "OB-TIMER0-FAST",
        evidence: Evidence::Keeps(fast),
    },
    ContractCheck {
        id: "CHK-TIMER0-FAST-NEG",
        obligation: "OB-TIMER0-FAST",
        evidence: Evidence::Refuses(fast, Wrong::FastIgnoresOcr0a),
    },
    ContractCheck {
        id: "CHK-TIMER0-PHASE-POS",
        obligation: "OB-TIMER0-PHASE",
        evidence: Evidence::Keeps(phase),
    },
    ContractCheck {
        id: "CHK-TIMER0-PHASE-NEG",
        obligation: "OB-TIMER0-PHASE",
        evidence: Evidence::Refuses(phase, Wrong::StaysTwiceAtTheEnds),
    },
    ContractCheck {
        id: "CHK-TIMER0-PHASE-FLAG-POS",
        obligation: "OB-TIMER0-PHASE-FLAG",
        evidence: Evidence::Keeps(phase_flag),
    },
    ContractCheck {
        id: "CHK-TIMER0-PHASE-FLAG-NEG",
        obligation: "OB-TIMER0-PHASE-FLAG",
        evidence: Evidence::Refuses(phase_flag, Wrong::PhaseFlagsAtTop),
    },
    ContractCheck {
        id: "CHK-TIMER0-PHASE-TIME-POS",
        obligation: "OB-TIMER0-PHASE-TIME",
        evidence: Evidence::Keeps(phase_time),
    },
    ContractCheck {
        id: "CHK-TIMER0-PHASE-TIME-NEG",
        obligation: "OB-TIMER0-PHASE-TIME",
        evidence: Evidence::Refuses(phase_time, Wrong::PhaseFlagsOneEarly),
    },
    ContractCheck {
        id: "CHK-TIMER0-RESERVED-MODES-POS",
        obligation: "OB-TIMER0-RESERVED-MODES",
        evidence: Evidence::Keeps(reserved_modes),
    },
    ContractCheck {
        id: "CHK-TIMER0-RESERVED-MODES-NEG",
        obligation: "OB-TIMER0-RESERVED-MODES",
        evidence: Evidence::Refuses(reserved_modes, Wrong::ReservedModesStop),
    },
    ContractCheck {
        id: "CHK-TIMER0-MATCH-POS",
        obligation: "OB-TIMER0-MATCH",
        evidence: Evidence::Keeps(r#match),
    },
    ContractCheck {
        id: "CHK-TIMER0-MATCH-NEG",
        obligation: "OB-TIMER0-MATCH",
        evidence: Evidence::Refuses(r#match, Wrong::MatchesOneEarly),
    },
    ContractCheck {
        id: "CHK-TIMER0-BLOCK-POS",
        obligation: "OB-TIMER0-BLOCK",
        evidence: Evidence::Keeps(block),
    },
    ContractCheck {
        id: "CHK-TIMER0-BLOCK-NEG",
        obligation: "OB-TIMER0-BLOCK",
        evidence: Evidence::Refuses(block, Wrong::WritesBlockNothing),
    },
    ContractCheck {
        id: "CHK-TIMER0-BLOCK-TOP-POS",
        obligation: "OB-TIMER0-BLOCK-TOP",
        evidence: Evidence::Keeps(block_top),
    },
    ContractCheck {
        id: "CHK-TIMER0-BLOCK-TOP-NEG",
        obligation: "OB-TIMER0-BLOCK-TOP",
        evidence: Evidence::Refuses(block_top, Wrong::BlockedRoundsEnd),
    },
    ContractCheck {
        id: "CHK-TIMER0-DIRECT-POS",
        obligation: "OB-TIMER0-DIRECT",
        evidence: Evidence::Keeps(direct),
    },
    ContractCheck {
        id: "CHK-TIMER0-DIRECT-NEG",
        obligation: "OB-TIMER0-DIRECT",
        evidence: Evidence::Refuses(direct, Wrong::AlwaysWaits),
    },
    ContractCheck {
        id: "CHK-TIMER0-BUFFER-FAST-POS",
        obligation: "OB-TIMER0-BUFFER-FAST",
        evidence: Evidence::Keeps(buffer_fast),
    },
    ContractCheck {
        id: "CHK-TIMER0-BUFFER-FAST-NEG",
        obligation: "OB-TIMER0-BUFFER-FAST",
        evidence: Evidence::Refuses(buffer_fast, Wrong::FastNeverWaits),
    },
    ContractCheck {
        id: "CHK-TIMER0-BUFFER-PHASE-POS",
        obligation: "OB-TIMER0-BUFFER-PHASE",
        evidence: Evidence::Keeps(buffer_phase),
    },
    ContractCheck {
        id: "CHK-TIMER0-BUFFER-PHASE-NEG",
        obligation: "OB-TIMER0-BUFFER-PHASE",
        evidence: Evidence::Refuses(buffer_phase, Wrong::PhaseWaitsForZero),
    },
    ContractCheck {
        id: "CHK-TIMER0-SWITCH-POS",
        obligation: "OB-TIMER0-SWITCH",
        evidence: Evidence::Keeps(switch),
    },
    ContractCheck {
        id: "CHK-TIMER0-SWITCH-NEG",
        obligation: "OB-TIMER0-SWITCH",
        evidence: Evidence::Refuses(switch, Wrong::ForgetsWhatWaits),
    },
    ContractCheck {
        id: "CHK-TIMER0-PLAIN-OUTPUT-POS",
        obligation: "OB-TIMER0-PLAIN-OUTPUT",
        evidence: Evidence::Keeps(plain_output),
    },
    ContractCheck {
        id: "CHK-TIMER0-PLAIN-OUTPUT-NEG",
        obligation: "OB-TIMER0-PLAIN-OUTPUT",
        evidence: Evidence::Refuses(plain_output, Wrong::ClearsAndSetsExchanged),
    },
    ContractCheck {
        id: "CHK-TIMER0-CONNECT-POS",
        obligation: "OB-TIMER0-CONNECT",
        evidence: Evidence::Keeps(connect),
    },
    ContractCheck {
        id: "CHK-TIMER0-CONNECT-NEG",
        obligation: "OB-TIMER0-CONNECT",
        evidence: Evidence::Refuses(connect, Wrong::AlwaysHasThePins),
    },
    ContractCheck {
        id: "CHK-TIMER0-FORCE-POS",
        obligation: "OB-TIMER0-FORCE",
        evidence: Evidence::Keeps(force),
    },
    ContractCheck {
        id: "CHK-TIMER0-FORCE-NEG",
        obligation: "OB-TIMER0-FORCE",
        evidence: Evidence::Refuses(force, Wrong::ForcedMatchesSetTheFlag),
    },
    ContractCheck {
        id: "CHK-TIMER0-FORCE-PULSES-POS",
        obligation: "OB-TIMER0-FORCE-PULSES",
        evidence: Evidence::Keeps(force_pulses),
    },
    ContractCheck {
        id: "CHK-TIMER0-FORCE-PULSES-NEG",
        obligation: "OB-TIMER0-FORCE-PULSES",
        evidence: Evidence::Refuses(force_pulses, Wrong::ForcesEverywhere),
    },
    ContractCheck {
        id: "CHK-TIMER0-FAST-OUTPUT-POS",
        obligation: "OB-TIMER0-FAST-OUTPUT",
        evidence: Evidence::Keeps(fast_output),
    },
    ContractCheck {
        id: "CHK-TIMER0-FAST-OUTPUT-NEG",
        obligation: "OB-TIMER0-FAST-OUTPUT",
        evidence: Evidence::Refuses(fast_output, Wrong::FastPulsesAreShorter),
    },
    ContractCheck {
        id: "CHK-TIMER0-FAST-FULL-POS",
        obligation: "OB-TIMER0-FAST-FULL",
        evidence: Evidence::Keeps(fast_full),
    },
    ContractCheck {
        id: "CHK-TIMER0-FAST-FULL-NEG",
        obligation: "OB-TIMER0-FAST-FULL",
        evidence: Evidence::Refuses(fast_full, Wrong::FullPulsesHaveAGap),
    },
    ContractCheck {
        id: "CHK-TIMER0-PHASE-OUTPUT-POS",
        obligation: "OB-TIMER0-PHASE-OUTPUT",
        evidence: Evidence::Keeps(phase_output),
    },
    ContractCheck {
        id: "CHK-TIMER0-PHASE-OUTPUT-NEG",
        obligation: "OB-TIMER0-PHASE-OUTPUT",
        evidence: Evidence::Refuses(phase_output, Wrong::PhasePulsesAreInverted),
    },
    ContractCheck {
        id: "CHK-TIMER0-PHASE-ENDS-POS",
        obligation: "OB-TIMER0-PHASE-ENDS",
        evidence: Evidence::Keeps(phase_ends),
    },
    ContractCheck {
        id: "CHK-TIMER0-PHASE-ENDS-NEG",
        obligation: "OB-TIMER0-PHASE-ENDS",
        evidence: Evidence::Refuses(phase_ends, Wrong::NoPulseIsAPulse),
    },
    ContractCheck {
        id: "CHK-TIMER0-PHASE-SYMMETRY-POS",
        obligation: "OB-TIMER0-PHASE-SYMMETRY",
        evidence: Evidence::Keeps(phase_symmetry),
    },
    ContractCheck {
        id: "CHK-TIMER0-PHASE-SYMMETRY-NEG",
        obligation: "OB-TIMER0-PHASE-SYMMETRY",
        evidence: Evidence::Refuses(phase_symmetry, Wrong::KeepsTheLevelAtTop),
    },
    ContractCheck {
        id: "CHK-TIMER0-TOGGLE-POS",
        obligation: "OB-TIMER0-TOGGLE",
        evidence: Evidence::Keeps(toggle),
    },
    ContractCheck {
        id: "CHK-TIMER0-TOGGLE-NEG",
        obligation: "OB-TIMER0-TOGGLE",
        evidence: Evidence::Refuses(toggle, Wrong::TogglesInEveryMode),
    },
    ContractCheck {
        id: "CHK-TIMER0-RESERVED-OUTPUT-POS",
        obligation: "OB-TIMER0-RESERVED-OUTPUT",
        evidence: Evidence::Keeps(reserved_output),
    },
    ContractCheck {
        id: "CHK-TIMER0-RESERVED-OUTPUT-NEG",
        obligation: "OB-TIMER0-RESERVED-OUTPUT",
        evidence: Evidence::Refuses(reserved_output, Wrong::SecondOutputToggles),
    },
    ContractCheck {
        id: "CHK-TIMER0-ABOVE-TOP-POS",
        obligation: "OB-TIMER0-ABOVE-TOP",
        evidence: Evidence::Keeps(above_top),
    },
    ContractCheck {
        id: "CHK-TIMER0-ABOVE-TOP-NEG",
        obligation: "OB-TIMER0-ABOVE-TOP",
        evidence: Evidence::Refuses(above_top, Wrong::TurnsAboveTop),
    },
    ContractCheck {
        id: "CHK-TIMER0-TOP-ZERO-POS",
        obligation: "OB-TIMER0-TOP-ZERO",
        evidence: Evidence::Keeps(top_zero),
    },
    ContractCheck {
        id: "CHK-TIMER0-TOP-ZERO-NEG",
        obligation: "OB-TIMER0-TOP-ZERO",
        evidence: Evidence::Refuses(top_zero, Wrong::ZeroGoesOn),
    },
    ContractCheck {
        id: "CHK-TIMER0-INTERRUPT-POS",
        obligation: "OB-TIMER0-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-TIMER0-INTERRUPT-NEG",
        obligation: "OB-TIMER0-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::AsksWithoutEnable),
    },
    ContractCheck {
        id: "CHK-TIMER0-CLEAR-POS",
        obligation: "OB-TIMER0-CLEAR",
        evidence: Evidence::Keeps(clear),
    },
    ContractCheck {
        id: "CHK-TIMER0-CLEAR-NEG",
        obligation: "OB-TIMER0-CLEAR",
        evidence: Evidence::Refuses(clear, Wrong::ZerosClear),
    },
    ContractCheck {
        id: "CHK-TIMER0-TAKEN-POS",
        obligation: "OB-TIMER0-TAKEN",
        evidence: Evidence::Keeps(taken),
    },
    ContractCheck {
        id: "CHK-TIMER0-TAKEN-NEG",
        obligation: "OB-TIMER0-TAKEN",
        evidence: Evidence::Refuses(taken, Wrong::TakingLeavesTheFlag),
    },
    ContractCheck {
        id: "CHK-TIMER0-SET-AND-CLEAR-POS",
        obligation: "OB-TIMER0-SET-AND-CLEAR",
        evidence: Evidence::Keeps(set_and_clear),
    },
    ContractCheck {
        id: "CHK-TIMER0-SET-AND-CLEAR-NEG",
        obligation: "OB-TIMER0-SET-AND-CLEAR",
        evidence: Evidence::Refuses(set_and_clear, Wrong::ClearingWins),
    },
    ContractCheck {
        id: "CHK-TIMER0-RESET-POS",
        obligation: "OB-TIMER0-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-TIMER0-RESET-NEG",
        obligation: "OB-TIMER0-RESET",
        evidence: Evidence::Refuses(reset, Wrong::KeepsItsOutputs),
    },
];

const TIFR: u16 = 0x35;
const TCCRA: u16 = 0x44;
const TCCRB: u16 = 0x45;
const TCNT: u16 = 0x46;
const OCRA: u16 = 0x47;
const OCRB: u16 = 0x48;
const TIMSK: u16 = 0x6E;

impl Bench {
    /// Mode `mode`, with these values to compare with and what the outputs do. The counter is 0, and no flag is set.
    fn with(
        wrong: Option<Wrong>,
        mode: u8,
        compare: [u8; 2],
        actions: [u8; 2],
    ) -> Result<Self, String> {
        let mut bench = Self::new(wrong);
        // In mode 0 a value takes effect at once, or with 0.
        bench.store(OCRA, compare[0])?;
        bench.store(OCRB, compare[1])?;
        (0..256).for_each(|_| bench.block.cycle(true));
        // The bits that choose the clock have nothing to do with the mode.
        bench.store(TCCRB, mode >> 2 << 3 | 0b111)?;
        bench.store(TCCRA, actions[0] << 6 | actions[1] << 4 | mode & 0b11)?;
        bench.store(TIFR, 0b111)?;
        Ok(bench)
    }

    fn clocks(&mut self, count: u32) {
        (0..count).for_each(|_| self.block.cycle(true));
    }

    /// Hold the counter to these values, one clock after the other.
    fn counts(&mut self, values: &[u8], why: &str) -> Result<(), String> {
        for value in values {
            self.clocks(1);
            self.reads(TCNT, *value, why)?;
        }
        Ok(())
    }

    /// Hold the levels of the outputs of `which`.
    fn levels(&self, which: u8, wanted: u8, why: &str) -> Result<(), String> {
        let found = self.block.outputs().to & which;
        held(found == wanted, || {
            format!("{why}: the outputs are {found:#04b}, not {wanted:#04b}")
        })
    }

    /// Hold which outputs have their pins.
    fn connects(&self, wanted: u8, why: &str) -> Result<(), String> {
        let found = self.block.outputs().pins;
        held(found == wanted, || {
            format!("{why}: {found:#04b} have their pins, not {wanted:#04b}")
        })
    }

    /// Hold output `which` to a level in each of so many clocks.
    fn pulses(&mut self, which: u8, levels: &[u8], why: &str) -> Result<(), String> {
        for level in levels {
            self.clocks(1);
            self.levels(1 << which, level << which, why)?;
        }
        Ok(())
    }

    fn asks(&self, wanted: u8, why: &str) -> Result<(), String> {
        let found = self.block.requests();
        held(found == wanted, || {
            format!("{why}: {found:#05b} asks, not {wanted:#05b}")
        })
    }
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    let values = [
        (0x6E, 0x05),
        (0x44, 0xA0),
        (0x45, 0x05),
        (0x47, 0x21),
        (0x48, 0x43),
        (0x46, 0x20),
    ];
    for (at, value) in values {
        bench.store(at, value)?;
    }
    for (at, value) in values {
        bench.reads(at, value, "what was written")?;
    }
    bench.clocks(2);
    bench.reads(0x46, 0x22, "the counter")?;
    bench.reads(0x35, 0b010, "the match of OCR0A")
}

fn one_bit(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 0, [0, 0], [0, 0])?;
    bench.store(TCNT, 0xFF)?;
    bench.clocks(2);
    bench.reads(TIFR, 0b111, "all three")?;
    bench.set_bit(TIFR, 1, true)?;
    bench.reads(TIFR, 0b101, "SBI clears one flag")?;
    bench.set_bit(TIFR, 0, false)?;
    bench.reads(TIFR, 0b101, "CBI clears none")
}

fn absent_bits(wrong: Option<Wrong>) -> Result<(), String> {
    Bench::new(wrong).has_no_absent_bits()
}

fn clock(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    for choice in 0..8 {
        bench.store(TCCRB, choice)?;
        let found = bench.block.select();
        held(found == choice, || {
            format!("it chooses {found}, not {choice}")
        })?;
    }
    bench.store(TCNT, 0x33)?;
    (0..9).for_each(|_| bench.block.cycle(false));
    bench.reads(TCNT, 0x33, "without a clock")
}

fn write_wins(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 2, [5, 9], [0, 0])?;
    bench.clocks(5);
    bench.block.counts_in_stores = true;
    bench.store(TCNT, 0x40)?;
    bench.reads(TCNT, 0x40, "and not 0, nor one more")?;
    bench.reads(TIFR, 0b010, "the match before it counts")
}

fn normal(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 0, [0x80, 0x80], [0, 0])?;
    bench.store(TCNT, 0xFD)?;
    bench.counts(&[0xFE, 0xFF], "up")?;
    bench.reads(TIFR, 0, "no overflow yet")?;
    bench.counts(&[0], "round")?;
    bench.reads(TIFR, 0b001, "with the 0")?;
    bench.counts(&[1, 2], "and on")
}

fn ctc(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 2, [3, 0x80], [0, 0])?;
    bench.counts(&[1, 2, 3, 0, 1, 2, 3, 0], "in rounds of four")?;
    bench.reads(TIFR, 0b010, "no overflow")?;
    let mut bench = Bench::with(wrong, 2, [0xFF, 0x80], [0, 0])?;
    bench.store(TCNT, 0xFE)?;
    bench.counts(&[0xFF, 0], "with 255")?;
    bench.reads(TIFR, 0b011, "both")
}

fn ctc_missed(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 2, [0x80, 0x90], [0, 0])?;
    bench.clocks(0x40);
    bench.store(OCRA, 0x20)?;
    bench.counts(&[0x41, 0x42], "above")?;
    bench.clocks(0xFF - 0x42);
    bench.counts(&[0, 1], "by way of 255")?;
    bench.reads(TIFR, 0b101, "with an overflow")
}

fn fast(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 7, [2, 0x80], [0, 0])?;
    bench.counts(&[1, 2], "mode 7")?;
    bench.reads(TIFR, 0, "at TOP")?;
    bench.counts(&[0], "mode 7")?;
    bench.reads(TIFR, 0b011, "after it")?;
    let mut bench = Bench::with(wrong, 3, [2, 0x80], [0, 0])?;
    bench.counts(&[1, 2, 3, 4], "mode 3")?;
    bench.store(TIFR, 0b111)?;
    bench.clocks(0xFF - 4);
    bench.reads(TIFR, 0b100, "at 255")?;
    bench.counts(&[0], "mode 3")?;
    bench.reads(TIFR, 0b101, "after it")
}

fn phase(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 5, [3, 0x80], [0, 0])?;
    bench.counts(&[1, 2, 3, 2, 1, 0, 1, 2, 3, 2], "mode 5")?;
    let mut bench = Bench::with(wrong, 1, [3, 0x80], [0, 0])?;
    bench.clocks(0xFE);
    bench.counts(&[0xFF, 0xFE, 0xFD], "mode 1")?;
    bench.clocks(0xFB);
    bench.counts(&[1, 0, 1], "and down")
}

fn phase_flag(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 5, [4, 0x80], [0, 0])?;
    bench.clocks(2);
    bench.store(TIFR, 0b111)?;
    bench.clocks(5);
    bench.reads(TIFR, 0b010, "over TOP and down to 1")?;
    bench.clocks(2);
    bench.reads(TIFR, 0b011, "over 0")
}

/// The choice: when it leaves 0.
fn phase_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 5, [4, 0x80], [0, 0])?;
    bench.clocks(7);
    bench.store(TIFR, 0b111)?;
    bench.counts(&[0], "at 0")?;
    bench.reads(TIFR, 0, "not yet")?;
    bench.counts(&[1], "after it")?;
    bench.reads(TIFR, 0b001, "now")
}

/// The choice: they are the modes 0 and 2.
fn reserved_modes(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 4, [2, 0x80], [0, 0])?;
    bench.counts(&[1, 2, 3, 4], "mode 4")?;
    let mut bench = Bench::with(wrong, 6, [2, 0x80], [0, 0])?;
    bench.counts(&[1, 2, 0, 1], "mode 6")
}

/// `match` is a word of the language: `r#match`.
fn r#match(wrong: Option<Wrong>) -> Result<(), String> {
    for mode in [0, 1, 2, 3, 5, 7] {
        let mut bench = Bench::with(wrong, mode, [4, 2], [0, 0])?;
        bench.clocks(2);
        bench.store(TIFR, 0b111)?;
        bench.counts(&[3], "after OCR0B")?;
        bench.reads(TIFR, 0b100, "OCF0B")?;
        bench.clocks(1);
        bench.reads(TIFR, 0b100, "at OCR0A")?;
        bench.clocks(1);
        held(bench.load(TIFR)? & 0b110 == 0b110, || {
            format!("mode {mode}: no OCF0A")
        })?;
    }
    Ok(())
}

fn block(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 0, [0x20, 0x21], [3, 0])?;
    bench.store(TCNT, 0x20)?;
    (0..7).for_each(|_| bench.block.cycle(false));
    bench.counts(&[0x21], "the first clock")?;
    bench.reads(TIFR, 0, "finds no match")?;
    bench.levels(0b01, 0, "and the output stays")?;
    bench.counts(&[0x22], "the second")?;
    bench.reads(TIFR, 0b100, "does")
}

/// The choice: it does not.
fn block_top(wrong: Option<Wrong>) -> Result<(), String> {
    for mode in [2, 7] {
        let mut bench = Bench::with(wrong, mode, [0x20, 0x80], [0, 0])?;
        bench.store(TCNT, 0x20)?;
        bench.counts(&[0x21, 0x22], "past TOP")?;
    }
    Ok(())
}

fn direct(wrong: Option<Wrong>) -> Result<(), String> {
    for mode in [0, 2] {
        let mut bench = Bench::with(wrong, mode, [0x80, 0x80], [0, 0])?;
        bench.clocks(2);
        bench.store(OCRB, 3)?;
        bench.reads(OCRB, 3, "the register")?;
        bench.clocks(2);
        bench.reads(TIFR, 0b100, "in the same round")?;
    }
    Ok(())
}

fn buffer_fast(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 7, [5, 0x80], [0, 0])?;
    bench.clocks(2);
    bench.store(OCRA, 7)?;
    bench.store(OCRB, 3)?;
    bench.reads(OCRA, 7, "the register")?;
    bench.reads(OCRB, 3, "the other one")?;
    bench.counts(&[3, 4, 5, 0], "the old round")?;
    bench.reads(TIFR, 0b011, "3 did not match")?;
    bench.counts(&[1, 2, 3, 4], "the new one")?;
    bench.reads(TIFR, 0b111, "it does now")?;
    bench.counts(&[5, 6, 7, 0], "with the new TOP")?;
    // A new value of 0 matches in the first clock of the next round.
    bench.clocks(3);
    bench.store(OCRB, 0)?;
    bench.clocks(5);
    bench.store(TIFR, 0b111)?;
    bench.counts(&[1], "the next round")?;
    bench.reads(TIFR, 0b100, "0 matches")
}

fn buffer_phase(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 5, [5, 0x80], [0, 0])?;
    bench.clocks(2);
    bench.store(OCRB, 4)?;
    bench.reads(OCRB, 4, "the register")?;
    bench.counts(&[3, 4, 5], "on the way up")?;
    bench.reads(TIFR, 0b001, "4 did not match")?;
    bench.counts(&[4], "on the way down")?;
    bench.reads(TIFR, 0b011, "it is there")?;
    bench.counts(&[3], "and further")?;
    bench.reads(TIFR, 0b111, "it matches")
}

/// The choice: it takes effect.
fn switch(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 3, [0x80, 0x80], [0, 0])?;
    bench.clocks(2);
    bench.store(OCRB, 4)?;
    bench.store(TCCRA, 0)?;
    bench.reads(OCRB, 4, "the register")?;
    bench.clocks(3);
    bench.reads(TIFR, 0b100, "in the same round")
}

fn plain_output(wrong: Option<Wrong>) -> Result<(), String> {
    for mode in [0, 2] {
        // Two rounds, by a write to the counter.
        for (action, levels) in [(0, [0, 0]), (1, [1, 0]), (2, [0, 0]), (3, [1, 1])] {
            let mut bench = Bench::with(wrong, mode, [9, 3], [0, action])?;
            for level in levels {
                bench.store(TCNT, 2)?;
                bench.pulses(1, &[bench.block.outputs().to >> 1, level, level], "OC0B")?;
            }
        }
        // From a high level on.
        let mut bench = Bench::with(wrong, mode, [3, 9], [3, 0])?;
        bench.pulses(0, &[0, 0, 0, 1], "OC0A is set")?;
        bench.store(TCCRA, 2 << 6 | mode)?;
        bench.store(TCNT, 2)?;
        bench.pulses(0, &[1, 0], "and cleared")?;
    }
    Ok(())
}

fn connect(wrong: Option<Wrong>) -> Result<(), String> {
    for mode in [0, 2] {
        let mut bench = Bench::with(wrong, mode, [3, 9], [3, 0])?;
        bench.clocks(4);
        bench.connects(0b01, "the first one")?;
        bench.store(TCCRA, 1 << 4 | mode)?;
        bench.connects(0b10, "the second one")?;
        bench.store(TCCRA, 2 << 6 | 3 << 4 | mode)?;
        bench.connects(0b11, "both")?;
        bench.levels(0b11, 0b01, "with the levels that they had")?;
        bench.store(TCCRA, mode)?;
        bench.connects(0, "none")?;
    }
    for mode in [1, 3, 5, 7] {
        let bench = Bench::with(wrong, mode, [3, 9], [2, 3])?;
        bench.connects(0b11, "with pulses")?;
        let bench = Bench::with(wrong, mode, [3, 9], [0, 0])?;
        bench.connects(0, "with pulses for nobody")?;
    }
    Ok(())
}

fn force(wrong: Option<Wrong>) -> Result<(), String> {
    for mode in [0, 2] {
        let mut bench = Bench::with(wrong, mode, [9, 9], [1, 3])?;
        bench.clocks(5);
        bench.store(TCCRB, 0x07)?;
        bench.levels(0b11, 0, "no match is forced")?;
        bench.store(TCCRB, 0x80)?;
        bench.levels(0b11, 0b01, "FOC0A toggles")?;
        bench.store(TCCRB, 0xC0)?;
        bench.levels(0b11, 0b10, "both")?;
        bench.reads(TCCRB, 0, "the bits read 0")?;
        bench.reads(TIFR, 0, "no flag")?;
        bench.reads(TCNT, 5, "the counter stays")?;
    }
    Ok(())
}

fn force_pulses(wrong: Option<Wrong>) -> Result<(), String> {
    for (mode, control) in [(1, 0), (3, 0), (5, 8), (7, 8)] {
        let mut bench = Bench::with(wrong, mode, [9, 9], [3, 3])?;
        let before = bench.block.outputs();
        bench.store(TCCRB, 0xC0 | control)?;
        bench.levels(0b11, before.to, "nothing happens")?;
    }
    Ok(())
}

fn fast_output(wrong: Option<Wrong>) -> Result<(), String> {
    for (action, high) in [(2, 1), (3, 0)] {
        let low = 1 - high;
        let mut bench = Bench::with(wrong, 7, [4, 1], [0, action])?;
        bench.clocks(4);
        bench.pulses(1, &[high, high, low, low, low, high, high, low], "OC0B")?;
        let mut bench = Bench::with(wrong, 3, [2, 9], [action, 0])?;
        bench.clocks(255);
        bench.pulses(0, &[high, high, high, low], "OC0A")?;
        bench.clocks(252);
        bench.pulses(0, &[high, high, high, low], "OC0A again")?;
    }
    Ok(())
}

fn fast_full(wrong: Option<Wrong>) -> Result<(), String> {
    for (action, high) in [(2, 1), (3, 0)] {
        let mut bench = Bench::with(wrong, 7, [3, 3], [action, action])?;
        bench.clocks(4);
        for which in 0..2 {
            bench.pulses(which, &[high; 9], "all the time")?;
        }
    }
    Ok(())
}

fn phase_output(wrong: Option<Wrong>) -> Result<(), String> {
    for (action, high) in [(2, 1), (3, 0)] {
        let low = 1 - high;
        let mut bench = Bench::with(wrong, 5, [4, 2], [0, action])?;
        bench.clocks(5);
        // From 2, on the way down.
        let round = [low, high, high, high, high, low, low, low];
        bench.pulses(1, &round, "OC0B")?;
        bench.pulses(1, &round, "OC0B again")?;
    }
    Ok(())
}

fn phase_ends(wrong: Option<Wrong>) -> Result<(), String> {
    for (action, high) in [(2, 1), (3, 0)] {
        let mut bench = Bench::with(wrong, 5, [4, 0], [action, action])?;
        bench.clocks(8);
        for _ in 0..20 {
            bench.clocks(1);
            bench.levels(0b11, high | (1 - high) << 1, "always high, and always low")?;
        }
    }
    Ok(())
}

fn phase_symmetry(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 5, [4, 4], [0, 2])?;
    bench.clocks(8);
    bench.pulses(1, &[1; 3], "always high")?;
    bench.store(OCRB, 1)?;
    bench.pulses(1, &[1, 0, 0, 0, 1, 1, 0], "TOP, 3, 2, 1, 0, 1, 2")
}

fn toggle(wrong: Option<Wrong>) -> Result<(), String> {
    for (mode, connects) in [(1, 0), (3, 0), (5, 1), (7, 1)] {
        let bench = Bench::with(wrong, mode, [2, 9], [1, 0])?;
        bench.connects(connects, "OC0A")?;
    }
    let mut bench = Bench::with(wrong, 7, [2, 9], [1, 0])?;
    bench.pulses(0, &[0, 0, 1, 1, 1, 0, 0, 0, 1], "with each round of mode 7")?;
    let mut bench = Bench::with(wrong, 5, [2, 9], [1, 0])?;
    bench.pulses(0, &[0, 0, 1, 1, 1, 1, 0], "and of mode 5")
}

/// The choice: the pin belongs to its port.
fn reserved_output(wrong: Option<Wrong>) -> Result<(), String> {
    for mode in [1, 3, 5, 7] {
        let mut bench = Bench::with(wrong, mode, [3, 1], [0, 1])?;
        bench.connects(0, "OC0B")?;
        bench.clocks(9);
        bench.levels(0b10, 0, "and nothing happens to it")?;
    }
    Ok(())
}

/// The choice: they go on.
fn above_top(wrong: Option<Wrong>) -> Result<(), String> {
    for mode in [5, 7] {
        let mut bench = Bench::with(wrong, mode, [4, 9], [0, 2])?;
        bench.clocks(8);
        bench.pulses(1, &[1; 20], "a value above TOP")?;
        bench.store(TCNT, 0xFD)?;
        bench.store(TIFR, 0b111)?;
        bench.counts(&[0xFE, 0xFF, 0], "a counter above TOP")?;
        bench.reads(TIFR, 0, "no flag")?;
        bench.counts(&[1, 2], "and round")?;
    }
    Ok(())
}

/// The choice: it stays there.
fn top_zero(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 5, [0, 0], [2, 3])?;
    bench.counts(&[0, 0, 0], "TOP is 0")?;
    bench.levels(0b11, 0b01, "as at TOP")
}

fn interrupt(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 0, [0, 0], [0, 0])?;
    bench.store(TCNT, 0xFF)?;
    bench.clocks(2);
    for mask in 0..8 {
        bench.store(TIMSK, mask)?;
        bench.asks(mask, "all flags are set")?;
    }
    Ok(())
}

fn clear(wrong: Option<Wrong>) -> Result<(), String> {
    for bits in 0..8 {
        let mut bench = Bench::with(wrong, 0, [0, 0], [0, 0])?;
        bench.store(TCNT, 0xFF)?;
        bench.clocks(2);
        bench.store(TIFR, bits)?;
        bench.reads(TIFR, 0b111 & !bits, "ones clear")?;
    }
    Ok(())
}

fn taken(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 0, [0, 0], [0, 0])?;
    bench.store(TCNT, 0xFF)?;
    bench.clocks(2);
    for (interrupt, flags) in [(0b010, 0b101), (0b100, 0b001), (0b001, 0)] {
        bench.block.taken(interrupt);
        bench.reads(TIFR, flags, "one goes")?;
    }
    Ok(())
}

/// The choice: it is set.
fn set_and_clear(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 0, [5, 9], [0, 0])?;
    bench.clocks(5);
    bench.block.counts_in_stores = true;
    bench.store(TIFR, 0b111)?;
    bench.reads(TIFR, 0b010, "the match comes in the same cycle")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 0, [1, 2], [3, 3])?;
    bench.store(TIMSK, 0b111)?;
    bench.clocks(9);
    bench.levels(0b11, 0b11, "both are high")?;
    bench.block.reset();
    for at in [TIFR, TCCRA, TCCRB, TCNT, OCRA, OCRB, TIMSK] {
        bench.reads(at, 0, "after a reset")?;
    }
    bench.levels(0b11, 0, "the outputs")
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/atmega328p-timer0-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}

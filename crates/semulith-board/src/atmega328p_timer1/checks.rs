//! The contract checks of timer 1, realized (`MCU-AVR.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::atmega328p_bus`] has the rules that all devices of the chip
//! share, and [`wrong`] has the timers that each break one of the contract's obligations.
//!
//! Where the data sheet leaves a point open, the examination holds the model to its own choice, which is not a
//! fact about the chip: the first line of each says so.
use super::{ICR1, OCR1A, OCR1B, TCCR1A, TCCR1B, TCCR1C, TCNT1, TIFR1, TIMSK1};
use crate::atmega328p_bus::tests::Fault;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};

mod wrong;
use wrong::{Bench, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-TIMER1-MAP-POS",
        obligation: "OB-TIMER1-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-TIMER1-MAP-NEG",
        obligation: "OB-TIMER1-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-TIMER1-ONE-BIT-POS",
        obligation: "OB-TIMER1-ONE-BIT",
        evidence: Evidence::Keeps(one_bit),
    },
    ContractCheck {
        id: "CHK-TIMER1-ONE-BIT-NEG",
        obligation: "OB-TIMER1-ONE-BIT",
        evidence: Evidence::Refuses(one_bit, Wrong::Bus(Fault::SingleBitsWriteAll)),
    },
    ContractCheck {
        id: "CHK-TIMER1-ABSENT-BITS-POS",
        obligation: "OB-TIMER1-ABSENT-BITS",
        evidence: Evidence::Keeps(absent_bits),
    },
    ContractCheck {
        id: "CHK-TIMER1-ABSENT-BITS-NEG",
        obligation: "OB-TIMER1-ABSENT-BITS",
        evidence: Evidence::Refuses(absent_bits, Wrong::Bus(Fault::KeepsAbsentBits)),
    },
    ContractCheck {
        id: "CHK-TIMER1-CLOCK-POS",
        obligation: "OB-TIMER1-CLOCK",
        evidence: Evidence::Keeps(clock),
    },
    ContractCheck {
        id: "CHK-TIMER1-CLOCK-NEG",
        obligation: "OB-TIMER1-CLOCK",
        evidence: Evidence::Refuses(clock, Wrong::ChoosesEveryCycle),
    },
    ContractCheck {
        id: "CHK-TIMER1-WORD-WRITE-POS",
        obligation: "OB-TIMER1-WORD-WRITE",
        evidence: Evidence::Keeps(word_write),
    },
    ContractCheck {
        id: "CHK-TIMER1-WORD-WRITE-NEG",
        obligation: "OB-TIMER1-WORD-WRITE",
        evidence: Evidence::Refuses(word_write, Wrong::HighBytesLandAtOnce),
    },
    ContractCheck {
        id: "CHK-TIMER1-WORD-READ-POS",
        obligation: "OB-TIMER1-WORD-READ",
        evidence: Evidence::Keeps(word_read),
    },
    ContractCheck {
        id: "CHK-TIMER1-WORD-READ-NEG",
        obligation: "OB-TIMER1-WORD-READ",
        evidence: Evidence::Refuses(word_read, Wrong::HighBytesAreRead),
    },
    ContractCheck {
        id: "CHK-TIMER1-COMPARE-READ-POS",
        obligation: "OB-TIMER1-COMPARE-READ",
        evidence: Evidence::Keeps(compare_read),
    },
    ContractCheck {
        id: "CHK-TIMER1-COMPARE-READ-NEG",
        obligation: "OB-TIMER1-COMPARE-READ",
        evidence: Evidence::Refuses(compare_read, Wrong::CompareReadsShare),
    },
    ContractCheck {
        id: "CHK-TIMER1-MASKED-POS",
        obligation: "OB-TIMER1-MASKED",
        evidence: Evidence::Keeps(masked),
    },
    ContractCheck {
        id: "CHK-TIMER1-MASKED-NEG",
        obligation: "OB-TIMER1-MASKED",
        evidence: Evidence::Refuses(masked, Wrong::KeepsUnusedBits),
    },
    ContractCheck {
        id: "CHK-TIMER1-WRITE-WINS-POS",
        obligation: "OB-TIMER1-WRITE-WINS",
        evidence: Evidence::Keeps(write_wins),
    },
    ContractCheck {
        id: "CHK-TIMER1-WRITE-WINS-NEG",
        obligation: "OB-TIMER1-WRITE-WINS",
        evidence: Evidence::Refuses(write_wins, Wrong::CountsWhatIsWritten),
    },
    ContractCheck {
        id: "CHK-TIMER1-NORMAL-POS",
        obligation: "OB-TIMER1-NORMAL",
        evidence: Evidence::Keeps(normal),
    },
    ContractCheck {
        id: "CHK-TIMER1-NORMAL-NEG",
        obligation: "OB-TIMER1-NORMAL",
        evidence: Evidence::Refuses(normal, Wrong::OverflowsOneEarly),
    },
    ContractCheck {
        id: "CHK-TIMER1-CTC-POS",
        obligation: "OB-TIMER1-CTC",
        evidence: Evidence::Keeps(ctc),
    },
    ContractCheck {
        id: "CHK-TIMER1-CTC-NEG",
        obligation: "OB-TIMER1-CTC",
        evidence: Evidence::Refuses(ctc, Wrong::ClearsOneLate),
    },
    ContractCheck {
        id: "CHK-TIMER1-MISSED-POS",
        obligation: "OB-TIMER1-MISSED",
        evidence: Evidence::Keeps(missed),
    },
    ContractCheck {
        id: "CHK-TIMER1-MISSED-NEG",
        obligation: "OB-TIMER1-MISSED",
        evidence: Evidence::Refuses(missed, Wrong::ClearsAbove),
    },
    ContractCheck {
        id: "CHK-TIMER1-FAST-POS",
        obligation: "OB-TIMER1-FAST",
        evidence: Evidence::Keeps(fast),
    },
    ContractCheck {
        id: "CHK-TIMER1-FAST-NEG",
        obligation: "OB-TIMER1-FAST",
        evidence: Evidence::Refuses(fast, Wrong::FastIgnoresTheRegisters),
    },
    ContractCheck {
        id: "CHK-TIMER1-PHASE-POS",
        obligation: "OB-TIMER1-PHASE",
        evidence: Evidence::Keeps(phase),
    },
    ContractCheck {
        id: "CHK-TIMER1-PHASE-NEG",
        obligation: "OB-TIMER1-PHASE",
        evidence: Evidence::Refuses(phase, Wrong::StaysTwiceAtTheEnds),
    },
    ContractCheck {
        id: "CHK-TIMER1-PHASE-FLAG-POS",
        obligation: "OB-TIMER1-PHASE-FLAG",
        evidence: Evidence::Keeps(phase_flag),
    },
    ContractCheck {
        id: "CHK-TIMER1-PHASE-FLAG-NEG",
        obligation: "OB-TIMER1-PHASE-FLAG",
        evidence: Evidence::Refuses(phase_flag, Wrong::PhaseFlagsAtTop),
    },
    ContractCheck {
        id: "CHK-TIMER1-RESERVED-MODE-POS",
        obligation: "OB-TIMER1-RESERVED-MODE",
        evidence: Evidence::Keeps(reserved_mode),
    },
    ContractCheck {
        id: "CHK-TIMER1-RESERVED-MODE-NEG",
        obligation: "OB-TIMER1-RESERVED-MODE",
        evidence: Evidence::Refuses(reserved_mode, Wrong::ReservedModeStops),
    },
    ContractCheck {
        id: "CHK-TIMER1-MATCH-POS",
        obligation: "OB-TIMER1-MATCH",
        evidence: Evidence::Keeps(r#match),
    },
    ContractCheck {
        id: "CHK-TIMER1-MATCH-NEG",
        obligation: "OB-TIMER1-MATCH",
        evidence: Evidence::Refuses(r#match, Wrong::MatchesOneEarly),
    },
    ContractCheck {
        id: "CHK-TIMER1-BLOCK-POS",
        obligation: "OB-TIMER1-BLOCK",
        evidence: Evidence::Keeps(block),
    },
    ContractCheck {
        id: "CHK-TIMER1-BLOCK-NEG",
        obligation: "OB-TIMER1-BLOCK",
        evidence: Evidence::Refuses(block, Wrong::WritesBlockNothing),
    },
    ContractCheck {
        id: "CHK-TIMER1-BLOCK-TOP-POS",
        obligation: "OB-TIMER1-BLOCK-TOP",
        evidence: Evidence::Keeps(block_top),
    },
    ContractCheck {
        id: "CHK-TIMER1-BLOCK-TOP-NEG",
        obligation: "OB-TIMER1-BLOCK-TOP",
        evidence: Evidence::Refuses(block_top, Wrong::BlockedPulsesEnd),
    },
    ContractCheck {
        id: "CHK-TIMER1-BLOCK-ROUND-POS",
        obligation: "OB-TIMER1-BLOCK-ROUND",
        evidence: Evidence::Keeps(block_round),
    },
    ContractCheck {
        id: "CHK-TIMER1-BLOCK-ROUND-NEG",
        obligation: "OB-TIMER1-BLOCK-ROUND",
        evidence: Evidence::Refuses(block_round, Wrong::BlockedRoundsEnd),
    },
    ContractCheck {
        id: "CHK-TIMER1-ZERO-WRITTEN-POS",
        obligation: "OB-TIMER1-ZERO-WRITTEN",
        evidence: Evidence::Keeps(zero_written),
    },
    ContractCheck {
        id: "CHK-TIMER1-ZERO-WRITTEN-NEG",
        obligation: "OB-TIMER1-ZERO-WRITTEN",
        evidence: Evidence::Refuses(zero_written, Wrong::StaysAtAWrittenZero),
    },
    ContractCheck {
        id: "CHK-TIMER1-DIRECT-POS",
        obligation: "OB-TIMER1-DIRECT",
        evidence: Evidence::Keeps(direct),
    },
    ContractCheck {
        id: "CHK-TIMER1-DIRECT-NEG",
        obligation: "OB-TIMER1-DIRECT",
        evidence: Evidence::Refuses(direct, Wrong::AlwaysWaits),
    },
    ContractCheck {
        id: "CHK-TIMER1-BUFFER-FAST-POS",
        obligation: "OB-TIMER1-BUFFER-FAST",
        evidence: Evidence::Keeps(buffer_fast),
    },
    ContractCheck {
        id: "CHK-TIMER1-BUFFER-FAST-NEG",
        obligation: "OB-TIMER1-BUFFER-FAST",
        evidence: Evidence::Refuses(buffer_fast, Wrong::FastNeverWaits),
    },
    ContractCheck {
        id: "CHK-TIMER1-BUFFER-PHASE-POS",
        obligation: "OB-TIMER1-BUFFER-PHASE",
        evidence: Evidence::Keeps(buffer_phase),
    },
    ContractCheck {
        id: "CHK-TIMER1-BUFFER-PHASE-NEG",
        obligation: "OB-TIMER1-BUFFER-PHASE",
        evidence: Evidence::Refuses(buffer_phase, Wrong::PhaseWaitsForZero),
    },
    ContractCheck {
        id: "CHK-TIMER1-BUFFER-ZERO-POS",
        obligation: "OB-TIMER1-BUFFER-ZERO",
        evidence: Evidence::Keeps(buffer_zero),
    },
    ContractCheck {
        id: "CHK-TIMER1-BUFFER-ZERO-NEG",
        obligation: "OB-TIMER1-BUFFER-ZERO",
        evidence: Evidence::Refuses(buffer_zero, Wrong::PhaseWaitsForTop),
    },
    ContractCheck {
        id: "CHK-TIMER1-SWITCH-POS",
        obligation: "OB-TIMER1-SWITCH",
        evidence: Evidence::Keeps(switch),
    },
    ContractCheck {
        id: "CHK-TIMER1-SWITCH-NEG",
        obligation: "OB-TIMER1-SWITCH",
        evidence: Evidence::Refuses(switch, Wrong::ForgetsWhatWaits),
    },
    ContractCheck {
        id: "CHK-TIMER1-ICR-WRITE-POS",
        obligation: "OB-TIMER1-ICR-WRITE",
        evidence: Evidence::Keeps(icr_write),
    },
    ContractCheck {
        id: "CHK-TIMER1-ICR-WRITE-NEG",
        obligation: "OB-TIMER1-ICR-WRITE",
        evidence: Evidence::Refuses(icr_write, Wrong::Icr1IsAlwaysWritten),
    },
    ContractCheck {
        id: "CHK-TIMER1-ICR-DIRECT-POS",
        obligation: "OB-TIMER1-ICR-DIRECT",
        evidence: Evidence::Keeps(icr_direct),
    },
    ContractCheck {
        id: "CHK-TIMER1-ICR-DIRECT-NEG",
        obligation: "OB-TIMER1-ICR-DIRECT",
        evidence: Evidence::Refuses(icr_direct, Wrong::Icr1Waits),
    },
    ContractCheck {
        id: "CHK-TIMER1-ICR-FLAG-POS",
        obligation: "OB-TIMER1-ICR-FLAG",
        evidence: Evidence::Keeps(icr_flag),
    },
    ContractCheck {
        id: "CHK-TIMER1-ICR-FLAG-NEG",
        obligation: "OB-TIMER1-ICR-FLAG",
        evidence: Evidence::Refuses(icr_flag, Wrong::Icf1NeverComesAtTop),
    },
    ContractCheck {
        id: "CHK-TIMER1-PLAIN-OUTPUT-POS",
        obligation: "OB-TIMER1-PLAIN-OUTPUT",
        evidence: Evidence::Keeps(plain_output),
    },
    ContractCheck {
        id: "CHK-TIMER1-PLAIN-OUTPUT-NEG",
        obligation: "OB-TIMER1-PLAIN-OUTPUT",
        evidence: Evidence::Refuses(plain_output, Wrong::ClearsAndSetsExchanged),
    },
    ContractCheck {
        id: "CHK-TIMER1-CONNECT-POS",
        obligation: "OB-TIMER1-CONNECT",
        evidence: Evidence::Keeps(connect),
    },
    ContractCheck {
        id: "CHK-TIMER1-CONNECT-NEG",
        obligation: "OB-TIMER1-CONNECT",
        evidence: Evidence::Refuses(connect, Wrong::AlwaysHasThePins),
    },
    ContractCheck {
        id: "CHK-TIMER1-FORCE-POS",
        obligation: "OB-TIMER1-FORCE",
        evidence: Evidence::Keeps(force),
    },
    ContractCheck {
        id: "CHK-TIMER1-FORCE-NEG",
        obligation: "OB-TIMER1-FORCE",
        evidence: Evidence::Refuses(force, Wrong::ForcedMatchesSetTheFlag),
    },
    ContractCheck {
        id: "CHK-TIMER1-FORCE-PULSES-POS",
        obligation: "OB-TIMER1-FORCE-PULSES",
        evidence: Evidence::Keeps(force_pulses),
    },
    ContractCheck {
        id: "CHK-TIMER1-FORCE-PULSES-NEG",
        obligation: "OB-TIMER1-FORCE-PULSES",
        evidence: Evidence::Refuses(force_pulses, Wrong::ForcesEverywhere),
    },
    ContractCheck {
        id: "CHK-TIMER1-FAST-OUTPUT-POS",
        obligation: "OB-TIMER1-FAST-OUTPUT",
        evidence: Evidence::Keeps(fast_output),
    },
    ContractCheck {
        id: "CHK-TIMER1-FAST-OUTPUT-NEG",
        obligation: "OB-TIMER1-FAST-OUTPUT",
        evidence: Evidence::Refuses(fast_output, Wrong::FastPulsesAreShorter),
    },
    ContractCheck {
        id: "CHK-TIMER1-FAST-FULL-POS",
        obligation: "OB-TIMER1-FAST-FULL",
        evidence: Evidence::Keeps(fast_full),
    },
    ContractCheck {
        id: "CHK-TIMER1-FAST-FULL-NEG",
        obligation: "OB-TIMER1-FAST-FULL",
        evidence: Evidence::Refuses(fast_full, Wrong::FullPulsesHaveAGap),
    },
    ContractCheck {
        id: "CHK-TIMER1-PHASE-OUTPUT-POS",
        obligation: "OB-TIMER1-PHASE-OUTPUT",
        evidence: Evidence::Keeps(phase_output),
    },
    ContractCheck {
        id: "CHK-TIMER1-PHASE-OUTPUT-NEG",
        obligation: "OB-TIMER1-PHASE-OUTPUT",
        evidence: Evidence::Refuses(phase_output, Wrong::PhasePulsesAreInverted),
    },
    ContractCheck {
        id: "CHK-TIMER1-PHASE-ENDS-POS",
        obligation: "OB-TIMER1-PHASE-ENDS",
        evidence: Evidence::Keeps(phase_ends),
    },
    ContractCheck {
        id: "CHK-TIMER1-PHASE-ENDS-NEG",
        obligation: "OB-TIMER1-PHASE-ENDS",
        evidence: Evidence::Refuses(phase_ends, Wrong::NoPulseIsAPulse),
    },
    ContractCheck {
        id: "CHK-TIMER1-SYMMETRY-POS",
        obligation: "OB-TIMER1-SYMMETRY",
        evidence: Evidence::Keeps(symmetry),
    },
    ContractCheck {
        id: "CHK-TIMER1-SYMMETRY-NEG",
        obligation: "OB-TIMER1-SYMMETRY",
        evidence: Evidence::Refuses(symmetry, Wrong::KeepsTheLevelAtTop),
    },
    ContractCheck {
        id: "CHK-TIMER1-TOGGLE-POS",
        obligation: "OB-TIMER1-TOGGLE",
        evidence: Evidence::Keeps(toggle),
    },
    ContractCheck {
        id: "CHK-TIMER1-TOGGLE-NEG",
        obligation: "OB-TIMER1-TOGGLE",
        evidence: Evidence::Refuses(toggle, Wrong::TogglesInEveryMode),
    },
    ContractCheck {
        id: "CHK-TIMER1-ABOVE-TOP-POS",
        obligation: "OB-TIMER1-ABOVE-TOP",
        evidence: Evidence::Keeps(above_top),
    },
    ContractCheck {
        id: "CHK-TIMER1-ABOVE-TOP-NEG",
        obligation: "OB-TIMER1-ABOVE-TOP",
        evidence: Evidence::Refuses(above_top, Wrong::TurnsAboveTop),
    },
    ContractCheck {
        id: "CHK-TIMER1-TOP-ZERO-POS",
        obligation: "OB-TIMER1-TOP-ZERO",
        evidence: Evidence::Keeps(top_zero),
    },
    ContractCheck {
        id: "CHK-TIMER1-TOP-ZERO-NEG",
        obligation: "OB-TIMER1-TOP-ZERO",
        evidence: Evidence::Refuses(top_zero, Wrong::ZeroGoesOn),
    },
    ContractCheck {
        id: "CHK-TIMER1-CAPTURE-POS",
        obligation: "OB-TIMER1-CAPTURE",
        evidence: Evidence::Keeps(capture),
    },
    ContractCheck {
        id: "CHK-TIMER1-CAPTURE-NEG",
        obligation: "OB-TIMER1-CAPTURE",
        evidence: Evidence::Refuses(capture, Wrong::CapturesTheOtherEdge),
    },
    ContractCheck {
        id: "CHK-TIMER1-CAPTURE-TIME-POS",
        obligation: "OB-TIMER1-CAPTURE-TIME",
        evidence: Evidence::Keeps(capture_time),
    },
    ContractCheck {
        id: "CHK-TIMER1-CAPTURE-TIME-NEG",
        obligation: "OB-TIMER1-CAPTURE-TIME",
        evidence: Evidence::Refuses(capture_time, Wrong::CapturesOneLate),
    },
    ContractCheck {
        id: "CHK-TIMER1-CAPTURE-COUNT-POS",
        obligation: "OB-TIMER1-CAPTURE-COUNT",
        evidence: Evidence::Keeps(capture_count),
    },
    ContractCheck {
        id: "CHK-TIMER1-CAPTURE-COUNT-NEG",
        obligation: "OB-TIMER1-CAPTURE-COUNT",
        evidence: Evidence::Refuses(capture_count, Wrong::CapturesTheNextCount),
    },
    ContractCheck {
        id: "CHK-TIMER1-NOISE-POS",
        obligation: "OB-TIMER1-NOISE",
        evidence: Evidence::Keeps(noise),
    },
    ContractCheck {
        id: "CHK-TIMER1-NOISE-NEG",
        obligation: "OB-TIMER1-NOISE",
        evidence: Evidence::Refuses(noise, Wrong::NoiseIsCaptured),
    },
    ContractCheck {
        id: "CHK-TIMER1-EDGE-CHANGE-POS",
        obligation: "OB-TIMER1-EDGE-CHANGE",
        evidence: Evidence::Keeps(edge_change),
    },
    ContractCheck {
        id: "CHK-TIMER1-EDGE-CHANGE-NEG",
        obligation: "OB-TIMER1-EDGE-CHANGE",
        evidence: Evidence::Refuses(edge_change, Wrong::NewEdgesCapture),
    },
    ContractCheck {
        id: "CHK-TIMER1-CAPTURE-OFF-POS",
        obligation: "OB-TIMER1-CAPTURE-OFF",
        evidence: Evidence::Keeps(capture_off),
    },
    ContractCheck {
        id: "CHK-TIMER1-CAPTURE-OFF-NEG",
        obligation: "OB-TIMER1-CAPTURE-OFF",
        evidence: Evidence::Refuses(capture_off, Wrong::CapturesOverTop),
    },
    ContractCheck {
        id: "CHK-TIMER1-INTERRUPT-POS",
        obligation: "OB-TIMER1-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-TIMER1-INTERRUPT-NEG",
        obligation: "OB-TIMER1-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::AsksWithoutEnable),
    },
    ContractCheck {
        id: "CHK-TIMER1-CLEAR-POS",
        obligation: "OB-TIMER1-CLEAR",
        evidence: Evidence::Keeps(clear),
    },
    ContractCheck {
        id: "CHK-TIMER1-CLEAR-NEG",
        obligation: "OB-TIMER1-CLEAR",
        evidence: Evidence::Refuses(clear, Wrong::ZerosClear),
    },
    ContractCheck {
        id: "CHK-TIMER1-TAKEN-POS",
        obligation: "OB-TIMER1-TAKEN",
        evidence: Evidence::Keeps(taken),
    },
    ContractCheck {
        id: "CHK-TIMER1-TAKEN-NEG",
        obligation: "OB-TIMER1-TAKEN",
        evidence: Evidence::Refuses(taken, Wrong::TakingLeavesTheFlag),
    },
    ContractCheck {
        id: "CHK-TIMER1-SET-AND-CLEAR-POS",
        obligation: "OB-TIMER1-SET-AND-CLEAR",
        evidence: Evidence::Keeps(set_and_clear),
    },
    ContractCheck {
        id: "CHK-TIMER1-SET-AND-CLEAR-NEG",
        obligation: "OB-TIMER1-SET-AND-CLEAR",
        evidence: Evidence::Refuses(set_and_clear, Wrong::ClearingWins),
    },
    ContractCheck {
        id: "CHK-TIMER1-RESET-POS",
        obligation: "OB-TIMER1-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-TIMER1-RESET-NEG",
        obligation: "OB-TIMER1-RESET",
        evidence: Evidence::Refuses(reset, Wrong::KeepsItsOutputs),
    },
];

/// The flags: the overflow, the matches of the two compare registers, and the capture.
const TOV: u8 = 1;
const OCFA: u8 = 1 << 1;
const OCFB: u8 = 1 << 2;
const ICF: u8 = 1 << 5;
const ALL_FLAGS: u8 = TOV | OCFA | OCFB | ICF;
/// ICNC1 and ICES1.
const CALM: u8 = 1 << 7;
const RISE: u8 = 1 << 6;

impl Bench {
    fn word(&mut self, at: u16, value: u16) -> Result<(), String> {
        let [high, low] = value.to_be_bytes();
        self.store(at + 1, high)?;
        self.store(at, low)
    }

    fn holds(&mut self, at: u16, wanted: u16, why: &str) -> Result<(), String> {
        let low = self.load(at)?;
        let found = u16::from_be_bytes([self.load(at + 1)?, low]);
        held(found == wanted, || {
            format!("{why}: {at:#x} is {found:#06x}, not {wanted:#06x}")
        })
    }

    /// WGM13 to WGM10, what the outputs do, and a choice of the clock, which has nothing to do with either.
    fn mode(&mut self, mode: u8, actions: [u8; 2]) -> Result<(), String> {
        self.store(TCCR1B, mode >> 2 << 3 | 0b111)?;
        self.store(TCCR1A, actions[0] << 6 | actions[1] << 4 | mode & 0b11)
    }

    /// Mode `mode`, with TOP and the values to compare with, and what the outputs do. The counter is 0, and no flag is
    /// set. In a mode with an odd number TOP is the first compare value.
    fn with(
        wrong: Option<Wrong>,
        mode: u8,
        top: u16,
        compare: [u16; 2],
        actions: [u8; 2],
    ) -> Result<Self, String> {
        let mut bench = Self::new(wrong);
        bench.word(
            OCR1A,
            if [4, 9, 11, 15].contains(&mode) {
                top
            } else {
                compare[0]
            },
        )?;
        bench.word(OCR1B, compare[1])?;
        // ICR1 can be written where it is TOP.
        bench.mode(12, [0, 0])?;
        bench.word(ICR1, top)?;
        bench.mode(mode, actions)?;
        bench.store(TIFR1, ALL_FLAGS)?;
        Ok(bench)
    }

    fn clocks(&mut self, count: u32) {
        (0..count).for_each(|_| self.block.cycle(true));
    }

    /// Cycles in which the timer does not count.
    fn cycles(&mut self, count: u32) {
        (0..count).for_each(|_| self.block.cycle(false));
    }

    /// Hold the counter to these values, one clock after the other.
    fn counts(&mut self, values: &[u16], why: &str) -> Result<(), String> {
        for value in values {
            self.clocks(1);
            self.holds(TCNT1, *value, why)?;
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
            format!("{why}: {found:#08b} asks, not {wanted:#08b}")
        })
    }

    /// All four flags.
    fn flagged(wrong: Option<Wrong>) -> Result<Self, String> {
        let mut bench = Self::with(wrong, 14, 2, [0, 1], [0, 0])?;
        bench.clocks(3);
        bench.reads(TIFR1, ALL_FLAGS, "all four")?;
        Ok(bench)
    }

    /// The input stands like this from now on, and the counter at `count`.
    fn input(&mut self, level: bool) {
        self.block.timer.connect(level);
    }
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    for (at, value) in [(0x6F, 0x25), (0x80, 0xA0), (0x81, 0xDD), (0x82, 0x00)] {
        bench.store(at, value)?;
        bench.reads(at, value, "what was written")?;
    }
    for (at, value) in [
        (0x88, 0x1234),
        (0x8A, 0x5678),
        (0x86, 0x9ABC),
        (0x84, 0x1233),
    ] {
        bench.word(at, value)?;
        bench.holds(at, value, "what was written")?;
    }
    bench.clocks(2);
    bench.holds(0x84, 0x1235, "the counter")?;
    bench.reads(0x36, 0b010, "the match of OCR1A")
}

fn one_bit(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::flagged(wrong)?;
    bench.set_bit(TIFR1, 5, true)?;
    bench.reads(TIFR1, TOV | OCFA | OCFB, "SBI clears one flag")?;
    bench.set_bit(TIFR1, 0, false)?;
    bench.reads(TIFR1, TOV | OCFA | OCFB, "CBI clears none")
}

fn absent_bits(wrong: Option<Wrong>) -> Result<(), String> {
    Bench::new(wrong).has_no_absent_bits()
}

fn clock(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    for choice in 0..8 {
        bench.store(TCCR1B, choice)?;
        let found = bench.block.select();
        held(found == choice, || {
            format!("it chooses {found}, not {choice}")
        })?;
    }
    bench.word(TCNT1, 0x3344)?;
    bench.cycles(9);
    bench.holds(TCNT1, 0x3344, "without a clock")
}

fn word_write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(TCNT1 + 1, 0x12)?;
    let count = bench.block.timer.counter.count();
    held(count == 0, || {
        format!("the counter is {count:#x} after the upper byte")
    })?;
    bench.store(TCNT1, 0x34)?;
    bench.holds(TCNT1, 0x1234, "both bytes")?;
    bench.store(OCR1A, 0x56)?;
    bench.holds(OCR1A, 0x1256, "the upper byte once more")?;
    bench.store(OCR1A + 1, 0x78)?;
    bench.store(OCR1B, 0x9A)?;
    bench.holds(OCR1B, 0x789A, "and that of another register")?;
    bench.holds(OCR1A, 0x1256, "which has not changed")
}

fn word_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 12, 0x5678, [0, 0], [0, 0])?;
    bench.word(TCNT1, 0x12FF)?;
    bench.reads(TCNT1, 0xFF, "the lower byte")?;
    bench.clocks(1);
    bench.reads(TCNT1 + 1, 0x12, "the upper byte of that moment")?;
    bench.reads(TCNT1, 0x00, "the lower byte now")?;
    bench.reads(TCNT1 + 1, 0x13, "the upper byte now")?;
    bench.reads(ICR1, 0x78, "ICR1")?;
    bench.reads(ICR1 + 1, 0x56, "its upper byte")?;
    bench.reads(TCNT1 + 1, 0x56, "which is in the shared byte")
}

fn compare_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.word(OCR1A, 0x1234)?;
    bench.word(OCR1B, 0x5678)?;
    bench.store(TCNT1 + 1, 0x9A)?;
    for (at, value) in [
        (OCR1A, 0x34),
        (OCR1A + 1, 0x12),
        (OCR1B, 0x78),
        (OCR1B + 1, 0x56),
    ] {
        bench.reads(at, value, "as it is")?;
        bench.reads(TCNT1 + 1, 0x9A, "the shared byte")?;
    }
    Ok(())
}

fn masked(wrong: Option<Wrong>) -> Result<(), String> {
    let tops = [
        (1, 0xFF),
        (2, 0x1FF),
        (3, 0x3FF),
        (5, 0xFF),
        (6, 0x1FF),
        (7, 0x3FF),
        (0, 0xFFFF),
        (4, 0xFFFF),
        (15, 0xFFFF),
    ];
    for (mode, unused) in tops {
        let mut bench = Bench::new(wrong);
        bench.mode(mode, [0, 0])?;
        for at in [OCR1A, OCR1B] {
            bench.word(at, 0xFEDC)?;
            bench.holds(at, 0xFEDC & unused, "the bits that the mode uses")?;
        }
    }
    Ok(())
}

fn write_wins(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 4, 5, [0, 9], [0, 0])?;
    bench.store(TCNT1 + 1, 0x40)?;
    bench.clocks(5);
    bench.store(TIFR1, ALL_FLAGS)?;
    bench.block.counts_in_stores = true;
    bench.store(TCNT1, 0x40)?;
    bench.block.counts_in_stores = false;
    bench.holds(TCNT1, 0x4040, "and not 0, nor one more")?;
    bench.reads(TIFR1, OCFA, "the match before it counts")
}

fn normal(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 0, 0, [0x80, 0x80], [0, 0])?;
    bench.word(TCNT1, 0xFFFD)?;
    bench.counts(&[0xFFFE, 0xFFFF], "up")?;
    bench.reads(TIFR1, 0, "no overflow yet")?;
    bench.counts(&[0], "round")?;
    bench.reads(TIFR1, TOV, "with the 0")?;
    bench.counts(&[1, 2], "and on")
}

fn ctc(wrong: Option<Wrong>) -> Result<(), String> {
    for (mode, flag) in [(4, OCFA), (12, ICF)] {
        let mut bench = Bench::with(wrong, mode, 3, [0x80, 0x80], [0, 0])?;
        bench.counts(&[1, 2, 3, 0, 1, 2, 3, 0], "in rounds of four")?;
        bench.reads(TIFR1, flag, "no overflow")?;
        let mut bench = Bench::with(wrong, mode, 0xFFFF, [0x80, 0x80], [0, 0])?;
        bench.word(TCNT1, 0xFFFE)?;
        bench.counts(&[0xFFFF, 0], "with 65,535")?;
        bench.reads(TIFR1, flag | TOV, "both")?;
    }
    Ok(())
}

fn missed(wrong: Option<Wrong>) -> Result<(), String> {
    for (mode, top) in [(4, OCR1A), (12, ICR1), (14, ICR1)] {
        let mut bench = Bench::with(wrong, mode, 0x80, [0x90, 0x90], [0, 0])?;
        bench.clocks(0x40);
        bench.word(top, 0x20)?;
        bench.counts(&[0x41, 0x42], "above")?;
        bench.word(TCNT1, 0xFFFE)?;
        bench.counts(&[0xFFFF, 0, 1], "by way of 65,535")?;
        bench.clocks(0x1F);
        bench.counts(&[0], "and round")?;
    }
    Ok(())
}

fn fast(wrong: Option<Wrong>) -> Result<(), String> {
    for (mode, top, flag) in [
        (5, 0xFF, 0),
        (6, 0x1FF, 0),
        (7, 0x3FF, 0),
        (14, 6, ICF),
        (15, 6, OCFA),
    ] {
        let mut bench = Bench::with(wrong, mode, top, [0xFFFF, 0xFFFF], [0, 0])?;
        bench.clocks(u32::from(top) - 1);
        // The values to compare with are above TOP, or 0 in the first round.
        bench.store(TIFR1, ALL_FLAGS)?;
        bench.counts(&[top], "at TOP")?;
        bench.reads(TIFR1, 0, "no flag yet")?;
        bench.counts(&[0], "after TOP")?;
        held(
            bench.load(TIFR1)? & !OCFB & !(OCFA & !flag) == TOV | flag,
            || format!("mode {mode}: the flags"),
        )?;
        bench.counts(&[1], "and on")?;
    }
    Ok(())
}

fn phase(wrong: Option<Wrong>) -> Result<(), String> {
    for mode in 8..=11 {
        let mut bench = Bench::with(wrong, mode, 3, [0x80, 0x80], [0, 0])?;
        bench.counts(&[1, 2, 3, 2, 1, 0, 1, 2, 3, 2], "with a register")?;
    }
    for (mode, top) in [(1, 0xFF), (2, 0x1FF), (3, 0x3FF)] {
        let mut bench = Bench::with(wrong, mode, 9, [3, 0x80], [0, 0])?;
        bench.clocks(u32::from(top) - 1);
        bench.counts(&[top, top - 1, top - 2], "with a fixed TOP")?;
        bench.clocks(u32::from(top) - 4);
        bench.counts(&[1, 0, 1], "and down")?;
    }
    Ok(())
}

fn phase_flag(wrong: Option<Wrong>) -> Result<(), String> {
    for mode in 8..=11 {
        let mut bench = Bench::with(wrong, mode, 4, [0x80, 0x80], [0, 0])?;
        bench.clocks(2);
        bench.store(TIFR1, ALL_FLAGS)?;
        bench.clocks(6);
        bench.holds(TCNT1, 0, "at 0")?;
        held(bench.load(TIFR1)? & TOV == 0, || {
            format!("mode {mode}: too early")
        })?;
        bench.clocks(1);
        held(bench.load(TIFR1)? & TOV != 0, || {
            format!("mode {mode}: no overflow")
        })?;
    }
    Ok(())
}

/// The choice: it is mode 12.
fn reserved_mode(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 13, 2, [0x80, 0x80], [0, 0])?;
    bench.counts(&[1, 2, 0, 1], "mode 13")
}

/// `match` is a word of the language: `r#match`.
fn r#match(wrong: Option<Wrong>) -> Result<(), String> {
    for mode in [0, 1, 4, 5, 8, 9, 10, 11, 12, 14, 15] {
        let mut bench = Bench::with(wrong, mode, 4, [4, 2], [0, 0])?;
        bench.clocks(2);
        bench.store(TIFR1, ALL_FLAGS)?;
        bench.counts(&[3], "after OCR1B")?;
        bench.reads(TIFR1, OCFB, "OCF1B")?;
        bench.clocks(1);
        bench.reads(TIFR1, OCFB, "at OCR1A")?;
        bench.clocks(1);
        held(bench.load(TIFR1)? & (OCFA | OCFB) == OCFA | OCFB, || {
            format!("mode {mode}: no OCF1A")
        })?;
    }
    Ok(())
}

fn block(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 0, 0, [0x120, 0x121], [3, 0])?;
    bench.word(TCNT1, 0x120)?;
    bench.cycles(7);
    bench.counts(&[0x121], "the first clock")?;
    bench.reads(TIFR1, 0, "finds no match")?;
    bench.levels(0b01, 0, "and the output stays")?;
    bench.counts(&[0x122], "the second")?;
    bench.reads(TIFR1, OCFB, "does")
}

fn block_top(wrong: Option<Wrong>) -> Result<(), String> {
    for mode in [8, 9, 10, 11, 14, 15] {
        let mut bench = Bench::with(wrong, mode, 0x20, [0x80, 0x80], [0, 0])?;
        bench.word(TCNT1, 0x20)?;
        bench.counts(&[0x21, 0x22], "past TOP")?;
        held(bench.load(TIFR1)? & (ICF | OCFA) == 0, || {
            format!("mode {mode}: a flag")
        })?;
    }
    Ok(())
}

/// The choice: it does not.
fn block_round(wrong: Option<Wrong>) -> Result<(), String> {
    for mode in [4, 12] {
        let mut bench = Bench::with(wrong, mode, 0x20, [0x80, 0x80], [0, 0])?;
        bench.word(TCNT1, 0x20)?;
        bench.counts(&[0x21, 0x22], "past TOP")?;
    }
    Ok(())
}

/// The choice: it goes up.
fn zero_written(wrong: Option<Wrong>) -> Result<(), String> {
    for mode in 8..=11 {
        let mut bench = Bench::with(wrong, mode, 6, [0x80, 0x80], [0, 0])?;
        bench.clocks(8);
        bench.word(TCNT1, 0)?;
        bench.counts(&[1, 2], "from 0")?;
    }
    Ok(())
}

fn direct(wrong: Option<Wrong>) -> Result<(), String> {
    for mode in [0, 4, 12] {
        let mut bench = Bench::with(wrong, mode, 0x80, [0x90, 0x90], [0, 0])?;
        bench.clocks(2);
        bench.word(OCR1B, 3)?;
        bench.holds(OCR1B, 3, "the register")?;
        bench.clocks(2);
        bench.reads(TIFR1, OCFB, "in the same round")?;
    }
    Ok(())
}

fn buffer_fast(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 15, 5, [0, 0x80], [0, 0])?;
    bench.clocks(2);
    bench.word(OCR1A, 7)?;
    bench.word(OCR1B, 3)?;
    bench.holds(OCR1A, 7, "the register")?;
    bench.holds(OCR1B, 3, "the other one")?;
    bench.counts(&[3, 4, 5, 0], "the old round")?;
    bench.reads(TIFR1, TOV | OCFA, "3 did not match")?;
    bench.counts(&[1, 2, 3, 4], "the new one")?;
    bench.reads(TIFR1, TOV | OCFA | OCFB, "it does now")?;
    bench.counts(&[5, 6, 7, 0], "with the new TOP")?;
    // A new value of 0 matches in the first clock of the next round.
    bench.clocks(3);
    bench.word(OCR1B, 0)?;
    bench.clocks(5);
    bench.store(TIFR1, ALL_FLAGS)?;
    bench.counts(&[1], "the next round")?;
    bench.reads(TIFR1, OCFB, "0 is left")?;
    for mode in [5, 6, 7, 14] {
        let mut bench = Bench::with(wrong, mode, 5, [0x80, 0x80], [0, 0])?;
        bench.clocks(2);
        bench.word(OCR1B, 3)?;
        bench.clocks(2);
        bench.reads(TIFR1, 0, "in the old round")?;
    }
    Ok(())
}

fn buffer_phase(wrong: Option<Wrong>) -> Result<(), String> {
    for mode in [10, 11] {
        let mut bench = Bench::with(wrong, mode, 5, [0x80, 0x80], [0, 0])?;
        bench.clocks(2);
        bench.word(OCR1B, 4)?;
        bench.holds(OCR1B, 4, "the register")?;
        bench.store(TIFR1, ALL_FLAGS)?;
        bench.counts(&[3, 4, 5], "on the way up")?;
        bench.reads(TIFR1, 0, "4 did not match")?;
        bench.counts(&[4, 3], "on the way down")?;
        held(bench.load(TIFR1)? & OCFB != 0, || {
            format!("mode {mode}: it did not match on the way down")
        })?;
    }
    for (mode, top) in [(1, 0xFF), (2, 0x1FF), (3, 0x3FF)] {
        let mut bench = Bench::with(wrong, mode, 5, [0x80, 0], [0, 0])?;
        bench.clocks(2);
        bench.word(OCR1B, top - 1)?;
        bench.store(TIFR1, ALL_FLAGS)?;
        bench.clocks(u32::from(top) - 2);
        held(bench.load(TIFR1)? & OCFB == 0, || {
            format!("mode {mode}: it matched on the way up")
        })?;
        bench.clocks(2);
        held(bench.load(TIFR1)? & OCFB != 0, || {
            format!("mode {mode}: it did not match on the way down")
        })?;
    }
    Ok(())
}

fn buffer_zero(wrong: Option<Wrong>) -> Result<(), String> {
    for mode in [8, 9] {
        let mut bench = Bench::with(wrong, mode, 5, [0x80, 0x80], [0, 0])?;
        bench.clocks(2);
        bench.word(OCR1B, 4)?;
        bench.store(TIFR1, ALL_FLAGS)?;
        bench.counts(&[3, 4, 5, 4, 3, 2, 1, 0], "the rest of the round")?;
        held(bench.load(TIFR1)? & OCFB == 0, || {
            format!("mode {mode}: it matched before 0")
        })?;
        bench.counts(&[1, 2, 3, 4, 5], "the next one")?;
        held(bench.load(TIFR1)? & OCFB != 0, || {
            format!("mode {mode}: it did not match after 0")
        })?;
    }
    Ok(())
}

/// The choice: it takes effect.
fn switch(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 5, 0, [0x80, 0x80], [0, 0])?;
    bench.clocks(2);
    bench.word(OCR1B, 4)?;
    bench.mode(0, [0, 0])?;
    bench.holds(OCR1B, 4, "the register")?;
    bench.clocks(3);
    bench.reads(TIFR1, OCFB, "in the same round")
}

fn icr_write(wrong: Option<Wrong>) -> Result<(), String> {
    for mode in [0, 1, 2, 3, 4, 5, 6, 7, 9, 11, 15] {
        let mut bench = Bench::with(wrong, mode, 0x1234, [0, 0], [0, 0])?;
        bench.word(ICR1, 0x5678)?;
        bench.holds(ICR1, 0x1234, "as before")?;
    }
    for mode in [8, 10, 12, 14] {
        let mut bench = Bench::with(wrong, mode, 0x1234, [0, 0], [0, 0])?;
        bench.word(ICR1, 0x5678)?;
        bench.holds(ICR1, 0x5678, "the new value")?;
    }
    Ok(())
}

fn icr_direct(wrong: Option<Wrong>) -> Result<(), String> {
    for (mode, after) in [(8, 2), (10, 2), (12, 0), (14, 0)] {
        let mut bench = Bench::with(wrong, mode, 9, [0x80, 0x80], [0, 0])?;
        bench.clocks(2);
        bench.word(ICR1, 3)?;
        bench.counts(&[3, after], "in the same round")?;
    }
    Ok(())
}

fn icr_flag(wrong: Option<Wrong>) -> Result<(), String> {
    for mode in [8, 10, 12, 14] {
        let mut bench = Bench::with(wrong, mode, 3, [0x80, 0x80], [0, 0])?;
        bench.clocks(3);
        held(bench.load(TIFR1)? & ICF == 0, || {
            format!("mode {mode}: at TOP")
        })?;
        bench.clocks(1);
        held(bench.load(TIFR1)? & ICF != 0, || {
            format!("mode {mode}: not after TOP")
        })?;
    }
    // Where TOP is something else, no flag of this kind comes.
    for mode in [4, 9, 11, 15] {
        let mut bench = Bench::with(wrong, mode, 3, [0x80, 0x80], [0, 0])?;
        bench.clocks(9);
        held(bench.load(TIFR1)? & ICF == 0, || {
            format!("mode {mode}: a flag of ICR1")
        })?;
    }
    Ok(())
}

fn plain_output(wrong: Option<Wrong>) -> Result<(), String> {
    for mode in [0, 4, 12] {
        // Two rounds, by a write to the counter.
        for (action, levels) in [(0, [0, 0]), (1, [1, 0]), (2, [0, 0]), (3, [1, 1])] {
            let mut bench = Bench::with(wrong, mode, 9, [9, 3], [0, action])?;
            for level in levels {
                bench.word(TCNT1, 2)?;
                bench.pulses(1, &[bench.block.outputs().to >> 1, level, level], "OC1B")?;
            }
        }
        // From a high level on.
        let mut bench = Bench::with(wrong, mode, 3, [3, 9], [3, 0])?;
        bench.pulses(0, &[0, 0, 0, 1], "OC1A is set")?;
        bench.mode(mode, [2, 0])?;
        bench.word(TCNT1, 2)?;
        bench.pulses(0, &[1, 0], "and cleared")?;
    }
    Ok(())
}

fn connect(wrong: Option<Wrong>) -> Result<(), String> {
    for mode in [0, 4, 12] {
        let mut bench = Bench::with(wrong, mode, 3, [3, 9], [3, 0])?;
        bench.clocks(4);
        bench.connects(0b01, "the first one")?;
        bench.mode(mode, [0, 1])?;
        bench.connects(0b10, "the second one")?;
        bench.mode(mode, [2, 3])?;
        bench.connects(0b11, "both")?;
        bench.levels(0b11, 0b01, "with the levels that they had")?;
        bench.mode(mode, [0, 0])?;
        bench.connects(0, "none")?;
    }
    for mode in [1, 2, 3, 5, 6, 7, 8, 9, 10, 11, 14, 15] {
        let bench = Bench::with(wrong, mode, 3, [3, 9], [2, 3])?;
        bench.connects(0b11, "with pulses")?;
        let bench = Bench::with(wrong, mode, 3, [3, 9], [0, 0])?;
        bench.connects(0, "with pulses for nobody")?;
    }
    Ok(())
}

fn force(wrong: Option<Wrong>) -> Result<(), String> {
    for mode in [0, 4, 12] {
        let mut bench = Bench::with(wrong, mode, 9, [9, 9], [1, 3])?;
        bench.clocks(5);
        bench.store(TCCR1C, 0x3F)?;
        bench.levels(0b11, 0, "no match is forced")?;
        bench.store(TCCR1C, 0x80)?;
        bench.levels(0b11, 0b01, "FOC1A toggles")?;
        bench.store(TCCR1C, 0xC0)?;
        bench.levels(0b11, 0b10, "both")?;
        bench.reads(TCCR1C, 0, "the bits read 0")?;
        bench.reads(TIFR1, 0, "no flag")?;
        bench.holds(TCNT1, 5, "the counter stays")?;
    }
    Ok(())
}

fn force_pulses(wrong: Option<Wrong>) -> Result<(), String> {
    for mode in [1, 2, 3, 5, 6, 7, 8, 9, 10, 11, 14, 15] {
        let mut bench = Bench::with(wrong, mode, 9, [9, 9], [3, 3])?;
        bench.store(TCCR1C, 0xC0)?;
        bench.levels(0b11, 0, "nothing happens")?;
    }
    Ok(())
}

fn fast_output(wrong: Option<Wrong>) -> Result<(), String> {
    for (action, high) in [(2, 1), (3, 0)] {
        let low = 1 - high;
        for mode in [14, 15] {
            let mut bench = Bench::with(wrong, mode, 4, [0, 1], [0, action])?;
            bench.clocks(4);
            bench.pulses(1, &[high, high, low, low, low, high, high, low], "OC1B")?;
        }
        for (mode, round) in [(5, 0x100), (6, 0x200), (7, 0x400)] {
            let mut bench = Bench::with(wrong, mode, 9, [2, 9], [action, 0])?;
            bench.clocks(round - 1);
            bench.pulses(0, &[high, high, high, low], "OC1A")?;
            bench.clocks(round - 4);
            bench.pulses(0, &[high, high, high, low], "OC1A again")?;
        }
    }
    Ok(())
}

fn fast_full(wrong: Option<Wrong>) -> Result<(), String> {
    for (action, high) in [(2, 1), (3, 0)] {
        for mode in [14, 15] {
            let mut bench = Bench::with(wrong, mode, 3, [3, 3], [action, action])?;
            bench.clocks(4);
            for which in 0..2 {
                bench.pulses(which, &[high; 9], "all the time")?;
            }
        }
    }
    Ok(())
}

fn phase_output(wrong: Option<Wrong>) -> Result<(), String> {
    for (action, high) in [(2, 1), (3, 0)] {
        let low = 1 - high;
        for mode in 8..=11 {
            let mut bench = Bench::with(wrong, mode, 4, [9, 2], [0, action])?;
            bench.clocks(5);
            // From 2, on the way down.
            let round = [low, high, high, high, high, low, low, low];
            bench.pulses(1, &round, "OC1B")?;
            bench.pulses(1, &round, "OC1B again")?;
        }
    }
    Ok(())
}

fn phase_ends(wrong: Option<Wrong>) -> Result<(), String> {
    for (action, high) in [(2, 1), (3, 0)] {
        for mode in 8..=11 {
            let mut bench = Bench::with(wrong, mode, 4, [4, 0], [action, action])?;
            bench.clocks(8);
            for _ in 0..20 {
                bench.clocks(1);
                bench.levels(0b11, high | (1 - high) << 1, "always high, and always low")?;
            }
        }
    }
    Ok(())
}

/// The choice: that of the way between its matches.
fn symmetry(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 11, 4, [0, 4], [0, 2])?;
    bench.clocks(8);
    bench.pulses(1, &[1; 3], "always high")?;
    bench.word(OCR1B, 1)?;
    bench.pulses(1, &[1, 0, 0, 0, 1, 1, 0], "TOP, 3, 2, 1, 0, 1, 2")
}

fn toggle(wrong: Option<Wrong>) -> Result<(), String> {
    for mode in [1, 2, 3, 5, 6, 7, 8, 9, 10, 11, 14, 15] {
        let bench = Bench::with(wrong, mode, 2, [2, 9], [1, 1])?;
        bench.connects(u8::from([9, 11, 14, 15].contains(&mode)), "OC1A alone")?;
    }
    for mode in [14, 15] {
        let mut bench = Bench::with(wrong, mode, 2, [2, 9], [1, 1])?;
        bench.pulses(
            0,
            &[0, 0, 1, 1, 1, 0, 0, 0, 1],
            "with each round of one slope",
        )?;
        bench.levels(0b10, 0, "and OC1B stays")?;
    }
    for mode in [9, 11] {
        let mut bench = Bench::with(wrong, mode, 2, [2, 9], [1, 1])?;
        bench.pulses(0, &[0, 0, 1, 1, 1, 1, 0], "and of two")?;
    }
    Ok(())
}

/// The choice: they go on.
fn above_top(wrong: Option<Wrong>) -> Result<(), String> {
    for mode in [8, 9, 10, 11, 15] {
        let mut bench = Bench::with(wrong, mode, 4, [9, 9], [0, 2])?;
        bench.clocks(8);
        bench.pulses(1, &[1; 20], "a value above TOP")?;
        bench.word(TCNT1, 0xFFFD)?;
        bench.store(TIFR1, ALL_FLAGS)?;
        bench.counts(&[0xFFFE, 0xFFFF, 0], "a counter above TOP")?;
        bench.reads(TIFR1, 0, "no flag")?;
        bench.counts(&[1, 2], "and round")?;
    }
    for mode in 8..=11 {
        let mut bench = Bench::with(wrong, mode, 4, [9, 9], [0, 0])?;
        bench.clocks(6);
        for above in [4, 6] {
            bench.word(TCNT1, above)?;
            bench.counts(&[above - 1, above - 2], "on the way down")?;
        }
    }
    Ok(())
}

/// The choice: it stays there.
fn top_zero(wrong: Option<Wrong>) -> Result<(), String> {
    for mode in 8..=11 {
        let mut bench = Bench::with(wrong, mode, 0, [0, 0], [2, 3])?;
        bench.counts(&[0, 0, 0], "TOP is 0")?;
        bench.levels(0b11, 0b01, "as at TOP")?;
    }
    Ok(())
}

fn capture(wrong: Option<Wrong>) -> Result<(), String> {
    for (edge, first) in [(RISE, true), (0, false)] {
        let mut bench = Bench::new(wrong);
        bench.input(!first);
        bench.cycles(9);
        bench.store(TCCR1B, edge)?;
        bench.store(TIFR1, ALL_FLAGS)?;
        for count in [0x1234, 0x5678] {
            bench.word(TCNT1, count)?;
            bench.input(first);
            bench.cycles(5);
            bench.holds(ICR1, count, "the edge captures")?;
            bench.reads(TIFR1, ICF, "its flag")?;
            bench.store(TIFR1, ICF)?;
            bench.word(TCNT1, 0x9999)?;
            bench.input(!first);
            bench.cycles(5);
            bench.holds(ICR1, count, "the other edge does not")?;
            bench.reads(TIFR1, 0, "no flag")?;
        }
    }
    Ok(())
}

fn capture_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(TCCR1B, RISE)?;
    bench.input(true);
    bench.cycles(2);
    bench.reads(TIFR1, 0, "after two cycles")?;
    bench.cycles(1);
    bench.reads(TIFR1, ICF, "after the third")
}

/// The choice: that of the cycle that ends with it.
fn capture_count(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(TCCR1B, RISE)?;
    bench.word(TCNT1, 0x100)?;
    bench.input(true);
    bench.clocks(3);
    bench.holds(TCNT1, 0x103, "the counter")?;
    bench.holds(ICR1, 0x102, "the capture")
}

fn noise(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(TCCR1B, RISE | CALM)?;
    for length in 1..4 {
        bench.input(true);
        bench.cycles(length);
        bench.input(false);
        bench.cycles(12);
        bench.reads(TIFR1, 0, "too short")?;
    }
    bench.input(true);
    bench.cycles(6);
    bench.reads(TIFR1, 0, "after six cycles")?;
    bench.cycles(1);
    bench.reads(TIFR1, ICF, "after the seventh")?;
    // Nor does a short gap end it.
    bench.store(TIFR1, ICF)?;
    bench.input(false);
    bench.cycles(3);
    bench.input(true);
    bench.cycles(12);
    bench.reads(TIFR1, 0, "a gap of three cycles")
}

/// The choice: it does not.
fn edge_change(wrong: Option<Wrong>) -> Result<(), String> {
    for level in [false, true] {
        let mut bench = Bench::new(wrong);
        bench.input(level);
        bench.cycles(12);
        bench.store(TIFR1, ALL_FLAGS)?;
        for control in [RISE, 0, CALM, CALM | RISE, RISE, 0] {
            bench.store(TCCR1B, control)?;
            bench.cycles(9);
            bench.reads(TIFR1, 0, "nothing is captured")?;
        }
    }
    Ok(())
}

fn capture_off(wrong: Option<Wrong>) -> Result<(), String> {
    for mode in [8, 10, 12, 14] {
        for edge in [0, RISE] {
            let mut bench = Bench::with(wrong, mode, 0x1234, [0, 0], [0, 0])?;
            bench.store(TCCR1B, mode >> 2 << 3 | edge)?;
            for level in [true, false, true, false] {
                bench.input(level);
                bench.cycles(9);
            }
            bench.reads(TIFR1, 0, "no capture")?;
            bench.holds(ICR1, 0x1234, "TOP stays")?;
        }
    }
    Ok(())
}

fn interrupt(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::flagged(wrong)?;
    for mask in 0..=0xFF {
        bench.store(TIMSK1, mask)?;
        bench.asks(mask & ALL_FLAGS, "all flags are set")?;
    }
    Ok(())
}

fn clear(wrong: Option<Wrong>) -> Result<(), String> {
    for bits in 0..=0xFF {
        let mut bench = Bench::flagged(wrong)?;
        bench.store(TIFR1, bits)?;
        bench.reads(TIFR1, ALL_FLAGS & !bits, "ones clear")?;
    }
    Ok(())
}

fn taken(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::flagged(wrong)?;
    for (interrupt, flags) in [
        (OCFA, TOV | OCFB | ICF),
        (ICF, TOV | OCFB),
        (OCFB, TOV),
        (TOV, 0),
    ] {
        bench.block.taken(interrupt);
        bench.reads(TIFR1, flags, "one goes")?;
    }
    Ok(())
}

/// The choice: it is set.
fn set_and_clear(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 0, 0, [5, 9], [0, 0])?;
    bench.clocks(5);
    bench.block.counts_in_stores = true;
    bench.store(TIFR1, ALL_FLAGS)?;
    bench.reads(TIFR1, OCFA, "the match comes in the same cycle")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 12, 9, [1, 2], [3, 3])?;
    bench.store(TIMSK1, ALL_FLAGS)?;
    bench.clocks(9);
    bench.levels(0b11, 0b11, "both are high")?;
    bench.block.reset();
    for at in [TIFR1, TIMSK1, TCCR1A, TCCR1B, TCCR1C] {
        bench.reads(at, 0, "after a reset")?;
    }
    for at in [OCR1A, OCR1B, TCNT1, ICR1] {
        bench.holds(at, 0, "after a reset")?;
    }
    bench.levels(0b11, 0, "the outputs")?;
    // An input that stands still is no edge.
    for level in [true, false] {
        bench.input(level);
        bench.cycles(12);
        bench.block.reset();
        bench.cycles(12);
        bench.reads(TIFR1, 0, "nothing is captured")?;
    }
    Ok(())
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/atmega328p-timer1-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}

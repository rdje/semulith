//! The contract checks of timer 2, realized (`MCU-AVR.2`).
//!
//! [`crate::contract`] says what a check is, [`crate::atmega328p_bus`] has the rules that all devices of the chip
//! share, and [`wrong`] has the timers that each break one of the contract's obligations.
//!
//! Where the data sheet leaves a point open, the examination holds the model to its own choice, which is not a
//! fact about the chip: the first line of each says so.
use super::{Source, ASSR, OCR2A, OCR2B, TCCR2A, TCCR2B, TCNT2, TIFR2, TIMSK2};
use crate::atmega328p_bus::tests::Fault;
use crate::atmega328p_bus::Registers;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};

mod wrong;
use wrong::{Bench, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-TIMER2-MAP-POS",
        obligation: "OB-TIMER2-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-TIMER2-MAP-NEG",
        obligation: "OB-TIMER2-MAP",
        evidence: Evidence::Refuses(map, Wrong::RegistersExchanged),
    },
    ContractCheck {
        id: "CHK-TIMER2-ONE-BIT-POS",
        obligation: "OB-TIMER2-ONE-BIT",
        evidence: Evidence::Keeps(one_bit),
    },
    ContractCheck {
        id: "CHK-TIMER2-ONE-BIT-NEG",
        obligation: "OB-TIMER2-ONE-BIT",
        evidence: Evidence::Refuses(one_bit, Wrong::Bus(Fault::SingleBitsWriteAll)),
    },
    ContractCheck {
        id: "CHK-TIMER2-ABSENT-BITS-POS",
        obligation: "OB-TIMER2-ABSENT-BITS",
        evidence: Evidence::Keeps(absent_bits),
    },
    ContractCheck {
        id: "CHK-TIMER2-ABSENT-BITS-NEG",
        obligation: "OB-TIMER2-ABSENT-BITS",
        evidence: Evidence::Refuses(absent_bits, Wrong::Bus(Fault::KeepsAbsentBits)),
    },
    ContractCheck {
        id: "CHK-TIMER2-READ-ONLY-POS",
        obligation: "OB-TIMER2-READ-ONLY",
        evidence: Evidence::Keeps(read_only),
    },
    ContractCheck {
        id: "CHK-TIMER2-READ-ONLY-NEG",
        obligation: "OB-TIMER2-READ-ONLY",
        evidence: Evidence::Refuses(read_only, Wrong::Bus(Fault::WritesWhatIsReadOnly)),
    },
    ContractCheck {
        id: "CHK-TIMER2-COUNT-POS",
        obligation: "OB-TIMER2-COUNT",
        evidence: Evidence::Keeps(count),
    },
    ContractCheck {
        id: "CHK-TIMER2-COUNT-NEG",
        obligation: "OB-TIMER2-COUNT",
        evidence: Evidence::Refuses(count, Wrong::HasThreeModes),
    },
    ContractCheck {
        id: "CHK-TIMER2-MATCHES-POS",
        obligation: "OB-TIMER2-MATCHES",
        evidence: Evidence::Keeps(matches),
    },
    ContractCheck {
        id: "CHK-TIMER2-MATCHES-NEG",
        obligation: "OB-TIMER2-MATCHES",
        evidence: Evidence::Refuses(matches, Wrong::ComparesWithOneMore),
    },
    ContractCheck {
        id: "CHK-TIMER2-OUTPUTS-POS",
        obligation: "OB-TIMER2-OUTPUTS",
        evidence: Evidence::Keeps(outputs),
    },
    ContractCheck {
        id: "CHK-TIMER2-OUTPUTS-NEG",
        obligation: "OB-TIMER2-OUTPUTS",
        evidence: Evidence::Refuses(outputs, Wrong::OutputsExchanged),
    },
    ContractCheck {
        id: "CHK-TIMER2-INTERRUPT-POS",
        obligation: "OB-TIMER2-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-TIMER2-INTERRUPT-NEG",
        obligation: "OB-TIMER2-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::TakingLeavesTheFlag),
    },
    ContractCheck {
        id: "CHK-TIMER2-AS-TIMER-0-POS",
        obligation: "OB-TIMER2-AS-TIMER-0",
        evidence: Evidence::Keeps(as_timer_0),
    },
    ContractCheck {
        id: "CHK-TIMER2-AS-TIMER-0-NEG",
        obligation: "OB-TIMER2-AS-TIMER-0",
        evidence: Evidence::Refuses(as_timer_0, Wrong::ReservedModesStop),
    },
    ContractCheck {
        id: "CHK-TIMER2-RATES-POS",
        obligation: "OB-TIMER2-RATES",
        evidence: Evidence::Keeps(rates),
    },
    ContractCheck {
        id: "CHK-TIMER2-RATES-NEG",
        obligation: "OB-TIMER2-RATES",
        evidence: Evidence::Refuses(rates, Wrong::RatesOfTimer0),
    },
    ContractCheck {
        id: "CHK-TIMER2-PHASE-POS",
        obligation: "OB-TIMER2-PHASE",
        evidence: Evidence::Keeps(phase),
    },
    ContractCheck {
        id: "CHK-TIMER2-PHASE-NEG",
        obligation: "OB-TIMER2-PHASE",
        evidence: Evidence::Refuses(phase, Wrong::BeginsHalfway),
    },
    ContractCheck {
        id: "CHK-TIMER2-SET-BACK-POS",
        obligation: "OB-TIMER2-SET-BACK",
        evidence: Evidence::Keeps(set_back),
    },
    ContractCheck {
        id: "CHK-TIMER2-SET-BACK-NEG",
        obligation: "OB-TIMER2-SET-BACK",
        evidence: Evidence::Refuses(set_back, Wrong::SetsNothingBack),
    },
    ContractCheck {
        id: "CHK-TIMER2-CRYSTAL-POS",
        obligation: "OB-TIMER2-CRYSTAL",
        evidence: Evidence::Keeps(crystal),
    },
    ContractCheck {
        id: "CHK-TIMER2-CRYSTAL-NEG",
        obligation: "OB-TIMER2-CRYSTAL",
        evidence: Evidence::Refuses(crystal, Wrong::CountsTheChipsClock),
    },
    ContractCheck {
        id: "CHK-TIMER2-SOURCE-POS",
        obligation: "OB-TIMER2-SOURCE",
        evidence: Evidence::Keeps(source),
    },
    ContractCheck {
        id: "CHK-TIMER2-SOURCE-NEG",
        obligation: "OB-TIMER2-SOURCE",
        evidence: Evidence::Refuses(source, Wrong::AlwaysACrystal),
    },
    ContractCheck {
        id: "CHK-TIMER2-CHANGE-POS",
        obligation: "OB-TIMER2-CHANGE",
        evidence: Evidence::Keeps(change),
    },
    ContractCheck {
        id: "CHK-TIMER2-CHANGE-NEG",
        obligation: "OB-TIMER2-CHANGE",
        evidence: Evidence::Refuses(change, Wrong::ChangeClears),
    },
    ContractCheck {
        id: "CHK-TIMER2-WAITS-POS",
        obligation: "OB-TIMER2-WAITS",
        evidence: Evidence::Keeps(waits),
    },
    ContractCheck {
        id: "CHK-TIMER2-WAITS-NEG",
        obligation: "OB-TIMER2-WAITS",
        evidence: Evidence::Refuses(waits, Wrong::LandsWithTheFirstEdge),
    },
    ContractCheck {
        id: "CHK-TIMER2-BUSY-POS",
        obligation: "OB-TIMER2-BUSY",
        evidence: Evidence::Keeps(busy),
    },
    ContractCheck {
        id: "CHK-TIMER2-BUSY-NEG",
        obligation: "OB-TIMER2-BUSY",
        evidence: Evidence::Refuses(busy, Wrong::IsNeverBusy),
    },
    ContractCheck {
        id: "CHK-TIMER2-BUSY-WRITE-POS",
        obligation: "OB-TIMER2-BUSY-WRITE",
        evidence: Evidence::Keeps(busy_write),
    },
    ContractCheck {
        id: "CHK-TIMER2-BUSY-WRITE-NEG",
        obligation: "OB-TIMER2-BUSY-WRITE",
        evidence: Evidence::Refuses(busy_write, Wrong::ForgetsTheSecond),
    },
    ContractCheck {
        id: "CHK-TIMER2-TOGETHER-POS",
        obligation: "OB-TIMER2-TOGETHER",
        evidence: Evidence::Keeps(together),
    },
    ContractCheck {
        id: "CHK-TIMER2-TOGETHER-NEG",
        obligation: "OB-TIMER2-TOGETHER",
        evidence: Evidence::Refuses(together, Wrong::LandByAddress),
    },
    ContractCheck {
        id: "CHK-TIMER2-READ-WAITING-POS",
        obligation: "OB-TIMER2-READ-WAITING",
        evidence: Evidence::Keeps(read_waiting),
    },
    ContractCheck {
        id: "CHK-TIMER2-READ-WAITING-NEG",
        obligation: "OB-TIMER2-READ-WAITING",
        evidence: Evidence::Refuses(read_waiting, Wrong::ReadsWhatIsInEffect),
    },
    ContractCheck {
        id: "CHK-TIMER2-NO-MATCH-POS",
        obligation: "OB-TIMER2-NO-MATCH",
        evidence: Evidence::Keeps(no_match),
    },
    ContractCheck {
        id: "CHK-TIMER2-NO-MATCH-NEG",
        obligation: "OB-TIMER2-NO-MATCH",
        evidence: Evidence::Refuses(no_match, Wrong::MatchesMeanwhile),
    },
    ContractCheck {
        id: "CHK-TIMER2-NO-MATCH-OTHER-POS",
        obligation: "OB-TIMER2-NO-MATCH-OTHER",
        evidence: Evidence::Keeps(no_match_other),
    },
    ContractCheck {
        id: "CHK-TIMER2-NO-MATCH-OTHER-NEG",
        obligation: "OB-TIMER2-NO-MATCH-OTHER",
        evidence: Evidence::Refuses(no_match_other, Wrong::OneStopsBoth),
    },
    ContractCheck {
        id: "CHK-TIMER2-FLAG-TIME-POS",
        obligation: "OB-TIMER2-FLAG-TIME",
        evidence: Evidence::Keeps(flag_time),
    },
    ContractCheck {
        id: "CHK-TIMER2-FLAG-TIME-NEG",
        obligation: "OB-TIMER2-FLAG-TIME",
        evidence: Evidence::Refuses(flag_time, Wrong::FlagsComeAtOnce),
    },
    ContractCheck {
        id: "CHK-TIMER2-OUTPUT-TIME-POS",
        obligation: "OB-TIMER2-OUTPUT-TIME",
        evidence: Evidence::Keeps(output_time),
    },
    ContractCheck {
        id: "CHK-TIMER2-OUTPUT-TIME-NEG",
        obligation: "OB-TIMER2-OUTPUT-TIME",
        evidence: Evidence::Refuses(output_time, Wrong::OutputsComeLater),
    },
    ContractCheck {
        id: "CHK-TIMER2-SET-BACK-TIME-POS",
        obligation: "OB-TIMER2-SET-BACK-TIME",
        evidence: Evidence::Keeps(set_back_time),
    },
    ContractCheck {
        id: "CHK-TIMER2-SET-BACK-TIME-NEG",
        obligation: "OB-TIMER2-SET-BACK-TIME",
        evidence: Evidence::Refuses(set_back_time, Wrong::SetsBackLater),
    },
    ContractCheck {
        id: "CHK-TIMER2-SLEEP-POS",
        obligation: "OB-TIMER2-SLEEP",
        evidence: Evidence::Keeps(sleep),
    },
    ContractCheck {
        id: "CHK-TIMER2-SLEEP-NEG",
        obligation: "OB-TIMER2-SLEEP",
        evidence: Evidence::Refuses(sleep, Wrong::NeverWakes),
    },
    ContractCheck {
        id: "CHK-TIMER2-WAKE-AGAIN-POS",
        obligation: "OB-TIMER2-WAKE-AGAIN",
        evidence: Evidence::Keeps(wake_again),
    },
    ContractCheck {
        id: "CHK-TIMER2-WAKE-AGAIN-NEG",
        obligation: "OB-TIMER2-WAKE-AGAIN",
        evidence: Evidence::Refuses(wake_again, Wrong::WakesOnce),
    },
    ContractCheck {
        id: "CHK-TIMER2-READ-AFTER-SLEEP-POS",
        obligation: "OB-TIMER2-READ-AFTER-SLEEP",
        evidence: Evidence::Keeps(read_after_sleep),
    },
    ContractCheck {
        id: "CHK-TIMER2-READ-AFTER-SLEEP-NEG",
        obligation: "OB-TIMER2-READ-AFTER-SLEEP",
        evidence: Evidence::Refuses(read_after_sleep, Wrong::ReadsTheCounterAtOnce),
    },
    ContractCheck {
        id: "CHK-TIMER2-RESET-POS",
        obligation: "OB-TIMER2-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-TIMER2-RESET-NEG",
        obligation: "OB-TIMER2-RESET",
        evidence: Evidence::Refuses(reset, Wrong::KeepsTheCrystal),
    },
];

/// The flags: the overflow, and the matches of the two compare registers.
const TOV: u8 = 1;
const OCFA: u8 = 1 << 1;
const OCFB: u8 = 1 << 2;
const ALL_FLAGS: u8 = TOV | OCFA | OCFB;
/// AS2, and EXCLK with it.
const CRYSTAL: u8 = 1 << 5;
const SIGNAL: u8 = 1 << 6 | CRYSTAL;

impl Bench {
    /// A timer in mode `mode` with these compare values and actions of the outputs. The counter is 0, no flag is set,
    /// and nothing is counted yet.
    fn with(
        wrong: Option<Wrong>,
        mode: u8,
        compare: [u8; 2],
        actions: [u8; 2],
    ) -> Result<Self, String> {
        let mut bench = Self::new(wrong);
        bench.store(OCR2A, compare[0])?;
        bench.store(OCR2B, compare[1])?;
        bench.store(TCCR2A, actions[0] << 6 | actions[1] << 4 | mode & 0b11)?;
        bench.store(TCCR2B, mode >> 2 << 3)?;
        Ok(bench)
    }

    /// The same on the crystal, with `rate` in effect.
    fn on_crystal(
        wrong: Option<Wrong>,
        mode: u8,
        compare: [u8; 2],
        rate: u8,
    ) -> Result<Self, String> {
        let mut bench = Self::with(wrong, mode, compare, [1, 1])?;
        bench.store(ASSR, CRYSTAL)?;
        bench.store(TCCR2B, mode >> 2 << 3 | rate)?;
        bench.edges(2);
        Ok(bench)
    }

    /// From now on the timer counts with every cycle of the chip.
    fn goes(&mut self, mode: u8) -> Result<(), String> {
        self.store(TCCR2B, mode >> 2 << 3 | 1)
    }

    fn cycles(&mut self, count: u32) {
        (0..count).for_each(|_| self.block.cycle(false));
    }

    /// Edges of the crystal while the chip is awake, with four cycles of the chip after each.
    fn edges(&mut self, count: u32) {
        for _ in 0..count {
            self.block.edge(true);
            self.cycles(4);
        }
    }

    fn counts(&mut self, values: &[u8], why: &str) -> Result<(), String> {
        for value in values {
            self.cycles(1);
            self.reads(TCNT2, *value, why)?;
        }
        Ok(())
    }

    fn levels(&self, wanted: u8, why: &str) -> Result<(), String> {
        let found = self.block.outputs().to;
        held(found == wanted, || {
            format!("{why}: the outputs are {found:#04b}, not {wanted:#04b}")
        })
    }

    fn wakes(&self, wanted: bool, why: &str) -> Result<(), String> {
        held(self.block.wakes() == wanted, || {
            format!("{why}: it wakes the chip or not, but {wanted} is right")
        })
    }

    /// All three flags.
    fn flagged(wrong: Option<Wrong>) -> Result<Self, String> {
        let mut bench = Self::with(wrong, 0, [255, 0], [0, 0])?;
        bench.goes(0)?;
        bench.cycles(256);
        bench.store(TCCR2B, 0)?;
        bench.reads(TIFR2, ALL_FLAGS, "all three")?;
        Ok(bench)
    }
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    for (at, value) in [
        (0x70, 0x05),
        (0xB0, 0xA2),
        (0xB1, 0x08),
        (0xB2, 0x5A),
        (0xB3, 0x5B),
        (0xB4, 0x34),
        (0xB6, 0x40),
    ] {
        bench.store(at, value)?;
        bench.reads(at, value, "what was written")?;
    }
    bench.goes(0)?;
    bench.cycles(3);
    bench.reads(0x37, 0b010, "the match of OCR2A")
}

fn one_bit(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::flagged(wrong)?;
    bench.set_bit(TIFR2, 1, true)?;
    bench.reads(TIFR2, TOV | OCFB, "SBI clears one flag")?;
    bench.set_bit(TIFR2, 0, false)?;
    bench.reads(TIFR2, TOV | OCFB, "CBI clears none")
}

fn absent_bits(wrong: Option<Wrong>) -> Result<(), String> {
    Bench::new(wrong).has_no_absent_bits()
}

fn read_only(wrong: Option<Wrong>) -> Result<(), String> {
    Bench::new(wrong).ignores_a_store_to_what_is_read_only()
}

fn count(wrong: Option<Wrong>) -> Result<(), String> {
    for (mode, round) in [
        (2, &[1, 2, 3, 0, 1][..]),
        (5, &[1, 2, 3, 2, 1, 0, 1]),
        (7, &[1, 2, 3, 0, 1]),
    ] {
        let mut bench = Bench::with(wrong, mode, [0, 0x80], [0, 0])?;
        // The new TOP takes effect at once or with the first clock.
        bench.store(OCR2A, 3)?;
        bench.goes(mode)?;
        bench.cycles(if mode == 2 { 0 } else { 1 });
        bench.store(TCNT2, 0)?;
        bench.counts(round, "to OCR2A")?;
    }
    for mode in [0, 1, 3] {
        let mut bench = Bench::with(wrong, mode, [3, 0x80], [0, 0])?;
        bench.goes(mode)?;
        bench.cycles(253);
        bench.store(TIFR2, ALL_FLAGS)?;
        let round: &[u8] = if mode == 1 {
            &[255, 254, 253]
        } else {
            &[255, 0, 1]
        };
        bench.counts(round, "to 255")?;
        let flags = if mode == 1 { 0 } else { TOV };
        held(bench.load(TIFR2)? & TOV == flags, || {
            format!("mode {mode}: the overflow")
        })?;
    }
    Ok(())
}

fn matches(wrong: Option<Wrong>) -> Result<(), String> {
    for (mode, is_direct) in [(0, true), (2, true), (1, false), (3, false)] {
        let mut bench = Bench::with(wrong, mode, [0x90, 0x80], [0, 0])?;
        bench.goes(mode)?;
        bench.cycles(2);
        bench.store(OCR2B, 6)?;
        bench.store(TIFR2, ALL_FLAGS)?;
        bench.counts(&[5, 6], "before")?;
        bench.reads(TIFR2, 0, "no match yet")?;
        bench.cycles(1);
        bench.reads(TIFR2, if is_direct { OCFB } else { 0 }, "at once or not")?;
    }
    Ok(())
}

fn outputs(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 0, [2, 4], [1, 3])?;
    bench.goes(0)?;
    bench.cycles(2);
    bench.levels(0, "before")?;
    bench.cycles(1);
    bench.levels(0b01, "OC2A toggles")?;
    bench.cycles(2);
    bench.levels(0b11, "OC2B is set")?;
    bench.store(TCCR2B, 0x80)?;
    bench.levels(0b10, "a forced match")?;
    let bench = Bench::with(wrong, 0, [2, 4], [0, 2])?;
    let pins = bench.block.outputs().pins;
    held(pins == 0b10, || format!("{pins:#04b} have their pins"))?;
    // A pulse at the first output: high at 0, 1 and 2.
    let mut bench = Bench::with(wrong, 3, [0, 0], [2, 0])?;
    bench.store(OCR2A, 2)?;
    bench.goes(3)?;
    bench.cycles(256);
    for level in [1, 1, 1, 0] {
        bench.levels(level, "OC2A")?;
        bench.cycles(1);
    }
    Ok(())
}

fn interrupt(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::flagged(wrong)?;
    for mask in 0..8 {
        bench.store(TIMSK2, mask)?;
        let found = bench.block.requests();
        held(found == mask, || {
            format!("{found:#05b} asks, not {mask:#05b}")
        })?;
    }
    bench.block.taken(OCFA);
    bench.reads(TIFR2, TOV | OCFB, "one was taken")?;
    bench.store(TIFR2, TOV)?;
    bench.reads(TIFR2, OCFB, "one was cleared")
}

/// The choice: they are the modes 0 and 2.
fn as_timer_0(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 6, [2, 0x80], [0, 0])?;
    bench.goes(6)?;
    bench.counts(&[1, 2, 0, 1], "mode 6")
}

fn rates(wrong: Option<Wrong>) -> Result<(), String> {
    for (rate, every) in [
        (1, 1),
        (2, 8),
        (3, 32),
        (4, 64),
        (5, 128),
        (6, 256),
        (7, 1024),
    ] {
        let mut bench = Bench::new(wrong);
        bench.store(TCCR2B, rate)?;
        bench.store(TCNT2, 0)?;
        bench.cycles(5 * every);
        bench.reads(TCNT2, 5, "five times as many cycles")?;
    }
    let mut bench = Bench::new(wrong);
    bench.cycles(3000);
    bench.reads(TCNT2, 0, "without a rate")
}

/// The choice: with the Nth cycle, and the store is one of them.
fn phase(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(TCCR2B, 2)?;
    bench.cycles(6);
    bench.reads(TCNT2, 0, "seven cycles")?;
    bench.cycles(1);
    bench.reads(TCNT2, 1, "eight cycles")
}

fn set_back(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(TCCR2B, 2)?;
    bench.cycles(5);
    bench.block.cycle(true);
    bench.cycles(7);
    bench.reads(TCNT2, 0, "it begins anew")?;
    bench.cycles(1);
    bench.reads(TCNT2, 1, "after eight cycles")
}

fn crystal(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::on_crystal(wrong, 0, [0x80, 0x80], 1)?;
    let before = bench.load(TCNT2)?;
    bench.cycles(50);
    bench.reads(TCNT2, before, "the clock of the chip")?;
    bench.edges(5);
    bench.reads(TCNT2, before + 5, "five edges")?;
    // Without AS2 the edges do nothing.
    let mut bench = Bench::with(wrong, 0, [0x80, 0x80], [0, 0])?;
    bench.goes(0)?;
    for _ in 0..5 {
        let was_set_back = bench.block.edge(true);
        held(!was_set_back, || "an edge without AS2".into())?;
    }
    bench.reads(TCNT2, 0, "edges that nobody asked for")
}

fn source(wrong: Option<Wrong>) -> Result<(), String> {
    for (status, wanted) in [
        (0, Source::Chip),
        (SIGNAL & !CRYSTAL, Source::Chip),
        (CRYSTAL, Source::Crystal),
        (SIGNAL, Source::Signal),
    ] {
        let mut bench = Bench::new(wrong);
        bench.store(ASSR, status)?;
        let found = bench.block.source();
        held(found == wanted, || {
            format!("{status:#x} is {found:?}, not {wanted:?}")
        })?;
    }
    Ok(())
}

/// The choice: they stay, and what waits takes effect.
fn change(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::with(wrong, 1, [0x12, 0x34], [2, 3])?;
    bench.store(TCNT2, 0x56)?;
    for status in [CRYSTAL, 0] {
        bench.store(ASSR, status)?;
        for (at, value) in [
            (OCR2A, 0x12),
            (OCR2B, 0x34),
            (TCNT2, 0x56),
            (TCCR2A, 0xB1),
            (TCCR2B, 0),
        ] {
            bench.reads(at, value, "after a change")?;
        }
    }
    bench.goes(1)?;
    bench.cycles(2);
    bench.store(ASSR, CRYSTAL)?;
    bench.reads(TCNT2, 0x59, "it counts in the cycle of the change")?;
    bench.store(OCR2A, 0x78)?;
    bench.store(ASSR, 0)?;
    bench.reads(ASSR, 0, "nothing waits")?;
    bench.reads(OCR2A, 0x78, "it has taken effect")
}

const WAITING: [(u16, u8, u8); 5] = [
    (TCCR2A, 0xA1, 1 << 1),
    (TCCR2B, 0x08, 1),
    (TCNT2, 0x55, 1 << 4),
    (OCR2A, 0x66, 1 << 3),
    (OCR2B, 0x77, 1 << 2),
];

fn waits(wrong: Option<Wrong>) -> Result<(), String> {
    // Each second store comes an edge later than the first one.
    for (at, data, _) in WAITING {
        for (other, value, _) in WAITING {
            if at == other {
                continue;
            }
            let mut bench = Bench::new(wrong);
            bench.store(ASSR, CRYSTAL)?;
            bench.store(at, data)?;
            bench.edges(1);
            bench.store(other, value)?;
            let effect = |bench: &Bench, at: u16| bench.block.timer.timer.clone().read(at).unwrap();
            held(effect(&bench, at) == 0, || {
                format!("{at:#x} after one edge")
            })?;
            bench.edges(1);
            held(effect(&bench, at) == data, || {
                format!("{at:#x} after two edges")
            })?;
            held(effect(&bench, other) == 0, || {
                format!("{other:#x} after one edge")
            })?;
            bench.edges(1);
            held(effect(&bench, other) == value, || {
                format!("{other:#x} after two edges")
            })?;
        }
    }
    Ok(())
}

fn busy(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    for (at, data, _) in WAITING {
        bench.store(at, data)?;
        bench.reads(ASSR, 0, "on the clock of the chip")?;
    }
    bench.store(ASSR, CRYSTAL)?;
    let mut all = CRYSTAL;
    for (at, data, bit) in WAITING {
        bench.store(at, data)?;
        all |= bit;
        bench.reads(ASSR, all, "one more waits")?;
    }
    bench.edges(1);
    bench.reads(ASSR, all, "after one edge")?;
    bench.edges(1);
    bench.reads(ASSR, CRYSTAL, "after two")
}

/// The choice: the second one replaces the first, and waits for two edges.
fn busy_write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(ASSR, CRYSTAL)?;
    bench.store(OCR2A, 0x11)?;
    bench.edges(1);
    bench.store(OCR2A, 0x22)?;
    bench.reads(OCR2A, 0x22, "what waits now")?;
    bench.edges(1);
    bench.reads(ASSR, CRYSTAL | 1 << 3, "one edge after it")?;
    bench.edges(1);
    bench.reads(ASSR, CRYSTAL, "two edges after it")?;
    bench.reads(OCR2A, 0x22, "the second value")
}

/// The choice: in the order in which they were written.
fn together(wrong: Option<Wrong>) -> Result<(), String> {
    // In mode 3 a new compare value waits for the next round, and in mode 0 it does not.
    let mut bench = Bench::on_crystal(wrong, 0, [0x80, 0x80], 1)?;
    bench.store(OCR2A, 9)?;
    bench.store(TCCR2A, 0b11)?;
    bench.edges(11);
    bench.reads(TIFR2, OCFA, "the compare value came first")?;
    let mut bench = Bench::on_crystal(wrong, 0, [0x80, 0x80], 1)?;
    bench.store(TCCR2A, 0b11)?;
    bench.store(OCR2A, 9)?;
    bench.edges(11);
    bench.reads(TIFR2, 0, "the mode came first")
}

fn read_waiting(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::new(wrong);
    bench.store(ASSR, CRYSTAL)?;
    for (at, data, _) in WAITING {
        bench.store(at, data)?;
        bench.reads(at, if at == TCNT2 { 0 } else { data }, "while it waits")?;
    }
    bench.store(TCCR2B, 0xC8)?;
    bench.reads(TCCR2B, 0x08, "the bits that force a match")
}

fn no_match(wrong: Option<Wrong>) -> Result<(), String> {
    for (at, wanted) in [
        (TCNT2, 0),
        (OCR2A, OCFB),
        (OCR2B, OCFA),
        (TCCR2A, OCFA | OCFB),
    ] {
        let mut bench = Bench::on_crystal(wrong, 0, [3, 3], 1)?;
        bench.edges(3);
        bench.reads(TCNT2, 3, "at the compare value")?;
        bench.store(at, 0x50)?;
        bench.edges(2);
        let found = bench.load(TIFR2)?;
        // Which of the others match is a rule of its own.
        held(found & !wanted == 0, || {
            format!("{found:#05b} matched while {at:#x} waited")
        })?;
        held(at != TCCR2A || found == wanted, || {
            format!("{found:#05b} matched, not both")
        })?;
    }
    Ok(())
}

/// The choice: it matches.
fn no_match_other(wrong: Option<Wrong>) -> Result<(), String> {
    for (at, wanted) in [(OCR2A, OCFB), (OCR2B, OCFA)] {
        let mut bench = Bench::on_crystal(wrong, 0, [3, 3], 1)?;
        bench.edges(3);
        bench.store(at, 0x50)?;
        bench.edges(2);
        bench.reads(TIFR2, wanted, "the other one")?;
    }
    Ok(())
}

fn flag_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::on_crystal(wrong, 0, [2, 0x80], 2)?;
    bench.edges(16);
    bench.reads(TCNT2, 2, "at the compare value")?;
    bench.edges(8);
    bench.reads(TCNT2, 3, "it has matched")?;
    bench.reads(TIFR2, 0, "nobody knows yet")?;
    while bench.load(TCNT2)? == 3 {
        bench.block.edge(true);
        held(bench.load(TIFR2)? == 0, || {
            "before the next clock of the timer".into()
        })?;
    }
    bench.cycles(2);
    bench.reads(TIFR2, 0, "after two cycles")?;
    bench.cycles(1);
    bench.reads(TIFR2, OCFA, "after three")
}

fn output_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::on_crystal(wrong, 0, [2, 0x80], 1)?;
    bench.edges(2);
    bench.levels(0, "before")?;
    bench.block.edge(true);
    bench.levels(0b01, "with the clock of the timer")
}

/// The choice: with the next one.
fn set_back_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::on_crystal(wrong, 0, [0x80, 0x80], 2)?;
    bench.edges(3);
    let before = bench.load(TCNT2)?;
    bench.block.cycle(true);
    bench.cycles(20);
    held(bench.block.edge(true), || {
        "the edge does not set it back".into()
    })?;
    held(!bench.block.edge(true), || {
        "the second edge does so again".into()
    })?;
    bench.edges(6);
    bench.reads(TCNT2, before, "seven edges after it")?;
    bench.edges(1);
    bench.reads(TCNT2, before + 1, "eight")
}

fn sleep(wrong: Option<Wrong>) -> Result<(), String> {
    for (mask, is_enabled) in [(OCFA, true), (OCFB | TOV, false)] {
        let mut bench = Bench::on_crystal(wrong, 0, [2, 0x80], 1)?;
        bench.store(TIMSK2, mask)?;
        bench.block.sleep();
        for _ in 0..3 {
            bench.block.edge(false);
            bench.wakes(false, "before the next clock")?;
        }
        bench.block.edge(false);
        bench.wakes(is_enabled, "with the next clock")?;
        bench.cycles(3);
        bench.reads(TIFR2, OCFA, "the program sees why")?;
        bench.block.edge(true);
        bench.wakes(false, "an edge later")?;
        bench.reads(TCNT2, 5, "it has counted on")?;
    }
    Ok(())
}

fn wake_again(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::on_crystal(wrong, 0, [2, 0x80], 1)?;
    bench.store(TIMSK2, OCFA)?;
    bench.edges(4);
    bench.reads(TIFR2, OCFA, "the first time")?;
    bench.block.taken(OCFA);
    bench.block.sleep();
    bench.wakes(true, "within the same cycle")?;
    bench.cycles(3);
    bench.reads(TIFR2, OCFA, "the second time")?;
    bench.block.taken(OCFA);
    bench.edges(1);
    bench.block.sleep();
    bench.wakes(false, "in the next cycle")?;
    bench.cycles(3);
    bench.reads(TIFR2, 0, "no third time")
}

fn read_after_sleep(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::on_crystal(wrong, 0, [0x80, 0x80], 1)?;
    bench.edges(1);
    for _ in 0..5 {
        bench.block.edge(false);
    }
    bench.cycles(9);
    bench.reads(TCNT2, 1, "as before")?;
    bench.block.edge(true);
    bench.reads(TCNT2, 7, "after an edge")
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut bench = Bench::on_crystal(wrong, 0, [1, 1], 1)?;
    bench.store(TIMSK2, ALL_FLAGS)?;
    bench.edges(4);
    bench.levels(0b11, "both are high")?;
    bench.store(OCR2A, 7)?;
    bench.block.reset();
    for at in [TIFR2, TIMSK2, TCCR2A, TCCR2B, TCNT2, OCR2A, OCR2B, ASSR] {
        bench.reads(at, 0, "after a reset")?;
    }
    bench.levels(0, "the outputs")?;
    let source = bench.block.source();
    held(source == Source::Chip, || format!("it runs on {source:?}"))
}

#[test]
fn every_check_of_the_contract_holds() {
    let contract =
        include_str!("../../../../profiles/atmega328p-timer2-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    run(CHECKS);
}

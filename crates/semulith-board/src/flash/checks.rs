//! The contract checks of the serial flash memory, realized (`MCU-FE310.3`, `MCU-RP2040.2`).
//!
//! [`crate::contract`] says what a check is, and [`wrong`] has the memories that each break one of the
//! contract's 44 obligations.
//!
//! Sixteen obligations record what the data sheet leaves open or to the type of the memory. Their
//! examinations hold the model to its own choice, which is not a fact about a memory on a board: the first
//! line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};

mod wrong;
use wrong::{Port, Wrong};

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-NOR-BEGIN-POS",
        obligation: "OB-NOR-BEGIN",
        evidence: Evidence::Keeps(begin),
    },
    ContractCheck {
        id: "CHK-NOR-BEGIN-NEG",
        obligation: "OB-NOR-BEGIN",
        evidence: Evidence::Refuses(begin, Wrong::GoesOnAfterTheRise),
    },
    ContractCheck {
        id: "CHK-NOR-RELEASED-POS",
        obligation: "OB-NOR-RELEASED",
        evidence: Evidence::Keeps(released),
    },
    ContractCheck {
        id: "CHK-NOR-RELEASED-NEG",
        obligation: "OB-NOR-RELEASED",
        evidence: Evidence::Refuses(released, Wrong::HearsWithoutItsPin),
    },
    ContractCheck {
        id: "CHK-NOR-MODES-POS",
        obligation: "OB-NOR-MODES",
        evidence: Evidence::Keeps(modes),
    },
    ContractCheck {
        id: "CHK-NOR-MODES-NEG",
        obligation: "OB-NOR-MODES",
        evidence: Evidence::Refuses(modes, Wrong::TakesOnlyModeZero),
    },
    ContractCheck {
        id: "CHK-NOR-MODES-OTHER-POS",
        obligation: "OB-NOR-MODES-OTHER",
        evidence: Evidence::Keeps(modes_other),
    },
    ContractCheck {
        id: "CHK-NOR-MODES-OTHER-NEG",
        obligation: "OB-NOR-MODES-OTHER",
        evidence: Evidence::Refuses(modes_other, Wrong::TakesEveryMode),
    },
    ContractCheck {
        id: "CHK-NOR-READ-POS",
        obligation: "OB-NOR-READ",
        evidence: Evidence::Keeps(read),
    },
    ContractCheck {
        id: "CHK-NOR-READ-NEG",
        obligation: "OB-NOR-READ",
        evidence: Evidence::Refuses(read, Wrong::LowestAddressByteFirst),
    },
    ContractCheck {
        id: "CHK-NOR-READ-ON-POS",
        obligation: "OB-NOR-READ-ON",
        evidence: Evidence::Keeps(read_on),
    },
    ContractCheck {
        id: "CHK-NOR-READ-ON-NEG",
        obligation: "OB-NOR-READ-ON",
        evidence: Evidence::Refuses(read_on, Wrong::StaysAtItsByte),
    },
    ContractCheck {
        id: "CHK-NOR-END-POS",
        obligation: "OB-NOR-END",
        evidence: Evidence::Keeps(end),
    },
    ContractCheck {
        id: "CHK-NOR-END-NEG",
        obligation: "OB-NOR-END",
        evidence: Evidence::Refuses(end, Wrong::OnesBehindTheEnd),
    },
    ContractCheck {
        id: "CHK-NOR-FAST-POS",
        obligation: "OB-NOR-FAST",
        evidence: Evidence::Keeps(fast),
    },
    ContractCheck {
        id: "CHK-NOR-FAST-NEG",
        obligation: "OB-NOR-FAST",
        evidence: Evidence::Refuses(fast, Wrong::FastWithoutAPause),
    },
    ContractCheck {
        id: "CHK-NOR-DUAL-POS",
        obligation: "OB-NOR-DUAL",
        evidence: Evidence::Keeps(dual),
    },
    ContractCheck {
        id: "CHK-NOR-DUAL-NEG",
        obligation: "OB-NOR-DUAL",
        evidence: Evidence::Refuses(dual, Wrong::DualOverOneLine),
    },
    ContractCheck {
        id: "CHK-NOR-QUAD-POS",
        obligation: "OB-NOR-QUAD",
        evidence: Evidence::Keeps(quad),
    },
    ContractCheck {
        id: "CHK-NOR-QUAD-NEG",
        obligation: "OB-NOR-QUAD",
        evidence: Evidence::Refuses(quad, Wrong::QuadOverTwoLines),
    },
    ContractCheck {
        id: "CHK-NOR-DUAL-ADDRESS-POS",
        obligation: "OB-NOR-DUAL-ADDRESS",
        evidence: Evidence::Keeps(dual_address),
    },
    ContractCheck {
        id: "CHK-NOR-DUAL-ADDRESS-NEG",
        obligation: "OB-NOR-DUAL-ADDRESS",
        evidence: Evidence::Refuses(dual_address, Wrong::DualAddressPausesLonger),
    },
    ContractCheck {
        id: "CHK-NOR-QUAD-ADDRESS-POS",
        obligation: "OB-NOR-QUAD-ADDRESS",
        evidence: Evidence::Keeps(quad_address),
    },
    ContractCheck {
        id: "CHK-NOR-QUAD-ADDRESS-NEG",
        obligation: "OB-NOR-QUAD-ADDRESS",
        evidence: Evidence::Refuses(quad_address, Wrong::QuadAddressPausesShorter),
    },
    ContractCheck {
        id: "CHK-NOR-MODE-BITS-POS",
        obligation: "OB-NOR-MODE-BITS",
        evidence: Evidence::Keeps(mode_bits),
    },
    ContractCheck {
        id: "CHK-NOR-MODE-BITS-NEG",
        obligation: "OB-NOR-MODE-BITS",
        evidence: Evidence::Refuses(mode_bits, Wrong::TakesOtherModeBits),
    },
    ContractCheck {
        id: "CHK-NOR-GO-ON-POS",
        obligation: "OB-NOR-GO-ON",
        evidence: Evidence::Keeps(go_on),
    },
    ContractCheck {
        id: "CHK-NOR-GO-ON-NEG",
        obligation: "OB-NOR-GO-ON",
        evidence: Evidence::Refuses(go_on, Wrong::AlwaysNeedsItsCommand),
    },
    ContractCheck {
        id: "CHK-NOR-GO-ON-END-POS",
        obligation: "OB-NOR-GO-ON-END",
        evidence: Evidence::Keeps(go_on_end),
    },
    ContractCheck {
        id: "CHK-NOR-GO-ON-END-NEG",
        obligation: "OB-NOR-GO-ON-END",
        evidence: Evidence::Refuses(go_on_end, Wrong::GoesOnForEver),
    },
    ContractCheck {
        id: "CHK-NOR-GO-ON-LEAVE-POS",
        obligation: "OB-NOR-GO-ON-LEAVE",
        evidence: Evidence::Keeps(go_on_leave),
    },
    ContractCheck {
        id: "CHK-NOR-GO-ON-LEAVE-NEG",
        obligation: "OB-NOR-GO-ON-LEAVE",
        evidence: Evidence::Refuses(go_on_leave, Wrong::TakesOnlyItsOwnFrames),
    },
    ContractCheck {
        id: "CHK-NOR-GO-ON-CUT-POS",
        obligation: "OB-NOR-GO-ON-CUT",
        evidence: Evidence::Keeps(go_on_cut),
    },
    ContractCheck {
        id: "CHK-NOR-GO-ON-CUT-NEG",
        obligation: "OB-NOR-GO-ON-CUT",
        evidence: Evidence::Refuses(go_on_cut, Wrong::EndsWithACutRead),
    },
    ContractCheck {
        id: "CHK-NOR-QUAD-ENABLE-POS",
        obligation: "OB-NOR-QUAD-ENABLE",
        evidence: Evidence::Keeps(quad_enable),
    },
    ContractCheck {
        id: "CHK-NOR-QUAD-ENABLE-NEG",
        obligation: "OB-NOR-QUAD-ENABLE",
        evidence: Evidence::Refuses(quad_enable, Wrong::QuadIsNotEnabled),
    },
    ContractCheck {
        id: "CHK-NOR-STATUS-2-POS",
        obligation: "OB-NOR-STATUS-2",
        evidence: Evidence::Keeps(status_2),
    },
    ContractCheck {
        id: "CHK-NOR-STATUS-2-NEG",
        obligation: "OB-NOR-STATUS-2",
        evidence: Evidence::Refuses(status_2, Wrong::HasNoQuadBit),
    },
    ContractCheck {
        id: "CHK-NOR-PAUSE-OTHER-POS",
        obligation: "OB-NOR-PAUSE-OTHER",
        evidence: Evidence::Keeps(pause_other),
    },
    ContractCheck {
        id: "CHK-NOR-PAUSE-OTHER-NEG",
        obligation: "OB-NOR-PAUSE-OTHER",
        evidence: Evidence::Refuses(pause_other, Wrong::CutsALongPause),
    },
    ContractCheck {
        id: "CHK-NOR-STATUS-POS",
        obligation: "OB-NOR-STATUS",
        evidence: Evidence::Keeps(status),
    },
    ContractCheck {
        id: "CHK-NOR-STATUS-NEG",
        obligation: "OB-NOR-STATUS",
        evidence: Evidence::Refuses(status, Wrong::StatusOnce),
    },
    ContractCheck {
        id: "CHK-NOR-PROTECTED-POS",
        obligation: "OB-NOR-PROTECTED",
        evidence: Evidence::Keeps(protected),
    },
    ContractCheck {
        id: "CHK-NOR-PROTECTED-NEG",
        obligation: "OB-NOR-PROTECTED",
        evidence: Evidence::Refuses(protected, Wrong::ProtectsItsLastBlock),
    },
    ContractCheck {
        id: "CHK-NOR-ENABLE-POS",
        obligation: "OB-NOR-ENABLE",
        evidence: Evidence::Keeps(enable),
    },
    ContractCheck {
        id: "CHK-NOR-ENABLE-NEG",
        obligation: "OB-NOR-ENABLE",
        evidence: Evidence::Refuses(enable, Wrong::EnableDoesNothing),
    },
    ContractCheck {
        id: "CHK-NOR-DISABLE-POS",
        obligation: "OB-NOR-DISABLE",
        evidence: Evidence::Keeps(disable),
    },
    ContractCheck {
        id: "CHK-NOR-DISABLE-NEG",
        obligation: "OB-NOR-DISABLE",
        evidence: Evidence::Refuses(disable, Wrong::DisableDoesNothing),
    },
    ContractCheck {
        id: "CHK-NOR-ENABLE-NEEDED-POS",
        obligation: "OB-NOR-ENABLE-NEEDED",
        evidence: Evidence::Keeps(enable_needed),
    },
    ContractCheck {
        id: "CHK-NOR-ENABLE-NEEDED-NEG",
        obligation: "OB-NOR-ENABLE-NEEDED",
        evidence: Evidence::Refuses(enable_needed, Wrong::WritesWithoutTheEnable),
    },
    ContractCheck {
        id: "CHK-NOR-ENABLE-USED-POS",
        obligation: "OB-NOR-ENABLE-USED",
        evidence: Evidence::Keeps(enable_used),
    },
    ContractCheck {
        id: "CHK-NOR-ENABLE-USED-NEG",
        obligation: "OB-NOR-ENABLE-USED",
        evidence: Evidence::Refuses(enable_used, Wrong::StaysEnabled),
    },
    ContractCheck {
        id: "CHK-NOR-PROGRAM-POS",
        obligation: "OB-NOR-PROGRAM",
        evidence: Evidence::Keeps(program),
    },
    ContractCheck {
        id: "CHK-NOR-PROGRAM-NEG",
        obligation: "OB-NOR-PROGRAM",
        evidence: Evidence::Refuses(program, Wrong::ProgramsOneByte),
    },
    ContractCheck {
        id: "CHK-NOR-PROGRAM-WRAP-POS",
        obligation: "OB-NOR-PROGRAM-WRAP",
        evidence: Evidence::Keeps(program_wrap),
    },
    ContractCheck {
        id: "CHK-NOR-PROGRAM-WRAP-NEG",
        obligation: "OB-NOR-PROGRAM-WRAP",
        evidence: Evidence::Refuses(program_wrap, Wrong::LeavesItsPage),
    },
    ContractCheck {
        id: "CHK-NOR-PROGRAM-OVER-POS",
        obligation: "OB-NOR-PROGRAM-OVER",
        evidence: Evidence::Keeps(program_over),
    },
    ContractCheck {
        id: "CHK-NOR-PROGRAM-OVER-NEG",
        obligation: "OB-NOR-PROGRAM-OVER",
        evidence: Evidence::Refuses(program_over, Wrong::ProgramsOnes),
    },
    ContractCheck {
        id: "CHK-NOR-PROGRAM-NOTHING-POS",
        obligation: "OB-NOR-PROGRAM-NOTHING",
        evidence: Evidence::Keeps(program_nothing),
    },
    ContractCheck {
        id: "CHK-NOR-PROGRAM-NOTHING-NEG",
        obligation: "OB-NOR-PROGRAM-NOTHING",
        evidence: Evidence::Refuses(program_nothing, Wrong::NothingUsesTheEnable),
    },
    ContractCheck {
        id: "CHK-NOR-ERASE-POS",
        obligation: "OB-NOR-ERASE",
        evidence: Evidence::Keeps(erase),
    },
    ContractCheck {
        id: "CHK-NOR-ERASE-NEG",
        obligation: "OB-NOR-ERASE",
        evidence: Evidence::Refuses(erase, Wrong::ErasesFromTheAddressOn),
    },
    ContractCheck {
        id: "CHK-NOR-ERASE-ALL-POS",
        obligation: "OB-NOR-ERASE-ALL",
        evidence: Evidence::Keeps(erase_all),
    },
    ContractCheck {
        id: "CHK-NOR-ERASE-ALL-NEG",
        obligation: "OB-NOR-ERASE-ALL",
        evidence: Evidence::Refuses(erase_all, Wrong::KnowsOneCodeForAll),
    },
    ContractCheck {
        id: "CHK-NOR-WHOLE-BYTES-POS",
        obligation: "OB-NOR-WHOLE-BYTES",
        evidence: Evidence::Keeps(whole_bytes),
    },
    ContractCheck {
        id: "CHK-NOR-WHOLE-BYTES-NEG",
        obligation: "OB-NOR-WHOLE-BYTES",
        evidence: Evidence::Refuses(whole_bytes, Wrong::TakesPartsOfAByte),
    },
    ContractCheck {
        id: "CHK-NOR-MORE-POS",
        obligation: "OB-NOR-MORE",
        evidence: Evidence::Keeps(more),
    },
    ContractCheck {
        id: "CHK-NOR-MORE-NEG",
        obligation: "OB-NOR-MORE",
        evidence: Evidence::Refuses(more, Wrong::IgnoresWhatFollows),
    },
    ContractCheck {
        id: "CHK-NOR-BUSY-POS",
        obligation: "OB-NOR-BUSY",
        evidence: Evidence::Keeps(busy),
    },
    ContractCheck {
        id: "CHK-NOR-BUSY-NEG",
        obligation: "OB-NOR-BUSY",
        evidence: Evidence::Refuses(busy, Wrong::AnswersWhileItWrites),
    },
    ContractCheck {
        id: "CHK-NOR-TIMES-POS",
        obligation: "OB-NOR-TIMES",
        evidence: Evidence::Keeps(times),
    },
    ContractCheck {
        id: "CHK-NOR-TIMES-NEG",
        obligation: "OB-NOR-TIMES",
        evidence: Evidence::Refuses(times, Wrong::WritesAtOnce),
    },
    ContractCheck {
        id: "CHK-NOR-RESET-POS",
        obligation: "OB-NOR-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-NOR-RESET-NEG",
        obligation: "OB-NOR-RESET",
        evidence: Evidence::Refuses(reset, Wrong::ResetKeepsTheEnable),
    },
    ContractCheck {
        id: "CHK-NOR-RESET-PAIR-POS",
        obligation: "OB-NOR-RESET-PAIR",
        evidence: Evidence::Keeps(reset_pair),
    },
    ContractCheck {
        id: "CHK-NOR-RESET-PAIR-NEG",
        obligation: "OB-NOR-RESET-PAIR",
        evidence: Evidence::Refuses(reset_pair, Wrong::ResetNeedsNoPair),
    },
    ContractCheck {
        id: "CHK-NOR-RESET-TIME-POS",
        obligation: "OB-NOR-RESET-TIME",
        evidence: Evidence::Keeps(reset_time),
    },
    ContractCheck {
        id: "CHK-NOR-RESET-TIME-NEG",
        obligation: "OB-NOR-RESET-TIME",
        evidence: Evidence::Refuses(reset_time, Wrong::IsReadyAfterTheReset),
    },
    ContractCheck {
        id: "CHK-NOR-RESET-BUSY-POS",
        obligation: "OB-NOR-RESET-BUSY",
        evidence: Evidence::Keeps(reset_busy),
    },
    ContractCheck {
        id: "CHK-NOR-RESET-BUSY-NEG",
        obligation: "OB-NOR-RESET-BUSY",
        evidence: Evidence::Refuses(reset_busy, Wrong::ResetEndsAWrite),
    },
    ContractCheck {
        id: "CHK-NOR-KEPT-POS",
        obligation: "OB-NOR-KEPT",
        evidence: Evidence::Keeps(kept),
    },
    ContractCheck {
        id: "CHK-NOR-KEPT-NEG",
        obligation: "OB-NOR-KEPT",
        evidence: Evidence::Refuses(kept, Wrong::ResetErases),
    },
    ContractCheck {
        id: "CHK-NOR-OTHER-POS",
        obligation: "OB-NOR-OTHER",
        evidence: Evidence::Keeps(other),
    },
    ContractCheck {
        id: "CHK-NOR-OTHER-NEG",
        obligation: "OB-NOR-OTHER",
        evidence: Evidence::Refuses(other, Wrong::SaysItIsAnotherMemory),
    },
    ContractCheck {
        id: "CHK-NOR-SIZE-POS",
        obligation: "OB-NOR-SIZE",
        evidence: Evidence::Keeps(size),
    },
    ContractCheck {
        id: "CHK-NOR-SIZE-NEG",
        obligation: "OB-NOR-SIZE",
        evidence: Evidence::Refuses(size, Wrong::HasTwoMegabytes),
    },
    ContractCheck {
        id: "CHK-NOR-NEW-POS",
        obligation: "OB-NOR-NEW",
        evidence: Evidence::Keeps(new),
    },
    ContractCheck {
        id: "CHK-NOR-NEW-NEG",
        obligation: "OB-NOR-NEW",
        evidence: Evidence::Refuses(new, Wrong::IsNewWithZeros),
    },
];

type Outcome = Result<(), String>;

/// Something to be found at 0x001000, and at the place that has its highest and lowest byte swapped.
const HERE: [u8; 4] = [0x10, 0x32, 0x54, 0x76];

fn over(lanes: u32, bytes: &[u8]) -> Vec<Frame> {
    let frame = |byte: &u8| Frame {
        mode: 0,
        lanes,
        bits: 8,
        sent: Some(*byte),
    };
    bytes.iter().map(frame).collect()
}

/// A read from its address on: the address, the mode bits, the pause, and one byte.
fn on(lanes: u32, at: u32, mode: u8) -> Vec<Frame> {
    let [_, high, middle, low] = at.to_be_bytes();
    let address = over(lanes, &[high, middle, low, mode]);
    let nothing = Frame {
        mode: 0,
        lanes,
        bits: 8,
        sent: None,
    };
    let clocks = if lanes == 4 { 4 } else { 0 };
    [address, pause(4, clocks), vec![nothing]].concat()
}

/// The clocks of a pause over so many lines, which nobody drives.
fn pause(lanes: u32, clocks: u32) -> Vec<Frame> {
    let frame = Frame {
        mode: 0,
        lanes,
        bits: lanes,
        sent: None,
    };
    vec![frame; clocks as usize]
}

/// A type of memory that can go on reading, and has the second status register.
const GOING: Part = Part {
    size: 2 << 20,
    goes_on: true,
    has_second_status: true,
};

impl Port {
    /// One of that type with [`HERE`] in it, whose first read had these mode bits, over two or four lines.
    fn going(wrong: Option<Wrong>, lanes: u32, mode: u8) -> Result<Self, String> {
        let mut port = Self::on(Flash::of(GOING), &[(0x1000, &HERE)], wrong);
        let code = over(1, &[if lanes == 2 { 0xBB } else { 0xEB }]);
        let first = [code, on(lanes, 0x1000, mode)].concat();
        port.gives(&first, &HERE[..1], "the first read")?;
        Ok(port)
    }

    /// The last frames of a command bring back `wanted`.
    fn gives(&mut self, frames: &[Frame], wanted: &[u8], what: &str) -> Outcome {
        let mut answers = self.say(frames);
        let came = answers.split_off(answers.len() - wanted.len());
        held(came == wanted, || {
            format!("{what}: {came:02x?}, not {wanted:02x?}")
        })
    }

    /// The next read needs no command, or it needs one.
    fn needs(&mut self, lanes: u32, a_command: bool) -> Outcome {
        if a_command {
            return self.has(0x1001, 0x32, "a read with its command");
        }
        self.gives(
            &on(lanes, 0x1002, 0xFF),
            &HERE[2..3],
            "a read without a command",
        )
    }

    /// A memory with [`HERE`] in it.
    fn with(wrong: Option<Wrong>) -> Self {
        Self::new(&[(0x1000, &HERE)], wrong)
    }

    /// One command, from the fall of the select pin to its rise.
    fn say(&mut self, frames: &[Frame]) -> Vec<u8> {
        self.select(false);
        let answers = frames.iter().map(|frame| self.transfer(*frame)).collect();
        self.select(true);
        answers
    }

    fn send(&mut self, bytes: &[u8]) {
        self.say(&over(1, bytes));
    }

    fn status(&mut self) -> u8 {
        self.say(&over(1, &[0x05, 0]))[1]
    }

    /// The byte at an address, as `03h` gives it.
    fn byte(&mut self, at: u32) -> u8 {
        let [_, high, middle, low] = at.to_be_bytes();
        self.say(&over(1, &[0x03, high, middle, low, 0]))[4]
    }

    /// Let so many microseconds pass.
    fn wait(&mut self, microseconds: u64) {
        for (hz, count) in [
            (100, microseconds / 10_000),
            (1_000_000, microseconds % 10_000),
        ] {
            for _ in 0..count {
                self.passes(hz);
            }
        }
    }

    /// Enable writing, give the command, and wait until any write is over.
    fn write(&mut self, bytes: &[u8]) {
        self.send(&[0x06]);
        self.send(bytes);
        self.wait(10_000_000);
    }

    fn has(&mut self, at: u32, wanted: u8, why: &str) -> Outcome {
        let there = self.byte(at);
        held(there == wanted, || {
            format!("{why}: {there:#x} at {at:#x}, not {wanted:#x}")
        })
    }

    fn shows(&mut self, wanted: u8, why: &str) -> Outcome {
        let status = self.status();
        held(status == wanted, || {
            format!("{why}: the status is {status:#x}, not {wanted:#x}")
        })
    }

    fn noted(&self, wanted: u64, why: &str) -> Outcome {
        let count = self.flash.notes().out_of_form;
        held(count == wanted, || {
            format!("{why}: {count} commands noted, not {wanted}")
        })
    }

    /// Hold a read of two bytes at 0x001001 to its form: the lines of the address and of what follows it.
    fn reads(&mut self, code: u8, address: u32, between: &[Frame], data: u32) -> Outcome {
        let mut frames = over(1, &[code]);
        frames.extend(over(address, &[0x00, 0x10, 0x01]));
        frames.extend(between);
        frames.extend(over(data, &[0, 0]));
        let answers = self.say(&frames);
        let (before, bytes) = answers.split_at(answers.len() - 2);
        held(
            bytes == [0x32, 0x54] && before.iter().all(|byte| *byte == 0xFF),
            || format!("{code:#x} gives {answers:x?}"),
        )
    }
}

fn begin(wrong: Option<Wrong>) -> Outcome {
    let mut port = Port::with(wrong);
    port.has(0x1000, 0x10, "a command")?;
    port.has(0x1001, 0x32, "the next command")
}

fn released(wrong: Option<Wrong>) -> Outcome {
    let mut port = Port::with(wrong);
    let answers: Vec<u8> = over(1, &[0x03, 0, 0x10, 0, 0])
        .into_iter()
        .map(|frame| port.transfer(frame))
        .collect();
    held(answers == [0xFF; 5], || {
        format!("without the pin: {answers:x?}")
    })
}

fn in_mode(port: &mut Port, mode: u32) -> u8 {
    let frames = over(1, &[0x03, 0, 0x10, 0, 0]).into_iter();
    port.say(
        &frames
            .map(|frame| Frame { mode, ..frame })
            .collect::<Vec<_>>(),
    )[4]
}

fn modes(wrong: Option<Wrong>) -> Outcome {
    let mut port = Port::with(wrong);
    let answers = [0, 3].map(|mode| in_mode(&mut port, mode));
    held(answers == [0x10; 2], || {
        format!("modes 0 and 3: {answers:x?}")
    })
}

/// The choice: nothing, and counted.
fn modes_other(wrong: Option<Wrong>) -> Outcome {
    let mut port = Port::with(wrong);
    let answers = [1, 2].map(|mode| in_mode(&mut port, mode));
    held(answers == [0xFF; 2], || {
        format!("modes 1 and 2: {answers:x?}")
    })?;
    port.noted(2, "modes 1 and 2")
}

fn read(wrong: Option<Wrong>) -> Outcome {
    let mut port = Port::new(&[(0x01_2305, &[0xA7]), (0x05_2301, &[0x5C])], wrong);
    port.has(0x01_2305, 0xA7, "three bytes of address")
}

fn read_on(wrong: Option<Wrong>) -> Outcome {
    let mut port = Port::with(wrong);
    let answers = port.say(&over(1, &[0x03, 0, 0x10, 0, 0, 0, 0, 0, 0]));
    held(answers[4..] == [0x10, 0x32, 0x54, 0x76, 0xFF], || {
        format!("{answers:x?}")
    })
}

/// The choice: from the start again.
fn end(wrong: Option<Wrong>) -> Outcome {
    let mut port = Port::new(&[(0, &[0xA7, 0xB8]), (SIZE - 1, &[0x5C])], wrong);
    let answers = port.say(&over(1, &[0x03, 0x3F, 0xFF, 0xFF, 0, 0, 0]));
    held(answers[4..] == [0x5C, 0xA7, 0xB8], || {
        format!("over the end: {answers:x?}")
    })?;
    port.has(0xC0_0001, 0xB8, "an address behind the end")
}

fn fast(wrong: Option<Wrong>) -> Outcome {
    Port::with(wrong).reads(0x0B, 1, &pause(1, 8), 1)
}

fn dual(wrong: Option<Wrong>) -> Outcome {
    Port::with(wrong).reads(0x3B, 1, &pause(1, 8), 2)
}

fn quad(wrong: Option<Wrong>) -> Outcome {
    Port::with(wrong).reads(0x6B, 1, &pause(1, 8), 4)
}

fn dual_address(wrong: Option<Wrong>) -> Outcome {
    Port::with(wrong).reads(0xBB, 2, &over(2, &[0xF0]), 2)
}

fn quad_address(wrong: Option<Wrong>) -> Outcome {
    let between = [over(4, &[0xF0]), pause(4, 4)].concat();
    Port::with(wrong).reads(0xEB, 4, &between, 4)
}

/// The choice: they are not looked at.
fn mode_bits(wrong: Option<Wrong>) -> Outcome {
    for lanes in [2, 4] {
        for mode in [0x00, 0x20, 0xA5, 0xAF, 0xE0] {
            Port::going(wrong, lanes, mode)?.needs(lanes, true)?;
        }
    }
    Ok(())
}

/// The choice: a parameter. The memory of the HiFive1 Rev B does not go on.
fn go_on(wrong: Option<Wrong>) -> Outcome {
    for lanes in [2, 4] {
        let mut port = Port::going(wrong, lanes, 0xA0)?;
        for (at, byte) in (0x1000..).zip(HERE) {
            port.gives(&on(lanes, at, 0xA0), &[byte], "a read without a command")?;
        }
        let mut port = Port::with(wrong);
        let code = over(1, &[if lanes == 2 { 0xBB } else { 0xEB }]);
        port.gives(
            &[code, on(lanes, 0x1000, 0xA0)].concat(),
            &HERE[..1],
            "a read",
        )?;
        port.needs(lanes, true)?;
    }
    Ok(())
}

fn go_on_end(wrong: Option<Wrong>) -> Outcome {
    for lanes in [2, 4] {
        for mode in [0xF0, 0xFF] {
            Port::going(wrong, lanes, mode)?.needs(lanes, true)?;
            let mut port = Port::going(wrong, lanes, 0xA0)?;
            port.gives(
                &on(lanes, 0x1003, mode),
                &HERE[3..],
                "the last one without a command",
            )?;
            port.needs(lanes, true)?;
        }
    }
    Ok(())
}

fn go_on_leave(wrong: Option<Wrong>) -> Outcome {
    for lanes in [2, 4] {
        // Every line is high, whether the host drives it or not.
        for high in [
            over(1, &[0xFF; 4]),
            over(2, &[0xFF; 8]),
            over(4, &[0xFF; 16]),
            pause(1, 32),
        ] {
            let mut port = Port::going(wrong, lanes, 0xA0)?;
            port.say(&high);
            port.send(&[0xFF; 2]);
            port.needs(lanes, true)?;
        }
    }
    Ok(())
}

/// The choice: nothing changes, and the next one needs no command either.
fn go_on_cut(wrong: Option<Wrong>) -> Outcome {
    for lanes in [2, 4] {
        for count in 0..4 {
            let mut port = Port::going(wrong, lanes, 0xA0)?;
            port.say(&on(lanes, 0x1000, 0xFF)[..count]);
            port.needs(lanes, false)?;
        }
    }
    Ok(())
}

/// The choice: a parameter. The memory of the HiFive1 Rev B has none, and does not know the command.
fn status_2(wrong: Option<Wrong>) -> Outcome {
    let mut port = Port::on(Flash::of(GOING), &[], wrong);
    for enable in [0x04, 0x06] {
        port.send(&[enable]);
        let status = port.say(&over(1, &[0x35, 0, 0]));
        held(status[1..] == [2, 2], || {
            format!("the second status is {status:02x?}")
        })?;
    }
    let mut port = Port::with(wrong);
    let status = port.say(&over(1, &[0x35, 0]))[1];
    held(status == 0xFF && port.flash.notes().unknown == 1, || {
        format!("there it is {status:#04x}")
    })
}

/// The choice: they work.
fn quad_enable(wrong: Option<Wrong>) -> Outcome {
    let mut port = Port::with(wrong);
    port.reads(0x6B, 1, &pause(1, 8), 4)?;
    port.reads(0xEB, 4, &[over(4, &[0xF0]), pause(4, 4)].concat(), 4)
}

/// The choice: nothing, and counted.
fn pause_other(wrong: Option<Wrong>) -> Outcome {
    let mut port = Port::with(wrong);
    for (count, (code, between, data)) in (1..).zip([
        // Eight clocks where four belong, seven and nine where eight do, and data over another number of lines.
        (0xBB, over(1, &[0xF0]), 2),
        (0x0B, pause(1, 7), 1),
        (0x3B, [pause(1, 7), pause(2, 1), over(1, &[0])].concat(), 1),
        (0x6B, pause(1, 8), 2),
    ]) {
        let address = if code == 0xBB { 2 } else { 1 };
        let gives = port.reads(code, address, &between, data);
        held(gives.is_err(), || format!("{code:#x} is answered"))?;
        port.noted(count, "another form")?;
    }
    Ok(())
}

fn status(wrong: Option<Wrong>) -> Outcome {
    let mut port = Port::with(wrong);
    port.send(&[0x06]);
    let ask = over(1, &[0x05, 0, 0, 0]);
    let answers = port.say(&ask);
    held(answers[1..] == [0b10; 3], || {
        format!("enabled: {answers:x?}")
    })?;
    port.send(&[0x20, 0, 0, 0]);
    let answers = port.say(&ask);
    held(answers[1..] == [0b11; 3], || {
        format!("in a write: {answers:x?}")
    })
}

fn protected(wrong: Option<Wrong>) -> Outcome {
    for block in 0..SIZE as u32 / 0x1_0000 {
        let at = block * 0x1_0000 + 0x1234;
        let [_, high, middle, low] = at.to_be_bytes();
        let mut port = Port::with(wrong);
        port.write(&[0x02, high, middle, low, 0x5A]);
        port.has(at, 0x5A, "written")?;
    }
    Ok(())
}

fn enable(wrong: Option<Wrong>) -> Outcome {
    let mut port = Port::with(wrong);
    port.shows(0, "at first")?;
    port.send(&[0x06]);
    port.shows(0b10, "after 06h")
}

fn disable(wrong: Option<Wrong>) -> Outcome {
    let mut port = Port::with(wrong);
    port.send(&[0x06]);
    port.send(&[0x04]);
    port.shows(0, "after 04h")?;
    port.send(&[0x02, 0, 0x10, 0, 0]);
    port.has(0x1000, 0x10, "after 04h")
}

fn enable_needed(wrong: Option<Wrong>) -> Outcome {
    let mut port = Port::with(wrong);
    for command in [
        &[0x02, 0, 0x10, 0, 0][..],
        &[0x20, 0, 0x10, 0],
        &[0x52, 0, 0x10, 0],
        &[0xD8, 0, 0x10, 0],
        &[0xC7],
        &[0x60],
    ] {
        port.send(command);
        port.wait(10_000_000);
        port.has(0x1000, 0x10, "not enabled")?;
    }
    let count = port.flash.notes().not_enabled;
    held(count == 6, || format!("{count} noted"))
}

fn enable_used(wrong: Option<Wrong>) -> Outcome {
    for command in [
        &[0x02, 0, 0, 0, 0][..],
        &[0x20, 0, 0, 0],
        &[0x52, 0, 0, 0],
        &[0xD8, 0, 0, 0],
        &[0xC7],
    ] {
        let mut port = Port::with(wrong);
        port.write(command);
        port.shows(0, "after a write")?;
        port.send(&[0x02, 0, 0x20, 0, 0]);
        port.wait(1_000);
        port.has(0x2000, 0xFF, "a second write")?;
    }
    Ok(())
}

fn program(wrong: Option<Wrong>) -> Outcome {
    let mut port = Port::with(wrong);
    let bytes: Vec<u8> = (0..=255).collect();
    port.write(&[&[0x02, 0, 0x20, 0], &bytes[..]].concat());
    for (at, byte) in (0x2000..).zip(&bytes) {
        port.has(at, *byte, "a whole page")?;
    }
    port.write(&[0x02, 0, 0x30, 0x80, 0xA7]);
    for (at, wanted) in [(0x307F, 0xFF), (0x3080, 0xA7), (0x3081, 0xFF)] {
        port.has(at, wanted, "one byte")?;
    }
    Ok(())
}

fn program_wrap(wrong: Option<Wrong>) -> Outcome {
    let mut port = Port::with(wrong);
    port.write(&[0x02, 0, 0x20, 0xFE, 1, 2, 3, 4]);
    for (at, wanted) in [
        (0x20FE, 1),
        (0x20FF, 2),
        (0x2000, 3),
        (0x2001, 4),
        (0x2002, 0xFF),
        (0x2100, 0xFF),
    ] {
        port.has(at, wanted, "over the end of a page")?;
    }
    let mut long = vec![0x02, 0, 0x30, 0, 0, 0];
    long.extend([0x11; 254]);
    long.extend([0xF3, 0xF4]);
    port.write(&long);
    for (at, wanted) in [
        (0x3000, 0xF3),
        (0x3001, 0xF4),
        (0x3002, 0x11),
        (0x30FF, 0x11),
        (0x3100, 0xFF),
    ] {
        port.has(at, wanted, "258 bytes")?;
    }
    Ok(())
}

/// The choice: ones become zeros, and zeros stay.
fn program_over(wrong: Option<Wrong>) -> Outcome {
    let mut port = Port::with(wrong);
    for (byte, wanted) in [(0xF5, 0xF5), (0x3C, 0x34), (0xFF, 0x34)] {
        port.write(&[0x02, 0, 0x20, 0, byte]);
        port.has(0x2000, wanted, "programmed again")?;
    }
    Ok(())
}

/// The choice: nothing, and writing stays enabled.
fn program_nothing(wrong: Option<Wrong>) -> Outcome {
    let mut port = Port::with(wrong);
    port.send(&[0x06]);
    port.send(&[0x02, 0, 0x10, 0]);
    port.shows(0b10, "without data")?;
    port.has(0x1000, 0x10, "without data")
}

fn erase(wrong: Option<Wrong>) -> Outcome {
    for (code, size) in [(0x20, 0x1000), (0x52, 0x8000), (0xD8, 0x1_0000)] {
        let mut port = Port::new(&[(0, &[0; 0x4_0000])], wrong);
        port.write(&[code, 0x01, 0x9A, 0xBC]);
        let from = 0x1_9ABC / size * size;
        for (at, wanted) in [
            (from - 1, 0),
            (from, 0xFF),
            (from + size - 1, 0xFF),
            (from + size, 0),
        ] {
            port.has(at, wanted, "a block")?;
        }
    }
    Ok(())
}

fn erase_all(wrong: Option<Wrong>) -> Outcome {
    for code in [0xC7, 0x60] {
        let mut port = Port::new(&[(0x1000, &HERE), (SIZE - 1, &[0])], wrong);
        port.write(&[code]);
        port.has(0x1000, 0xFF, "everything")?;
        port.has(SIZE as u32 - 1, 0xFF, "everything")?;
    }
    Ok(())
}

fn whole_bytes(wrong: Option<Wrong>) -> Outcome {
    for command in [&[0x02, 0, 0x10, 0, 0][..], &[0x20, 0, 0x10, 0], &[0xC7]] {
        let mut port = Port::with(wrong);
        port.send(&[0x06]);
        let mut frames = over(1, command);
        frames.last_mut().unwrap().bits = 7;
        port.say(&frames);
        port.wait(10_000_000);
        port.has(0x1000, 0x10, "a part of a byte")?;
    }
    Ok(())
}

/// The choice: nothing, and counted.
fn more(wrong: Option<Wrong>) -> Outcome {
    let mut port = Port::with(wrong);
    port.send(&[0x06, 0]);
    port.shows(0, "06h and a byte")?;
    for command in [&[0x20, 0, 0x10, 0, 0][..], &[0xC7, 0]] {
        port.write(command);
        port.has(0x1000, 0x10, "an erase and a byte")?;
    }
    port.noted(3, "a byte more")
}

fn busy(wrong: Option<Wrong>) -> Outcome {
    let mut port = Port::with(wrong);
    port.send(&[0x06]);
    port.send(&[0x20, 0, 0x20, 0]);
    port.shows(0b11, "in a write")?;
    port.has(0x1000, 0xFF, "a read is ignored")?;
    port.send(&[0x04]);
    port.shows(0b11, "04h is ignored")?;
    let count = port.flash.notes().too_early;
    held(count == 2, || format!("{count} noted"))?;
    port.wait(45_000);
    port.shows(0, "after the write")?;
    port.has(0x1000, 0x10, "after the write")
}

/// The choice: the typical times, and a quarter of the last one for a quarter of the size.
fn times(wrong: Option<Wrong>) -> Outcome {
    for (command, microseconds) in [
        (&[0x02, 0, 0x20, 0, 0][..], 400),
        (&[0x20, 0, 0x20, 0], 45_000),
        (&[0x52, 0, 0x20, 0], 120_000),
        (&[0xD8, 0, 0x20, 0], 150_000),
        (&[0xC7], 10_000_000),
    ] {
        let mut port = Port::with(wrong);
        port.send(&[0x06]);
        port.send(command);
        port.wait(microseconds - 1);
        port.shows(0b11, "a microsecond before")?;
        port.wait(1);
        port.shows(0, "in time")?;
    }
    Ok(())
}

fn reset(wrong: Option<Wrong>) -> Outcome {
    let mut port = Port::with(wrong);
    for command in [0x06, 0x66, 0x99] {
        port.send(&[command]);
    }
    port.wait(30);
    port.shows(0, "after a reset")
}

fn reset_pair(wrong: Option<Wrong>) -> Outcome {
    let mut port = Port::with(wrong);
    for commands in [&[0x06, 0x99][..], &[0x06, 0x66, 0x06, 0x99]] {
        for command in commands {
            port.send(&[*command]);
        }
        port.shows(0b10, "no pair")?;
    }
    Ok(())
}

fn reset_time(wrong: Option<Wrong>) -> Outcome {
    let mut port = Port::with(wrong);
    port.send(&[0x66]);
    port.send(&[0x99]);
    port.wait(29);
    port.has(0x1000, 0xFF, "during a reset")?;
    port.shows(0xFF, "during a reset")?;
    port.wait(1);
    port.has(0x1000, 0x10, "after a reset")
}

/// The choice: it is ignored.
fn reset_busy(wrong: Option<Wrong>) -> Outcome {
    let mut port = Port::with(wrong);
    port.send(&[0x06]);
    port.send(&[0x20, 0, 0x10, 0]);
    port.send(&[0x66]);
    port.send(&[0x99]);
    port.wait(44_999);
    port.shows(0b11, "the write goes on")
}

fn kept(wrong: Option<Wrong>) -> Outcome {
    let mut port = Port::with(wrong);
    port.send(&[0x66]);
    port.send(&[0x99]);
    port.wait(30);
    port.has(0x1000, 0x10, "after a reset")
}

/// The choice: no answer, and counted.
fn other(wrong: Option<Wrong>) -> Outcome {
    let mut port = Port::with(wrong);
    for (count, code) in (1..).zip([0x9F, 0x90, 0xAB, 0x5A, 0x35, 0x15, 0x4B]) {
        let answers = port.say(&over(1, &[code, 0, 0, 0, 0, 0, 0]));
        held(answers == [0xFF; 7], || format!("{code:#x}: {answers:x?}"))?;
        let notes = port.flash.notes();
        held(
            notes.unknown == count && notes.last_unknown == Some(code),
            || format!("{notes:?}"),
        )?;
    }
    Ok(())
}

/// The choice: 4 MiB.
fn size(wrong: Option<Wrong>) -> Outcome {
    let mut port = Port::new(
        &[(0x10_0007, &[1]), (0x20_0007, &[2]), (0x30_0007, &[3])],
        wrong,
    );
    for (at, wanted) in [
        (0x10_0007, 1),
        (0x20_0007, 2),
        (0x30_0007, 3),
        (0x40_0007, 0xFF),
    ] {
        port.has(at, wanted, "a place of its own")?;
    }
    held(port.flash.bytes().len() == 4 << 20, || {
        "another size".to_owned()
    })
}

/// The choice: it is erased.
fn new(wrong: Option<Wrong>) -> Outcome {
    let mut port = Port::new(&[], wrong);
    [0, 0x1000, SIZE as u32 - 1]
        .into_iter()
        .try_for_each(|at| port.has(at, 0xFF, "a new memory"))
}

#[test]
fn every_declared_check_is_realized() {
    let contract = include_str!("../../../../profiles/spi-nor-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
}

#[test]
fn the_model_keeps_each_obligation_and_each_wrong_memory_breaks_one() {
    run(CHECKS);
}

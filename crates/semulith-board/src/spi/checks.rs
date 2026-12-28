//! The contract checks of the serial interface, realized (`MCU-FE310.2`).
//!
//! [`crate::contract`] says what a check is, and [`wrong`] has the blocks that each break one of the
//! contract's 54 obligations.
//!
//! Twenty obligations record what the manual leaves open. Their examinations hold the model to its own choice,
//! which is not a fact about the chip: the first line of each says so.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use AccessWidth::{B, D, H, W};

mod wrong;
use wrong::{Port, Wrong};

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
        evidence: Evidence::Refuses(map, Wrong::RegistersReversed),
    },
    ContractCheck {
        id: "CHK-SPI-ACCESS-OTHER-POS",
        obligation: "OB-SPI-ACCESS-OTHER",
        evidence: Evidence::Keeps(access_other),
    },
    ContractCheck {
        id: "CHK-SPI-ACCESS-OTHER-NEG",
        obligation: "OB-SPI-ACCESS-OTHER",
        evidence: Evidence::Refuses(access_other, Wrong::AnswersBytes),
    },
    ContractCheck {
        id: "CHK-SPI-RESERVED-POS",
        obligation: "OB-SPI-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-SPI-RESERVED-NEG",
        obligation: "OB-SPI-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::OnesInTheGaps),
    },
    ContractCheck {
        id: "CHK-SPI-RESERVED-BITS-POS",
        obligation: "OB-SPI-RESERVED-BITS",
        evidence: Evidence::Keeps(reserved_bits),
    },
    ContractCheck {
        id: "CHK-SPI-RESERVED-BITS-NEG",
        obligation: "OB-SPI-RESERVED-BITS",
        evidence: Evidence::Refuses(reserved_bits, Wrong::KeepsReservedBits),
    },
    ContractCheck {
        id: "CHK-SPI-INSTANCES-POS",
        obligation: "OB-SPI-INSTANCES",
        evidence: Evidence::Keeps(instances),
    },
    ContractCheck {
        id: "CHK-SPI-INSTANCES-NEG",
        obligation: "OB-SPI-INSTANCES",
        evidence: Evidence::Refuses(instances, Wrong::EveryBlockHasAFlash),
    },
    ContractCheck {
        id: "CHK-SPI-RESET-POS",
        obligation: "OB-SPI-RESET",
        evidence: Evidence::Keeps(reset),
    },
    ContractCheck {
        id: "CHK-SPI-RESET-NEG",
        obligation: "OB-SPI-RESET",
        evidence: Evidence::Refuses(reset, Wrong::ResetsTheDivisorToZero),
    },
    ContractCheck {
        id: "CHK-SPI-QUEUES-RESET-POS",
        obligation: "OB-SPI-QUEUES-RESET",
        evidence: Evidence::Keeps(queues_reset),
    },
    ContractCheck {
        id: "CHK-SPI-QUEUES-RESET-NEG",
        obligation: "OB-SPI-QUEUES-RESET",
        evidence: Evidence::Refuses(queues_reset, Wrong::ResetKeepsTheQueues),
    },
    ContractCheck {
        id: "CHK-SPI-DEPTH-POS",
        obligation: "OB-SPI-DEPTH",
        evidence: Evidence::Keeps(depth),
    },
    ContractCheck {
        id: "CHK-SPI-DEPTH-NEG",
        obligation: "OB-SPI-DEPTH",
        evidence: Evidence::Refuses(depth, Wrong::HoldsOneMore),
    },
    ContractCheck {
        id: "CHK-SPI-SCKDIV-POS",
        obligation: "OB-SPI-SCKDIV",
        evidence: Evidence::Keeps(sckdiv),
    },
    ContractCheck {
        id: "CHK-SPI-SCKDIV-NEG",
        obligation: "OB-SPI-SCKDIV",
        evidence: Evidence::Refuses(sckdiv, Wrong::DividesByTheValue),
    },
    ContractCheck {
        id: "CHK-SPI-SCKMODE-POS",
        obligation: "OB-SPI-SCKMODE",
        evidence: Evidence::Keeps(sckmode),
    },
    ContractCheck {
        id: "CHK-SPI-SCKMODE-NEG",
        obligation: "OB-SPI-SCKMODE",
        evidence: Evidence::Refuses(sckmode, Wrong::ModeIsLost),
    },
    ContractCheck {
        id: "CHK-SPI-CSDEF-POS",
        obligation: "OB-SPI-CSDEF",
        evidence: Evidence::Keeps(csdef),
    },
    ContractCheck {
        id: "CHK-SPI-CSDEF-NEG",
        obligation: "OB-SPI-CSDEF",
        evidence: Evidence::Refuses(csdef, Wrong::RestsHighAlways),
    },
    ContractCheck {
        id: "CHK-SPI-CSID-POS",
        obligation: "OB-SPI-CSID",
        evidence: Evidence::Keeps(csid),
    },
    ContractCheck {
        id: "CHK-SPI-CSID-NEG",
        obligation: "OB-SPI-CSID",
        evidence: Evidence::Refuses(csid, Wrong::AlwaysTheFirstPin),
    },
    ContractCheck {
        id: "CHK-SPI-CS-AUTO-POS",
        obligation: "OB-SPI-CS-AUTO",
        evidence: Evidence::Keeps(cs_auto),
    },
    ContractCheck {
        id: "CHK-SPI-CS-AUTO-NEG",
        obligation: "OB-SPI-CS-AUTO",
        evidence: Evidence::Refuses(cs_auto, Wrong::AutoHolds),
    },
    ContractCheck {
        id: "CHK-SPI-CS-HOLD-POS",
        obligation: "OB-SPI-CS-HOLD",
        evidence: Evidence::Keeps(cs_hold),
    },
    ContractCheck {
        id: "CHK-SPI-CS-HOLD-NEG",
        obligation: "OB-SPI-CS-HOLD",
        evidence: Evidence::Refuses(cs_hold, Wrong::HoldIsAuto),
    },
    ContractCheck {
        id: "CHK-SPI-CS-HOLD-END-POS",
        obligation: "OB-SPI-CS-HOLD-END",
        evidence: Evidence::Keeps(cs_hold_end),
    },
    ContractCheck {
        id: "CHK-SPI-CS-HOLD-END-NEG",
        obligation: "OB-SPI-CS-HOLD-END",
        evidence: Evidence::Refuses(cs_hold_end, Wrong::HoldsWhenTheNumberChanges),
    },
    ContractCheck {
        id: "CHK-SPI-HOLD-RELEASE-POS",
        obligation: "OB-SPI-HOLD-RELEASE",
        evidence: Evidence::Keeps(hold_release),
    },
    ContractCheck {
        id: "CHK-SPI-HOLD-RELEASE-NEG",
        obligation: "OB-SPI-HOLD-RELEASE",
        evidence: Evidence::Refuses(hold_release, Wrong::ReleasesLate),
    },
    ContractCheck {
        id: "CHK-SPI-CS-OFF-POS",
        obligation: "OB-SPI-CS-OFF",
        evidence: Evidence::Keeps(cs_off),
    },
    ContractCheck {
        id: "CHK-SPI-CS-OFF-NEG",
        obligation: "OB-SPI-CS-OFF",
        evidence: Evidence::Refuses(cs_off, Wrong::OffIsAuto),
    },
    ContractCheck {
        id: "CHK-SPI-CSSCK-POS",
        obligation: "OB-SPI-CSSCK",
        evidence: Evidence::Keeps(cssck),
    },
    ContractCheck {
        id: "CHK-SPI-CSSCK-NEG",
        obligation: "OB-SPI-CSSCK",
        evidence: Evidence::Refuses(cssck, Wrong::NoDelayBefore),
    },
    ContractCheck {
        id: "CHK-SPI-SCKCS-POS",
        obligation: "OB-SPI-SCKCS",
        evidence: Evidence::Keeps(sckcs),
    },
    ContractCheck {
        id: "CHK-SPI-SCKCS-NEG",
        obligation: "OB-SPI-SCKCS",
        evidence: Evidence::Refuses(sckcs, Wrong::NoDelayAfter),
    },
    ContractCheck {
        id: "CHK-SPI-INTERCS-POS",
        obligation: "OB-SPI-INTERCS",
        evidence: Evidence::Keeps(intercs),
    },
    ContractCheck {
        id: "CHK-SPI-INTERCS-NEG",
        obligation: "OB-SPI-INTERCS",
        evidence: Evidence::Refuses(intercs, Wrong::NoPauseBetweenSelections),
    },
    ContractCheck {
        id: "CHK-SPI-INTERXFR-POS",
        obligation: "OB-SPI-INTERXFR",
        evidence: Evidence::Keeps(interxfr),
    },
    ContractCheck {
        id: "CHK-SPI-INTERXFR-NEG",
        obligation: "OB-SPI-INTERXFR",
        evidence: Evidence::Refuses(interxfr, Wrong::NoPauseBetweenFrames),
    },
    ContractCheck {
        id: "CHK-SPI-FRAME-TIME-POS",
        obligation: "OB-SPI-FRAME-TIME",
        evidence: Evidence::Keeps(frame_time),
    },
    ContractCheck {
        id: "CHK-SPI-FRAME-TIME-NEG",
        obligation: "OB-SPI-FRAME-TIME",
        evidence: Evidence::Refuses(frame_time, Wrong::LeavesTheQueueAtTheEnd),
    },
    ContractCheck {
        id: "CHK-SPI-SAMPLING-POS",
        obligation: "OB-SPI-SAMPLING",
        evidence: Evidence::Keeps(sampling),
    },
    ContractCheck {
        id: "CHK-SPI-SAMPLING-NEG",
        obligation: "OB-SPI-SAMPLING",
        evidence: Evidence::Refuses(sampling, Wrong::SamplingIsLost),
    },
    ContractCheck {
        id: "CHK-SPI-PROTO-POS",
        obligation: "OB-SPI-PROTO",
        evidence: Evidence::Keeps(proto),
    },
    ContractCheck {
        id: "CHK-SPI-PROTO-NEG",
        obligation: "OB-SPI-PROTO",
        evidence: Evidence::Refuses(proto, Wrong::OneLineAlways),
    },
    ContractCheck {
        id: "CHK-SPI-LEN-POS",
        obligation: "OB-SPI-LEN",
        evidence: Evidence::Keeps(len),
    },
    ContractCheck {
        id: "CHK-SPI-LEN-NEG",
        obligation: "OB-SPI-LEN",
        evidence: Evidence::Refuses(len, Wrong::EightBitsAlways),
    },
    ContractCheck {
        id: "CHK-SPI-ENDIAN-POS",
        obligation: "OB-SPI-ENDIAN",
        evidence: Evidence::Keeps(endian),
    },
    ContractCheck {
        id: "CHK-SPI-ENDIAN-NEG",
        obligation: "OB-SPI-ENDIAN",
        evidence: Evidence::Refuses(endian, Wrong::HighestFirstAlways),
    },
    ContractCheck {
        id: "CHK-SPI-ALIGNMENT-POS",
        obligation: "OB-SPI-ALIGNMENT",
        evidence: Evidence::Keeps(alignment),
    },
    ContractCheck {
        id: "CHK-SPI-ALIGNMENT-NEG",
        obligation: "OB-SPI-ALIGNMENT",
        evidence: Evidence::Refuses(alignment, Wrong::LowerEndAlways),
    },
    ContractCheck {
        id: "CHK-SPI-DIR-POS",
        obligation: "OB-SPI-DIR",
        evidence: Evidence::Keeps(dir),
    },
    ContractCheck {
        id: "CHK-SPI-DIR-NEG",
        obligation: "OB-SPI-DIR",
        evidence: Evidence::Refuses(dir, Wrong::TransmitsAndReceives),
    },
    ContractCheck {
        id: "CHK-SPI-VALUES-POS",
        obligation: "OB-SPI-VALUES",
        evidence: Evidence::Keeps(values),
    },
    ContractCheck {
        id: "CHK-SPI-VALUES-NEG",
        obligation: "OB-SPI-VALUES",
        evidence: Evidence::Refuses(values, Wrong::ThreeIsFourLines),
    },
    ContractCheck {
        id: "CHK-SPI-LANES-POS",
        obligation: "OB-SPI-LANES",
        evidence: Evidence::Keeps(line_order),
    },
    ContractCheck {
        id: "CHK-SPI-LANES-NEG",
        obligation: "OB-SPI-LANES",
        evidence: Evidence::Refuses(line_order, Wrong::DropsAShortPeriod),
    },
    ContractCheck {
        id: "CHK-SPI-TXDATA-POS",
        obligation: "OB-SPI-TXDATA",
        evidence: Evidence::Keeps(txdata),
    },
    ContractCheck {
        id: "CHK-SPI-TXDATA-NEG",
        obligation: "OB-SPI-TXDATA",
        evidence: Evidence::Refuses(txdata, Wrong::TxdataReadsBack),
    },
    ContractCheck {
        id: "CHK-SPI-TXDATA-FULL-POS",
        obligation: "OB-SPI-TXDATA-FULL",
        evidence: Evidence::Keeps(txdata_full),
    },
    ContractCheck {
        id: "CHK-SPI-TXDATA-FULL-NEG",
        obligation: "OB-SPI-TXDATA-FULL",
        evidence: Evidence::Refuses(txdata_full, Wrong::OverwritesWhenFull),
    },
    ContractCheck {
        id: "CHK-SPI-RXDATA-POS",
        obligation: "OB-SPI-RXDATA",
        evidence: Evidence::Keeps(rxdata),
    },
    ContractCheck {
        id: "CHK-SPI-RXDATA-NEG",
        obligation: "OB-SPI-RXDATA",
        evidence: Evidence::Refuses(rxdata, Wrong::RxdataStays),
    },
    ContractCheck {
        id: "CHK-SPI-RXDATA-EMPTY-POS",
        obligation: "OB-SPI-RXDATA-EMPTY",
        evidence: Evidence::Keeps(rxdata_empty),
    },
    ContractCheck {
        id: "CHK-SPI-RXDATA-EMPTY-NEG",
        obligation: "OB-SPI-RXDATA-EMPTY",
        evidence: Evidence::Refuses(rxdata_empty, Wrong::RepeatsTheLastAnswer),
    },
    ContractCheck {
        id: "CHK-SPI-RXDATA-WRITE-POS",
        obligation: "OB-SPI-RXDATA-WRITE",
        evidence: Evidence::Keeps(rxdata_write),
    },
    ContractCheck {
        id: "CHK-SPI-RXDATA-WRITE-NEG",
        obligation: "OB-SPI-RXDATA-WRITE",
        evidence: Evidence::Refuses(rxdata_write, Wrong::RxdataTakesWrites),
    },
    ContractCheck {
        id: "CHK-SPI-RX-FULL-POS",
        obligation: "OB-SPI-RX-FULL",
        evidence: Evidence::Keeps(rx_full),
    },
    ContractCheck {
        id: "CHK-SPI-RX-FULL-NEG",
        obligation: "OB-SPI-RX-FULL",
        evidence: Evidence::Refuses(rx_full, Wrong::LosesTheOldest),
    },
    ContractCheck {
        id: "CHK-SPI-TXWM-POS",
        obligation: "OB-SPI-TXWM",
        evidence: Evidence::Keeps(txwm),
    },
    ContractCheck {
        id: "CHK-SPI-TXWM-NEG",
        obligation: "OB-SPI-TXWM",
        evidence: Evidence::Refuses(txwm, Wrong::TxwmAtTheMark),
    },
    ContractCheck {
        id: "CHK-SPI-RXWM-POS",
        obligation: "OB-SPI-RXWM",
        evidence: Evidence::Keeps(rxwm),
    },
    ContractCheck {
        id: "CHK-SPI-RXWM-NEG",
        obligation: "OB-SPI-RXWM",
        evidence: Evidence::Refuses(rxwm, Wrong::RxwmAtTheMark),
    },
    ContractCheck {
        id: "CHK-SPI-WATERMARK-EQUAL-POS",
        obligation: "OB-SPI-WATERMARK-EQUAL",
        evidence: Evidence::Keeps(watermark_equal),
    },
    ContractCheck {
        id: "CHK-SPI-WATERMARK-EQUAL-NEG",
        obligation: "OB-SPI-WATERMARK-EQUAL",
        evidence: Evidence::Refuses(watermark_equal, Wrong::StaysRaisedAtTheMark),
    },
    ContractCheck {
        id: "CHK-SPI-INTERRUPT-POS",
        obligation: "OB-SPI-INTERRUPT",
        evidence: Evidence::Keeps(interrupt),
    },
    ContractCheck {
        id: "CHK-SPI-INTERRUPT-NEG",
        obligation: "OB-SPI-INTERRUPT",
        evidence: Evidence::Refuses(interrupt, Wrong::InterruptsWithoutLeave),
    },
    ContractCheck {
        id: "CHK-SPI-INTERLOCK-POS",
        obligation: "OB-SPI-INTERLOCK",
        evidence: Evidence::Keeps(interlock),
    },
    ContractCheck {
        id: "CHK-SPI-INTERLOCK-NEG",
        obligation: "OB-SPI-INTERLOCK",
        evidence: Evidence::Refuses(interlock, Wrong::ChangesAtOnce),
    },
    ContractCheck {
        id: "CHK-SPI-INTERLOCK-READS-POS",
        obligation: "OB-SPI-INTERLOCK-READS",
        evidence: Evidence::Keeps(interlock_reads),
    },
    ContractCheck {
        id: "CHK-SPI-INTERLOCK-READS-NEG",
        obligation: "OB-SPI-INTERLOCK-READS",
        evidence: Evidence::Refuses(interlock_reads, Wrong::ReadsWhatIsInForce),
    },
    ContractCheck {
        id: "CHK-SPI-FLASH-OFF-POS",
        obligation: "OB-SPI-FLASH-OFF",
        evidence: Evidence::Keeps(flash_off),
    },
    ContractCheck {
        id: "CHK-SPI-FLASH-OFF-NEG",
        obligation: "OB-SPI-FLASH-OFF",
        evidence: Evidence::Refuses(flash_off, Wrong::WindowIsAlwaysOpen),
    },
    ContractCheck {
        id: "CHK-SPI-FLASH-COMMAND-POS",
        obligation: "OB-SPI-FLASH-COMMAND",
        evidence: Evidence::Keeps(flash_command),
    },
    ContractCheck {
        id: "CHK-SPI-FLASH-COMMAND-NEG",
        obligation: "OB-SPI-FLASH-COMMAND",
        evidence: Evidence::Refuses(flash_command, Wrong::AlwaysTheSameCommand),
    },
    ContractCheck {
        id: "CHK-SPI-FLASH-ADDRESS-POS",
        obligation: "OB-SPI-FLASH-ADDRESS",
        evidence: Evidence::Keeps(flash_address),
    },
    ContractCheck {
        id: "CHK-SPI-FLASH-ADDRESS-NEG",
        obligation: "OB-SPI-FLASH-ADDRESS",
        evidence: Evidence::Refuses(flash_address, Wrong::LowestByteFirst),
    },
    ContractCheck {
        id: "CHK-SPI-FLASH-DATA-POS",
        obligation: "OB-SPI-FLASH-DATA",
        evidence: Evidence::Keeps(flash_data),
    },
    ContractCheck {
        id: "CHK-SPI-FLASH-DATA-NEG",
        obligation: "OB-SPI-FLASH-DATA",
        evidence: Evidence::Refuses(flash_data, Wrong::HighestByteFirst),
    },
    ContractCheck {
        id: "CHK-SPI-FLASH-PAD-POS",
        obligation: "OB-SPI-FLASH-PAD",
        evidence: Evidence::Keeps(flash_pad),
    },
    ContractCheck {
        id: "CHK-SPI-FLASH-PAD-NEG",
        obligation: "OB-SPI-FLASH-PAD",
        evidence: Evidence::Refuses(flash_pad, Wrong::PadCodeIsLost),
    },
    ContractCheck {
        id: "CHK-SPI-FLASH-PAD-REST-POS",
        obligation: "OB-SPI-FLASH-PAD-REST",
        evidence: Evidence::Keeps(flash_pad_rest),
    },
    ContractCheck {
        id: "CHK-SPI-FLASH-PAD-REST-NEG",
        obligation: "OB-SPI-FLASH-PAD-REST",
        evidence: Evidence::Refuses(flash_pad_rest, Wrong::RepeatsThePadCode),
    },
    ContractCheck {
        id: "CHK-SPI-FLASH-SEQUENTIAL-POS",
        obligation: "OB-SPI-FLASH-SEQUENTIAL",
        evidence: Evidence::Keeps(flash_sequential),
    },
    ContractCheck {
        id: "CHK-SPI-FLASH-SEQUENTIAL-NEG",
        obligation: "OB-SPI-FLASH-SEQUENTIAL",
        evidence: Evidence::Refuses(flash_sequential, Wrong::CommandsEachTime),
    },
    ContractCheck {
        id: "CHK-SPI-FLASH-SEQUENTIAL-END-POS",
        obligation: "OB-SPI-FLASH-SEQUENTIAL-END",
        evidence: Evidence::Keeps(flash_sequential_end),
    },
    ContractCheck {
        id: "CHK-SPI-FLASH-SEQUENTIAL-END-NEG",
        obligation: "OB-SPI-FLASH-SEQUENTIAL-END",
        evidence: Evidence::Refuses(flash_sequential_end, Wrong::GoesOnAfterAChange),
    },
    ContractCheck {
        id: "CHK-SPI-FLASH-QUEUE-POS",
        obligation: "OB-SPI-FLASH-QUEUE",
        evidence: Evidence::Keeps(flash_queue),
    },
    ContractCheck {
        id: "CHK-SPI-FLASH-QUEUE-NEG",
        obligation: "OB-SPI-FLASH-QUEUE",
        evidence: Evidence::Refuses(flash_queue, Wrong::QueueRunsBesideTheFlash),
    },
    ContractCheck {
        id: "CHK-SPI-FLASH-SELECT-POS",
        obligation: "OB-SPI-FLASH-SELECT",
        evidence: Evidence::Keeps(flash_select),
    },
    ContractCheck {
        id: "CHK-SPI-FLASH-SELECT-NEG",
        obligation: "OB-SPI-FLASH-SELECT",
        evidence: Evidence::Refuses(flash_select, Wrong::OffStopsTheWindow),
    },
    ContractCheck {
        id: "CHK-SPI-FLASH-WIDTH-POS",
        obligation: "OB-SPI-FLASH-WIDTH",
        evidence: Evidence::Keeps(flash_width),
    },
    ContractCheck {
        id: "CHK-SPI-FLASH-WIDTH-NEG",
        obligation: "OB-SPI-FLASH-WIDTH",
        evidence: Evidence::Refuses(flash_width, Wrong::AnswersEightBytes),
    },
    ContractCheck {
        id: "CHK-SPI-FLASH-TIME-POS",
        obligation: "OB-SPI-FLASH-TIME",
        evidence: Evidence::Keeps(flash_time),
    },
    ContractCheck {
        id: "CHK-SPI-FLASH-TIME-NEG",
        obligation: "OB-SPI-FLASH-TIME",
        evidence: Evidence::Refuses(flash_time, Wrong::ReadsTakeTime),
    },
];

const ALL: u32 = u32::MAX;
/// The second instance of the chip, and the first.
pub(super) const PLAIN: Shape = Shape {
    selects: 4,
    flash: false,
    depth: 8,
};
pub(super) const FLASH: Shape = Shape {
    selects: 1,
    flash: true,
    depth: 8,
};
/// With a divisor of 0, a frame of 8 bits on one line: 3 cycles to the first edge, 15 to the last, and 2 to the
/// end of the selection.
const TO_ANSWER: u64 = 18;
const TO_END: u64 = 20;
const LONG: u64 = 10_000;
const EIGHT: u32 = 8 << 16;

impl Port {
    /// The second instance with the fastest clock and these settings.
    fn quick(settings: &[(u64, u32)], wrong: Option<Wrong>) -> Result<Self, String> {
        Self::with(PLAIN, settings, wrong)
    }

    fn with(shape: Shape, settings: &[(u64, u32)], wrong: Option<Wrong>) -> Result<Self, String> {
        let mut port = Self::new(shape, wrong);
        port.writes(SCKDIV, 0)?;
        port.sets(settings)?;
        Ok(port)
    }

    fn sets(&mut self, settings: &[(u64, u32)]) -> Result<(), String> {
        settings
            .iter()
            .try_for_each(|(offset, data)| self.writes(*offset, *data))
    }

    fn writes(&mut self, offset: u64, data: u32) -> Result<(), String> {
        self.store(offset, W, data.into())
            .map_err(|failure| format!("a store at {offset:#x} is refused: {failure:?}"))
    }

    /// Hold a load of 32 bits to one answer.
    fn reads(&mut self, offset: u64, wanted: u32, why: &str) -> Result<(), String> {
        let answer = self.load(offset, W);
        held(answer == Ok(wanted.into()), || {
            format!("{why}: {offset:#x} is {answer:x?}, not {wanted:#x}")
        })
    }

    fn shows(&mut self, offset: u64, width: AccessWidth, wanted: u64) -> Result<(), String> {
        let answer = self.read(offset, width);
        held(answer == Ok(wanted), || {
            format!("{offset:#x} shows {answer:x?}, not {wanted:#x}")
        })
    }

    fn has_levels(&self, wanted: u32, why: &str) -> Result<(), String> {
        let levels = self.bench.levels;
        held(levels == wanted, || {
            format!("{why}: the pins are {levels:04b}, not {wanted:04b}")
        })
    }

    fn has_seen(&self, wanted: usize, why: &str) -> Result<(), String> {
        let count = self.bench.seen.len();
        held(count == wanted, || {
            format!("{why}: {count} frames, not {wanted}")
        })
    }

    /// Hold the next frame to the cycle in which it is over.
    fn is_over_after(&mut self, cycles: u64, why: &str) -> Result<(), String> {
        let count = self.bench.seen.len();
        self.advance(cycles - 1);
        self.has_seen(count, why)?;
        self.advance(1);
        self.has_seen(count + 1, why)
    }

    /// Hold the pins to the cycle in which they get other levels.
    fn moves_after(&mut self, cycles: u64, from: u32, to: u32, why: &str) -> Result<(), String> {
        self.advance(cycles - 1);
        self.has_levels(from, why)?;
        self.advance(1);
        self.has_levels(to, why)
    }

    /// The lines, the bits and what was sent, of each frame.
    fn talk(&self, wanted: &[(u32, u32, Option<u8>)]) -> Result<(), String> {
        let seen: Vec<_> = self
            .bench
            .seen
            .iter()
            .map(|(_, f)| (f.lanes, f.bits, f.sent))
            .collect();
        held(seen == wanted, || {
            format!("{seen:x?} went over the lines, not {wanted:x?}")
        })
    }

    fn answers(&mut self, answers: &[u8]) {
        self.bench.answers.extend(answers);
    }
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let values = [
        (SCKDIV, 5),
        (SCKMODE, 1),
        (CSID, 2),
        (CSDEF, 7),
        (CSMODE, 3),
        (DELAY0, 0x0002_0003),
        (DELAY1, 0x0004_0005),
        (EXTRADEL, 6),
        (SAMPLEDEL, 8),
        (FMT, 0x0007_0001),
        (TXMARK, 4),
        (RXMARK, 6),
        (IE, 2),
    ];
    let mut port = Port::new(PLAIN, wrong);
    port.sets(&values)?;
    for (offset, wanted) in values {
        port.reads(offset, wanted, "each register for itself")?;
    }
    port.reads(IP, 1, "no frame, and a mark of 4")?;
    let mut port = Port::new(FLASH, wrong);
    port.sets(&[(FFMT, 0x0012_0003), (FCTRL, 0)])?;
    port.reads(FFMT, 0x0012_0003, "each register for itself")?;
    port.reads(FCTRL, 0, "each register for itself")
}

/// The choice: refused, by the reason.
fn access_other(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(PLAIN, wrong);
    for (offset, width, failure) in [
        (TXMARK, B, Failure::AccessFault),
        (TXMARK, H, Failure::AccessFault),
        (TXMARK, D, Failure::AccessFault),
        (TXMARK + 2, W, Failure::Misaligned),
        (TXMARK + 1, H, Failure::Misaligned),
    ] {
        let (loaded, stored) = (port.load(offset, width), port.store(offset, width, 1));
        held(loaded == Err(failure) && stored == Err(failure), || {
            format!("{width:?} at {offset:#x}: {loaded:x?}, {stored:?}")
        })?;
    }
    port.reads(TXMARK, 0, "nothing was written")
}

/// The choice: 0, nothing kept, and counted.
fn reserved(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(FLASH, wrong);
    let gaps = [
        0x08, 0x0C, 0x1C, 0x20, 0x24, 0x30, 0x34, 0x44, 0x58, 0x5C, 0x68, 0x6C, 0x78, 0xFFC,
    ];
    for (round, offset) in gaps.into_iter().enumerate() {
        port.writes(offset, ALL)?;
        port.reads(offset, 0, "there is no register")?;
        let count = port.off_map();
        held(count == 2 * round as u64 + 2, || format!("{count} noted"))?;
    }
    Ok(())
}

/// The choice: they read 0 and keep nothing.
fn reserved_bits(wrong: Option<Wrong>) -> Result<(), String> {
    for (shape, csid, csdef) in [(PLAIN, 3, 0xF), (FLASH, 0, 1)] {
        let mut port = Port::new(shape, wrong);
        for (offset, there) in [
            (SCKDIV, 0xFFF),
            (SCKMODE, 3),
            (CSID, csid),
            (CSDEF, csdef),
            (CSMODE, 3),
            (DELAY0, 0x00FF_00FF),
            (DELAY1, 0x00FF_00FF),
            (EXTRADEL, 0xFFF),
            (SAMPLEDEL, 0x1F),
            (FMT, 0x000F_000F),
            (TXMARK, 7),
            (RXMARK, 7),
            (IE, 3),
        ] {
            port.writes(offset, ALL)?;
            port.reads(offset, there, "the fields alone")?;
        }
    }
    let mut port = Port::new(FLASH, wrong);
    port.sets(&[(FCTRL, ALL), (FFMT, ALL)])?;
    port.reads(FCTRL, 1, "the field alone")?;
    port.reads(FFMT, 0xFFFF_3FFF, "the fields alone")
}

fn instances(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(PLAIN, wrong);
    for offset in [FCTRL, FFMT] {
        port.writes(offset, ALL)?;
        port.reads(offset, 0, "no flash, no register")?;
    }
    held(port.off_map() == 4, || "there is something".into())?;
    let window = port.read(0, W);
    held(window == Err(Failure::AccessFault), || {
        format!("a window without a flash: {window:x?}")
    })?;
    port.reads(CSDEF, 0xF, "four pins")?;
    let mut port = Port::new(FLASH, wrong);
    port.reads(CSDEF, 1, "one pin")?;
    held(port.read(0, W).is_ok(), || "no window".into())
}

fn reset(wrong: Option<Wrong>) -> Result<(), String> {
    for (shape, csdef, fmt, flash) in [(PLAIN, 0xF, EIGHT, 0), (FLASH, 1, EIGHT | 8, 1)] {
        let mut port = Port::new(shape, wrong);
        for round in 0..2 {
            for (offset, wanted) in [
                (SCKDIV, 3),
                (SCKMODE, 0),
                (CSID, 0),
                (CSDEF, csdef),
                (CSMODE, 0),
                (DELAY0, 0x0001_0001),
                (DELAY1, 1),
                (EXTRADEL, 0),
                (SAMPLEDEL, 0),
                (FMT, fmt),
                (TXMARK, flash),
                (RXMARK, 0),
                (FCTRL, flash),
                (FFMT, 0x0003_0007 * flash),
                (IE, 0),
            ] {
                port.reads(offset, wanted, &format!("reset {round}"))?;
                port.writes(offset, !wanted)?;
            }
            port.reset();
        }
    }
    Ok(())
}

/// The choice: empty.
fn queues_reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::quick(&[(TXDATA, 1)], wrong)?;
    port.advance(LONG);
    port.sets(&[(TXDATA, 2), (TXDATA, 3)])?;
    port.reset();
    port.reads(RXDATA, FULL_OR_EMPTY, "no answer is left")?;
    port.advance(LONG);
    port.has_seen(1, "no frame is left")
}

/// The choice: as many as the block is made for.
fn depth(wrong: Option<Wrong>) -> Result<(), String> {
    for depth in [1, 3, 8] {
        let mut port = Port::new(Shape { depth, ..PLAIN }, wrong);
        for _ in 0..depth {
            port.reads(TXDATA, 0, "there is room")?;
            port.writes(TXDATA, 1)?;
        }
        port.reads(TXDATA, FULL_OR_EMPTY, "full")?;
    }
    Ok(())
}

fn sckdiv(wrong: Option<Wrong>) -> Result<(), String> {
    for sckdiv in [0, 1, 4, 0xFFF] {
        let mut port = Port::quick(&[(SCKDIV, sckdiv), (TXDATA, 0)], wrong)?;
        port.is_over_after(TO_ANSWER * (u64::from(sckdiv) + 1), "18 halves of a period")?;
    }
    Ok(())
}

fn sckmode(wrong: Option<Wrong>) -> Result<(), String> {
    for sckmode in 0..4 {
        let mut port = Port::quick(&[(SCKMODE, sckmode), (TXDATA, 0)], wrong)?;
        port.advance(LONG);
        let mode = port.bench.seen[0].1.mode;
        held(mode == sckmode, || {
            format!("a frame of mode {mode}, not {sckmode}")
        })?;
    }
    Ok(())
}

fn csdef(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::quick(&[(CSDEF, 0b0110)], wrong)?;
    port.advance(1);
    port.has_levels(0b0110, "at rest")?;
    port.writes(TXDATA, 0)?;
    port.advance(1);
    port.has_levels(0b0111, "the first pin is asserted by a 1")
}

fn csid(wrong: Option<Wrong>) -> Result<(), String> {
    for pin in 0..4 {
        let mut port = Port::quick(&[(CSID, pin), (TXDATA, 0)], wrong)?;
        port.advance(1);
        port.has_levels(0xF ^ 1 << pin, "one pin alone")?;
    }
    Ok(())
}

fn cs_auto(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::quick(&[(TXDATA, 1), (TXDATA, 2)], wrong)?;
    port.advance(1);
    port.has_levels(0b1110, "it begins with the frame")?;
    port.moves_after(TO_END - 1, 0b1110, 0b1111, "it ends with the frame")?;
    port.moves_after(2, 0b1111, 0b1110, "and again")?;
    port.advance(LONG);
    port.has_levels(0b1111, "at the end")
}

fn cs_hold(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::quick(&[(CSMODE, HOLD), (TXDATA, 1)], wrong)?;
    port.advance(1);
    port.has_levels(0b1110, "it begins with the frame")?;
    port.advance(LONG);
    port.has_levels(0b1110, "it stays")?;
    port.writes(TXDATA, 1)?;
    port.advance(LONG);
    port.has_seen(2, "the second frame")?;
    port.has_levels(0b1110, "it still stays")
}

fn cs_hold_end(wrong: Option<Wrong>) -> Result<(), String> {
    for (offset, data, levels) in [
        (CSMODE, 0, 0b1111),
        (CSMODE, OFF, 0b1111),
        (CSID, 1, 0b1111),
        (CSDEF, 0b1110, 0b1110),
        // What does not end it: another pin's level, the same value, and another register.
        (CSDEF, 0b0111, 0b0110),
        (CSID, 0, 0b1110),
        (SCKDIV, 7, 0b1110),
    ] {
        let mut port = Port::quick(&[(CSMODE, HOLD), (TXDATA, 1)], wrong)?;
        port.advance(LONG);
        port.writes(offset, data)?;
        port.advance(LONG);
        port.has_levels(levels, &format!("after {data:#x} at {offset:#x}"))?;
    }
    let mut port = Port::with(FLASH, &[(FCTRL, 0), (CSMODE, HOLD), (TXDATA, 1)], wrong)?;
    port.advance(LONG);
    port.has_levels(0, "held")?;
    port.writes(FCTRL, 1)?;
    port.advance(LONG);
    port.has_levels(1, "the flash is shown")
}

/// The choice: with the next cycle.
fn hold_release(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::quick(&[(CSMODE, HOLD), (TXDATA, 1)], wrong)?;
    port.advance(TO_ANSWER);
    port.writes(CSMODE, 0)?;
    port.advance(1);
    port.has_levels(0b1111, "a cycle later")
}

fn cs_off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::quick(&[(CSMODE, OFF), (TXDATA, 1)], wrong)?;
    port.advance(1);
    port.has_levels(0b1111, "the hardware leaves it")?;
    port.advance(LONG);
    port.has_seen(1, "the frame is sent")?;
    port.writes(CSDEF, 0b1011)?;
    port.advance(1);
    port.has_levels(0b1011, "a program moves it")
}

fn cssck(wrong: Option<Wrong>) -> Result<(), String> {
    for (cssck, sckmode, halves) in [(0, 0, 1), (0, 1, 0), (3, 0, 7), (3, 1, 6), (255, 2, 511)] {
        let settings = [(DELAY0, cssck), (SCKMODE, sckmode), (TXDATA, 1)];
        let mut port = Port::quick(&settings, wrong)?;
        port.is_over_after(halves + 15, "from the pin to the last edge")?;
    }
    Ok(())
}

fn sckcs(wrong: Option<Wrong>) -> Result<(), String> {
    for (sckcs, sckmode, halves) in [(0, 0, 0), (0, 1, 1), (3, 0, 6), (3, 1, 7), (255, 2, 510)] {
        let settings = [(DELAY0, sckcs << 16), (SCKMODE, sckmode), (TXDATA, 1)];
        let mut port = Port::quick(&settings, wrong)?;
        let before = 15 + u64::from(1 - (sckmode & 1));
        port.moves_after(
            before + halves,
            0b1110,
            0b1111,
            "from the last edge to the pin",
        )?;
    }
    Ok(())
}

fn intercs(wrong: Option<Wrong>) -> Result<(), String> {
    for intercs in [1, 5, 255] {
        let settings = [(DELAY1, intercs), (TXDATA, 1), (TXDATA, 2)];
        let mut port = Port::quick(&settings, wrong)?;
        port.advance(TO_END);
        port.moves_after(2 * u64::from(intercs), 0b1111, 0b1110, "the pause")?;
    }
    let mut port = Port::quick(&[(DELAY1, 0), (TXDATA, 1), (TXDATA, 2)], wrong)?;
    port.advance(TO_END);
    port.has_levels(0b1110, "without a pause")
}

fn interxfr(wrong: Option<Wrong>) -> Result<(), String> {
    for (csmode, first) in [(HOLD, TO_ANSWER), (OFF, 15)] {
        for interxfr in [0, 3, 255] {
            let settings = [
                (CSMODE, csmode),
                (DELAY1, interxfr << 16),
                (TXDATA, 1),
                (TXDATA, 2),
            ];
            let mut port = Port::quick(&settings, wrong)?;
            port.is_over_after(first, "the first frame")?;
            port.is_over_after(1 + 2 * u64::from(interxfr) + 15, "the second frame")?;
        }
    }
    Ok(())
}

/// The choice: it leaves when it begins, and the answer is there with the last edge.
fn frame_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::quick(&[(TXMARK, 1), (TXDATA, 1)], wrong)?;
    port.reads(IP, 0, "it is in the queue")?;
    port.advance(1);
    port.reads(IP, 1, "it has begun")?;
    port.advance(TO_ANSWER - 2);
    port.reads(IP, 1, "a cycle before the last edge")?;
    port.advance(1);
    port.reads(IP, 3, "the last edge")
}

fn sampling(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::quick(&[(EXTRADEL, 0x123), (SAMPLEDEL, 0x11)], wrong)?;
    port.reads(EXTRADEL, 0x123, "cycles")?;
    port.reads(SAMPLEDEL, 0x11, "stages")
}

fn proto(wrong: Option<Wrong>) -> Result<(), String> {
    for (proto, lines, periods) in [(0, 1, 8), (1, 2, 4), (2, 4, 2)] {
        let mut port = Port::quick(&[(FMT, EIGHT | TX | proto), (TXDATA, 0x5A)], wrong)?;
        port.is_over_after(3 + 2 * periods - 1, "a bit for each line and period")?;
        port.talk(&[(lines, 8, Some(0x5A))])?;
    }
    Ok(())
}

fn len(wrong: Option<Wrong>) -> Result<(), String> {
    for len in 0..=8 {
        let mut port = Port::quick(&[(FMT, len << 16), (TXDATA, 0xFF)], wrong)?;
        port.answers(&[0xFF]);
        port.is_over_after(
            3 + (2 * u64::from(len)).saturating_sub(1),
            "a period for each bit",
        )?;
        let bits = (0xFF00_u32 >> len) as u8;
        port.talk(&[(1, len, Some(bits))])?;
        port.reads(RXDATA, bits.into(), "so many bits")?;
    }
    Ok(())
}

fn endian(wrong: Option<Wrong>) -> Result<(), String> {
    for (order, sent, received) in [(0, 0b0001_0110, 0x07), (LSB, 0b0110_1000, 0xE0)] {
        let mut port = Port::quick(&[(FMT, EIGHT | order), (TXDATA, 0b0001_0110)], wrong)?;
        port.answers(&[0x07]);
        port.advance(LONG);
        port.talk(&[(1, 8, Some(sent))])?;
        port.reads(RXDATA, received, "in the same order")?;
    }
    Ok(())
}

fn alignment(wrong: Option<Wrong>) -> Result<(), String> {
    for (order, data, answer, received) in [(0, 0x5A, 0x9F, 0x90), (LSB, 0x5A, 0x9F, 0x09)] {
        let mut port = Port::quick(&[(FMT, 4 << 16 | order), (TXDATA, data)], wrong)?;
        port.answers(&[answer]);
        port.advance(LONG);
        // The upper half with its highest bit first is 0101, and so is the lower one with its lowest.
        port.talk(&[(1, 4, Some(0x50))])?;
        port.reads(RXDATA, received, "at the same end")?;
    }
    Ok(())
}

fn dir(wrong: Option<Wrong>) -> Result<(), String> {
    for (proto, dir, sent, received) in [
        (0, 0, Some(0x5A), 0x33),
        (0, TX, Some(0x5A), FULL_OR_EMPTY),
        (1, 0, None, 0x33),
        (1, TX, Some(0x5A), FULL_OR_EMPTY),
        (2, 0, None, 0x33),
        (2, TX, Some(0x5A), FULL_OR_EMPTY),
    ] {
        let mut port = Port::quick(&[(FMT, EIGHT | dir | proto), (TXDATA, 0x5A)], wrong)?;
        port.answers(&[0x33]);
        port.advance(LONG);
        port.talk(&[(1 << proto, 8, sent)])?;
        port.reads(RXDATA, received, &format!("protocol {proto}, dir {dir}"))?;
    }
    Ok(())
}

/// The choice: 3 is 0 for a protocol, 1 is 0 for `csmode`, and more than enough is enough.
fn values(wrong: Option<Wrong>) -> Result<(), String> {
    let settings = [(FMT, 0xF << 16 | 3), (CSMODE, 1), (TXDATA, 0x5A)];
    let mut port = Port::quick(&settings, wrong)?;
    port.moves_after(TO_END, 0b1110, 0b1111, "the pin goes back")?;
    port.talk(&[(1, 8, Some(0x5A))])?;
    let mut port = Port::with(FLASH, &[(FFMT, 7 << 1)], wrong)?;
    port.shows(0x1234_5678, B, 0)?;
    let address = [0x12, 0x34, 0x56, 0x78].map(|byte| (1, 8, Some(byte)));
    port.talk(&[&address[..], &[(1, 8, None)]].concat())
}

/// The choice: the order of one line, and a last period that is not full.
fn line_order(wrong: Option<Wrong>) -> Result<(), String> {
    for (proto, lines, len, periods) in [(1, 2, 5, 3), (2, 4, 7, 2), (2, 4, 1, 1)] {
        for (order, data) in [(0, 0b1011_0101_u8), (LSB, 0b1010_1101)] {
            let settings = [(FMT, len << 16 | TX | order | proto), (TXDATA, data.into())];
            let mut port = Port::quick(&settings, wrong)?;
            port.is_over_after(3 + 2 * periods - 1, "the periods")?;
            port.talk(&[(lines, len, Some(0b1011_0101 & (0xFF00_u32 >> len) as u8))])?;
        }
    }
    Ok(())
}

fn txdata(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::quick(&[(TXDATA, 1), (TXDATA, 2), (TXDATA, 0xFFFF_FF03)], wrong)?;
    port.reads(TXDATA, 0, "nothing but the flag")?;
    port.advance(LONG);
    port.talk(&[1, 2, 3].map(|byte| (1, 8, Some(byte))))
}

fn txdata_full(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with(Shape { depth: 2, ..PLAIN }, &[], wrong)?;
    port.sets(&[(TXDATA, 1), (TXDATA, 2), (TXDATA, 3)])?;
    port.advance(LONG);
    port.talk(&[1, 2].map(|byte| (1, 8, Some(byte))))
}

fn rxdata(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::quick(&[(TXDATA, 0), (TXDATA, 0)], wrong)?;
    port.answers(&[0xA1, 0xB2]);
    port.advance(LONG);
    port.reads(RXDATA, 0xA1, "the oldest")?;
    port.reads(RXDATA, 0xB2, "the next")?;
    let last = port.load(RXDATA, W).unwrap();
    held(last >> 31 == 1, || "the queue is not empty".into())
}

/// The choice: 0.
fn rxdata_empty(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::quick(&[(TXDATA, 0)], wrong)?;
    port.answers(&[0xA1]);
    port.reads(RXDATA, FULL_OR_EMPTY, "before")?;
    port.advance(LONG);
    port.reads(RXDATA, 0xA1, "an answer")?;
    port.reads(RXDATA, FULL_OR_EMPTY, "after")
}

fn rxdata_write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::quick(&[(RXDATA, 0x55)], wrong)?;
    port.reads(RXDATA, FULL_OR_EMPTY, "nothing was received")?;
    held(port.off_map() == 0, || "noted as a stray access".into())
}

/// The choice: the answer is lost.
fn rx_full(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with(Shape { depth: 2, ..PLAIN }, &[], wrong)?;
    port.answers(&[1, 2, 3]);
    for _ in 0..3 {
        port.writes(TXDATA, 0)?;
        port.advance(LONG);
    }
    for wanted in [1, 2, FULL_OR_EMPTY] {
        port.reads(RXDATA, wanted, "the first two")?;
    }
    Ok(())
}

fn txwm(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::quick(&[], wrong)?;
    port.reads(IP, 0, "nothing is less than 0")?;
    port.writes(TXMARK, 3)?;
    for (count, wanted) in [1, 1, 1, 0, 0].into_iter().enumerate() {
        port.reads(IP, wanted, &format!("{count} frames and a mark of 3"))?;
        port.writes(TXDATA, 0)?;
    }
    Ok(())
}

fn rxwm(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::quick(&[(RXMARK, 2)], wrong)?;
    for (count, wanted) in [0, 0, 0, 2, 2].into_iter().enumerate() {
        port.reads(IP, wanted, &format!("{count} answers and a mark of 2"))?;
        port.writes(TXDATA, 0)?;
        port.advance(LONG);
    }
    Ok(())
}

/// The choice: it falls at the mark.
fn watermark_equal(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::quick(&[(TXMARK, 2), (RXMARK, 1), (TXDATA, 0)], wrong)?;
    port.reads(IP, 1, "one frame and a mark of 2")?;
    port.writes(TXDATA, 0)?;
    port.reads(IP, 0, "two frames")?;
    port.advance(LONG);
    port.reads(IP, 3, "two answers and a mark of 1")?;
    port.reads(RXDATA, 0, "one is fetched")?;
    port.reads(IP, 1, "one answer")
}

fn interrupt(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::quick(&[(TXMARK, 1)], wrong)?;
    for (ie, wanted) in [(0, false), (1, true), (2, false), (3, true)] {
        port.writes(IE, ie)?;
        held(port.interrupt() == wanted, || {
            format!("the first bit is raised, ie is {ie}")
        })?;
    }
    port.sets(&[(TXDATA, 0), (IP, 0)])?;
    port.advance(LONG);
    port.reads(IP, 3, "a write changes nothing")?;
    port.writes(TXMARK, 0)?;
    for (ie, wanted) in [(0, false), (1, false), (2, true), (3, true)] {
        port.writes(IE, ie)?;
        held(port.interrupt() == wanted, || {
            format!("the second bit is raised, ie is {ie}")
        })?;
    }
    Ok(())
}

fn interlock(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::quick(&[(TXDATA, 0x01), (TXDATA, 0x01)], wrong)?;
    port.advance(5);
    port.sets(&[(FMT, EIGHT | LSB), (SCKMODE, 3), (SCKDIV, 1), (CSID, 1)])?;
    port.is_over_after(TO_ANSWER - 5, "the first frame has its own clock")?;
    port.moves_after(2, 0b1110, 0b1111, "and its own pin")?;
    // The next one: 2 halves of pause, 2 to the first edge and 15 to the last, of 2 cycles each. The pause was
    // counted with the old clock.
    port.moves_after(2, 0b1111, 0b1101, "the next frame has the new pin")?;
    port.is_over_after(2 * 17, "and the new clock")?;
    port.talk(&[(1, 8, Some(0x01)), (1, 8, Some(0x80))])?;
    let modes = [0, 1].map(|frame| port.bench.seen[frame].1.mode);
    held(modes == [0, 3], || format!("the modes {modes:?}"))
}

/// The choice: the new value, and the marks and the enables act at once.
fn interlock_reads(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::quick(&[(TXDATA, 0)], wrong)?;
    port.advance(5);
    port.sets(&[(SCKDIV, 9), (TXMARK, 1), (IE, 1)])?;
    port.reads(SCKDIV, 9, "not in force yet")?;
    port.reads(IP, 1, "the mark")?;
    held(port.interrupt(), || "no interrupt".into())
}

fn flash_off(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with(FLASH, &[(FCTRL, 0)], wrong)?;
    port.answers(&[0xFF; 8]);
    port.shows(0x100, W, 0)?;
    port.has_seen(0, "nothing goes over the lines")?;
    port.writes(TXDATA, 0x5A)?;
    port.advance(5);
    port.shows(0x100, W, 0)?;
    port.has_seen(0, "the transfer goes on by itself")
}

fn flash_command(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(FLASH, wrong);
    port.shows(0x0A_0B0C, B, 0)?;
    let one = |byte| (1, 8, Some(byte));
    port.talk(&[one(3), one(0x0A), one(0x0B), one(0x0C), (1, 8, None)])?;
    // 0xBB: the command on one line, two bytes of address and 4 idle periods on two, the data on four.
    let mut port = Port::with(FLASH, &[(FFMT, 0x00BB_2445)], wrong)?;
    port.shows(0x0A_0B0C, H, 0)?;
    let two = |byte| (2, 8, Some(byte));
    port.talk(&[
        one(0xBB),
        two(0x0B),
        two(0x0C),
        two(0),
        (4, 8, None),
        (4, 8, None),
    ])?;
    let mut port = Port::with(FLASH, &[(FFMT, 0x0003_0002)], wrong)?;
    port.shows(0x0C, B, 0)?;
    port.talk(&[one(0x0C), (1, 8, None)])
}

/// The choice: the offset in the window, the highest byte first.
fn flash_address(wrong: Option<Wrong>) -> Result<(), String> {
    for (bytes, sent) in [
        (1, &[0x78][..]),
        (3, &[0x34, 0x56, 0x78]),
        (4, &[0x12, 0x34, 0x56, 0x78]),
    ] {
        let mut port = Port::with(FLASH, &[(FFMT, bytes << 1)], wrong)?;
        port.shows(0x1234_5678, B, 0)?;
        let mut wanted: Vec<_> = sent.iter().map(|byte| (1, 8, Some(*byte))).collect();
        wanted.push((1, 8, None));
        port.talk(&wanted)?;
    }
    Ok(())
}

fn flash_data(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(FLASH, wrong);
    port.answers(&[0, 0, 0, 0, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77]);
    port.shows(0x100, W, 0x4433_2211)?;
    port.shows(0x104, H, 0x6655)?;
    port.shows(0x106, B, 0x77)
}

fn flash_pad(wrong: Option<Wrong>) -> Result<(), String> {
    for (ffmt, idle) in [
        (0xA500_0040, vec![(1, 4, Some(0xA0))]),
        (0xA500_0820, vec![(4, 8, Some(0xA5))]),
        (0xA500_0000, vec![]),
    ] {
        let mut port = Port::with(FLASH, &[(FFMT, ffmt)], wrong)?;
        port.shows(0, B, 0)?;
        port.talk(&[idle, vec![(1, 8, None)]].concat())?;
    }
    Ok(())
}

/// The choice: nothing is driven.
fn flash_pad_rest(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with(FLASH, &[(FFMT, 0xA500_00C0)], wrong)?;
    port.shows(0, B, 0)?;
    port.talk(&[(1, 8, Some(0xA5)), (1, 4, None), (1, 8, None)])
}

fn flash_sequential(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(FLASH, wrong);
    for (offset, width, frames) in [
        (0x100, W, 8),
        (0x104, H, 10),
        (0x106, B, 11),
        (0x106, B, 16),
    ] {
        port.shows(offset, width, 0)?;
        port.has_seen(frames, &format!("a read at {offset:#x}"))?;
        port.has_levels(0, "the pin stays")?;
    }
    Ok(())
}

/// The choice: a register that gets another value.
fn flash_sequential_end(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(FLASH, wrong);
    port.shows(0x100, W, 0)?;
    port.advance(LONG);
    port.writes(SCKDIV, 3)?;
    port.shows(0x104, W, 0)?;
    port.has_seen(12, "the same value, and time, end nothing")?;
    port.writes(SCKDIV, 5)?;
    port.shows(0x108, W, 0)?;
    port.has_seen(20, "a new command")?;
    port.writes(SCKDIV, 6)?;
    port.advance(1);
    port.has_levels(1, "the pin goes back")
}

/// The choice: they wait.
fn flash_queue(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with(FLASH, &[(TXDATA, 0x9F)], wrong)?;
    port.advance(LONG);
    port.has_seen(0, "the flash is shown")?;
    port.writes(FCTRL, 0)?;
    port.advance(LONG);
    port.talk(&[(1, 8, Some(0x9F))])
}

/// The choice: the pin moves in any case.
fn flash_select(wrong: Option<Wrong>) -> Result<(), String> {
    for csmode in 0..4 {
        let mut port = Port::with(FLASH, &[(CSMODE, csmode)], wrong)?;
        port.shows(0x100, W, 0)?;
        let levels: Vec<u32> = port.bench.seen.iter().map(|(levels, _)| *levels).collect();
        held(levels == [0; 8], || format!("csmode {csmode}: {levels:?}"))?;
    }
    Ok(())
}

/// The choice: up to 32 bits, and aligned.
fn flash_width(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(FLASH, wrong);
    for (offset, width, wanted) in [
        (0x101, B, Ok(0)),
        (0x102, H, Ok(0)),
        (0x104, W, Ok(0)),
        (0x108, D, Err(Failure::AccessFault)),
        (0x101, H, Err(Failure::Misaligned)),
        (0x102, W, Err(Failure::Misaligned)),
    ] {
        let answer = port.read(offset, width);
        held(answer == wanted, || {
            format!("{width:?} at {offset:#x}: {answer:x?}")
        })?;
    }
    Ok(())
}

/// The choice: none.
fn flash_time(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::with(FLASH, &[], wrong)?;
    port.shows(0x100, W, 0)?;
    port.sets(&[(FCTRL, 0), (TXDATA, 1)])?;
    port.is_over_after(2 + TO_ANSWER, "after the pause of the pin")
}

#[test]
fn the_registry_realizes_every_declared_check() {
    let contract = include_str!("../../../../profiles/sifive-spi-lab-v0/contract-obligations.sexp");
    assert_eq!(realized(CHECKS), declared(contract));
    assert_eq!(CHECKS.len(), 108);
}

#[test]
fn every_check_keeps_the_model_and_refuses_its_wrong_block() {
    run(CHECKS);
}

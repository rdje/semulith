//! The USB controller in the chip: its place on the bus, its clock, its reset, its interrupt, and its pins.
use super::*;
use crate::rp2040_usb::{Drive, Packet, Pull, To};
use std::collections::VecDeque;

const SIE_CTRL: u32 = 0x5011_004C;
const SIE_STATUS: u32 = 0x5011_0050;
const SOF_RD: u32 = 0x5011_0048;
/// The clock for USB: on, from its PLL, from the crystal.
const USB_CTRL: u32 = 0x4000_8054;

/// What is at the other end of the cable in these tests: it does what is planned, and then nothing any more.
#[derive(Default)]
pub struct Line {
    pub plan: VecDeque<Drive>,
    pub seen: Vec<Pull>,
    pub heard: Vec<Option<Packet>>,
}

impl Host for Line {
    fn next(&mut self, pull: Pull) -> Drive {
        self.seen.push(pull);
        if pull == Pull::Nothing {
            return Drive::Rest(12);
        }
        self.plan.pop_front().unwrap_or(Drive::Rest(12_000))
    }

    fn hears(&mut self, answer: Option<Packet>) {
        self.heard.push(answer);
    }
}

/// 48 MHz from the PLL for USB, and `sys` of the other PLL for the processors: 1,200 MHz through two dividers. Then the controller is a device
/// that is always supplied, and `body` follows.
fn device(dividers: &str, body: &str) -> Bench {
    Bench::new(&format!(
        "main: {LET_GO} {FROM_CRYSTAL}
        ldr  r0, =0x4002c000; movs r1, #100; ldr r2, =0x55000; bl pll
        ldr  r0, =0x40028000; movs r1, #100; ldr r2, ={dividers}; bl pll
        ldr  r0, =0x40008000; ldr r1, =0x800; str r1, [r0, #0x54]
        movs r1, #1; str r1, [r0, #0x3c]
        ldr  r0, =0x50110000; movs r1, #9; str r1, [r0, #0x74]; movs r1, #0xc; str r1, [r0, #0x78]
        movs r1, #1; str r1, [r0, #0x40]; ldr r1, =0x10000; str r1, [r0, #0x4c]
        {body}
        pll: movs r3, #1; str r3, [r0]; str r1, [r0, #8]
        ldr  r1, =0x3004; adds r1, r1, r0; movs r3, #0x21; str r3, [r1]
        locks: ldr r3, [r0]; asrs r3, r3, #31; beq locks
        str  r2, [r0, #12]; movs r3, #8; str r3, [r1]; bx lr
        .ltorg"
    ))
}

/// 60 MHz: 1,200 through 5 and 4.
const FAST: &str = "0x54000";

/// A bus reset of 20 microseconds, and then the plan. The device goes and comes back, so that it begins at once.
fn plugged(bench: &mut Bench, plan: &[Drive]) {
    bench.outside.cable = Some(Line {
        plan: [&[Drive::Reset(240)], plan].concat().into(),
        ..Line::default()
    });
    bench.write(SIE_CTRL, 0);
    bench.write(SIE_CTRL, 1 << 16);
}

/// A frame comes a millisecond after the bus is at rest, whatever the processors do, and four milliseconds with the crystal in place of the PLL.
#[test]
fn frames_come_in_by_the_clock_of_usb() {
    for (ctrl, bit) in [(0x800, 1), (0x860, 4)] {
        let mut bench = device(FAST, "done: b done");
        bench.until(0, "done");
        assert!(bench.chip.usb().is_shown());
        bench.write(USB_CTRL, ctrl);
        // Endpoint 0 has nothing to give. What the memory holds at the start could be read as a long answer.
        bench.write(0x5010_0080, 0);
        let to = To {
            address: 0,
            endpoint: 0,
        };
        plugged(
            &mut bench,
            &[
                Drive::Rest(12_000),
                Drive::Send(Packet::Frame(5)),
                Drive::Send(Packet::In(to)),
            ],
        );
        bench.lasts(MS * bit * 101 / 100);
        assert_eq!(bench.read(SOF_RD), 0);
        bench.lasts(MS * bit * 3 / 100);
        assert_eq!(bench.read(SOF_RD), 5);
        // The host began one exchange, and with the crystal the controller had the wrong clock.
        let (all, odd) = (
            bench.chip.usb().notes().exchanges,
            bench.chip.notes().usb_odd,
        );
        assert_eq!((all, odd), (1, u64::from(bit == 4)));
        assert_eq!(bench.chip.notes().usb_slow, 0);
        // Without its clock, or with the gate of it closed, time stands for it.
        for (register, on, off) in [
            (USB_CTRL, ctrl, 0),
            (0x4000_80A4, 0x7FFF, 0x7FFF & !(1 << 10)),
            (0x4000_80A4, 0x7FFF, 0x7FFF & !(1 << 11)),
        ] {
            bench.write(register, off);
            plugged(&mut bench, &[Drive::Send(Packet::Frame(6))]);
            bench.lasts(MS / 10);
            assert_eq!(bench.read(SOF_RD), 5, "{register:#x}");
            bench.write(register, on);
            bench.lasts(MS / 10);
            assert_eq!(bench.read(SOF_RD), 6, "{register:#x}");
            plugged(&mut bench, &[Drive::Send(Packet::Frame(5))]);
            bench.lasts(MS / 10);
            assert_eq!(bench.read(SOF_RD), 5);
        }
    }
}

/// The clock of the processors changes a hundred times, 60 MHz and 256 times less, and the one for USB goes on as before.
#[test]
fn another_clock_for_the_processors() {
    let mut bench = device(FAST, "done: b done");
    bench.until(0, "done");
    // Pieces of a microsecond, after the reset of the bus.
    plugged(&mut bench, &vec![Drive::Rest(12); 5_000]);
    bench.lasts(MS / 10);
    let pieces = |bench: &Bench| bench.outside.cable.as_ref().unwrap().seen.len() as u64;
    let (time, before) = (bench.outside.time, pieces(&bench));
    for divider in [1 << 16, 1 << 8].repeat(50) {
        bench.write(0x4000_8040, divider);
        bench.lasts(MS / 100);
    }
    let passed = (bench.outside.time - time) / (MS / 1_000);
    let count = pieces(&bench) - before;
    assert!(
        passed > 1_000 && count.abs_diff(passed) < 8,
        "{count} in {passed}"
    );
}

/// A computer sees that the device is gone while the controller is held in its reset.
#[test]
fn a_reset_with_a_computer_at_the_cable() {
    let mut bench = device(FAST, "done: b done");
    bench.until(0, "done");
    plugged(&mut bench, &vec![Drive::Rest(12); 5_000]);
    let last = |bench: &Bench| *bench.outside.cable.as_ref().unwrap().seen.last().unwrap();
    bench.lasts(MS / 10);
    assert_eq!(last(&bench), Pull::Up);
    bench.write(0x4000_C000, 1 << 24);
    bench.lasts(MS / 10);
    assert_eq!(last(&bench), Pull::Nothing);
}

/// The known error RP2040-E16: the processors need a clock that is faster by a tenth. At 54.5 MHz it is, and at 52.2 MHz not.
#[test]
fn the_processors_have_to_be_faster() {
    for (dividers, feedback, slow) in [("0x64000", 109, 0), ("0x64000", 105, 1)] {
        let mut bench = device(dividers, "done: b done");
        bench.until(0, "done");
        // 12 MHz, times the feedback, through 6 and 4.
        bench.write(0x4002_8008, feedback);
        // Endpoint 0 has nothing to give. What the memory holds at the start could be read as a long answer.
        bench.write(0x5010_0080, 0);
        let to = To {
            address: 0,
            endpoint: 0,
        };
        plugged(&mut bench, &[Drive::Send(Packet::In(to))]);
        bench.lasts(MS / 10);
        assert_eq!(bench.chip.usb().notes().exchanges, 1);
        assert_eq!(bench.chip.notes().usb_slow, slow, "{feedback}");
    }
}

/// The memory takes bytes and halfwords, and its reset, its power, and that of the registers are those of the chip.
#[test]
fn the_memory_and_the_registers_on_the_bus() {
    let mut bench = Bench::new(&format!("main: {LET_GO} done: b done"));
    bench.until(0, "done");
    let store = |addr: u32, width, data: u32| Request::Store {
        width,
        addr: addr.into(),
        data: data.into(),
    };
    let load = |addr: u32, width| Request::Load {
        width,
        addr: addr.into(),
    };
    bench.write(0x5010_0FFC, 0x4433_2211);
    assert_eq!(
        bench.access(1, store(0x5010_0FFE, AccessWidth::B, 0x55)).0,
        Ok(0)
    );
    assert_eq!(
        bench.access(1, load(0x5010_0FFE, AccessWidth::H)).0,
        Ok(0x4455)
    );
    assert_eq!(bench.read(0x5010_0FFC), 0x4455_2211);
    assert_eq!(
        bench.access(0, load(0x5010_1000, AccessWidth::W)).0,
        Err(Failure::AccessFault)
    );
    assert_eq!(
        bench.access(0, load(0x5011_4000, AccessWidth::W)).0,
        Err(Failure::AccessFault)
    );
    // The other places of a register.
    bench.write(0x5011_2074, 9);
    bench.write(0x5011_3074, 1);
    assert_eq!(bench.read(0x5011_0074), 8);
    // Without power it works, and it is noted.
    bench.write(0x4000_4018, 1 << 6);
    let before = bench.chip.notes();
    assert_eq!(bench.read(0x5010_0FFC), 0x4455_2211);
    assert_eq!(bench.read(0x5011_0074), 8);
    bench.write(0x4000_4018, 0x3F);
    assert_eq!(bench.read(0x5010_0FFC), 0x4455_2211);
    assert_eq!(bench.chip.notes().powered_down, before.powered_down + 1);
    // In its reset neither is there. The memory keeps what it has.
    bench.write(0x4000_C000, 1 << 24);
    assert_eq!((bench.read(0x5010_0FFC), bench.read(0x5011_0074)), (0, 0));
    bench.write(0x5010_0FFC, 7);
    assert_eq!(bench.chip.notes().held, before.held + 3);
    bench.write(0x4000_C000, 0);
    assert_eq!(
        (bench.read(0x5010_0FFC), bench.read(0x5011_0074)),
        (0x4455_2211, 0)
    );
}

/// Each frame wakes the processor, which counts them.
#[test]
fn an_interrupt_for_each_frame() {
    let mut bench = device(
        FAST,
        "ldr r1, =0x20000; movs r2, #0x90; str r1, [r0, r2]
        ldr  r2, =0xe000e100; movs r1, #32; str r1, [r2]; movs r7, #0
        sleeps: wfi; b sleeps
        irq: ldr r1, [r0, #0x48]; adds r7, r7, r1; bx lr",
    );
    bench.until(0, "sleeps");
    let frames = [1, 20, 300].map(|n| [Drive::Rest(600), Drive::Send(Packet::Frame(n))]);
    plugged(&mut bench, &frames.concat());
    bench.lasts(MS);
    assert_eq!(bench.r(7), 321);
}

/// What can still wake a processor that sleeps: with nobody at the cable only the rest of the bus, if the program asks to be told of it, and
/// a computer whenever the program listens.
#[test]
fn who_can_wake_it() {
    const SUSPEND: u32 = 1 << 14;
    const FRAME: u32 = 1 << 17;
    for (enable, lines, by_itself, by_a_computer) in [
        (SUSPEND, 32, true, true),
        (FRAME, 32, false, true),
        (0, 32, false, false),
        (SUSPEND, 16, false, false),
    ] {
        let mut bench = device(
            FAST,
            &format!(
                "ldr r1, ={enable}; movs r2, #0x90; str r1, [r0, r2]
                ldr  r2, =0xe000e100; movs r1, #{lines}; str r1, [r2]; movs r7, #0
                sleeps: wfi; b sleeps
                irq: movs r1, #0x10; str r1, [r0, #0x50]; adds r7, #1; bx lr"
            ),
        );
        bench.until(0, "sleeps");
        // The clock of the processors has just begun to change.
        bench.lasts(MS / 100);
        let case = format!("{enable:#x} {lines}");
        assert_eq!(bench.chip.rests(), !by_itself, "{case}");
        assert_eq!(bench.chip.answers_a_computer(), by_a_computer, "{case}");
        bench.lasts(5 * MS);
        assert_eq!(bench.r(7), u32::from(by_itself), "{case}");
        assert!(bench.chip.rests(), "{case}");
        // Neither is one whose controller is off, and one that has gone.
        bench.write(0x5011_0040, 0);
        assert!(!bench.chip.answers_a_computer(), "{case}");
        bench.write(0x5011_0040, 1);
        assert_eq!(bench.chip.answers_a_computer(), by_a_computer, "{case}");
        bench.write(SIE_CTRL, 0);
        assert!(
            !bench.chip.answers_a_computer() && !bench.chip.usb().is_shown(),
            "{case}"
        );
    }
}

/// Function 9 of three pins: whether too much is drawn from the supply of the cable, whether that is there, and the wish to have it.
#[test]
fn the_pins_for_the_supply() {
    let mut bench = Bench::new(&format!("main: {LET_GO} {FROM_CRYSTAL} done: b done"));
    bench.until(0, "done");
    for pin in [3, 4, 5] {
        bench.write(0x4001_4004 + 8 * pin, 9);
    }
    bench.write(0x5011_0074, 1);
    bench.write(0x5011_0040, 1);
    let level = |pin: u32, high: bool| Levels {
        driven: 1 << pin,
        pulled: 0,
        high: u32::from(high) << pin,
    };
    let start = bench.outside.time;
    let both = |power: bool, too_much: bool| {
        let (a, b) = (level(4, power), level(3, too_much));
        Levels {
            driven: a.driven | b.driven,
            pulled: 0,
            high: a.high | b.high,
        }
    };
    let looks = [(false, false), (true, false), (true, true), (false, true)];
    for (n, (power, too_much)) in (0..).zip(looks) {
        bench
            .outside
            .plan
            .push((start + n * MS / 10, both(power, too_much)));
    }
    for (n, (power, too_much)) in (0..).zip(looks) {
        let until = start + n * MS / 10 + MS / 20;
        bench.lasts(until - bench.outside.time);
        let status = bench.read(SIE_STATUS);
        assert_eq!(
            (status & 1 != 0, status >> 10 & 1 != 0),
            (power, too_much),
            "{n}: {status:#x}"
        );
    }
    // The third pin goes high when a host gives power.
    assert_eq!(bench.chip.levels().driven >> 5 & 1, 1);
    assert_eq!(bench.chip.levels().high >> 5 & 1, 0);
    bench.write(SIE_CTRL, 1 << 11);
    bench.lasts(MS / 100);
    assert_eq!(bench.chip.levels().high >> 5 & 1, 1);
}

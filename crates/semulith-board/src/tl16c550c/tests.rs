//! The serial port against its dossier's expected reads, then as drivers use one.
//!
//! The values come from the expectation files, which were derived from the data sheet before this
//! model existed. Only the stimulus, prose there, is written here.
use super::*;
use crate::expectations::{steps, Pinned};

const RESET: &str =
    include_str!("../../../../profiles/tl16c550c-lab-v0/expectations/reset.expected.sexp");
const FIFO: &str =
    include_str!("../../../../profiles/tl16c550c-lab-v0/expectations/fifo.expected.sexp");
const TRANSMIT: &str =
    include_str!("../../../../profiles/tl16c550c-lab-v0/expectations/transmit.expected.sexp");
const LOOPBACK: &str =
    include_str!("../../../../profiles/tl16c550c-lab-v0/expectations/loopback.expected.sexp");

/// Read what a step names, in its order, and hold each read to its value. Several values are
/// several reads, and `msr[7:4]` is the upper half of MSR.
fn observe(port: &mut Tl16c550c, number: usize, pinned: &[Pinned<'_>]) {
    assert!(!pinned.is_empty(), "step {number} pins nothing");
    for (register, values) in pinned {
        let (address, shift) = match *register {
            "rbr" => (DATA, 0),
            "ier" => (IER, 0),
            "iir" => (IIR, 0),
            "lcr" => (LCR, 0),
            "mcr" => (MCR, 0),
            "lsr" => (LSR, 0),
            "msr[7:4]" => (MSR, 4),
            other => panic!("no such register: {other}"),
        };
        for value in values.split(' ') {
            let wanted = u8::from_str_radix(value.strip_prefix("0x").unwrap(), 16).unwrap();
            let read = port.load(address) >> shift;
            assert_eq!(
                read, wanted,
                "step {number}: {register} reads {read:#04x}, not {wanted:#04x}"
            );
        }
    }
}

#[test]
fn the_reads_after_a_master_reset() {
    let steps = steps(RESET);
    assert_eq!(steps.len(), 4);
    let mut used = Tl16c550c::new();
    for (address, data) in [
        (FCR, 0xC1),
        (IER, 0x0F),
        (LCR, 0x1B),
        (MCR, 0x0B),
        (DATA, b'x'),
    ] {
        used.store(address, data);
    }
    used.arrive(Frame::new(b'y', 0x0B));
    used.store(LSR, 0);
    used.master_reset();
    assert_eq!(
        used.notes().status_writes,
        1,
        "the notes are the whole run's"
    );
    for mut port in [Tl16c550c::new(), used] {
        for number in 1..=3 {
            observe(&mut port, number, &steps[number - 1]);
        }
    }
    assert!(
        steps[3].is_empty(),
        "what a reset leaves alone stays unpinned"
    );
}

#[test]
fn the_receiver_fifo_its_trigger_level_and_its_interrupt() {
    let steps = steps(FIFO);
    assert_eq!(steps.len(), 5);
    let mut port = Tl16c550c::new();
    port.store(LCR, 0x03);
    port.store(FCR, 0x41);
    port.store(IER, 0x01);
    observe(&mut port, 1, &steps[0]);
    for character in 0x41..=0x43 {
        port.arrive(Frame::new(character, 3));
    }
    observe(&mut port, 2, &steps[1]);
    port.arrive(Frame::new(0x44, 3));
    for number in 3..=5 {
        observe(&mut port, number, &steps[number - 1]);
    }
}

#[test]
fn the_transmitter_interrupt_and_the_two_ways_to_clear_it() {
    let steps = steps(TRANSMIT);
    assert_eq!(steps.len(), 3);
    let mut port = Tl16c550c::new();
    port.store(IER, 0x02);
    observe(&mut port, 1, &steps[0]);
    observe(&mut port, 2, &steps[1]);
    port.store(DATA, 0x55);
    observe(&mut port, 3, &steps[2]);
}

#[test]
fn the_loop_back_a_driver_finds_the_part_with() {
    let steps = steps(LOOPBACK);
    assert_eq!(steps.len(), 2);
    let mut port = Tl16c550c::new();
    port.store(MCR, 0x1A);
    observe(&mut port, 1, &steps[0]);
    port.store(LCR, 0x03);
    port.store(DATA, 0xAE);
    assert_eq!(port.character_time(), None, "SOUT shows nothing");
    observe(&mut port, 2, &steps[1]);
}

/// A driver that sleeps between interrupts returns every character it is sent, at full speed.
#[test]
fn an_interrupt_driver_echoes_a_line_that_never_pauses() {
    let text: Vec<u8> = (0..500_u32)
        .map(|n| (n * 7 % 251).to_le_bytes()[0])
        .collect();
    let mut port = Tl16c550c::new();
    for (address, data) in [(LCR, DLAB | 3), (DATA, 1), (IER, 0), (LCR, 3), (FCR, 0x87)] {
        port.store(address, data);
    }
    port.store(IER, ERBI | ETBEI | ELSI);
    let mut arriving = text.iter();
    let (mut waiting, mut sent, mut causes) = (VecDeque::new(), Vec::new(), [0; 16]);
    for _ in 0..text.len() + 40 {
        if let Some(character) = arriving.next() {
            port.arrive(Frame::new(*character, 3));
        }
        sent.extend(port.character_time().map(|frame| frame.received(3).0));
        while port.interrupt() {
            let cause = port.load(IIR) & 0x0F;
            causes[usize::from(cause)] += 1;
            match cause {
                RECEIVED | TIMED_OUT => {
                    while port.load(LSR) & DR != 0 {
                        waiting.push_back(port.load(DATA));
                    }
                }
                EMPTY => {}
                other => panic!("no reason for interrupt {other:#x}"),
            }
            if port.load(LSR) & THRE != 0 {
                for character in waiting.drain(..waiting.len().min(FIFO_DEPTH)) {
                    port.store(DATA, character);
                }
            }
        }
    }
    assert_eq!(sent, text);
    assert_eq!(port.notes(), Notes::default());
    assert!(causes[usize::from(RECEIVED)] >= 500 / 8, "{causes:?}");
    assert_eq!(
        causes[usize::from(TIMED_OUT)],
        1,
        "the last four characters"
    );
}

/// Whatever a guest and a line do, the registers and the pins agree with each other.
#[test]
fn random_use_keeps_the_registers_consistent() {
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    let mut random = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state.to_le_bytes()
    };
    let mut port = Tl16c550c::new();
    let mut seen = [0_u32; 16];
    for _ in 0..200_000 {
        let [action, address, data, errors, ..] = random();
        match action % 16 {
            0..=3 => {
                port.load(address);
            }
            // A set DLAB or loop-back would hide most of the part most of the time.
            4..=6 if address & 7 == LCR => port.store(LCR, if data < 16 { data | DLAB } else { 3 }),
            4..=6 => port.store(address, data),
            // In the part's own format for the most part, else in another, or as a break.
            7..=9 => port.arrive(match errors {
                0..=15 => Frame::space(errors),
                16..=79 => Frame::new(data, errors),
                _ => Frame::new(data, port.format()),
            }),
            10 => port.drive(data),
            11 if data == 0 => port.master_reset(),
            _ => {
                port.character_time();
            }
        }
        assert!(port.receiver.len() <= port.places() && port.transmitter.len() <= port.places());
        assert!(port
            .receiver
            .front()
            .is_none_or(|oldest| oldest.errors == 0));
        assert!(port.quiet == 0 || (port.fifos_on() && !port.receiver.is_empty()));
        assert!(!port.empty_pending || (port.transmitter.is_empty() && port.ier & ETBEI != 0));
        let held = port.mcr & AUTOFLOW != 0 && port.levels() & CTS == 0;
        assert!(port.transmitter.is_empty() || port.leaving.is_some() || held);
        let status = port.line_status();
        assert!(
            status & TEMT == 0 || status & THRE != 0,
            "TEMT without THRE"
        );
        let mut reader = port.clone();
        let named = reader.load(IIR);
        assert_eq!(named & NONE == 0, port.interrupt(), "INTRPT and IIR bit 0");
        assert_eq!(named & 0x30, 0, "IIR bits 4 and 5");
        seen[usize::from(named & 0x0F)] += 1;
    }
    for name in [NONE, LINE_STATUS, RECEIVED, TIMED_OUT, EMPTY, MODEM_STATUS] {
        assert!(seen[usize::from(name)] > 100, "{name:#x} is rare: {seen:?}");
    }
}

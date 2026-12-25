//! The board against the laboratory, against its own decisions, and running programs.
use super::map::{CLINT0, RAM0, TEST0, UART0};
use super::*;
use crate::laboratory::{self, requests, Board};
use crate::{clint, tl16c550c};
use semulith_core::env::AccessWidth::{B, D};
use semulith_core::exec_rv64gc::HartEvent;
use semulith_core::state_rv64gc::{
    PrivilegeMode, CSR_MCAUSE, CSR_MCYCLE, CSR_MIE, CSR_MSTATUS, CSR_MTVEC,
};
use semulith_verify::guests_rv64gc::GUESTS;

impl Board for Virtboard {
    fn step(&mut self, hart: &mut ArchitecturalState) {
        assert_eq!(self.run(hart, 1), Stop::Steps);
    }
    fn place(&mut self, addr: u64, image: &[u8]) {
        self.load_image(addr, image).unwrap();
    }
    fn held(&self, addr: u64, len: usize) -> Vec<u8> {
        let mut bytes = vec![0; len];
        self.read_ram(addr, &mut bytes).unwrap();
        bytes
    }
}

/// Every guest runs on the board as it is after its reset. The laboratory drives no level, and here
/// `mtimecmp` starts at 0, so the timer's level is on: a guest that looks at MTIP or enables MTIE sees
/// that. Such a guest runs with the timer set to a time that never comes. One more guest checks that
/// nothing answers at the address of `mtime`, where this board has it.
#[test]
fn every_laboratory_guest_runs_unchanged() {
    let mut as_reset = 0;
    let mut sees_the_timer = Vec::new();
    for guest in GUESTS.iter().filter(|guest| guest.refusals.is_empty()) {
        if guest.name == "guest-no-device" {
            continue;
        }
        let run = |quiet: bool| {
            let mut board = Virtboard::new(b"");
            if quiet {
                board.clint0.store(clint::MTIMECMP, D, u64::MAX).unwrap();
            }
            laboratory::runs_unchanged(guest, &mut board)?;
            assert_eq!(board.uart0.notes(), tl16c550c::Notes::default());
            assert_eq!(board.test0, Finisher::new(), "{}", guest.name);
            Ok::<(), String>(())
        };
        if let Err(seen) = run(false) {
            assert_eq!(run(true), Ok(()), "{seen}");
            sees_the_timer.push(guest.name);
        } else {
            as_reset += 1;
        }
    }
    assert_eq!((as_reset, GUESTS.len()), (198, 210), "{sees_the_timer:?}");
    let five = ["env-irq-sources", "i-prio", "i-timer", "w-notrap", "w-sw"];
    sees_the_timer.sort_unstable();
    assert_eq!(sees_the_timer, five);
}

#[test]
fn ram_answers_as_the_laboratory_memory() {
    laboratory::ram_answers_alike(&mut Virtboard::new(b""), RAM0);
}

/// `D-VIRT-ACCESS-POLICY` over all three regions and past both edges of each: a device answers loads
/// and stores of its declared widths, as it does alone, and every other request is refused and
/// changes nothing.
#[test]
fn a_device_answers_only_what_the_policy_lists() {
    let mut board = Virtboard::new(b"");
    let mut answered = [0; 3];
    for (number, region) in [UART0, CLINT0, TEST0].into_iter().enumerate() {
        for addr in region.base - 8..region.base + region.size + 8 {
            for request in requests(addr) {
                let (width, data) = match request {
                    Request::Load { width, .. } => (width, None),
                    Request::Store { width, data, .. } => (width, Some(data)),
                    _ => (B, None),
                };
                let plain = matches!(request, Request::Load { .. } | Request::Store { .. });
                let (mut clint, mut test, mut line) = (
                    board.clint0.clone(),
                    board.test0.clone(),
                    board.uart0.clone(),
                );
                // The timer block alone takes any width at a reserved offset.
                let declared = number != 1 || width.bytes() >= 4;
                let inside = region.offset(addr, width.bytes());
                let inside = inside.filter(|_| plain && declared);
                let expected = inside.map(|offset| match (number, data) {
                    (0, data) => line.access(offset, width, data),
                    (1, None) => clint.load(offset, width),
                    (1, Some(data)) => clint.store(offset, width, data).map(|()| 0),
                    (_, None) => test.load(offset, width),
                    (_, Some(data)) => test.store(offset, width, data).map(|()| 0),
                });
                let answer = board.request(request);
                let wanted = match expected {
                    _ if bus::target(request).is_err() => Err(Failure::Misaligned),
                    Some(Ok(_)) if data.is_some() => Ok(Response::StoreDone),
                    Some(Ok(value)) => Ok(Response::Load(value)),
                    Some(Err(failure)) => Err(failure),
                    None => Err(Failure::AccessFault),
                };
                assert_eq!(answer, wanted.map_err(Into::into), "{request:x?}");
                assert_eq!(board.clint0, clint, "{request:x?}");
                assert_eq!(board.test0, test, "{request:x?}");
                assert_eq!(board.uart0, line, "{request:x?}");
                answered[number] += u32::from(answer.is_ok());
            }
        }
    }
    // Loads and stores: 8 bytes; 32 and 64 bits everywhere but 64 bits at msip; 16 and 32 bits.
    let clint = 2 * (0x1_0000 / 4 + 0x1_0000 / 8 - 1);
    assert_eq!(answered, [2 * 8, clint, 2 * (0x1000 / 2 + 0x1000 / 4)]);
}

#[test]
fn nothing_answers_between_the_regions() {
    let mut board = Virtboard::new(b"");
    for addr in [
        0,
        0x1000,
        0xF_FFF8,
        0x10_1000,
        0x1FF_FFF8,
        0x201_0000,
        0xFFF_FFF8,
        0x1000_0008,
        0x1000_1000,
        0x7FFF_FFF8,
        0x8800_0000,
    ] {
        for request in requests(addr) {
            let answer = board.request(request);
            assert_eq!(answer, Err(Failure::AccessFault.into()), "{request:x?}");
        }
    }
}

/// The board with `words` at the start of RAM, and the hart about to run them.
fn at_reset(words: &[u32], input: &[u8]) -> (Virtboard, ArchitecturalState) {
    let mut board = Virtboard::new(input);
    let image: Vec<u8> = words.iter().flat_map(|word| word.to_le_bytes()).collect();
    board.place(RAM0.base, &image);
    (board, ArchitecturalState::zeroed_at(RAM0.base))
}

const DONE: Stop = Stop::Asked(Ask::Pass(0));

const PERIODIC: [u32; 28] = [
    0x0300_00ef, // jal x1, 48: x1: the handler, the next instruction
    0xff84_b503, // ld x10, x9, -8: the handler: the time of the call
    0x00a6_3023, // sd x10, 0, x12: is noted in RAM
    0x0086_0613, // addi x12, x12, 8
    0x00b4_0433, // add x8, x8, x11: the next call is due one period after this one was
    0x0082_b023, // sd x8, 0, x5
    0xfff6_8693, // addi x13, x13, -1
    0x0006_9863, // bne x13, x0, 16: unless it was the last
    0x0000_5737, // lui x14, 5
    0x5557_0713, // addi x14, x14, 1365
    0x00e3_a023, // sw x14, 0, x7: 0x5555 to the test device: done
    0x3020_0073, // mret
    0x3050_9073, // csrrw x0, mtvec, x1
    0x0200_42b7, // lui x5, 0x2004: mtimecmp
    0x0200_c4b7, // lui x9, 0x200c: 8 bytes past mtime
    0x0010_03b7, // lui x7, 0x100: the test device
    0x0010_0613, // addi x12, x0, 1
    0x01f6_1613, // slli x12, x12, 31
    0x4006_0613, // addi x12, x12, 1024: the notes
    0x00a0_0693, // addi x13, x0, 10: ten calls
    0x3e80_0593, // addi x11, x0, 1000: one every 1,000 ticks
    0x0005_8413, // addi x8, x11, 0
    0x0082_b023, // sd x8, 0, x5
    0x0800_0713, // addi x14, x0, 128
    0x3047_2073, // csrrs x0, mie, x14: MTIE
    0x3004_6073, // csrrsi x0, mstatus, 8: MIE
    0x1050_0073, // wfi
    0xffdf_f06f, // jal x0, -4
];

const CALLED: [u32; 15] = [
    0x01c0_00ef, // jal x1, 28: x1: the handler, the next instruction
    0x3420_2573, // csrrs x10, mcause, x0
    0x0002_a023, // sw x0, 0, x5: msip = 0 ends the interrupt
    0x3440_25f3, // csrrs x11, mip, x0
    0x0000_5737, // lui x14, 5
    0x5557_0713, // addi x14, x14, 1365
    0x00e3_a023, // sw x14, 0, x7: done
    0x3050_9073, // csrrw x0, mtvec, x1
    0x0200_02b7, // lui x5, 0x2000: msip
    0x0010_03b7, // lui x7, 0x100: the test device
    0x0010_0693, // addi x13, x0, 1
    0x3044_6073, // csrrsi x0, mie, 8: MSIE
    0x3004_6073, // csrrsi x0, mstatus, 8: MIE
    0x00d2_a023, // sw x13, 0, x5: msip = 1
    0x0010_0613, // addi x12, x0, 1: never reached
];

const PRINT: [u32; 15] = [
    0x1000_0337, // lui x6, 0x10000: the serial port
    0x0000_0297, // auipc x5, 0
    0x0382_8293, // addi x5, x5, 56: the message, after the last word
    0x0002_c403, // lbu x8, x5, 0
    0x0004_0e63, // beq x8, x0, 28: the end
    0x0053_4483, // lbu x9, x6, 5: LSR
    0x0204_f493, // andi x9, x9, 32: THRE
    0xfe04_8ce3, // beq x9, x0, -8: while a character waits
    0x0083_0023, // sb x8, 0, x6: THR
    0x0012_8293, // addi x5, x5, 1
    0xfe5f_f06f, // jal x0, -28
    0x0010_03b7, // lui x7, 0x100
    0x0000_5737, // lui x14, 5
    0x5557_0713, // addi x14, x14, 1365
    0x00e3_a023, // sw x14, 0, x7: done
];

const ECHO: [u32; 15] = [
    0x1000_0337, // lui x6, 0x10000: the serial port
    0x0830_0413, // addi x8, x0, 0x83
    0x0083_01a3, // sb x8, 3, x6: LCR: 8 data bits, and the divisor
    0x0010_0413, // addi x8, x0, 1
    0x0083_0023, // sb x8, 0, x6: DLL = 1
    0x0030_0413, // addi x8, x0, 3
    0x0083_01a3, // sb x8, 3, x6: LCR: 8 data bits
    0x0070_0413, // addi x8, x0, 7
    0x0083_0123, // sb x8, 2, x6: FCR: the FIFOs, both cleared
    0x0053_4483, // lbu x9, x6, 5: LSR
    0x0014_f513, // andi x10, x9, 1: DR
    0xfe05_0ce3, // beq x10, x0, -8: while nothing has come
    0x0003_4403, // lbu x8, x6, 0: RBR
    0x0083_0023, // sb x8, 0, x6: THR, whose FIFO empties as fast as the other fills
    0xfedf_f06f, // jal x0, -20
];

const FAIL: [u32; 5] = [
    0x0010_03b7, // lui x7, 0x100: the test device
    0x0002_3737, // lui x14, 0x23
    0x3337_0713, // addi x14, x14, 819: 0x23333: failed, with code 2
    0x00e3_a023, // sw x14, 0, x7
    0x0010_0513, // addi x10, x0, 1: never reached
];

const CLOCKS: [u32; 7] = [
    0x0200_c4b7, // lui x9, 0x200c: 8 bytes past mtime
    0xc010_2573, // csrrs x10, time, x0
    0xff84_b583, // ld x11, x9, -8: mtime
    0xb000_2673, // csrrs x12, mcycle, x0
    0xfe04_bc23, // sd x0, -8, x9: mtime = 0
    0xc010_26f3, // csrrs x13, time, x0
    0xb000_2773, // csrrs x14, mcycle, x0
];

/// The timer interrupts a waiting hart at each time it was set to, to the tick, and only then.
#[test]
fn a_program_is_called_every_thousand_ticks() {
    let (mut board, mut hart) = at_reset(&PERIODIC, b"");
    let mut events = Vec::new();
    assert_eq!(board.run_observed(&mut hart, 20_000, &mut events), DONE);
    // The interrupt is a step of its own, and the handler reads the time in its first instruction.
    let calls: Vec<u64> = board
        .held(RAM0.base + 1024, 88)
        .chunks(8)
        .map(|word| u64::from_le_bytes(word.try_into().unwrap()))
        .collect();
    let mut wanted: Vec<u64> = (1..=10).map(|n| 1000 * n + 1).collect();
    wanted.push(0);
    assert_eq!(calls, wanted);
    let taken = events.iter().filter(
        |event| matches!(event, HartEvent::Interrupt { cause, .. } if *cause == 1 << 63 | 7),
    );
    assert_eq!(
        (taken.count(), hart.read_csr(CSR_MCAUSE)),
        (10, 1 << 63 | 7)
    );
}

/// `mtimecmp` starts at 0, so a program that enables the timer interrupt before it sets a time is
/// interrupted at once (`D-VIRT-RESET`).
#[test]
fn a_forgotten_mtimecmp_interrupts_at_once() {
    let (mut board, mut hart) = at_reset(&[0x0000_0013; 4], b"");
    hart.write_csr(CSR_MIE, 1 << 7);
    hart.write_csr(CSR_MSTATUS, 1 << 3);
    board.run(&mut hart, 1);
    assert_eq!(hart.read_csr(CSR_MCAUSE), 1 << 63 | 7);
    assert_eq!(hart.read_csr(CSR_MCYCLE), 1);
}

/// A hart calls itself through `msip`: the next instruction is already the handler's, and a write of
/// 0 ends the interrupt.
#[test]
fn a_program_calls_itself_through_msip() {
    let (mut board, mut hart) = at_reset(&CALLED, b"");
    assert_eq!(board.run(&mut hart, 100), DONE);
    let (cause, pending, missed) = (hart.read_x(10), hart.read_x(11), hart.read_x(12));
    // Bit 7 is the timer's, whose time was never set.
    assert_eq!((cause, pending, missed), (1 << 63 | 3, 1 << 7, 0));
}

/// `time` is `mtime`, a write moves both, and `mcycle` goes on counting steps.
#[test]
fn a_program_reads_one_clock_in_two_places() {
    let (mut board, mut hart) = at_reset(&CLOCKS, b"");
    assert_eq!(board.run(&mut hart, CLOCKS.len() as u64), Stop::Steps);
    let read = [10, 11, 12, 13, 14].map(|x| hart.read_x(x));
    assert_eq!(read, [1, 2, 3, 1, 6]);
    assert_eq!((board.clint0().mtime(), hart.read_csr(CSR_MCYCLE)), (3, 7));
}

/// A driver that polls the line status sends each character as the one before it leaves, at the rate
/// of the line: with everything at its reset value, 7 bits at 230,400 baud.
#[test]
fn a_program_prints_at_the_rate_of_the_line() {
    let message = b"hello from the second board\n";
    let (mut board, mut hart) = at_reset(&PRINT, b"");
    board.place(RAM0.base + 4 * PRINT.len() as u64, message);
    assert_eq!(board.run(&mut hart, 100_000), DONE);
    let time = board.clint0().mtime();
    // 5 data bits: the format a program that sets none gets.
    let shown: Vec<u8> = message.iter().map(|byte| byte & 0x1F).collect();
    assert_eq!(board.uart0().sent().len(), message.len() - 2);
    assert_eq!(board.console(), shown);
    let characters = message.len() as u64 - 2;
    assert!(
        (304 * characters..304 * characters + 60).contains(&time),
        "{time}"
    );
    let notes = board.uart0().notes();
    assert_eq!(
        (notes.lost_characters, notes.without_a_divisor),
        (0, message.len() as u64)
    );
}

/// Characters arrive at the rate of the line and are sent back at the same rate, so none is lost.
#[test]
fn a_program_echoes_what_it_receives() {
    let input = b"forty-two characters, which is more than 16";
    let (mut board, mut hart) = at_reset(&ECHO, input);
    assert_eq!(board.run(&mut hart, 30_000), Stop::Steps);
    assert_eq!(board.uart0().unread(), 0);
    assert_eq!(board.console(), input);
    assert_eq!(board.uart0().notes(), tl16c550c::Notes::default());
}

/// A recording waits for a program that does not read: with the FIFOs off, one character has a place.
/// The format has 5 data bits.
#[test]
fn a_recording_waits_for_a_place() {
    let (mut board, mut hart) = at_reset(&[0x0000_006f], b"abc");
    assert_eq!(board.uart0.access(3, B, Some(0)), Ok(0));
    assert_eq!(board.run(&mut hart, 10_000), Stop::Steps);
    assert_eq!(board.uart0().unread(), 2);
    assert_eq!(board.uart0.access(0, B, None), Ok(u64::from(b'a' & 0x1F)));
    assert_eq!(board.run(&mut hart, 400), Stop::Steps);
    assert_eq!(board.uart0.access(0, B, None), Ok(u64::from(b'b' & 0x1F)));
}

/// A program that reports a failure has executed nothing after it, and the run stays ended.
#[test]
fn a_program_says_that_it_failed() {
    let (mut board, mut hart) = at_reset(&FAIL, b"");
    let failed = Stop::Asked(Ask::Fail(2));
    assert_eq!(board.run(&mut hart, 100), failed);
    let after = (hart.pc(), hart.read_csr(CSR_MCYCLE), hart.read_x(10));
    assert_eq!(after, (RAM0.base + 16, 4, 0));
    assert_eq!(board.run(&mut hart, 100), failed);
    assert_eq!(hart.pc(), RAM0.base + 16, "the run went on");
}

/// Each request ends the run on the last step of its budget too.
#[test]
fn a_run_ends_with_the_instruction_that_asks() {
    for (word, ask) in [
        (0x5555, Ask::Pass(0)),
        (0x3333, Ask::Fail(0)),
        (0x7777, Ask::Reset),
    ] {
        let (mut board, mut hart) = at_reset(&[0x00e3_a023], b""); // sw x14, 0, x7
        hart.write_x(7, TEST0.base);
        hart.write_x(14, word);
        assert_eq!(board.run(&mut hart, 1), Stop::Asked(ask));
    }
}

/// A word with no meaning is an illegal instruction, and whoever watches the run is told.
#[test]
fn a_word_with_no_meaning_traps() {
    let (mut board, mut hart) = at_reset(&[0xFFFF_FFFF], b"");
    hart.write_csr(CSR_MTVEC, RAM0.base + 0x100);
    let mut events = Vec::new();
    assert_eq!(board.run_observed(&mut hart, 1, &mut events), Stop::Steps);
    let (at, handler) = (RAM0.base, RAM0.base + 0x100);
    let trap = HartEvent::Trap {
        cause: 2,
        tval: 0xFFFF_FFFF,
        epc: at,
        from: PrivilegeMode::M,
        to: PrivilegeMode::M,
        handler,
    };
    assert_eq!((events, hart.pc()), (vec![trap], handler));
}

#[test]
fn an_image_outside_ram_is_refused_whole() {
    let mut board = Virtboard::new(b"");
    let end = RAM0.base + RAM0.size;
    for addr in [0, RAM0.base - 1, end - 3, end, u64::MAX - 1] {
        assert_eq!(
            board.load_image(addr, &[1; 4]),
            Err(OutsideRam),
            "{addr:#x}"
        );
    }
    assert_eq!(board.load_image(end - 4, &[7; 4]), Ok(()));
    assert_eq!(board.held(end - 5, 5), [0, 7, 7, 7, 7]);
    assert_eq!(board.read_ram(end - 5, &mut [0; 6]), Err(OutsideRam));
}

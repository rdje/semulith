//! The board against the laboratory and the second board, against its own decisions, and running programs.
use super::map::{CLINT0, DISK0, PLIC0, RAM0, TEST0, UART0};
use super::*;
use crate::finisher::Ask;
use crate::laboratory::{self, requests, Board};
use crate::virtio_blk::{
    DEVICE_NEEDS_RESET, DRIVER_FEATURES, DRIVER_FEATURES_SEL, F_FLUSH, F_VERSION_1, INTERRUPT_ACK,
    INTERRUPT_STATUS, QUEUE_DESC, QUEUE_DEVICE, QUEUE_DRIVER, QUEUE_NOTIFY, QUEUE_NUM, QUEUE_READY,
    SECTOR, STATUS,
};
use crate::{clint, plic, tl16c550c, virtboard};
use semulith_core::env::AccessWidth::{B, D, W};
use semulith_core::env::Failure;
use semulith_core::state_rv64gc::{CSR_MCAUSE, CSR_MIE, CSR_MIP, CSR_MSTATUS};
use semulith_verify::guests_rv64gc::GUESTS;

impl Board for Computer {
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

/// A disk of eight sectors; each byte of sector s is 0xa0 + s.
fn disk() -> VirtioBlk {
    let image = (0..8 * SECTOR).map(|at| 0xA0 + (at / SECTOR) as u8);
    VirtioBlk::new(image.collect())
}

/// The board as it is after its reset.
fn board() -> Computer {
    Computer::new(b"", disk())
}

/// As on the second board (`virtboard/tests.rs`): five guests look at the timer, whose level is on
/// after the reset, and one checks that nothing answers where this board has its timer.
#[test]
fn every_laboratory_guest_runs_unchanged() {
    let mut as_reset = 0;
    let mut sees_the_timer = Vec::new();
    for guest in GUESTS.iter().filter(|guest| guest.refusals.is_empty()) {
        if guest.name == "guest-no-device" {
            continue;
        }
        let run = |quiet: bool| {
            let mut board = board();
            if quiet {
                store(&mut board, CLINT0.base + clint::MTIMECMP, D, u64::MAX);
            }
            laboratory::runs_unchanged(guest, &mut board)?;
            assert_eq!(board.plic0, Plic::new(map::PLIC0_SHAPE), "{}", guest.name);
            assert_eq!(board.disk0, disk(), "{}", guest.name);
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
    laboratory::ram_answers_alike(&mut board(), RAM0);
}

/// `D-COMP-LIKE-VIRTBOARD`: the shared regions are in the same places, and each request to one gets
/// the answer that the second board gives.
#[test]
fn what_it_shares_with_the_second_board_answers_alike() {
    use virtboard::map as there;
    let shared = [
        (RAM0, there::RAM0),
        (UART0, there::UART0),
        (CLINT0, there::CLINT0),
        (TEST0, there::TEST0),
    ];
    let (mut here, mut second) = (board(), Virtboard::new(b""));
    for (region, same) in shared {
        assert_eq!(region, same);
        let end = region.base + region.size.min(0x1_0000);
        for addr in region.base - 8..end + 8 {
            for request in requests(addr) {
                assert_eq!(
                    here.request(request),
                    second.request(request),
                    "{request:x?}"
                );
            }
        }
    }
    assert_eq!(here.base.uart0(), second.uart0());
    assert_eq!(here.base.clint0(), second.clint0());
    assert_eq!(here.base.test0(), second.test0());
}

/// `D-COMP-ACCESS-POLICY` over the two new regions and past their edges: a device answers loads and
/// stores as it does alone, and every other request is refused and changes nothing.
#[test]
fn a_new_device_answers_only_what_the_policy_lists() {
    let mut board = board();
    let mut answered = [0; 2];
    let all = |base: u64, from: u64, to: u64| base + from - 8..base + to + 8;
    let plic = [
        all(PLIC0.base, 0, 0x200),
        all(PLIC0.base, plic::PENDING, plic::PENDING + 0x20),
        all(PLIC0.base, plic::ENABLE, plic::ENABLE + 0x200),
        all(PLIC0.base, plic::THRESHOLD, plic::THRESHOLD + 0x3000),
        all(PLIC0.base, PLIC0.size, PLIC0.size),
    ];
    let disk = [all(DISK0.base, 0, DISK0.size)];
    let places = plic.into_iter().flatten().map(|addr| (0, PLIC0, addr));
    for (number, region, addr) in
        places.chain(disk.into_iter().flatten().map(|addr| (1, DISK0, addr)))
    {
        for request in requests(addr) {
            let (width, data) = match request {
                Request::Load { width, .. } => (width, None),
                Request::Store { width, data, .. } => (width, Some(data)),
                _ => (B, None),
            };
            let plain = matches!(request, Request::Load { .. } | Request::Store { .. });
            let (mut plic, mut disk) = (board.plic0.clone(), board.disk0.clone());
            let inside = region.offset(addr, width.bytes()).filter(|_| plain);
            let expected = inside.map(|offset| match (number, data) {
                (0, None) => plic.load(offset, width),
                (0, Some(data)) => plic.store(offset, width, data).map(|()| 0),
                (_, None) => disk.load(offset, width),
                (_, Some(data)) => disk.store(offset, width, data).map(|()| 0),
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
            assert_eq!((&board.plic0, &board.disk0), (&plic, &disk), "{request:x?}");
            answered[number] += u32::from(answer.is_ok());
        }
    }
    // Loads and stores: 32 bits at every word that the ranges above reach inside the region; and 32 bits
    // everywhere, 8 and 16 in the configuration space.
    let words = [0x208, 0x30, 0x210, 0x3010, 8].map(|bytes: u32| bytes / 4);
    let configuration = 0xF00;
    let disk = 0x1000 / 4 + configuration / 2 + configuration;
    assert_eq!(answered, [2 * words.iter().sum::<u32>(), 2 * disk]);
}

#[test]
fn nothing_answers_between_the_regions() {
    let mut board = board();
    for addr in [
        0,
        0xF_FFF8,
        0x10_1000,
        0x201_0000,
        0xBFF_FFF8,
        0xC60_0000,
        0xFFF_FFF8,
        0x1000_0008,
        0x1000_0FF8,
        0x1000_2000,
        0x7FFF_FFF8,
        0x8800_0000,
    ] {
        for request in requests(addr) {
            let answer = board.request(request);
            assert_eq!(answer, Err(Failure::AccessFault.into()), "{request:x?}");
        }
    }
}

fn store(board: &mut Computer, addr: u64, width: AccessWidth, data: u64) {
    let request = Request::Store { width, addr, data };
    assert_eq!(board.request(request), Ok(Response::StoreDone));
}

fn load(board: &mut Computer, addr: u64) -> u64 {
    match board.request(Request::Load { width: W, addr }) {
        Ok(Response::Load(value)) => value,
        other => panic!("{addr:#x}: {other:?}"),
    }
}

/// The hart about to run `words`, at the start of RAM.
fn runs(board: &mut Computer, words: &[u32]) -> ArchitecturalState {
    let image: Vec<u8> = words.iter().flat_map(|word| word.to_le_bytes()).collect();
    board.place(RAM0.base, &image);
    ArchitecturalState::zeroed_at(RAM0.base)
}

/// Where the driver of these tests has its queue and its request.
const TABLE: u64 = RAM0.base + 0x1000;
const AVAILABLE: u64 = RAM0.base + 0x2000;
const USED: u64 = RAM0.base + 0x3000;
const HEADER: u64 = RAM0.base + 0x4000;
const ANSWER: u64 = RAM0.base + 0x4100;
const DATA: u64 = RAM0.base + 0x5000;

/// Start the disk as a driver does, with a queue of eight descriptors.
fn start(board: &mut Computer, first: u32) {
    let mut write = |offset, data: u32| store(board, DISK0.base + offset, W, data.into());
    for status in [0, 1, 3] {
        write(STATUS, status);
    }
    for (word, features) in [(0, first), (1, F_VERSION_1)] {
        write(DRIVER_FEATURES_SEL, word);
        write(DRIVER_FEATURES, features);
    }
    write(STATUS, 11);
    write(QUEUE_NUM, 8);
    for (offset, address) in [
        (QUEUE_DESC, TABLE),
        (QUEUE_DRIVER, AVAILABLE),
        (QUEUE_DEVICE, USED),
    ] {
        write(offset, address as u32);
        write(offset + 4, (address >> 32) as u32);
    }
    write(QUEUE_READY, 1);
    write(STATUS, 15);
    for addr in [AVAILABLE, USED] {
        board.place(addr, &[0; 68]);
    }
}

/// One request in the descriptors 0 to 2, offered as number `n` of this driver's, with its data at
/// `at`. Type 0 reads the disk and type 1 writes it.
fn offer(board: &mut Computer, n: u16, kind: u32, sector: u64, at: u64) {
    let header = u128::from(kind) | u128::from(sector) << 64;
    board.place(HEADER, &header.to_le_bytes());
    let into = if kind == 0 { 3 } else { 1 };
    for (number, (addr, len, flags)) in
        (0_u64..).zip([(HEADER, 16_u32, 1_u16), (at, 512, into), (ANSWER, 1, 2)])
    {
        let entry = u128::from(addr)
            | u128::from(len) << 64
            | u128::from(flags) << 96
            | u128::from(number as u16 + 1) << 112;
        board.place(TABLE + 16 * number, &entry.to_le_bytes());
    }
    board.place(ANSWER, &[0xFF]);
    board.place(AVAILABLE + 2, &(n + 1).to_le_bytes());
    store(board, DISK0.base + QUEUE_NOTIFY, W, 0);
}

const NOPS: [u32; 1] = [0x0000_006f]; // jal x0, 0

/// `D-COMP-DISK-TIME`: the request is carried out as `mtime` reaches the time of the notification and
/// 1,000, the one after it 1,000 ticks later, and nothing shows before.
#[test]
fn the_disk_works_every_thousand_ticks() {
    let mut board = board();
    let mut hart = runs(&mut board, &NOPS);
    board.run(&mut hart, 77);
    start(&mut board, F_FLUSH);
    offer(&mut board, 0, 0, 2, DATA);
    // The same three descriptors once more: a second read of the sector.
    board.place(AVAILABLE + 2, &2_u16.to_le_bytes());
    let given_back = |board: &Computer| {
        (
            board.held(USED + 2, 1)[0],
            board.held(DATA, 1)[0],
            board.disk0.interrupts(),
        )
    };
    board.run(&mut hart, 999);
    assert_eq!(given_back(&board), (0, 0, false));
    board.run(&mut hart, 1);
    assert_eq!(given_back(&board), (1, 0xA2, true));
    assert_eq!(board.held(DATA, 512), [0xA2; 512]);
    assert_eq!(board.held(ANSWER, 1), [0]);
    board.run(&mut hart, 999);
    assert_eq!(given_back(&board).0, 1);
    board.run(&mut hart, 1);
    assert_eq!(given_back(&board).0, 2);
    assert!(board.disk0.is_notified(), "it looks once more");
    board.run(&mut hart, 1000);
    assert!(!board.disk0.is_notified(), "and finds nothing");
    assert_eq!(board.base.clint0().mtime(), 77 + 3000);
}

const SLEEP: [u32; 4] = [
    0x1050_0073, // wfi: until an interrupt that mie enables is pending
    0xc010_2573, // csrrs x10, time, x0
    0x3440_25f3, // csrrs x11, mip, x0
    0x1440_2673, // csrrs x12, sip, x0
];

/// The controller's two contexts, and both of the hart's levels (`D-COMP-PLIC-SHAPE`): each context
/// wakes the hart in the step after the disk has worked, and shows in its own bit alone.
#[test]
fn the_disk_wakes_the_hart_through_the_controller() {
    for (context, bit) in [(0, 11), (1, 9)] {
        let mut board = board();
        let mut hart = runs(&mut board, &SLEEP);
        hart.write_csr(CSR_MIE, 1 << bit);
        store(&mut board, PLIC0.base + 4, W, 7);
        let enable = PLIC0.base + plic::ENABLE + plic::ENABLE_STRIDE * context;
        store(&mut board, enable, W, 1 << map::DISK0_SOURCE);
        start(&mut board, F_FLUSH);
        offer(&mut board, 0, 0, 2, DATA);
        board.run(&mut hart, 1100);
        // The first step waits, the last one that waits ends at 1,000, and the next instruction runs then.
        assert_eq!(hart.read_x(10), 1000, "context {context}");
        assert_eq!(hart.read_x(11) & !(1 << 7), 1 << bit);
        // The driver takes it: the claim, the disk's acknowledgement, the completion.
        let claim = PLIC0.base + plic::THRESHOLD + plic::CONTEXT_STRIDE * context + plic::CLAIM;
        assert_ne!(board.external, [false; 2]);
        assert_eq!(load(&mut board, claim), map::DISK0_SOURCE as u64);
        assert_eq!(board.external, [false; 2], "the claim has taken it");
        assert_eq!(load(&mut board, DISK0.base + INTERRUPT_STATUS), 1);
        store(&mut board, DISK0.base + INTERRUPT_ACK, W, 1);
        board.run(&mut hart, 1);
        store(&mut board, claim, W, map::DISK0_SOURCE as u64);
        assert_eq!(load(&mut board, claim), 0, "nothing is left to take");
        assert_eq!(board.external, [false; 2]);
        board.run(&mut hart, 1);
        assert_eq!(hart.read_csr(CSR_MIP) & !(1 << 7), 0);
    }
}

const ECHO: [u32; 30] = [
    0x01c0_00ef, // jal x1, start: x1: the handler, the next instruction
    0x0043_a403, // lw x8, x7, 4: the claim
    0x0003_4483, // lbu x9, x6, 0: RBR
    0x0093_0023, // sb x9, 0, x6: THR
    0x0083_a223, // sw x8, 4, x7: the completion
    0x0015_0513, // addi x10, x10, 1: one more call
    0x3020_0073, // mret
    0x3050_9073, // csrrw x0, mtvec, x1
    0x1000_0337, // lui x6, 0x10000: the serial port
    0x0830_0413, // addi x8, x0, 0x83
    0x0083_01a3, // sb x8, 3, x6: LCR: 8 data bits, and the divisor
    0x0010_0413, // addi x8, x0, 1
    0x0083_0023, // sb x8, 0, x6: DLL = 1
    0x0003_00a3, // sb x0, 1, x6: DLM = 0
    0x0c00_02b7, // lui x5, 0xc000: the interrupt controller
    0x0282_a423, // sw x8, 40, x5: source 10 has priority 1
    0x0c00_23b7, // lui x7, 0xc002
    0x4000_0493, // addi x9, x0, 1024
    0x0093_a023, // sw x9, 0, x7: context 0 may take source 10
    0x0c20_03b7, // lui x7, 0xc200: its threshold is 0
    0x0030_0413, // addi x8, x0, 3
    0x0083_01a3, // sb x8, 3, x6: LCR: 8 data bits
    0x0010_0413, // addi x8, x0, 1
    0x0083_00a3, // sb x8, 1, x6: IER: received data
    0x0000_1437, // lui x8, 0x1
    0x8004_0413, // addi x8, x8, -2048
    0x3044_2073, // csrrs x0, mie, x8: MEIE
    0x3004_6073, // csrrsi x0, mstatus, 8: MIE
    0x1050_0073, // wfi
    0xffdf_f06f, // jal x0, wait
];

/// The serial port interrupts for each character that comes, and the program sends it back. Between
/// two characters the hart sleeps: 434 ticks each at 230,400 baud, with ten bits.
#[test]
fn a_program_is_called_for_each_character() {
    let input = b"interrupted by every one of these";
    let mut board = Computer::new(input, disk());
    let mut hart = runs(&mut board, &ECHO);
    let steps = 434 * (input.len() as u64 + 1);
    assert_eq!(board.run(&mut hart, steps + 100), Stop::Steps);
    assert_eq!(hart.read_x(10), input.len() as u64, "one call for each");
    assert_eq!(hart.read_x(8), map::UART0_SOURCE as u64);
    assert_eq!(board.console(), input);
    assert_eq!(board.base.uart0().notes(), tl16c550c::Notes::default());
}

const RESERVE: [u32; 4] = [
    0x1002_b52f, // lr.d x10, (x5): a reservation for the 8 bytes at x5
    0x0003_5603, // lhu x12, x6, 0: the used ring's index
    0xfe06_0ee3, // beq x12, x0, -4: until the disk has given the request back
    0x1872_b6af, // sc.d x13, x7, (x5)
];

/// `D-COMP-DISK-MEMORY`: a store-conditional fails when the disk has written to the reserved bytes
/// since the load-reserved: to the data, to the ring or to the answer. It succeeds beside them.
#[test]
fn a_write_of_the_disk_ends_a_reservation() {
    for (reserved, fails) in [
        (DATA, true),
        (DATA + 504, true),
        (DATA - 8, false),
        (DATA + 512, false),
        (USED, true),
        (USED + 8, true),
        (USED + 16, false),
        (ANSWER, true),
        (HEADER, false),
        (TABLE, false),
        (AVAILABLE, false),
    ] {
        let mut board = board();
        let mut hart = runs(&mut board, &RESERVE);
        start(&mut board, F_FLUSH);
        offer(&mut board, 0, 0, 2, DATA);
        hart.write_x(5, reserved);
        hart.write_x(6, USED + 2);
        board.run(&mut hart, 1010);
        assert_eq!(hart.read_x(12), 1, "the request has come back");
        assert_eq!(hart.read_x(13), u64::from(fails), "{reserved:#x}");
    }
}

/// What the disk writes is what the next instruction fetches, and what a program wrote is what the
/// disk reads.
#[test]
fn the_disk_and_the_hart_see_one_memory() {
    let mut board = board();
    let mut hart = runs(&mut board, &NOPS);
    start(&mut board, F_FLUSH);
    // Sector 2 is a word that has no meaning, 0xa2a2_a2a2, and comes over the loop that is running.
    offer(&mut board, 0, 0, 2, RAM0.base);
    board.run(&mut hart, 1000);
    assert_eq!(hart.pc(), RAM0.base);
    board.run(&mut hart, 1);
    assert_ne!(hart.pc(), RAM0.base, "the loop is gone");

    let mut hart = runs(&mut board, &[0x0062_b023, 0x0000_006f]); // sd x6, 0, x5; jal x0, 0
    hart.write_x(5, DATA);
    hart.write_x(6, 0x1122_3344_5566_7788);
    board.run(&mut hart, 1);
    offer(&mut board, 1, 1, 5, DATA);
    board.run(&mut hart, 1000);
    offer(&mut board, 2, 0, 5, DATA + 0x1000);
    board.run(&mut hart, 1000);
    assert_eq!(
        board.held(DATA + 0x1000, 8),
        0x1122_3344_5566_7788_u64.to_le_bytes()
    );
}

/// RAM is all that the disk reaches: a part of a request in a device's region, or past the end of
/// RAM, stops the disk, and it writes nothing there.
#[test]
fn the_disk_reaches_ram_alone() {
    for at in [
        UART0.base,
        CLINT0.base,
        DISK0.base,
        RAM0.base + RAM0.size - 511,
        0,
    ] {
        let mut board = board();
        let mut hart = runs(&mut board, &NOPS);
        start(&mut board, F_FLUSH);
        offer(&mut board, 0, 0, 2, at);
        let (serial, timer) = (
            board.base.uart0().sent().to_vec(),
            load(&mut board, CLINT0.base),
        );
        board.run(&mut hart, 1000);
        let status = load(&mut board, DISK0.base + STATUS);
        assert_eq!(status, u64::from(15 | DEVICE_NEEDS_RESET), "{at:#x}");
        assert_eq!(board.held(USED, 16), [0; 16]);
        assert_eq!(board.base.uart0().sent(), serial);
        assert_eq!(load(&mut board, CLINT0.base), timer);
        assert_eq!(board.held(RAM0.base + RAM0.size - 511, 511), [0; 511]);
    }
}

/// `D-COMP-RESET` and `D-COMP-DISK-POWER`: a reset leaves the disk as it is, a loss of power takes
/// what no flush made stable, and either leaves the disk's registers at their start.
#[test]
fn a_reset_keeps_the_disk_and_a_loss_of_power_what_is_stable() {
    for (accepted, power_goes, wanted) in [
        (F_FLUSH, false, 0x77),
        (F_FLUSH, true, 0xA3),
        (0, true, 0x77),
    ] {
        let mut board = board();
        let mut hart = runs(&mut board, &NOPS);
        start(&mut board, accepted);
        board.place(DATA, &[0x77; 512]);
        offer(&mut board, 0, 1, 3, DATA);
        board.run(&mut hart, 1000);
        assert_eq!(board.held(ANSWER, 1), [0]);
        let (input, mut disk0) = board.into_parts();
        if power_goes {
            disk0 = VirtioBlk::new(disk0.power_off());
        }
        let mut board = Computer::new(&input, disk0);
        assert_eq!(load(&mut board, DISK0.base + STATUS), 0);
        assert_eq!(board.held(DATA, 8), [0; 8], "RAM is gone either way");
        let mut hart = runs(&mut board, &NOPS);
        start(&mut board, F_FLUSH);
        offer(&mut board, 0, 0, 3, DATA);
        board.run(&mut hart, 1000);
        assert_eq!(board.held(DATA, 512), [wanted; 512]);
    }
}

/// The run ends with the instruction that asks for it, on the last step of its budget too, and stays
/// ended. The serial line's input that has not come goes to the next start.
#[test]
fn a_run_ends_as_on_the_second_board() {
    for steps in [1, 100] {
        let mut board = Computer::new(b"later", disk());
        let mut hart = runs(&mut board, &[0x00e3_a023, 0x0015_0513]); // sw x14, 0, x7; addi x10, x10, 1
        hart.write_x(7, TEST0.base);
        hart.write_x(14, 0x7777);
        for _ in 0..2 {
            assert_eq!(board.run(&mut hart, steps), Stop::Asked(Ask::Reset));
            assert_eq!((hart.pc(), hart.read_x(10)), (RAM0.base + 4, 0));
        }
        assert_eq!(board.into_parts().0, b"later");
    }
}

const FIRST: [u32; 3] = [
    0xc010_2573, // csrrs x10, time, x0
    0xc010_25f3, // csrrs x11, time, x0
    0x3440_2673, // csrrs x12, mip, x0
];

/// The hart has its inputs from the first step on, and those of the moment: the time goes on by one
/// from step to step, and the timer's level is on after the reset, for `mtimecmp` is 0.
#[test]
fn the_hart_has_its_inputs_before_every_step() {
    let mut board = board();
    let mut hart = runs(&mut board, &FIRST);
    board.run(&mut hart, 3);
    let read = [10, 11, 12].map(|x| hart.read_x(x));
    assert_eq!(read, [0, 1, 1 << 7]);
    let mut hart = runs(&mut board, &FIRST);
    hart.write_csr(CSR_MIE, 1 << 7);
    hart.write_csr(CSR_MSTATUS, 1 << 3);
    board.run(&mut hart, 1);
    assert_eq!(hart.read_csr(CSR_MCAUSE), 1 << 63 | 7);
}

/// `D-COMP-PLIC-SHAPE`: 95 sources whose priorities have 3 bits, and no other.
#[test]
fn the_controller_has_the_shape_that_the_board_declares() {
    let mut board = board();
    for (source, wanted) in [(0, 0), (1, 7), (94, 7), (95, 7), (96, 0)] {
        store(&mut board, PLIC0.base + 4 * source, W, 0xFF);
        assert_eq!(
            load(&mut board, PLIC0.base + 4 * source),
            wanted,
            "source {source}"
        );
    }
    for (context, wanted) in [(0, 0xFFFF_FFFE), (1, 0xFFFF_FFFE), (2, 0)] {
        let enable = PLIC0.base + plic::ENABLE + plic::ENABLE_STRIDE * context;
        store(&mut board, enable, W, u64::MAX);
        assert_eq!(load(&mut board, enable), wanted, "context {context}");
    }
}

/// A disk that is reset while it works forgets the request, and the next one takes its whole time.
#[test]
fn a_disk_that_is_reset_begins_anew() {
    let mut board = board();
    let mut hart = runs(&mut board, &NOPS);
    start(&mut board, F_FLUSH);
    offer(&mut board, 0, 0, 2, DATA);
    board.run(&mut hart, 700);
    start(&mut board, F_FLUSH);
    board.run(&mut hart, 1000);
    assert_eq!(
        board.held(USED, 16),
        [0; 16],
        "nobody has notified it since"
    );
    offer(&mut board, 0, 0, 3, DATA);
    board.run(&mut hart, 999);
    assert_eq!(board.held(USED, 16), [0; 16]);
    board.run(&mut hart, 1);
    assert_eq!(
        (board.held(USED + 2, 1)[0], board.held(DATA, 1)[0]),
        (1, 0xA3)
    );
}

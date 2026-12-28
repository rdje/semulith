//! The board against the laboratory and the second board, against its own decisions, and running programs.
use super::map::{CLINT0, DISK0, NET0, PLIC0, RAM0, TEST0, UART0};
use super::*;
use crate::finisher::Ask;
use crate::laboratory::{self, requests, Board};
use crate::virtio_blk::{
    DEVICE_NEEDS_RESET, DRIVER_FEATURES, DRIVER_FEATURES_SEL, F_FLUSH, F_VERSION_1, INTERRUPT_ACK,
    INTERRUPT_STATUS, QUEUE_DESC, QUEUE_DEVICE, QUEUE_DRIVER, QUEUE_NOTIFY, QUEUE_NUM, QUEUE_READY,
    SECTOR, STATUS,
};
use crate::{clint, plic, tl16c550c, virtboard, virtio_blk, virtio_net};
use semulith_core::env::AccessWidth::{B, D, W};
use semulith_core::env::{AccessWidth, Failure};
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
            assert_eq!(board.net0, VirtioNet::new(NET0_ADDRESS), "{}", guest.name);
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

/// `D-COMP-ACCESS-POLICY` over the three new regions and past their edges: a device answers loads and
/// stores as it does alone, and every other request is refused and changes nothing.
#[test]
fn a_new_device_answers_only_what_the_policy_lists() {
    let mut board = board();
    let mut answered = [0; 3];
    let all = |base: u64, from: u64, to: u64| base + from - 8..base + to + 8;
    let plic = [
        all(PLIC0.base, 0, 0x200),
        all(PLIC0.base, plic::PENDING, plic::PENDING + 0x20),
        all(PLIC0.base, plic::ENABLE, plic::ENABLE + 0x200),
        all(PLIC0.base, plic::THRESHOLD, plic::THRESHOLD + 0x3000),
        all(PLIC0.base, PLIC0.size, PLIC0.size),
    ];
    // The disk's region ends where the card's begins, and each device answers its own part alone.
    let places = plic.into_iter().flatten().map(|addr| (0, PLIC0, addr));
    let disk = all(DISK0.base, 0, DISK0.size).map(|addr| (1, DISK0, addr));
    let net = all(NET0.base, 0, NET0.size).map(|addr| (2, NET0, addr));
    for (number, region, addr) in places.chain(disk).chain(net) {
        let region = if [DISK0, NET0].contains(&region) {
            // The eight bytes before and after belong to the neighbour.
            [DISK0, NET0]
                .into_iter()
                .find(|r| r.offset(addr, 1).is_some())
        } else {
            Some(region)
        };
        let number = match region {
            Some(region) if region == DISK0 => 1,
            Some(region) if region == NET0 => 2,
            _ => number,
        };
        for request in requests(addr) {
            let (width, data) = match request {
                Request::Load { width, .. } => (width, None),
                Request::Store { width, data, .. } => (width, Some(data)),
                _ => (B, None),
            };
            let plain = matches!(request, Request::Load { .. } | Request::Store { .. });
            let (mut plic, mut disk) = (board.plic0.clone(), board.disk0.clone());
            let mut net = board.net0.clone();
            let inside = region
                .and_then(|region| region.offset(addr, width.bytes()))
                .filter(|_| plain);
            let expected = inside.map(|offset| match (number, data) {
                (0, None) => plic.load(offset, width),
                (0, Some(data)) => plic.store(offset, width, data).map(|()| 0),
                (1, None) => disk.load(offset, width),
                (1, Some(data)) => disk.store(offset, width, data).map(|()| 0),
                (_, None) => net.load(offset, width),
                (_, Some(data)) => net.store(offset, width, data).map(|()| 0),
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
            assert_eq!(board.net0, net, "{request:x?}");
            answered[number] += u32::from(answer.is_ok());
        }
    }
    // Loads and stores: 32 bits at every word that the ranges above reach inside the region; and 32 bits
    // everywhere, 8 and 16 in the configuration space.
    let words = [0x208, 0x30, 0x210, 0x3010, 8].map(|bytes: u32| bytes / 4);
    let configuration = 0xF00;
    let either = 0x1000 / 4 + configuration / 2 + configuration;
    // The eight bytes of each that the other's range reaches too are asked twice.
    let [disk, net] = [either + 2 + 4 + 8, either + 2];
    assert_eq!(answered, [2 * words.iter().sum::<u32>(), 2 * disk, 2 * net]);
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
        0x1000_3000,
        0x1000_8FF8,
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

/// `D-COMP-DEVICE-MEMORY`: a store-conditional fails when the disk has written to the reserved bytes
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
/// RAM, stops the disk, and it writes nothing there. A read would touch that part and a flush would not.
#[test]
fn the_disk_reaches_ram_alone() {
    let places = [
        UART0.base,
        CLINT0.base,
        DISK0.base,
        RAM0.base + RAM0.size - 511,
        0,
    ];
    for (at, kind) in places.into_iter().flat_map(|at| [(at, 0), (at, 4)]) {
        let mut board = board();
        let mut hart = runs(&mut board, &NOPS);
        start(&mut board, F_FLUSH);
        offer(&mut board, 0, kind, if kind == 0 { 2 } else { 0 }, at);
        let (serial, timer) = (
            board.base.uart0().sent().to_vec(),
            load(&mut board, CLINT0.base),
        );
        board.run(&mut hart, 1000);
        let status = load(&mut board, DISK0.base + STATUS);
        assert_eq!(status, u64::from(15 | DEVICE_NEEDS_RESET), "{at:#x}");
        assert!(board.rests(), "a disk that has stopped does nothing more");
        assert_eq!(board.held(USED, 16), [0; 16]);
        assert_eq!(board.base.uart0().sent(), serial);
        assert_eq!(load(&mut board, CLINT0.base), timer);
        assert_eq!(board.held(RAM0.base + RAM0.size - 511, 511), [0; 511]);
    }
}

/// Section 2.7.5.2: a chain has at most 2^32 bytes. One byte more and the disk stops, though every part is in
/// RAM and a flush touches none of them.
#[test]
fn a_chain_has_at_most_four_gigabytes() {
    const LONG_TABLE: u64 = RAM0.base + 0x8000;
    const PARTS: u64 = (1 << 32) / RAM0.size;
    // The header and the status are the other 17 bytes.
    for (last, stops) in [(RAM0.size - 17, false), (RAM0.size - 16, true)] {
        let mut board = board();
        let mut hart = runs(&mut board, &NOPS);
        start(&mut board, F_FLUSH);
        for (offset, data) in [
            (QUEUE_READY, 0),
            (QUEUE_NUM, 64),
            (QUEUE_DESC, LONG_TABLE as u32),
            (QUEUE_READY, 1),
        ] {
            store(&mut board, DISK0.base + offset, W, data.into());
        }
        offer(&mut board, 0, 4, 0, DATA);
        let data = (1..=PARTS).map(|number| {
            (
                RAM0.base,
                if number < PARTS { RAM0.size } else { last },
                3_u16,
            )
        });
        let parts = [(HEADER, 16, 1)]
            .into_iter()
            .chain(data)
            .chain([(ANSWER, 1, 2)]);
        for (number, (addr, len, flags)) in (0_u64..).zip(parts) {
            let entry = u128::from(addr)
                | u128::from(len) << 64
                | u128::from(flags) << 96
                | u128::from(number + 1) << 112;
            board.place(LONG_TABLE + 16 * number, &entry.to_le_bytes());
        }
        board.run(&mut hart, 1000);
        let status = load(&mut board, DISK0.base + STATUS);
        assert_eq!(
            status & u64::from(DEVICE_NEEDS_RESET) != 0,
            stops,
            "{last:#x}"
        );
        assert_eq!(board.held(USED + 2, 1)[0], u8::from(!stops));
        assert_eq!(board.held(ANSWER, 1)[0], if stops { 0xFF } else { 0 });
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
        store(&mut board, DISK0.base, W, 1);
        assert_eq!(board.disk0.forbidden(), 1);
        let (input, mut disk0) = board.into_parts();
        if power_goes {
            disk0 = VirtioBlk::new(disk0.power_off());
        }
        let mut board = Computer::new(&input, disk0);
        assert_eq!(load(&mut board, DISK0.base + STATUS), 0);
        assert_eq!(board.disk0.forbidden(), 0, "each start counts for itself");
        assert_eq!(board.held(DATA, 8), [0; 8], "RAM is gone either way");
        let mut hart = runs(&mut board, &NOPS);
        start(&mut board, F_FLUSH);
        offer(&mut board, 0, 0, 3, DATA);
        board.run(&mut hart, 1000);
        assert_eq!(board.held(DATA, 512), [wanted; 512]);
    }
}

/// A disk that can only be read is one after a reset too, and one that can be written stays that.
#[test]
fn a_reset_leaves_the_kind_of_the_disk() {
    let image = disk().power_off();
    for (disk, read_only) in [
        (VirtioBlk::read_only(image.clone()), true),
        (VirtioBlk::new(image), false),
    ] {
        let board = Computer::new(b"", disk);
        let mut board = Computer::new(b"", board.into_parts().1);
        let offered = load(&mut board, DISK0.base + virtio_blk::DEVICE_FEATURES);
        assert_eq!(offered & u64::from(virtio_blk::F_RO) != 0, read_only);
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

/// The network driver's queues, by their numbers: where the table and the two rings are.
const NET_TABLE: [u64; 2] = [RAM0.base + 0x1_0000, RAM0.base + 0x2_0000];
const NET_AVAILABLE: [u64; 2] = [RAM0.base + 0x1_1000, RAM0.base + 0x2_1000];
const NET_USED: [u64; 2] = [RAM0.base + 0x1_2000, RAM0.base + 0x2_2000];
/// The buffers of the two queues, 0x800 bytes for each packet.
const NET_BUFFER: [u64; 2] = [RAM0.base + 0x1_4000, RAM0.base + 0x2_4000];

/// Start the network card as a driver does, with eight descriptors in each queue.
fn start_net(board: &mut Computer) {
    let mut write = |offset, data: u32| store(board, NET0.base + offset, W, data.into());
    for status in [0, 1, 3] {
        write(STATUS, status);
    }
    for (word, features) in [(0, virtio_net::F_MAC), (1, F_VERSION_1)] {
        write(DRIVER_FEATURES_SEL, word);
        write(DRIVER_FEATURES, features);
    }
    write(STATUS, 11);
    for queue in 0..2 {
        write(virtio_net::QUEUE_SEL, queue as u32);
        write(QUEUE_NUM, 8);
        for (offset, address) in [
            (QUEUE_DESC, NET_TABLE[queue]),
            (QUEUE_DRIVER, NET_AVAILABLE[queue]),
            (QUEUE_DEVICE, NET_USED[queue]),
        ] {
            write(offset, address as u32);
            write(offset + 4, (address >> 32) as u32);
        }
        write(QUEUE_READY, 1);
    }
    write(STATUS, 15);
    for queue in 0..2 {
        board.place(NET_AVAILABLE[queue], &[0; 20]);
        board.place(NET_USED[queue], &[0; 68]);
    }
}

/// Descriptor `n` of `queue`, `len` bytes of its buffer, offered as the driver's chain number `n`.
fn offer_net(board: &mut Computer, queue: usize, n: u16, len: u32) {
    let number = u64::from(n);
    let write = if queue == 0 { 2_u128 } else { 0 };
    let entry =
        u128::from(NET_BUFFER[queue] + 0x800 * number) | u128::from(len) << 64 | write << 96;
    board.place(NET_TABLE[queue] + 16 * number, &entry.to_le_bytes());
    board.place(NET_AVAILABLE[queue] + 4 + 2 * number, &n.to_le_bytes());
    board.place(NET_AVAILABLE[queue] + 2, &(n + 1).to_le_bytes());
    store(board, NET0.base + QUEUE_NOTIFY, W, queue as u64);
}

/// A packet of `len` bytes, each `seed`.
fn frame(len: usize, seed: u8) -> Vec<u8> {
    vec![seed; len]
}

/// The driver sends a packet.
fn sends(board: &mut Computer, n: u16, packet: &[u8]) {
    let place = NET_BUFFER[1] + 0x800 * u64::from(n);
    board.place(place, &[0; 12]);
    board.place(place + 12, packet);
    offer_net(board, 1, n, packet.len() as u32 + 12);
}

/// How many chains of `queue` the card has given back.
fn net_used(board: &Computer, queue: usize) -> u8 {
    board.held(NET_USED[queue] + 2, 1)[0]
}

/// `D-COMP-NET-TIME`: a packet leaves as the time comes to the time of its notification and 1,000, the
/// one after it 1,000 ticks later, whatever their lengths.
#[test]
fn the_card_sends_every_thousand_ticks() {
    let mut board = board();
    let mut hart = runs(&mut board, &NOPS);
    board.run(&mut hart, 77);
    start_net(&mut board);
    let packets = [frame(1514, 1), frame(14, 2)];
    for (n, packet) in (0..).zip(&packets) {
        sends(&mut board, n, packet);
    }
    board.run(&mut hart, 999);
    assert_eq!((net_used(&board, 1), board.take_sent()), (0, vec![]));
    board.run(&mut hart, 1);
    let [first, second] = packets;
    let left = |tick, packet| vec![Passage { tick, packet }];
    assert_eq!(board.take_sent(), left(1077, first));
    assert_eq!((net_used(&board, 1), board.net0.interrupts()), (1, true));
    assert!(!board.rests());
    board.run(&mut hart, 1000);
    assert_eq!(board.take_sent(), left(2077, second));
    assert_eq!(net_used(&board, 1), 2);
    board.run(&mut hart, 1000);
    assert_eq!(board.take_sent(), vec![]);
    assert!(board.rests(), "it looked once more and found nothing");
    assert_eq!(board.now(), 3077);
}

/// `D-COMP-NET-WIRE`: a packet is in its buffer as the time comes to its tick, two of one tick in their
/// order, and one for which there is no buffer is lost.
#[test]
fn packets_arrive_at_their_ticks() {
    let mut board = board();
    let mut hart = runs(&mut board, &NOPS);
    let bring = |board: &mut Computer, tick, packet| board.bring(Passage { tick, packet });
    assert_eq!(
        bring(&mut board, 5, frame(60, 9)),
        Ok(()),
        "no driver has started"
    );
    board.run(&mut hart, 10);
    assert_eq!((board.net0.lost(), board.rests()), (1, true));
    start_net(&mut board);
    for n in 0..3 {
        offer_net(&mut board, 0, n, 12 + 1514);
    }
    for (tick, seed) in [(100, 1), (200, 2), (200, 3), (300, 4)] {
        assert_eq!(bring(&mut board, tick, frame(60, seed)), Ok(()));
    }
    let first = |n: u64| NET_BUFFER[0] + 0x800 * n;
    board.run(&mut hart, 89);
    assert!((net_used(&board, 0), board.net0.interrupts()) == (0, false) && !board.rests());
    board.run(&mut hart, 1);
    assert_eq!((net_used(&board, 0), board.net0.interrupts()), (1, true));
    assert_eq!(board.held(first(0) + 12, 60), frame(60, 1));
    assert_eq!(board.held(first(0) + 72, 1), [0], "and nothing behind it");
    board.run(&mut hart, 100);
    assert_eq!(net_used(&board, 0), 3);
    assert_eq!(board.held(first(1) + 12, 60), frame(60, 2));
    assert_eq!(board.held(first(2) + 12, 60), frame(60, 3));
    board.run(&mut hart, 100);
    assert_eq!((net_used(&board, 0), board.net0.lost()), (3, 2));
    assert!(board.rests());
}

/// What cannot be on the wire is refused: a packet whose time has come, one that would overtake
/// another, and what is no Ethernet frame.
#[test]
fn the_wire_takes_what_can_arrive() {
    let mut board = board();
    let mut hart = runs(&mut board, &NOPS);
    board.run(&mut hart, 10);
    for (tick, len, wanted) in [
        (10, 60, Err(NotOnTheWire::TooLate)),
        (11, 13, Err(NotOnTheWire::NoFrame)),
        (11, 1515, Err(NotOnTheWire::NoFrame)),
        (20, 14, Ok(())),
        (19, 60, Err(NotOnTheWire::TooLate)),
        (20, 1514, Ok(())),
    ] {
        let packet = frame(len, 0);
        assert_eq!(
            board.bring(Passage { tick, packet }),
            wanted,
            "{tick} {len}"
        );
    }
    board.run(&mut hart, 9);
    assert_eq!(board.net0.lost(), 0);
    board.run(&mut hart, 1);
    assert_eq!(board.net0.lost(), 2, "both came, and nobody took them");
    let packet = frame(14, 0);
    assert_eq!(board.bring(Passage { tick: 21, packet }), Ok(()));
}

/// The card is source 2 of the controller, for both contexts, and its line falls with the
/// acknowledgement (`D-COMP-PLIC-SHAPE`).
#[test]
fn a_packet_wakes_the_hart_through_the_controller() {
    for (context, bit) in [(0, 11), (1, 9)] {
        let mut board = board();
        let mut hart = runs(&mut board, &SLEEP);
        hart.write_csr(CSR_MIE, 1 << bit);
        store(&mut board, PLIC0.base + 8, W, 7);
        let enable = PLIC0.base + plic::ENABLE + plic::ENABLE_STRIDE * context;
        store(&mut board, enable, W, 1 << 2);
        start_net(&mut board);
        offer_net(&mut board, 0, 0, 1526);
        let packet = frame(60, 7);
        assert_eq!(board.bring(Passage { tick: 500, packet }), Ok(()));
        board.run(&mut hart, 600);
        assert_eq!(hart.read_x(10), 500, "context {context}");
        assert_eq!(hart.read_x(11) & !(1 << 7), 1 << bit);
        let claim = PLIC0.base + plic::THRESHOLD + plic::CONTEXT_STRIDE * context + plic::CLAIM;
        assert_eq!(load(&mut board, claim), 2);
        assert_eq!(load(&mut board, NET0.base + INTERRUPT_STATUS), 1);
        store(&mut board, NET0.base + INTERRUPT_ACK, W, 1);
        board.run(&mut hart, 1);
        store(&mut board, claim, W, 2);
        assert_eq!(load(&mut board, claim), 0, "nothing is left to take");
        board.run(&mut hart, 1);
        assert_eq!(hart.read_csr(CSR_MIP) & !(1 << 7), 0);
    }
}

/// `D-COMP-DEVICE-MEMORY`: a packet that arrives ends a reservation on the bytes it is written to.
#[test]
fn a_packet_ends_a_reservation() {
    let data = NET_BUFFER[0];
    for (reserved, fails) in [
        (data, true),
        (data + 72, false),
        (data + 64, true),
        (NET_USED[0], true),
        (NET_AVAILABLE[0], false),
        (NET_BUFFER[1], false),
    ] {
        let mut board = board();
        let mut hart = runs(&mut board, &RESERVE);
        start_net(&mut board);
        offer_net(&mut board, 0, 0, 1526);
        hart.write_x(5, reserved);
        hart.write_x(6, NET_USED[0] + 2);
        let packet = frame(60, 7);
        assert_eq!(board.bring(Passage { tick: 100, packet }), Ok(()));
        board.run(&mut hart, 110);
        assert_eq!(hart.read_x(12), 1, "the packet has come");
        assert_eq!(hart.read_x(13), u64::from(fails), "{reserved:#x}");
    }
}

/// RAM is all that the card reaches, in both directions.
#[test]
fn the_card_reaches_ram_alone() {
    for at in [UART0.base, DISK0.base, RAM0.base + RAM0.size - 60, 0] {
        for (queue, table) in NET_TABLE.into_iter().enumerate() {
            let mut board = board();
            let mut hart = runs(&mut board, &NOPS);
            start_net(&mut board);
            offer_net(&mut board, queue, 0, 72);
            board.place(table, &at.to_le_bytes());
            let packet = frame(60, 7);
            assert_eq!(board.bring(Passage { tick: 1000, packet }), Ok(()));
            board.run(&mut hart, 1000);
            let status = load(&mut board, NET0.base + STATUS);
            assert_eq!(
                status,
                u64::from(15 | DEVICE_NEEDS_RESET),
                "{at:#x} {queue}"
            );
            assert_eq!(board.take_sent(), vec![]);
            assert_eq!(net_used(&board, queue), 0);
            assert_eq!(board.base.uart0().sent(), b"");
        }
    }
}

/// The disk and the card work side by side, each on its own time, and the disk first in one tick.
#[test]
fn the_disk_and_the_card_do_not_wait_for_each_other() {
    let mut board = board();
    let mut hart = runs(&mut board, &NOPS);
    start(&mut board, F_FLUSH);
    start_net(&mut board);
    offer(&mut board, 0, 0, 2, NET_BUFFER[1] + 0x800 + 12);
    board.run(&mut hart, 400);
    sends(&mut board, 0, &frame(60, 1));
    board.run(&mut hart, 600);
    assert_eq!((board.held(USED + 2, 1), net_used(&board, 1)), (vec![1], 0));
    board.run(&mut hart, 400);
    assert_eq!(net_used(&board, 1), 1);
    // Both are due in one tick: the disk reads sector 2 into the packet that the card sends then.
    let mut board = self::board();
    let mut hart = runs(&mut board, &NOPS);
    start(&mut board, F_FLUSH);
    start_net(&mut board);
    sends(&mut board, 0, &frame(512, 0));
    offer(&mut board, 0, 0, 2, NET_BUFFER[1] + 12);
    board.run(&mut hart, 1000);
    let packet = frame(512, 0xA2);
    assert_eq!(board.take_sent(), [Passage { tick: 1000, packet }]);
}

/// `D-COMP-RESET` and `D-COMP-NET-WIRE`: a reset stops the card and takes what is on the wire.
#[test]
fn a_reset_empties_the_wire() {
    let mut board = board();
    start_net(&mut board);
    sends(&mut board, 0, &frame(60, 1));
    let packet = frame(60, 2);
    assert_eq!(board.bring(Passage { tick: 50, packet }), Ok(()));
    let (input, disk0) = board.into_parts();
    let mut board = Computer::new(&input, disk0);
    let mut hart = runs(&mut board, &NOPS);
    board.run(&mut hart, 2000);
    assert_eq!((board.now(), board.net0.lost()), (2000, 0));
    assert_eq!(board.take_sent(), vec![]);
    assert_eq!(load(&mut board, NET0.base + STATUS), 0);
}

/// The ticks of the wire are the board's: a program that sets `mtime` does not move them.
#[test]
fn a_program_cannot_move_the_wires_time() {
    let mut board = board();
    let mut hart = runs(&mut board, &NOPS);
    let packet = frame(60, 1);
    assert_eq!(board.bring(Passage { tick: 100, packet }), Ok(()));
    store(&mut board, CLINT0.base + clint::MTIME, D, 0xFFFF);
    board.run(&mut hart, 99);
    assert_eq!((board.net0.lost(), board.now()), (0, 99));
    board.run(&mut hart, 1);
    assert_eq!(board.net0.lost(), 1);
}

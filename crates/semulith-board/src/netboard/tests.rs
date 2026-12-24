//! The board against the laboratory, against its own access policy, and running programs.
use super::map::{ETH0, RAM0, UART0};
use super::*;
use crate::{lan9118, uart};
use semulith_core::state_rv64gc::{PrivilegeMode, CSR_MCAUSE, CSR_MEPC, CSR_MTVAL, CSR_SATP};
use semulith_verify::fixtures::FlatMemory;
use semulith_verify::guests_rv64gc::GUESTS;
use semulith_verify::run_rv64gc;

const WIDTHS: [AccessWidth; 4] = [
    AccessWidth::B,
    AccessWidth::H,
    AccessWidth::W,
    AccessWidth::D,
];

/// Every request there is at `addr`.
fn requests(addr: u64) -> Vec<Request> {
    let data = 0x8899_AABB_CCDD_EEFF;
    let mut requests = vec![
        Request::Fetch { addr },
        Request::FetchParcel { addr },
        Request::WalkAccess { addr },
    ];
    for width in WIDTHS {
        requests.push(Request::Store { width, addr, data });
        requests.push(Request::Load { width, addr });
        requests.push(Request::AtomicLoad { width, addr });
        requests.push(Request::StorePermission { width, addr });
    }
    requests
}

/// The laboratory's guests start at the board's RAM and touch no device, so the board promises
/// (`D-BOARD-MEMORY-MAP`) that they run on it unchanged. Six inject faults the laboratory's own
/// memory answers, which no board has.
#[test]
fn every_laboratory_guest_runs_unchanged() {
    let mut ran = 0;
    for guest in GUESTS.iter().filter(|guest| guest.refusals.is_empty()) {
        let (laboratory, memory) = run_rv64gc::run_guest(guest);
        let mut board = Netboard::new(&[], &[]);
        board.load_image(guest.entry, guest.image).unwrap();
        let mut hart = ArchitecturalState::zeroed_at(guest.entry);
        for (number, step) in laboratory.steps.iter().enumerate() {
            let before: Vec<u64> = (0..32).map(|x| hart.read_x(x)).collect();
            assert_eq!(hart.pc(), step.pc, "{} step {number}", guest.name);
            assert_eq!(board.run(&mut hart, 1), Stop::Steps, "{}", guest.name);
            let writes: Vec<(u8, u64)> = (0..32)
                .map(|x| (x, hart.read_x(x)))
                .filter(|(x, now)| before[usize::from(*x)] != *now)
                .collect();
            let seen = (hart.mode(), &writes);
            assert_eq!(
                seen,
                (step.mode, &step.writes),
                "{} step {number}",
                guest.name
            );
        }
        let written = memory.bytes();
        let held = held(&board, guest.entry, written.len());
        assert_eq!(held, written, "{}", guest.name);
        assert_eq!(board.uart0(), &Uart::new(&[]), "{}", guest.name);
        assert_eq!(board.eth0(), &Lan9118::new(&[]), "{}", guest.name);
        ran += 1;
    }
    assert_eq!((ran, GUESTS.len()), (204, 210));
}

/// `len` bytes of the board's RAM from `addr`.
fn held(board: &Netboard, addr: u64, len: usize) -> Vec<u8> {
    let mut bytes = vec![0; len];
    board.read_ram(addr, &mut bytes).unwrap();
    bytes
}

/// RAM answers as the laboratory's memory does, request by request, at both its edges. The
/// laboratory's region is as small as each edge needs.
#[test]
fn ram_answers_as_the_laboratory_memory() {
    const WINDOW: usize = 0x2000;
    let end = RAM0.base + RAM0.size;
    let mut board = Netboard::new(&[], &[]);
    for (base, edge) in [(RAM0.base, RAM0.base), (end - WINDOW as u64, end)] {
        let mut laboratory = FlatMemory::with_fetch_align(base, WINDOW, 2);
        let middle = base + 0x1000;
        let near = |address: u64| address - 9..address + 10;
        for addr in near(edge)
            .chain(near(middle))
            .chain([0, 1, u64::MAX - 7, u64::MAX])
        {
            for request in requests(addr) {
                let answer = board.request(request);
                assert_eq!(answer, laboratory.request(request), "{request:x?}");
            }
        }
        assert_eq!(held(&board, base, WINDOW), laboratory.bytes());
    }
}

/// `D-BOARD-ACCESS-POLICY` over the whole serial region and past both its edges. An answered
/// request reaches the device once, as it is; a refused one leaves the device as it was.
#[test]
fn a_device_answers_only_what_the_policy_lists() {
    let mut board = Netboard::new(b"characters to receive", &[]);
    board.uart0.store(uart::TXCTRL, AccessWidth::W, 1).unwrap();
    board.uart0.store(uart::RXCTRL, AccessWidth::W, 1).unwrap();
    let end = UART0.base + UART0.size;
    let mut counts = (0, 0, 0);
    for addr in UART0.base - 8..end + 8 {
        for request in requests(addr) {
            let mut alone = board.uart0.clone();
            let expected = match request {
                _ if !(UART0.base..end).contains(&addr) || addr % 4 != 0 => None,
                Request::Load { width, .. } if width == AccessWidth::W => {
                    let value = alone.load(addr - UART0.base, width).unwrap();
                    Some(Response::Load(value))
                }
                Request::Store { width, data, .. } if width == AccessWidth::W => {
                    alone.store(addr - UART0.base, width, data).unwrap();
                    Some(Response::StoreDone)
                }
                _ => None,
            };
            let answer = board.request(request);
            assert_eq!(
                board.uart0, alone,
                "{request:x?}: the device is not as expected"
            );
            match (answer, expected) {
                (Ok(answer), Some(expected)) if answer == expected => counts.0 += 1,
                (Err(BoundaryError::Target(Failure::AccessFault)), None) => counts.1 += 1,
                (Err(BoundaryError::Target(Failure::Misaligned)), None) => counts.2 += 1,
                other => panic!("{request:x?}: {other:?}"),
            }
        }
    }
    assert!(
        counts.0 == 2 * 1024 && counts.1 > 0 && counts.2 > 0,
        "{counts:?}"
    );
}

/// The same policy over the whole network region. A store may also ask for a function the
/// model lacks, which the board records and refuses.
#[test]
fn the_network_region_follows_the_same_policy() {
    let mut board = Netboard::new(&[], &[]);
    let end = ETH0.base + ETH0.size;
    let (mut answered, mut unmodelled) = (0, 0);
    for addr in ETH0.base - 8..end + 8 {
        for request in requests(addr) {
            let mut alone = board.eth0.clone();
            let offset = addr.wrapping_sub(ETH0.base);
            let inside = (ETH0.base..end).contains(&addr) && addr % 4 == 0;
            let expected = match request {
                Request::Load { width, .. } if inside && width == AccessWidth::W => {
                    Ok(Response::Load(alone.load(offset, width).unwrap()))
                }
                Request::Store { width, data, .. } if inside && width == AccessWidth::W => {
                    let stored = alone.store(offset, width, data);
                    stored.map(|()| Response::StoreDone)
                }
                _ => Err(Refusal::Fault(Failure::AccessFault)),
            };
            let answer = board.request(request);
            assert_eq!(board.eth0, alone, "{request:x?}");
            let asked = board.unmodelled.take();
            match (answer, expected) {
                (Ok(answer), Ok(expected)) if answer == expected => answered += 1,
                (Err(_), Err(Refusal::Fault(_))) => assert_eq!(asked, None, "{request:x?}"),
                (Err(_), Err(Refusal::NoModel)) => {
                    assert_eq!(asked, Some(request));
                    unmodelled += 1;
                }
                other => panic!("{request:x?}: {other:?}"),
            }
        }
    }
    assert_eq!((answered, unmodelled), (2 * 64 - 1, 1));
}

#[test]
fn nothing_answers_between_the_regions() {
    let mut board = Netboard::new(&[], &[]);
    for addr in [
        0,
        0x1000_FFF8,
        0x1001_1000,
        0x1001_FFF8,
        0x1002_0100,
        0x7FFF_FFF8,
    ] {
        for request in requests(addr) {
            assert_eq!(
                board.request(request),
                Err(Failure::AccessFault.into()),
                "{request:x?}"
            );
        }
    }
    assert_eq!(board.unmodelled, None);
}

/// Load instruction words at the start of RAM, with x5 naming `device`.
fn at_reset(words: &[u32], input: &[u8], device: u64) -> (Netboard, ArchitecturalState) {
    let mut board = Netboard::new(input, &[]);
    let image: Vec<u8> = words.iter().flat_map(|word| word.to_le_bytes()).collect();
    board.load_image(RAM0.base, &image).unwrap();
    let mut hart = ArchitecturalState::zeroed_at(RAM0.base);
    hart.write_x(5, device);
    hart.write_x(6, 0x1234);
    hart.write_x(7, 0x55);
    (board, hart)
}

/// What the processor makes of each refusal: the access fault of the original access, with the
/// destination register and the device as they were. The six cases are the ones the processor's
/// own contract check puts to its fixture region (`OB-GC-ENV-DATA-ACCESS-V4`).
#[test]
fn a_refusal_reaches_the_guest_as_an_access_fault() {
    let (lr, amoadd, sc) = (0x1002_a32f, 0x0072_a32f, 0x1872_a32f);
    let (lb, addi) = (0x0002_8303, 0x0010_0313);
    let device = UART0.base + uart::RXDATA;
    let cases = [
        ("an atomic read: LR.W", lr, 5, device),
        ("an atomic read: AMOADD.W", amoadd, 7, device),
        ("a store-permission check: SC.W", sc, 7, device),
        ("an undeclared width: LB", lb, 5, device),
        ("a fetch", addi, 1, UART0.base),
        ("a page-table walk", addi, 1, RAM0.base),
    ];
    for (what, word, cause, tval) in cases {
        let (mut board, mut hart) = at_reset(&[word], b"k", device);
        match what {
            "a fetch" => hart.set_pc(UART0.base),
            "a page-table walk" => {
                hart.set_mode(PrivilegeMode::S);
                hart.write_csr(CSR_SATP, 8 << 60 | UART0.base >> 12);
            }
            _ => {}
        }
        let (pc, before) = (hart.pc(), board.uart0.clone());
        assert_eq!(board.run(&mut hart, 1), Stop::Steps, "{what}");
        let trap = [CSR_MCAUSE, CSR_MTVAL, CSR_MEPC].map(|csr| hart.read_csr(csr));
        assert_eq!(trap, [cause, tval, pc], "{what}");
        assert_eq!(hart.read_x(6), 0x1234, "{what}: a partial effect");
        assert_eq!(board.uart0, before, "{what}: a side effect");
    }
}

/// `lui x5, UART0` and `addi x7, x0, 1`, then x7 to `txctrl` and to `rxctrl`: both on.
const SERIAL_ON: [u32; 4] = [0x1001_02b7, 0x0010_0393, 0x0072_a423, 0x0072_a623];

#[test]
fn a_program_prints_on_the_console() {
    let message = b"hello from the board\n";
    let mut words = SERIAL_ON.to_vec();
    words.extend([
        0x0000_0317, // auipc x6, 0
        0x0283_0313, // addi  x6, x6, 40: the message, after the last word
        0x0003_4403, // lbu   x8, 0(x6)
        0x0004_0c63, // beq   x8, x0, +24: the end
        0x0002_a483, // lw    x9, 0(x5): txdata
        0xfe04_cee3, // blt   x9, x0, -4: while full
        0x0082_a023, // sw    x8, 0(x5)
        0x0013_0313, // addi  x6, x6, 1
        0xfe9f_f06f, // jal   x0, -24
        0x0000_006f, // jal   x0, 0
    ]);
    let (mut board, mut hart) = at_reset(&words, &[], 0);
    let text = RAM0.base + 4 * words.len() as u64;
    board.load_image(text, message).unwrap();
    assert_eq!(board.run(&mut hart, 1000), Stop::Steps);
    assert_eq!(board.console(), message);
    assert_eq!(board.uart0().notes(), uart::Notes::default());
    assert_eq!(hart.read_csr(CSR_MCAUSE), 0, "the program never trapped");
}

#[test]
fn a_program_echoes_what_it_receives() {
    let mut words = SERIAL_ON.to_vec();
    words.extend([
        0x0042_a403, // lw  x8, 4(x5): rxdata
        0xfe04_4ee3, // blt x8, x0, -4: while empty
        0x0002_a483, // lw  x9, 0(x5): txdata
        0xfe04_cee3, // blt x9, x0, -4: while full
        0x0082_a023, // sw  x8, 0(x5)
        0xfedf_f06f, // jal x0, -20
    ]);
    let input = b"thirty characters, more or less";
    let (mut board, mut hart) = at_reset(&words, input, 0);
    assert_eq!(board.run(&mut hart, 1000), Stop::Steps);
    assert_eq!(board.console(), input);
    assert_eq!(board.uart0().notes(), uart::Notes::default());
}

/// A driver in 27 instructions: write a table of registers, then send every frame back.
const ECHO: [u32; 27] = [
    0x1002_02b7, // lui   x5, ETH0
    0x0000_0317, // auipc x6, 0
    0x0683_0313, // addi  x6, x6, 104: the table, after the last word
    0x0642_a483, // lw    x9, 0x64(x5): BYTE_TEST, the read that makes writes work
    0x0003_2403, // lw    x8, 0(x6): an offset
    0x0004_4c63, // blt   x8, x0, +24: the end of the table
    0x0043_2483, // lw    x9, 4(x6): its value
    0x0054_0433, // add   x8, x8, x5
    0x0094_2023, // sw    x9, 0(x8)
    0x0083_0313, // addi  x6, x6, 8
    0xfe9f_f06f, // jal   x0, -24
    0x07c2_a483, // lw    x9, 0x7C(x5): RX_FIFO_INF
    0x0104_d493, // srli  x9, x9, 16
    0xfe04_8ce3, // beq   x9, x0, -8: while no frame waits
    0x0402_a483, // lw    x9, 0x40(x5): take its status word
    0x0000_34b7, // lui   x9, 3: the first and last buffer
    0x03c4_8493, // addi  x9, x9, 60: of 60 bytes
    0x0292_a023, // sw    x9, 0x20(x5): command A
    0x03c0_0493, // addi  x9, x0, 60
    0x0292_a023, // sw    x9, 0x20(x5): command B
    0x00f0_0513, // addi  x10, x0, 15
    0x0002_a483, // lw    x9, 0(x5): a word of the frame
    0x0292_a023, // sw    x9, 0x20(x5)
    0xfff5_0513, // addi  x10, x10, -1
    0xfe05_1ae3, // bne   x10, x0, -12
    0x0002_a483, // lw    x9, 0(x5): the check sequence, which the chip adds again
    0xfc5f_f06f, // jal   x0, -60
];

#[test]
fn a_program_sends_back_every_frame_it_receives() {
    let both_ways = 1 << 20 | 1 << 18 | 1 << 3 | 1 << 2;
    let table = [
        (lan9118::HW_CFG, 1 << 20 | 5 << 16),
        (lan9118::MAC_CSR_DATA, both_ways),
        (lan9118::MAC_CSR_CMD, 1 << 31 | 1),
        (lan9118::TX_CFG, 1 << 1),
    ];
    let mut words = ECHO.to_vec();
    words.extend(
        table
            .iter()
            .flat_map(|(offset, value)| [*offset as u32, *value]),
    );
    words.push(u32::MAX);
    let frames: Vec<Vec<u8>> = (0..20)
        .map(|n| lan9118::test_frame([0xFF; 6], 46, &[n; 46]))
        .collect();
    let mut board = Netboard::new(&[], &frames);
    let image: Vec<u8> = words.iter().flat_map(|word| word.to_le_bytes()).collect();
    board.load_image(RAM0.base, &image).unwrap();
    let mut hart = ArchitecturalState::zeroed_at(RAM0.base);
    assert_eq!(board.run(&mut hart, 5000), Stop::Steps);
    assert_eq!(board.network(), frames);
    assert_eq!(board.eth0().notes(), lan9118::Notes::default());
    assert_eq!(hart.read_csr(CSR_MCAUSE), 0, "the program never trapped");
}

#[test]
fn a_store_that_asks_for_a_missing_function_stops_the_run() {
    // The sleep state D1, in bits 13 and 12 of the word stored.
    let (lw, sw) = (0x0002_a383, 0x0062_a023);
    let addr = ETH0.base + lan9118::PMT_CTRL;
    let (mut board, mut hart) = at_reset(&[lw, sw], &[], addr);
    let expected = Request::Store {
        width: AccessWidth::W,
        addr,
        data: 0x1234,
    };
    assert_eq!(board.run(&mut hart, 9), Stop::NoModel(expected));
}

#[test]
fn an_image_outside_ram_is_refused_whole() {
    let mut board = Netboard::new(&[], &[]);
    let end = RAM0.base + RAM0.size;
    for addr in [0, RAM0.base - 1, end - 3, end, u64::MAX - 1] {
        assert_eq!(
            board.load_image(addr, &[1; 4]),
            Err(OutsideRam),
            "{addr:#x}"
        );
    }
    assert_eq!(board.load_image(end - 4, &[7; 4]), Ok(()));
    assert_eq!(held(&board, end - 5, 5), [0, 7, 7, 7, 7]);
    assert_eq!(board.read_ram(end - 5, &mut [0; 6]), Err(OutsideRam));
}

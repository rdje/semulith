//! Each fact that `profiles/oddboard-lab-v0/board.sexp` promises, asked of the machine. The numbers are
//! written here again and not read from the map, which the definition could get wrong.
use super::map::PLAN;
use crate::assembled::Assembled;
use crate::carry::Carrier;
use crate::virtboard::Stop;
use crate::virtio_blk::VirtioBlk;
use semulith_core::env::{AccessWidth, BoundaryError, Environment, Failure, Request, Response};
use semulith_core::privilege::{PrivilegeMode, PrivilegedHart};
use semulith_core::state_rv64gc::ArchitecturalState;

const ENTRY: u64 = 0x4000_0000;
const MTIMECMP: u64 = 0xa00_4000;
const MTIME: u64 = 0xa00_bff8;
const UART: u64 = 0xb00_0000;
const PLIC: u64 = 0x1c00_0000;
/// `jal x0, 0`: a program that stays where it is.
const STAY: u32 = 0x0000_006F;

fn board() -> Assembled {
    Assembled::new(&PLAN, b"", VirtioBlk::new(Vec::new()))
}

/// The board with `program` at its entry, and a hart as the reset leaves it.
fn with(program: &[u32]) -> (Assembled, ArchitecturalState) {
    let mut board = board();
    let image: Vec<u8> = program.iter().flat_map(|word| word.to_le_bytes()).collect();
    board.load_image(ENTRY, &image).expect("RAM is there");
    let hart = ArchitecturalState::zeroed_at(board.start(ENTRY));
    (board, hart)
}

fn load(board: &mut Assembled, width: AccessWidth, addr: u64) -> Result<u64, Failure> {
    match board.request(Request::Load { width, addr }) {
        Ok(Response::Load(value)) => Ok(value),
        Err(BoundaryError::Target(refused)) => Err(refused),
        other => panic!("{other:?}"),
    }
}

fn store(board: &mut Assembled, width: AccessWidth, addr: u64, data: u64) -> bool {
    board.request(Request::Store { width, addr, data }).is_ok()
}

fn csr(hart: &ArchitecturalState, address: u16) -> u64 {
    hart.csr_raw(hart.csr_index(address).expect("the processor has it"))
}

#[test]
fn a_program_begins_as_firmware_leaves_the_processor() {
    let (mut board, mut hart) = with(&[STAY]);
    assert_eq!(hart.pc(), 0x1_0000, "the reset leads to the boot memory");
    assert!(board.inputs().machine_timer, "pending from the start");
    let mut steps = 0;
    while hart.pc() != ENTRY {
        assert!(matches!(board.run(&mut hart, 1), Stop::Steps) && steps < 100);
        steps += 1;
    }
    assert_eq!(steps, 43);
    assert_eq!(hart.mode(), PrivilegeMode::M);
    for register in 1..32 {
        let holds = match register {
            5 => ENTRY,
            10 | 11 => 0,
            _ => u64::MAX,
        };
        assert_eq!(hart.read_x(register), holds, "x{register}");
    }
    let (mstatus, mie, mtvec) = (0x300, 0x304, 0x305);
    let (medeleg, mideleg, mscratch, sscratch) = (0x302, 0x303, 0x340, 0x140);
    let held =
        [mie, mtvec, medeleg, mideleg, mscratch, sscratch].map(|address| csr(&hart, address));
    assert_eq!(held, [0, 0x1_00ac, 0xb109, 0x222, u64::MAX, u64::MAX]);
    assert_eq!(csr(&hart, mstatus) & 0xa, 0, "no interrupt is enabled");
    assert!(
        board.inputs().machine_timer,
        "and the timer's is still pending"
    );
}

#[test]
fn a_trap_before_the_program_sets_its_handler_stays_in_the_boot_memory() {
    // The bytes of a word that nobody wrote: at the entry, the complement of its address.
    let (mut board, mut hart) = with(&[0]);
    board.run(&mut hart, 60);
    assert_eq!((hart.pc(), csr(&hart, 0x342)), (0x1_00ac, 2));
    board.run(&mut hart, 1_000);
    assert_eq!(hart.pc(), 0x1_00ac);
}

#[test]
fn memory_is_not_zero_and_has_a_gap_and_the_boot_memory_is_not_written() {
    use AccessWidth::{D, W};
    let mut board = board();
    for addr in [ENTRY, 0x40ff_fffc, 0x4110_0000, 0x4110_1230, 0x47ff_fffc] {
        assert_eq!(
            load(&mut board, W, addr),
            Ok(u64::from(!(addr as u32))),
            "{addr:#x}"
        );
    }
    assert_eq!(load(&mut board, D, 0x4000_0008), Ok(0xbfff_fff3_bfff_fff7));
    assert!(store(&mut board, AccessWidth::B, 0x4000_0009, 0));
    assert_eq!(load(&mut board, D, 0x4000_0008), Ok(0xbfff_fff3_bfff_00f7));
    // The first address of nothing after a region, and its last.
    let gaps = [
        (0x4100_0000, 0x410f_fff8),
        (0x4800_0000, 0x7fff_fff8),
        (0x8000_0000, 0x8000_0000),
        (0x1_1000, 0x8ff_fff8),
        (0, 0xfff8),
    ];
    for addr in gaps.into_iter().flat_map(|(first, last)| [first, last]) {
        assert_eq!(
            load(&mut board, D, addr),
            Err(Failure::AccessFault),
            "{addr:#x}"
        );
        assert!(!store(&mut board, D, addr, 0), "{addr:#x}");
    }
    assert!(board.load_image(0x40ff_ffff, &[0, 0]).is_err());
    assert_eq!(load(&mut board, W, 0x1_0000), Ok(0x0000_0297));
    let addr = 0x1_0000;
    for request in [
        Request::Store {
            width: W,
            addr,
            data: 0,
        },
        Request::StorePermission { width: W, addr },
        Request::AtomicLoad { width: W, addr },
        Request::WalkAccess { addr },
    ] {
        assert!(board.request(request).is_err(), "{request:?}");
    }
    assert!(board.request(Request::FetchParcel { addr }).is_ok());
    assert!(board.load_image(addr, &[0]).is_err());
}

/// Steps until `there` holds, and no more than `most`.
fn until(
    board: &mut Assembled,
    hart: &mut ArchitecturalState,
    most: u64,
    there: impl Fn(&Assembled) -> bool,
) -> Option<u64> {
    (0..=most).find(|step| {
        let now = there(board);
        if !now && *step < most {
            board.between(hart);
        }
        now
    })
}

#[test]
fn the_clock_is_slow_and_its_levels_come_late() {
    use AccessWidth::{D, W};
    let (mut board, mut hart) = with(&[STAY]);
    assert_eq!(PLAN.steps_hz, 32_768 * 1_024);
    let time = |board: &Assembled| board.timer().expect("it has one").mtime();
    for tick in 1..4 {
        assert_eq!(
            until(&mut board, &mut hart, 2_000, |b| time(b) == tick),
            Some(1_024)
        );
    }
    assert_eq!(board.inputs().time, Some(3));
    assert_eq!(load(&mut board, D, MTIME), Ok(3));
    // The level falls 20 steps after it would on a board without the delay, and rises so too.
    assert!(board.inputs().machine_timer);
    assert!(store(&mut board, D, MTIMECMP, 5));
    let fell = until(&mut board, &mut hart, 100, |b| !b.inputs().machine_timer);
    assert_eq!(fell, Some(21));
    let wait = board.steps_until(5);
    let ticked = until(&mut board, &mut hart, 3_000, |b| time(b) == 5);
    assert!(ticked == Some(wait) && wait > 1_024 && !board.inputs().machine_timer);
    let rose = until(&mut board, &mut hart, 100, |b| b.inputs().machine_timer);
    assert_eq!(rose, Some(20));
    assert!(store(&mut board, W, 0xa00_0000, 1));
    let software = until(&mut board, &mut hart, 100, |b| b.inputs().machine_software);
    assert_eq!(software, Some(21));
}

#[test]
fn a_change_that_is_taken_back_reaches_the_processor_as_long_as_it_was() {
    let (mut board, mut hart) = with(&[STAY]);
    assert!(store(&mut board, AccessWidth::W, 0xa00_0000, 1));
    for _ in 0..3 {
        board.between(&mut hart);
    }
    assert!(store(&mut board, AccessWidth::W, 0xa00_0000, 0));
    let mut comes = Vec::new();
    let seen: Vec<bool> = (3..60)
        .map(|_| {
            board.between(&mut hart);
            let there = board.inputs().machine_software;
            comes.push(board.software_interrupt_comes());
            there
        })
        .collect();
    assert_eq!(seen.iter().position(|level| *level), Some(17));
    assert_eq!(seen.iter().filter(|level| **level).count(), 3);
    // It is known to come until it has gone.
    assert_eq!(comes.iter().position(|comes| !comes), Some(20));
    assert!(!comes[20..].contains(&true));
}

#[test]
fn the_serial_port_has_its_registers_four_bytes_apart() {
    use AccessWidth::{B, D, H, W};
    let mut board = board();
    for (width, value) in [(B, 0x5a), (H, 0xc3), (W, 0x99)] {
        assert!(
            store(&mut board, width, UART + 0x1c, 0x7700 | value),
            "{width:?}"
        );
        for reads in [B, H, W] {
            assert_eq!(load(&mut board, reads, UART + 0x1c), Ok(value), "{reads:?}");
        }
    }
    assert_eq!(
        load(&mut board, B, UART + 0x14),
        Ok(0x60),
        "LSR: nothing to send"
    );
    for addr in [UART + 1, UART + 0x1d, UART + 0x1e] {
        assert_eq!(
            load(&mut board, B, addr),
            Err(Failure::AccessFault),
            "{addr:#x}"
        );
    }
    assert_eq!(load(&mut board, D, UART + 0x18), Err(Failure::AccessFault));
    assert_eq!(load(&mut board, B, UART + 0x20), Err(Failure::AccessFault));
    // Each access inside its region counts, a refused one too.
    let uses: Vec<_> = board.uses().collect();
    assert_eq!(
        uses,
        [("uart0", 17), ("clint0", 0), ("test0", 0), ("plic0", 0)]
    );
}

/// The start bit comes 16 periods of BAUDOUT after the write, which is one bit, and the character has arrived
/// in the middle of its first stop bit. With a divisor of 13 a bit is 208 cycles of the clock at 24 MHz.
#[test]
fn a_character_takes_as_long_as_its_divisor_says() {
    use AccessWidth::B;
    let (mut board, mut hart) = with(&[STAY]);
    for (register, value) in [(3, 0x83), (0, 13), (1, 0), (3, 3), (0, 65)] {
        assert!(store(&mut board, B, UART + 4 * register, value));
    }
    let sent = |b: &Assembled| b.serial().expect("it has one").sent() == b"A";
    let cycles = 208 * 21 / 2;
    let steps = (cycles * 33_554_432_u64).div_ceil(24_000_000);
    assert_eq!(until(&mut board, &mut hart, 9_000, sent), Some(steps));
}

#[test]
fn an_interrupt_comes_through_the_other_context_and_not_again_at_once() {
    use AccessWidth::{B, W};
    let (mut board, mut hart) = with(&[STAY]);
    let (priority, enable, claim) = (PLIC + 4 * 5, PLIC + 0x2080, PLIC + 0x20_1004);
    // Two bits of priority: 4 is 0, and 7 is 3.
    for (data, held) in [(4, 0), (7, 3), (1, 1)] {
        assert!(store(&mut board, W, priority, data));
        assert_eq!(load(&mut board, W, priority), Ok(held));
    }
    assert!(store(&mut board, W, enable, u64::from(u32::MAX)));
    assert_eq!(
        load(&mut board, W, enable),
        Ok(0x1f_fffe),
        "sources 1 to 20"
    );
    // The transmitter has a free place and says so.
    assert!(store(&mut board, B, UART + 4, 2));
    let external = |b: &Assembled| b.inputs().machine_external;
    assert_eq!(until(&mut board, &mut hart, 9, external), Some(1));
    assert!(!board.inputs().supervisor_external, "its context is 0");
    // Nobody has claimed it, so there is nothing to complete.
    assert!(store(&mut board, W, claim, 5));
    assert!(external(&board) && !board.controller().expect("it has one").is_resting());
    assert_eq!(load(&mut board, W, claim), Ok(5));
    assert!(!external(&board));
    assert_eq!(
        until(&mut board, &mut hart, 500, external),
        None,
        "it is claimed"
    );
    assert!(store(&mut board, W, claim, 5));
    // A second completion does not bring the request sooner.
    for _ in 0..10 {
        board.between(&mut hart);
    }
    assert!(store(&mut board, W, claim, 5) && !board.rests());
    assert_eq!(until(&mut board, &mut hart, 100, external), Some(30));
    assert_eq!(load(&mut board, W, claim), Ok(5));
    // Nor does it bring another one.
    assert_eq!(until(&mut board, &mut hart, 100, external), None);
}

#[test]
fn a_level_on_its_way_is_saved_too() {
    let (mut one, mut hart) = with(&[STAY]);
    for value in [1, 0] {
        assert!(store(&mut one, AccessWidth::W, 0xa00_0000, value));
        (0..4).for_each(|_| one.between(&mut hart));
    }
    let mut other = board();
    Carrier::back(&Carrier::out(&mut one), &mut other).expect("it fits");
    let mut levels = |board: &mut Assembled| -> Vec<bool> {
        let step = |_| {
            board.between(&mut hart);
            board.inputs().machine_software
        };
        (0..40).map(step).collect()
    };
    let went_on = levels(&mut one);
    assert_eq!(went_on.iter().filter(|level| **level).count(), 4);
    assert_eq!(levels(&mut other), went_on);
}

#[test]
fn a_saved_machine_goes_on_as_the_one_that_was_not_saved() {
    // It lets the serial port ask, takes the request, completes it, and begins again.
    let program = [
        0x0b00_02b7, // lui x5, 0xb000: the serial port
        0x1c00_0337, // lui x6, 0x1c000: the controller
        0x0020_0393, // addi x7, x0, 2
        0x0072_a223, // sw x7, 4(x5): IER
        0x0073_2a23, // sw x7, 20(x6): the priority of source 5
        0x0000_2437, // lui x8, 2
        0x0083_0433, // add x8, x6, x8
        0x0200_0393, // addi x7, x0, 32
        0x0874_2023, // sw x7, 128(x8): enable it in context 1
        0x0020_1437, // lui x8, 0x201
        0x0083_0433, // add x8, x6, x8
        0x0044_2483, // lw x9, 4(x8): claim
        0x0094_2223, // sw x9, 4(x8): complete
        0xff9f_f06f, // jal x0, -8
    ];
    let (mut one, mut hart) = with(&program);
    one.run(&mut hart, 75);
    let (mut claimed, mut resting) = (0, 0);
    for _ in 0..3_000 {
        claimed += u32::from(hart.read_x(9) == 5);
        resting += u32::from(one.controller().expect("it has one").is_resting());
        one.run(&mut hart, 1);
        if one.now() % 97 == 0 {
            let mut other = with(&program).0;
            Carrier::back(&Carrier::out(&mut one.clone()), &mut other).expect("it fits");
            let (mut there, mut here) = (hart.clone(), hart.clone());
            let mut same = one.clone();
            same.run(&mut there, 200);
            other.run(&mut here, 200);
            assert!(
                Carrier::out(&mut same) == Carrier::out(&mut other),
                "{}",
                one.now()
            );
            assert!(
                Carrier::out(&mut there) == Carrier::out(&mut here),
                "{}",
                one.now()
            );
        }
    }
    assert!(claimed > 0 && resting > 0, "{claimed} {resting}");
}

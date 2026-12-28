//! Each fact that `profiles/clockboard-lab-v0/board.sexp` promises, asked of the machine. The numbers are
//! written here again and not read from the map, which the definition could get wrong.
use super::map::PLAN;
use crate::assembled::Assembled;
use crate::carry::Carrier;
use crate::virtio_blk::VirtioBlk;
use semulith_core::env::AccessWidth::{self, B, D, H, W};
use semulith_core::env::{BoundaryError, Environment, Failure, Request, Response};
use semulith_core::state_rv64gc::ArchitecturalState;

const ENTRY: u64 = 0x8000_0000;
const MTIME: u64 = 0x200_bff8;
const UART: u64 = 0x1000_0000;
const PLIC: u64 = 0xc00_0000;
const CLAIM: u64 = PLIC + 0x20_0004;
const RTC: u64 = 0x10_1000;
const TIME_LOW: u64 = RTC;
const TIME_HIGH: u64 = RTC + 4;
const ALARM_LOW: u64 = RTC + 8;
const ALARM_HIGH: u64 = RTC + 12;
/// 2026-12-25 12:52:35 UTC, by `date -u -d '2026-12-25 12:52:35' +%s`.
const DATE: u64 = 1_798_203_155 * 1_000_000_000;

fn board() -> Assembled {
    Assembled::new(&PLAN, b"", VirtioBlk::new(Vec::new()))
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

/// `steps` steps pass, and no program does anything in them.
fn pass(board: &mut Assembled, steps: u64) {
    let mut hart = ArchitecturalState::zeroed_at(ENTRY);
    for _ in 0..steps {
        board.between(&mut hart);
    }
}

fn date(board: &Assembled) -> u64 {
    board.clock().expect("it has one").time()
}

fn mtime(board: &Assembled) -> u64 {
    board.timer().expect("it has one").mtime()
}

/// The levels that the controller's contexts have at the hart, for machine and supervisor mode.
fn external(board: &Assembled) -> [bool; 2] {
    let inputs = board.inputs();
    [inputs.machine_external, inputs.supervisor_external]
}

/// The controller lets `source` through to its context for machine mode.
fn listen(board: &mut Assembled, source: u64) {
    assert!(store(board, W, PLIC + 4 * source, 1));
    assert!(store(board, W, PLIC + 0x2000, 1 << source));
}

/// The alarm rings at `at`, and may ask.
fn wake_at(board: &mut Assembled, at: u64) {
    assert!(store(board, W, RTC + 0x10, 1));
    assert!(store(board, W, ALARM_HIGH, at >> 32));
    assert!(store(board, W, ALARM_LOW, at));
}

#[test]
fn a_tick_of_the_time_is_100_nanoseconds_of_the_date() {
    let mut board = board();
    assert_eq!((date(&board), mtime(&board)), (DATE, 0));
    for steps in [1, 1, 998, 12_345] {
        pass(&mut board, steps);
        assert_eq!(date(&board), DATE + 100 * mtime(&board));
    }
    assert_eq!(mtime(&board), 13_345);
    assert_eq!(load(&mut board, D, MTIME), Ok(13_345));
    let low = load(&mut board, W, TIME_LOW).unwrap();
    let high = load(&mut board, W, TIME_HIGH).unwrap();
    assert_eq!(high << 32 | low, DATE + 1_334_500);
}

/// Step n of a program sees what n - 1 steps have left.
#[test]
fn the_low_half_of_the_date_runs_over_after_four_milliseconds() {
    const HIGH: u64 = DATE >> 32;
    assert_eq!(((HIGH + 1) << 32) - DATE, 3_998_208);
    let mut board = board();
    assert_eq!(load(&mut board, W, TIME_HIGH), Ok(0), "nothing was kept");
    pass(&mut board, 39_983 - 1);
    let low = load(&mut board, W, TIME_LOW).unwrap();
    assert!(low > 0xffff_ff00, "{low:#x}");
    pass(&mut board, 1);
    // The 39,984th step. The high half is still the one that belongs to the low half that was read.
    assert_eq!(load(&mut board, W, TIME_HIGH), Ok(HIGH));
    let low = load(&mut board, W, TIME_LOW).unwrap();
    assert!(low < 100, "{low:#x}");
    assert_eq!(load(&mut board, W, TIME_HIGH), Ok(HIGH + 1));
}

#[test]
fn an_alarm_reaches_the_hart_with_the_step_that_brings_the_time_to_it() {
    // Exactly at a step, and a nanosecond after one.
    for (later, steps) in [(1_000, 10), (1_001, 11), (100, 1), (1, 1)] {
        let mut board = board();
        pass(&mut board, 50);
        listen(&mut board, 11);
        let at = date(&board) + later;
        wake_at(&mut board, at);
        assert_eq!(board.alarm_in(), Some(steps), "{later}");
        assert!(board.rests(), "it is time and nothing else");
        pass(&mut board, steps - 1);
        assert_eq!(external(&board), [false; 2], "{later}");
        assert_eq!(load(&mut board, W, RTC + 0x18), Ok(1), "{later}");
        pass(&mut board, 1);
        assert_eq!(external(&board), [true, false], "{later}");
        assert_eq!(load(&mut board, W, RTC + 0x18), Ok(0), "{later}");
        assert_eq!(
            (board.alarm_in(), load(&mut board, W, CLAIM)),
            (None, Ok(11))
        );
    }
}

#[test]
fn an_alarm_that_may_not_ask_wakes_nobody_until_it_may() {
    let mut board = board();
    listen(&mut board, 11);
    wake_at(&mut board, DATE + 1_000);
    assert!(store(&mut board, W, RTC + 0x10, 0));
    assert_eq!(board.alarm_in(), None);
    pass(&mut board, 50);
    assert_eq!(external(&board), [false; 2]);
    assert!(store(&mut board, W, RTC + 0x10, 1));
    assert_eq!(
        external(&board),
        [false; 2],
        "the line moves between two steps"
    );
    pass(&mut board, 1);
    assert_eq!(external(&board), [true, false]);
}

#[test]
fn a_request_is_ended_before_it_is_completed_or_it_comes_again() {
    let asks = || {
        let mut board = board();
        listen(&mut board, 11);
        wake_at(&mut board, DATE);
        pass(&mut board, 1);
        assert_eq!(external(&board), [true, false]);
        assert_eq!(load(&mut board, W, CLAIM), Ok(11));
        assert_eq!(external(&board), [false; 2], "the claim shows at once");
        board
    };
    let mut right = asks();
    assert!(store(&mut right, W, RTC + 0x1c, 0));
    // The next step completes, and the controller has seen the line fall.
    pass(&mut right, 1);
    assert!(store(&mut right, W, CLAIM, 11));
    assert_eq!(external(&right), [false; 2]);
    pass(&mut right, 100);
    assert_eq!(external(&right), [false; 2]);
    let mut wrong = asks();
    assert!(store(&mut wrong, W, CLAIM, 11));
    assert_eq!(external(&wrong), [true, false], "forwarded again at once");
    pass(&mut wrong, 1);
    assert!(store(&mut wrong, W, RTC + 0x1c, 0));
    pass(&mut wrong, 1);
    assert_eq!(
        external(&wrong),
        [true, false],
        "and it stays, for nobody claimed it"
    );
    assert_eq!(load(&mut wrong, W, CLAIM), Ok(11));
    assert!(store(&mut wrong, W, CLAIM, 11));
    assert_eq!(external(&wrong), [false; 2]);
}

#[test]
fn the_controller_is_that_of_the_third_board() {
    let mut board = board();
    for (data, held) in [(7, 7), (8, 0), (9, 1)] {
        assert!(store(&mut board, W, PLIC + 4 * 95, data));
        assert_eq!(load(&mut board, W, PLIC + 4 * 95), Ok(held));
    }
    assert!(store(&mut board, W, PLIC + 4 * 96, 7));
    assert_eq!(load(&mut board, W, PLIC + 4 * 96), Ok(0), "95 sources");
    // The clock and the serial port ask at once, and context 1 is supervisor mode's.
    for source in [10, 11] {
        assert!(store(&mut board, W, PLIC + 4 * source, 1));
    }
    assert!(store(&mut board, W, PLIC + 0x2080, 3 << 10));
    assert!(store(&mut board, B, UART + 1, 2));
    wake_at(&mut board, DATE);
    pass(&mut board, 1);
    assert_eq!(external(&board), [false, true]);
    assert_eq!(load(&mut board, W, PLIC + 0x20_1004), Ok(10));
    assert_eq!(load(&mut board, W, PLIC + 0x20_1004), Ok(11));
    assert_eq!(external(&board), [false; 2]);
}

#[test]
fn a_reset_leaves_the_date_and_stops_the_alarm() {
    let mut board = board();
    pass(&mut board, 700);
    assert!(store(&mut board, W, TIME_HIGH, 0x1234));
    load(&mut board, W, TIME_LOW).unwrap();
    listen(&mut board, 11);
    wake_at(&mut board, u64::MAX);
    let before = date(&board);
    assert_eq!(before >> 32, 0x1234, "a program set it");
    let mut board = board.restarted(b"");
    assert_eq!((date(&board), mtime(&board), board.now()), (before, 0, 0));
    assert_eq!(
        load(&mut board, W, TIME_HIGH),
        Ok(0x1234),
        "kept before the reset"
    );
    for (addr, name) in [
        (ALARM_LOW, "its alarm's time"),
        (ALARM_HIGH, "its alarm's time"),
        (RTC + 0x10, "its enable bit"),
        (RTC + 0x18, "its alarm"),
        (PLIC + 44, "the priority of source 11"),
    ] {
        assert_eq!(load(&mut board, W, addr), Ok(0), "{name}");
    }
    assert_eq!(board.alarm_in(), None);
    pass(&mut board, 3);
    assert_eq!(date(&board), before + 300);
}

#[test]
fn the_clock_takes_words_and_has_no_neighbour() {
    let mut board = board();
    for width in [B, H, D] {
        assert_eq!(
            load(&mut board, width, TIME_LOW),
            Err(Failure::AccessFault),
            "{width:?}"
        );
        assert!(!store(&mut board, width, TIME_LOW, 0), "{width:?}");
    }
    for addr in [RTC + 0x24, RTC + 0xffc, RTC + 0x1000] {
        assert_eq!(
            load(&mut board, W, addr),
            Err(Failure::AccessFault),
            "{addr:#x}"
        );
    }
    let (width, addr) = (W, TIME_LOW);
    for request in [
        Request::AtomicLoad { width, addr },
        Request::StorePermission { width, addr },
        Request::FetchParcel { addr },
        Request::WalkAccess { addr },
    ] {
        assert!(board.request(request).is_err(), "{request:?}");
    }
    let ignored = |board: &Assembled| board.clock().expect("it has one").off_map();
    assert_eq!(ignored(&board), 0);
    assert_eq!(load(&mut board, W, RTC + 0x20), Ok(0));
    assert_eq!(
        load(&mut board, W, RTC + 0x1c),
        Ok(0),
        "it can only be written"
    );
    assert_eq!(ignored(&board), 2);
    let used = board.uses().find(|(name, _)| *name == "rtc0");
    assert_eq!(used, Some(("rtc0", 10)), "refused or not");
}

#[test]
fn a_saved_clock_goes_on_as_the_one_that_was_not_saved() {
    let mut one = board();
    listen(&mut one, 11);
    wake_at(&mut one, DATE + 5_000);
    load(&mut one, W, TIME_LOW).unwrap();
    for _ in 0..12 {
        pass(&mut one, 9);
        let mut other = board();
        Carrier::back(&Carrier::out(&mut one.clone()), &mut other).expect("it fits");
        let mut same = one.clone();
        for _ in 0..80 {
            pass(&mut same, 1);
            pass(&mut other, 1);
            assert_eq!(external(&same), external(&other));
        }
        assert!(
            Carrier::out(&mut same) == Carrier::out(&mut other),
            "{}",
            one.now()
        );
    }
    assert_eq!(external(&one), [true, false]);
}

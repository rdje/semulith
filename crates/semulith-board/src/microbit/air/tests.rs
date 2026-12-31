use super::*;
use semulith_armv7m::asm::assemble;

/// The settings of the original MicroPython for the micro:bit, and the radio in r0.
const SETTINGS: &str = "
    ldr r0, =0x40001000; ldr r1, =0x20000100; str.w r1, [r0, #0x504]; movs r1, #7; str.w r1, [r0, #0x508]
    movs r1, #8; str.w r1, [r0, #0x514]; ldr r1, =0x02040020; str.w r1, [r0, #0x518]; ldr r1, =0x75626974; str.w r1, [r0, #0x51c]
    movs r1, #1; str.w r1, [r0, #0x530]; movs r1, #2; str.w r1, [r0, #0x534]; ldr r1, =0x11021; str.w r1, [r0, #0x538]
    ldr r1, =0xffff; str.w r1, [r0, #0x53c]; movs r1, #0x18; str.w r1, [r0, #0x554]
";
/// It sends one packet with four bytes, 500 microseconds after the power came on, and turns the radio off.
const SENDS: &str = "
    ldr r5, =0x20000100; ldr r1, =0x20694804; str r1, [r5]; movs r1, #0x41; str r1, [r5, #4]
    ldr r3, =10000; wait: subs r3, #1; bne wait
    movs r1, #3; str.w r1, [r0, #0x200]; movs r1, #1; str r1, [r0]
    off: ldr.w r1, [r0, #0x110]; cmp r1, #0; beq off
";
/// It sleeps until a packet has come, and has its CRC and its strength in r5 and r6, and the packet in r7 and r8.
const LISTENS: &str = "
    movs r1, #8; str.w r1, [r0, #0x304]; ldr r3, =0xe000e100; movs r1, #2; str r1, [r3]
    movs r1, #0x11; str.w r1, [r0, #0x200]; movs r1, #1; str r1, [r0, #4]
";

fn board(body: &str, end: &str) -> Microbit {
    let vectors = "irq+1,".repeat(47);
    let text = format!(
        ".word 0x20020000, main+1, stuck+1, stuck+1, stuck+1, stuck+1, stuck+1, 0, 0, 0, 0, stuck+1, 0, 0, stuck+1, stuck+1
         .word {vectors} irq+1
         main: {SETTINGS} {body} {end}
         stuck: b stuck
         irq: ldr.w r5, [r0, #0x400]; ldr.w r6, [r0, #0x548]; ldr r3, =0x20000100; ldr r7, [r3]; ldr.w r8, [r3, #4]; there: b there"
    );
    let program = assemble(0, &text).unwrap_or_else(|why| panic!("{why}"));
    let mut board = Microbit::new(b"");
    board.load_image(0, &program.bytes).expect("it fits");
    board.start().expect("the contract");
    board
}

/// Both boards go on until they rest.
fn run(boards: [Microbit; 2]) -> Together {
    let mut together = Together::two(boards);
    while !together.rests() {
        let before = together.boards().iter().map(|board| board.chip().ticks());
        let before: Vec<_> = before.collect();
        let next = together.next();
        assert!(
            before.iter().all(|ticks| before[next] <= *ticks),
            "{before:?}"
        );
        together.step().expect("the contract");
        let took = together.boards()[next].chip().ticks() - before[next];
        assert!(took <= WAY, "a step of {took} cycles");
        assert!(before[next] < 1_000_000, "it never ends");
    }
    together
}

fn registers(board: &Microbit, numbers: [u32; 4]) -> [u32; 4] {
    numbers.map(|n| board.chip().processor().r(n))
}

/// A packet goes from one board to the other, whichever of them is the first one, and is 40 dB weaker at the other end.
#[test]
fn a_packet_goes_to_the_other_board() {
    for is_turned in [false, true] {
        let mut boards = [
            board(SENDS, "done: wfi; b done"),
            board(LISTENS, "sleep: wfi; b sleep"),
        ];
        if is_turned {
            boards.reverse();
        }
        let together = run(boards);
        let [mut sender, mut receiver] = [0, 1].map(|n| &together.boards()[n]);
        if is_turned {
            std::mem::swap(&mut sender, &mut receiver);
        }
        let [right, strength, first, second] = registers(receiver, [5, 6, 7, 8]);
        assert_eq!((right, strength), (1, 40));
        assert_eq!((first, second & 0xFF), (0x2069_4804, 0x41));
        for board in [sender, receiver] {
            assert_eq!(board.chip().notes().unmodelled, 0);
        }
        let antenna = |board: &Microbit| board.outside.antenna.clone().expect("an antenna");
        assert_eq!(antenna(receiver).arrives, None, "the air is empty again");
        assert!(antenna(receiver).given.is_empty() && antenna(sender).given.is_empty());
    }
}

/// The cycle in which the watchdog resets a chip is one of its time too, and what it sends afterwards arrives.
#[test]
fn a_board_that_starts_again_keeps_its_time() {
    let body = format!(
        "ldr r4, =0x40000400; ldr r1, [r4]; cbnz r1, again; ldr r4, =0x40010000; movs r1, #15; str.w r1, [r4, #0x504]
         movs r1, #1; str r1, [r4]; hangs: b hangs
         again: {SENDS}"
    );
    let together = run([
        board(&body, "done: wfi; b done"),
        board(LISTENS, "sleep: wfi; b sleep"),
    ]);
    let [sender, receiver] = [0, 1].map(|n| &together.boards()[n]);
    assert_eq!(registers(receiver, [5, 6, 7, 8])[..3], [1, 40, 0x2069_4804]);
    for board in [sender, receiver] {
        let antenna = board.outside.antenna.as_ref().expect("an antenna");
        assert_eq!(antenna.now, board.chip().ticks());
    }
}

/// A signal is on its way for four microseconds, in the order in which it was sent.
#[test]
fn a_signal_needs_its_time() {
    let mut antenna = Antenna::default();
    let signal = |level: bool| {
        Some(Signal {
            megahertz: 2402,
            way: crate::nrf52833_radio::Way::Nordic,
            bit: 16,
            dbm: -40,
            level: Some(level),
            begins: false,
        })
    };
    antenna
        .comes
        .extend([(3, signal(true)), (4, signal(false)), (6, None)]);
    let arrives: Vec<_> = (0..7)
        .map(|_| {
            antenna.passes();
            antenna.has(None)
        })
        .collect();
    let wanted = [
        None,
        None,
        signal(true),
        signal(false),
        signal(false),
        None,
        None,
    ];
    assert_eq!(arrives, wanted);
    assert!(antenna.given.is_empty(), "nothing has changed");
    for (ours, times) in [
        (signal(true), vec![8]),
        (signal(true), vec![8]),
        (None, vec![8, 8]),
    ] {
        antenna.has(ours);
        let given: Vec<_> = antenna.given.iter().map(|(at, _)| *at).collect();
        assert_eq!(given, times);
    }
}

/// A board alone hears nothing and goes on as before.
#[test]
fn a_board_alone() {
    let mut together = Together::alone(board(SENDS, "done: wfi; b done"));
    while !together.rests() {
        assert_eq!(together.next(), 0);
        together.step().expect("the contract");
    }
    assert!(together.boards()[0].outside.antenna.is_none());
    let mut listener = Together::alone(board(LISTENS, "sleep: wfi; b sleep"));
    while !listener.rests() {
        listener.step().expect("the contract");
    }
    assert_eq!(registers(&listener.boards()[0], [5, 6, 7, 8]), [0; 4]);
}

/// While a signal is on its way, the boards do not rest.
#[test]
fn a_signal_on_its_way_is_no_rest() {
    let mut together = run([
        board("", "done: wfi; b done"),
        board("", "done: wfi; b done"),
    ]);
    assert!(together.rests());
    let antenna = together.boards[1].outside.antenna.as_mut();
    antenna
        .expect("an antenna")
        .comes
        .push_back((u64::MAX, None));
    assert!(!together.rests());
}

/// Two boards of one kind have different numbers from the maker, and different random numbers.
#[test]
fn the_second_board_is_another_one() {
    let numbers = |board: &Microbit| {
        let mut read = board.clone();
        let program = "ldr r0, =0x10000060; ldrd r1, r2, [r0]; ldr.w r3, [r0, #0x20]; ldr.w r4, [r0, #0x30]; ldr.w r5, [r0, #0x44]
            ldr r0, =0x4000d000; movs r6, #1; str.w r6, [r0, #0x200]; str r6, [r0]; draws: ldr.w r6, [r0, #0x100]; cmp r6, #0; beq draws; ldr.w r6, [r0, #0x508]
            done: b done";
        let text = format!(".word 0x20020000, main+1\n main: {program}");
        let program = assemble(0, &text).unwrap_or_else(|why| panic!("{why}"));
        read.load_image(0, &program.bytes).expect("it fits");
        read.start().expect("the contract");
        for _ in 0..100_000 {
            read.step().expect("the contract");
        }
        assert!(read.rests());
        [1, 2, 3, 4, 5, 6].map(|n| read.chip().processor().r(n))
    };
    let [one, other] = [Microbit::new(b""), Microbit::another()].map(|board| numbers(&board));
    assert_eq!(
        one[..5],
        [0x0B17_2026, 0x5EC0_17D0, 0x11, 0x55, 0x0052_0833]
    );
    assert_eq!(
        other[..5],
        [0x0B17_2027, 0x5EC0_17D0, 0x10, 0x54, 0x0052_0834]
    );
    assert_ne!(one[5], other[5]);
}

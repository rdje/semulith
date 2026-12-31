//! The acts of a hand, on a board whose program reads the places for a finger again and again.
use super::*;
use semulith_armv7m::asm::assemble;

/// The input registers of both ports go to `r0` and `r4`.
const READS: &str = "
        .word 0x20001000, main+1
main:   ldr r1, =0x50000000; ldr r3, =0x50000300; movs r2, #0; str.w r2, [r1, #0x738]; str.w r2, [r1, #0x75c]
        str.w r2, [r1, #0x708]; str.w r2, [r1, #0x70c]; str.w r2, [r1, #0x710]; str.w r2, [r3, #0x710]
reads:  ldr.w r0, [r1, #0x510]; ldr.w r4, [r3, #0x510]; b reads
        .ltorg
";

fn board() -> Microbit {
    let mut board = Microbit::new(b"");
    let program = assemble(0, READS).unwrap_or_else(|why| panic!("{why}"));
    board.load_image(0, &program.bytes).expect("room");
    board.start().expect("it starts");
    board
}

/// What the program has read after a moment: the two buttons, the logo and the rings are `false` while a finger is there.
fn felt(board: &mut Microbit) -> [bool; 6] {
    for _ in 0..50 {
        board.step().expect("a step");
    }
    let cpu = board.chip().processor();
    [(0, 14), (0, 23), (4, 4), (0, 2), (0, 3), (0, 4)]
        .map(|(register, bit)| cpu.r(register) >> bit & 1 != 0)
}

#[test]
fn every_line_is_an_act() {
    for (line, act) in [
        ("press a", Act::Press(Touch::A)),
        ("press b", Act::Press(Touch::B)),
        ("press logo", Act::Press(Touch::Logo)),
        ("release a", Act::Release(Touch::A)),
        ("release ring0", Act::Release(Touch::Ring(0))),
        ("release ring1", Act::Release(Touch::Ring(1))),
        ("press ring2", Act::Press(Touch::Ring(2))),
        ("tilt 0 0 -1000", Act::Tilt([0, 0, -1000])),
        ("tilt -16000 16000 7", Act::Tilt([-16_000, 16_000, 7])),
        ("pause 0", Act::Pause(0)),
        ("pause 1500", Act::Pause(1_500)),
    ] {
        assert_eq!(Act::read(line), Some(act), "{line}");
        assert_eq!(act.to_string(), line);
    }
}

#[test]
fn a_line_that_is_no_act_has_its_number() {
    for line in [
        "press",
        "press ",
        "press c",
        "press ring3",
        "press A",
        "release",
        "release x",
        "tilt",
        "tilt 1 2",
        "tilt 1 2 3 4",
        "tilt 1 2 x",
        "tilt 16001 0 0",
        "tilt 0 -16001 0",
        "pause",
        "pause -1",
        "pause 1 2",
        "pauses 1",
        " press a",
        "shake",
    ] {
        let said = Hands::read(&format!("type x\npress a\n\n{line}\nkeys 1")).expect_err(line);
        assert!(said.starts_with("line 4 is not `wait TEXT`, "), "{said}");
        assert!(said.ends_with(&format!(": {line}")), "{said}");
    }
    // The lines for the keyboard have theirs too, in every part.
    for (text, number) in [
        ("keys 1", 1),
        ("press a\nkeys 1", 2),
        ("type x\npress a\n#\n\npress b\ntype y\nat x", 7),
    ] {
        let said = Hands::read(text).expect_err(text);
        assert!(
            said.starts_with(&format!("line {number} is not `wait TEXT`, ")),
            "{said}"
        );
    }
}

#[test]
fn each_act_waits_for_the_one_before_it() {
    let text = "# a hand\npress a\npress ring1\nwait go\nrelease a\ntype yes\ntype no\npress logo\nwait go\ntilt 100 200 -300";
    let (mut script, mut hands) = Hands::read(text).expect("a script");
    let mut board = board();
    let mut look = |said: &str, board: &mut Microbit| {
        hands.look(&mut script, board);
        let keys = script.look(0, said.as_bytes());
        let typed = String::from_utf8(keys).expect("text");
        (typed, felt(board), hands.is_done(), hands.left(&script))
    };
    let still = *board.sensor().surroundings();
    let waits =
        "the script was still waiting for the console to show \"go\", and had 0 more act(s)";
    let (keys, felt, is_done, left) = look("g", &mut board);
    assert_eq!(
        (keys.as_str(), felt, is_done),
        ("", [false, true, true, true, false, true], false)
    );
    assert_eq!(
        left,
        Some(format!("{waits}; 3 act(s) of a hand come after that"))
    );
    // The text is there: the hand comes at the next look.
    let (keys, felt, _, left) = look("go", &mut board);
    assert_eq!((keys.as_str(), felt[0]), ("", false));
    assert_eq!(
        left,
        Some(
            "the script was still at `release a`, and 2 act(s) of a hand come after that"
                .to_owned()
        )
    );
    let (keys, felt, _, _) = look("go", &mut board);
    assert_eq!(
        (keys.as_str(), felt),
        ("yes\rno\r", [true, true, true, true, false, true])
    );
    let (keys, felt, _, left) = look("go", &mut board);
    assert_eq!((keys.as_str(), felt[2]), ("", false));
    assert_eq!(
        left,
        Some(format!("{waits}; 1 act(s) of a hand come after that")),
        "it looks behind the first one"
    );
    assert_eq!(*board.sensor().surroundings(), still);
    look("go go", &mut board);
    let (_, _, is_done, left) = look("go go", &mut board);
    assert_eq!((is_done, left), (true, None));
    let now = *board.sensor().surroundings();
    assert_eq!(
        now,
        Surroundings {
            acceleration: [100, -200, -300],
            ..still
        }
    );
}

#[test]
fn a_pause_is_in_the_time_of_the_board() {
    let (mut script, mut hands) =
        Hands::read("pause 2\npress a\npause 0\npress b\npause 1\nrelease a").expect("a script");
    let mut board = board();
    let begin = board.time();
    let mut times = Vec::new();
    while !hands.is_done() {
        let before = hands.acts.len();
        hands.look(&mut script, &mut board);
        if hands.acts.len() < before {
            times.push(((board.time() - begin) / MILLISECOND, hands.acts.len()));
        }
        board.step().expect("a step");
    }
    // The pause of nothing ends at once.
    assert_eq!(times, [(2, 2), (3, 0)]);
    assert_eq!(felt(&mut board)[..2], [true, false]);
}

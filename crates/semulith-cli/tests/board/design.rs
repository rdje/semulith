//! A block beside a board whose inside is in another program (`COSIM.5`), from the outside.
use super::{scratch, semulith, words, ENOUGH};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

const BOARD: [&str; 3] = ["--board", "clockboard-lab-v0", ENOUGH];
/// `COUNT` at the five moments at which the program reads it, as its low digits, and what the command says of the block.
const SAID: &str = "gmcio\n";

/// It starts the timer and sleeps until its interrupt, five times. Each time it reads the counter at once and shows its low digit.
const COUNTS: [u32; 40] = [
    0x6000_02b7, // lui x5, 0x60000: the timer
    0x0c00_03b7, // lui x7, 0xc000: the interrupt controller
    0x0c20_04b7, // lui x9, 0xc200: its claims
    0x1000_0837, // lui x16, 0x10000: the serial port
    0x0030_0313, // addi x6, x0, 3
    0x0068_01a3, // sb x6, 3, x16: 8 data bits
    0x0010_0313, // addi x6, x0, 1
    0x0068_0123, // sb x6, 2, x16: its queues
    0x0263_a823, // sw x6, 48, x7: source 12 has a priority
    0x0c00_2437, // lui x8, 0xc002
    0x0000_1337, // lui x6, 1
    0x0064_2023, // sw x6, 0, x8: and is on
    0x8003_0313, // addi x6, x6, -2048
    0x3043_2073, // csrrs x0, mie, x6: MEIE
    0x0640_0313, // addi x6, x0, 100
    0x0062_a223, // sw x6, 4, x5: COMPARE
    0x0030_0313, // addi x6, x0, 3
    0x0062_a423, // sw x6, 8, x5: CTRL: it counts and interrupts
    0x0050_0a13, // addi x20, x0, 5: five times
    0x1050_0073, // again: wfi
    0x0044_a503, // lw x10, x9, 4: the claim: 12
    0x0002_a583, // lw x11, x5, 0: COUNT
    0x0645_8613, // addi x12, x11, 100
    0x00c2_a223, // sw x12, 4, x5: COMPARE: 100 later
    0x0010_0313, // addi x6, x0, 1
    0x0062_a623, // sw x6, 12, x5: STATUS: no hit any more
    0x00a4_a223, // sw x10, 4, x9: the claim is done
    0x00f5_f693, // andi x13, x11, 15
    0x0616_8693, // addi x13, x13, 97: the low digit of COUNT as a letter
    0x00d8_0023, // sb x13, 0, x16
    0x00ba_8ab3, // add x21, x21, x11: the sum of all
    0xfffa_0a13, // addi x20, x20, -1
    0xfc0a_16e3, // bne x20, x0, again
    0x00a0_0693, // addi x13, x0, 10
    0x00d8_0023, // sb x13, 0, x16
    0x0010_0537, // lui x10, 0x100: the test device
    0x0000_5737, // lui x14, 5
    0x5557_0713, // addi x14, x14, 0x555
    0x00e5_2023, // sw x14, 0, x10: passed
    0x0000_006f, // jal x0, 0
];

/// A run with everything that it leaves: how it ends, what it says, the processor and the memory.
fn run(program: &Path, name: &str, more: &[&str]) -> (i32, String, String, [Vec<u8>; 2]) {
    let kept = scratch(name);
    let _ = std::fs::remove_dir_all(&kept);
    let save = format!("--save={}", kept.to_str().unwrap());
    let run = ["board", "run", program.to_str().unwrap(), &save];
    let (code, out, err) = semulith(&[&run, &BOARD[..], more].concat());
    let left = ["processor.sexp", "ram.bin"]
        .map(|file| std::fs::read(kept.join(file)).unwrap_or_default());
    let _ = std::fs::remove_dir_all(&kept);
    (code, out, err, left)
}

/// The project's own small simulator, in another process.
fn simulator() -> String {
    let program = env!("CARGO_BIN_EXE_semulith");
    assert!(
        !program.contains(char::is_whitespace),
        "the option separates words at spaces: {program}"
    );
    format!("--simulator={program} board simulator")
}

#[test]
fn a_program_sees_no_difference_between_the_model_and_the_design() {
    let program = words("design.elf", &COUNTS);
    let place = "--design=timer@0x60000000:12";
    let model = run(&program, "design-model", &[place]);
    let design = run(&program, "design-other", &[place, &simulator()]);
    assert_eq!((model.0, &*model.1), (0, SAID), "{}", model.2);
    let says = "accesses to the design: 17, for which the processor waited 17 steps";
    assert!(model.2.contains(says), "{}", model.2);
    assert!(!model.3[0].is_empty() && !model.3[1].is_empty());
    assert_eq!([&design.1, &design.2], [&model.1, &model.2]);
    assert!(design == model, "what is left");
    // Without its line nothing wakes the program.
    let (code, out, err, _) = run(&program, "design-deaf", &["--design=timer@0x60000000"]);
    assert!(
        code == 0 && out.is_empty() && err.contains("wait"),
        "{code}: {out}{err}"
    );
}

/// What the book tells the reader to do: its program, with the model and with a simulator that is a Python file.
#[test]
fn the_example_of_the_book_runs() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let runs = |more: &[&str]| {
        let out = Command::new("python3")
            .args([
                "-B",
                "scripts/run_on_board.py",
                "examples/cosimulation/ticker.s",
            ])
            .args([
                "--semulith",
                env!("CARGO_BIN_EXE_semulith"),
                "--design=timer@0x60000000:12",
            ])
            .args([&BOARD[..], more].concat())
            .current_dir(&root)
            .output()
            .unwrap();
        [out.stdout, out.stderr].map(|text| String::from_utf8(text).unwrap())
    };
    let model = runs(&[]);
    assert_eq!(model[0], SAID, "{}", model[1]);
    assert!(
        model[1].contains("passed, as the program says, after 532 steps"),
        "{}",
        model[1]
    );
    assert_eq!(
        runs(&["--simulator=python3 -B examples/cosimulation/timer.py"]),
        model
    );
}

#[test]
fn a_block_that_cannot_be_there_is_refused() {
    let program = words("design-refused.elf", &COUNTS);
    let snapshot = scratch("design.snapshot");
    let snapshot = format!("--snapshot={}", snapshot.to_str().unwrap());
    let refused = |more: &[&str], board: &str, why: &str| {
        let run = ["board", "run", program.to_str().unwrap(), "--board", board];
        let (code, out, err) = semulith(&[&run, more].concat());
        assert!(
            code == 2 && out.is_empty() && err.contains(why),
            "{more:?}: {code}: {err}"
        );
    };
    let own = simulator();
    let place = "--design=timer@0x60000000:12";
    let clockboard = BOARD[1];
    refused(&["--design=timer"], clockboard, "NAME@0x");
    refused(
        &["--design=clock@0x60000000"],
        clockboard,
        "no model has the name clock",
    );
    refused(&["--design=clock@0x60000000", &own], clockboard, "clock");
    refused(&["--design=timer@0x10000000"], clockboard, "uart0 is there");
    refused(
        &["--design=timer@0x60000000:10", &own],
        clockboard,
        "uart0 has it",
    );
    refused(
        &[place, "--simulator=no-such-program"],
        clockboard,
        "no-such-program",
    );
    refused(&[place, place], clockboard, "more than one --design");
    refused(&[&own], clockboard, "no --design for it");
    refused(
        &[place],
        "virtboard-lab-v0",
        "virtboard-lab-v0 needs --assembled",
    );
    refused(
        &[place, "--assembled"],
        "virtboard-lab-v0",
        "no interrupt controller",
    );
    for save in [[&*snapshot, "--snapshot-after=5"], ["--resume=none", ""]] {
        let save: Vec<&str> = save.into_iter().filter(|word| !word.is_empty()).collect();
        refused(
            &[&[place], &save[..]].concat(),
            clockboard,
            "a snapshot cannot hold what is in the design",
        );
    }
}

/// The small simulator ends well behind a farewell, and not without one.
#[test]
fn the_own_simulator_wants_a_farewell() {
    for (requests, answers, code) in [
        ("hello 0\nbye\nhello 0\n", 2, 0),
        ("hello 0\n", 1, 1),
        ("", 0, 1),
    ] {
        let mut child = Command::new(env!("CARGO_BIN_EXE_semulith"))
            .args(["board", "simulator"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(requests.as_bytes())
            .unwrap();
        let out = child.wait_with_output().unwrap();
        let said = String::from_utf8(out.stdout).unwrap();
        assert_eq!(
            (said.lines().count(), out.status.code()),
            (answers, Some(code)),
            "{requests}: {said}"
        );
    }
}

/// A simulator that ends in the middle of a run ends the run, with a word that tells whose fault it is.
#[test]
fn a_simulator_that_ends_ends_the_run() {
    let program = words("design-ends.elf", &COUNTS);
    let run = |simulator: &str| {
        let simulator = format!("--simulator={simulator}");
        let run = [
            "board",
            "run",
            program.to_str().unwrap(),
            "--design=timer@0x60000000:12",
            &simulator,
        ];
        semulith(&[&run, &BOARD[..]].concat())
    };
    // It answers nothing at all.
    let (code, _, err) = run("true");
    assert!(
        code == 2 && err.contains("the design: true: "),
        "{code}: {err}"
    );
    // It gets so many requests and no more, and ends without having heard the farewell.
    let own = env!("CARGO_BIN_EXE_semulith");
    let script = scratch("design-ends.sh");
    let passes = "n=0\nwhile [ $n -lt 40 ] && read -r line; do echo \"$line\"; n=$((n + 1)); done";
    std::fs::write(&script, format!("{passes} | '{own}' board simulator\n")).unwrap();
    let (code, _, err) = run(&format!("sh {}", script.to_str().unwrap()));
    assert!(
        code == 1 && err.contains("the design failed: "),
        "{code}: {err}"
    );
}

#[test]
fn a_program_that_resets_the_board_resets_the_design() {
    // COMPARE and CTRL are written, then the test device is asked for a reset. The second time the program finds what a reset leaves.
    let code = [
        0x6000_02b7, // lui x5, 0x60000
        0x0082_a303, // lw x6, 8(x5): CTRL, which is 0 behind a reset
        0x0003_1c63, // bne x6, x0, 24: it is not
        0x0030_0313, // addi x6, x0, 3
        0x0062_a423, // sw x6, 8(x5)
        0x0010_0537, // lui x10, 0x100
        0x0000_7737, // lui x14, 7
        0x7777_0713, // addi x14, x14, 0x777
        0x00e5_2023, // sw x14, 0(x10): the reset
        0x0000_006f, // jal x0, 0
    ];
    let program = words("design-reset.elf", &code);
    let run = [
        "board",
        "run",
        program.to_str().unwrap(),
        "--design=timer@0x60000000",
        "--restarts=2",
        "--serial-input=abc",
    ];
    for more in [vec![], vec![simulator()]] {
        let more: Vec<&str> = more.iter().map(String::as_str).collect();
        let (code, _, err) = semulith(&[&run, &BOARD[..], &more].concat());
        let steps: Vec<&str> = err
            .lines()
            .filter_map(|line| {
                line.split_once("asks for a reset after ")?
                    .1
                    .split_once(" steps")
            })
            .map(|(steps, _)| steps)
            .collect();
        // The second start takes as many steps as the first one: the board and the design are both as at the beginning.
        assert_eq!(steps, ["9", "18"], "{code}: {err}");
        for says in [
            "--restarts allows no other start",
            "\ncharacters of the serial input that never arrived: 3\n",
            "\naccesses to the design: 6, ",
        ] {
            assert!(err.contains(says), "{says}: {err}");
        }
    }
}

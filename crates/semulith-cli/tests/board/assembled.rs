//! Machines that are put together from a board's description (`BOARD-COMPOSE.3`), from the outside.
use super::{elf, scratch, semulith, words, ENOUGH, WAIT};
use semulith_board::probe::{computer_lab_v0, virtboard_lab_v0};
use std::path::Path;

/// How a run ends, what it says, and what it leaves in `--save`.
type Run = (i32, String, String, [Vec<u8>; 2]);

fn run(program: &Path, board: &str, how: &[&str], name: &str) -> Run {
    let kept = scratch(name);
    let _ = std::fs::remove_dir_all(&kept);
    let save = format!("--save={}", kept.to_str().unwrap());
    let mut args = vec!["board", "run", program.to_str().unwrap()];
    args.extend(["--board", board, ENOUGH, "--serial-input=hello", &save]);
    args.extend(how);
    let (code, out, err) = semulith(&args);
    let left = [kept.join("processor.sexp"), kept.join("ram.bin")];
    let left = left.map(|file| std::fs::read(file).unwrap());
    std::fs::remove_dir_all(&kept).unwrap();
    (code, out, err, left)
}

/// The command says the same of a board that was written by hand and of the one from its description: the
/// text, the steps, the notes, the processor and the memory at the end.
#[test]
fn a_board_from_its_description_runs_as_the_one_written_by_hand() {
    let mut passed = 0;
    for (board, probes) in [
        ("virtboard-lab-v0", virtboard_lab_v0::PROBES),
        ("computer-lab-v0", virtboard_lab_v0::PROBES),
        ("computer-lab-v0", computer_lab_v0::PROBES),
    ] {
        for probe in probes {
            let program = elf("same.elf", 0x8000_0000, probe.image);
            let by_hand = run(&program, board, &[], "same-by-hand");
            let assembled = run(&program, board, &["--assembled"], "same-assembled");
            let said = |run: &Run| (run.0, run.2.clone());
            assert_eq!(said(&by_hand), said(&assembled), "{board}, {}", probe.name);
            assert!(
                by_hand == assembled,
                "{board}, {}: what is left",
                probe.name
            );
            passed += usize::from(by_hand.0 == 0);
        }
    }
    assert!(passed > 5, "only {passed} of them ended well");
}

/// A program that waits has ended on the one if it has on the other, whichever interrupt it waits for.
#[test]
fn both_know_when_a_program_waits_for_ever() {
    // addi x6, x0, …: MTIE, MSIE, SEIE, and MEIE with all above it.
    let waits_for = [0x0800_0313, 0x0080_0313, 0x2000_0313, 0x8000_0313];
    let mut ended = Vec::new();
    for enable in waits_for {
        let mut code = WAIT;
        code[3] = enable;
        // mtimecmp far away, so that the timer's interrupt is not pending: addi x6, x0, -1.
        code[1] = 0xfff0_0313;
        let program = words("waits-for.elf", &code);
        for board in ["virtboard-lab-v0", "computer-lab-v0"] {
            let by_hand = run(&program, board, &[], "waits-by-hand");
            let assembled = run(&program, board, &["--assembled"], "waits-assembled");
            assert!(
                by_hand == assembled,
                "{board}, {enable:#x}: {}",
                assembled.2
            );
            ended.push(by_hand.0 == 0);
        }
    }
    assert_eq!(ended, [false, false, true, true, true, true, true, true]);
}

#[test]
fn a_snapshot_of_one_machine_is_none_of_the_other() {
    let program = elf("other-machine.elf", 0x8000_0000, &[0x6f, 0, 0, 0]);
    let file = scratch("other-machine.snapshot");
    let _ = std::fs::remove_file(&file);
    let (program, file) = (program.to_str().unwrap(), file.to_str().unwrap());
    let run = [
        "board",
        "run",
        program,
        "--board",
        "computer-lab-v0",
        ENOUGH,
    ];
    let with = |more: &[&str]| semulith(&[&run[..], more].concat());
    let taken = ["--assembled", "--snapshot-after=0", "--snapshot", file];
    let (code, _, err) = with(&taken);
    assert_eq!(code, 0, "{err}");
    let (code, _, err) = with(&["--resume", file]);
    let why = "it is of computer-lab-v0, assembled, and this is computer-lab-v0";
    assert!(code == 2 && err.contains(why), "{err}");
    let (code, _, err) = with(&["--assembled", "--resume", file]);
    assert_eq!(code, 0, "{err}");
}

#[test]
fn a_board_whose_parts_are_not_all_known_is_refused() {
    let args = ["board", "run", "none.elf", "--assembled"];
    let (code, _, err) = semulith(&args);
    let why = "--assembled: not all parts of netboard-lab-v0 can be put together";
    assert!(code == 2 && err.contains(why), "{err}");
}

// ---- `oddboard-lab-v0`, of which there is a description and nothing else

const RAM: u64 = 0x4000_0000;

/// It needs the zeros that its file only counts, and the memory after them as the reset leaves it.
const HELLO: [u32; 16] = [
    0x0000_0497, // auipc x9, 0: the program's first address
    0x0b00_02b7, // lui x5, 0xb000: the serial port
    0x0030_0313, // addi x6, x0, 3
    0x0062_a623, // sw x6, 12(x5): LCR: 8 data bits
    0x1004_a383, // lw x7, 0x100(x9): the program's, and 0
    0x2004_a403, // lw x8, 0x200(x9): nobody's, so the complement of its address
    0x0413_8313, // addi x6, x7, 65
    0x0062_a023, // sw x6, 0(x5): "A"
    0x0094_0433, // add x8, x8, x9
    0x2014_0413, // addi x8, x8, 0x201: 0
    0x0900_0537, // lui x10, 0x9000: the test device
    0x0000_5737, // lui x14, 5
    0x5557_0713, // addi x14, x14, 0x555
    0x0087_0733, // add x14, x14, x8
    0x00e5_2023, // sw x14, 0(x10): 0x5555: passed
    0x0000_006f, // jal x0, 0
];

/// It sets the timer to its second tick, does something for 60 steps, so that the old level has gone, and
/// waits.
const WAITS: [u32; 10] = [
    0x0a00_42b7, // lui x5, 0xa004: mtimecmp
    0x0020_0313, // addi x6, x0, 2
    0x0062_b023, // sd x6, 0(x5)
    0x0800_0313, // addi x6, x0, 128
    0x3043_2073, // csrrs x0, mie, x6: MTIE
    0x01e0_0393, // addi x7, x0, 30
    0xfff3_8393, // addi x7, x7, -1
    0xfe03_9ee3, // bne x7, x0, -4
    0x1050_0073, // wfi
    0x0000_006f, // jal x0, 0
];

/// It says "B" and asks for a reset.
const AGAIN: [u32; 10] = [
    0x0b00_02b7, // lui x5, 0xb000
    0x0030_0313, // addi x6, x0, 3
    0x0062_a623, // sw x6, 12(x5)
    0x0420_0313, // addi x6, x0, 66
    0x0062_a023, // sw x6, 0(x5)
    0x0900_0537, // lui x10, 0x9000
    0x0000_7737, // lui x14, 7
    0x7777_0713, // addi x14, x14, 0x777
    0x00e5_2023, // sw x14, 0(x10): 0x7777
    0x0000_006f, // jal x0, 0
];

/// `semulith board run` on `code` on that board, its segment `size` bytes long in memory.
fn odd(name: &str, code: &[u32], size: u64, more: &[&str]) -> (i32, String, String) {
    let bytes: Vec<u8> = code.iter().flat_map(|word| word.to_le_bytes()).collect();
    let program = elf(name, RAM, &bytes);
    let mut file = std::fs::read(&program).unwrap();
    let memsz = 64 + 40;
    file[memsz..memsz + 8].copy_from_slice(&size.to_le_bytes());
    std::fs::write(&program, file).unwrap();
    let mut args = vec!["board", "run", program.to_str().unwrap()];
    args.extend(["--board", "oddboard-lab-v0"]);
    args.extend(more);
    semulith(&args)
}

#[test]
fn a_board_that_is_only_a_description_runs_a_program() {
    let (code, out, err) = odd("odd-hello.elf", &HELLO, 0x180, &[ENOUGH]);
    assert_eq!((code, out.as_str()), (0, "A"), "{err}");
    // 43 steps are the boot program's.
    let said = "board run: passed, as the program says, after 58 steps";
    assert!(err.contains(said), "{err}");
    // Of a program that counts fewer zeros the word is nobody's.
    let (code, _, err) = odd("odd-short.elf", &HELLO, 0x100, &[ENOUGH]);
    assert!(code == 0 && err.contains(said), "{err}");
    let (_, out, _) = odd("odd-short.elf", &HELLO, 0x100, &[ENOUGH]);
    assert_ne!(out, "A");
}

#[test]
fn a_slow_clock_wakes_a_program_late() {
    let (code, _, err) = odd("odd-waits.elf", &WAITS, 40, &["--steps=2068"]);
    assert!(code == 3 && err.contains("still running"), "{err}");
    // The second tick comes with step 2,048, and its level reaches the hart 20 steps later.
    let (code, _, err) = odd("odd-waits.elf", &WAITS, 40, &["--steps=3000"]);
    assert!(code == 0 && err.contains("ended after 2070 steps"), "{err}");
}

#[test]
fn a_run_goes_on_with_the_slow_clock_where_it_was() {
    let file = scratch("odd-waits.snapshot");
    let _ = std::fs::remove_file(&file);
    let file = file.to_str().unwrap();
    let stop = ["--snapshot-after=200", "--snapshot", file, "--steps=3000"];
    let (code, _, err) = odd("odd-stops.elf", &WAITS, 40, &stop);
    assert_eq!(code, 0, "{err}");
    assert!(err.contains("a timer that expires in 1848 steps"), "{err}");
    let (code, _, err) = odd(
        "odd-stops.elf",
        &WAITS,
        40,
        &["--resume", file, "--steps=3000"],
    );
    assert!(code == 0 && err.contains("ended after 2070 steps"), "{err}");
}

/// A program runs as the board's book has it, with the numbers that the page gives.
fn the_file_on_the_page(board: &str, file: &str) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let page = root.join(format!("docs/models/{board}/src/running-a-program.md"));
    let page = std::fs::read_to_string(page).unwrap();
    let from = page
        .find(&format!("# {file}: "))
        .expect("the program is on the page");
    let program = &page[from..from + page[from..].find("```").unwrap()];
    let source = scratch(file);
    std::fs::write(&source, program).unwrap();
    for option in [&["--board", board][..], &[&format!("--board={board}")]] {
        let out = std::process::Command::new("python3")
            .args(["-B", "scripts/run_on_board.py"])
            .arg(&source)
            .args(["--semulith", env!("CARGO_BIN_EXE_semulith")])
            .args(option)
            .current_dir(&root)
            .output()
            .unwrap();
        let err = String::from_utf8(out.stderr).unwrap();
        assert_eq!(
            (out.status.code(), &out.stdout[..]),
            (Some(0), &b"ok"[..]),
            "{err}"
        );
        let end = err
            .lines()
            .find(|line| line.starts_with("board run: "))
            .unwrap();
        assert!(page.contains(end), "{end}");
    }
}

#[test]
fn an_assembly_file_begins_where_the_memory_of_the_board_does() {
    the_file_on_the_page("oddboard-lab-v0", "hello-odd.s");
}

#[test]
fn a_reset_leads_through_the_boot_program_again() {
    let (code, out, err) = odd("odd-again.elf", &AGAIN, 40, &["--restarts=2", ENOUGH]);
    assert_eq!((code, out.as_str()), (1, "BBB"), "{err}");
    assert!(err.contains("the program asks for a reset"), "{err}");
}

#[test]
fn a_memory_with_a_gap_is_kept_in_two_files() {
    let kept = scratch("odd-kept");
    let _ = std::fs::remove_dir_all(&kept);
    let save = format!("--save={}", kept.to_str().unwrap());
    let (code, _, err) = odd("odd-kept.elf", &HELLO, 0x180, &[ENOUGH, &save]);
    assert_eq!(code, 0, "{err}");
    let processor = std::fs::read_to_string(kept.join("processor.sexp")).unwrap();
    let bases = "(ram_base \"0x40000000\")\n  (ram_base \"0x41100000\")\n";
    assert!(processor.contains(bases), "{processor}");
    for (name, base, size) in [
        ("ram.bin", 0x4000_0000_u32, 16 << 20),
        ("ram-2.bin", 0x4110_0000, 0x6f0_0000),
    ] {
        let ram = std::fs::read(kept.join(name)).unwrap();
        assert_eq!(ram.len(), size, "{name}");
        let last = base + size as u32 - 4;
        assert_eq!(ram[size - 4..], (!last).to_le_bytes(), "{name}");
    }
    std::fs::remove_dir_all(&kept).unwrap();
}

#[test]
fn the_odd_board_has_no_other_memory_and_no_disk() {
    let high = elf("odd-high.elf", 0x4110_0000, &[0x6f, 0, 0, 0]);
    let run = [
        "board",
        "run",
        high.to_str().unwrap(),
        "--board",
        "oddboard-lab-v0",
    ];
    let (code, _, err) = semulith(&run);
    let why = "4 bytes at 0x41100000 lie outside RAM, 0x40000000 to 0x41000000";
    assert!(code == 2 && err.contains(why), "{err}");
    for (option, why) in [
        (
            "--disk=x",
            "--disk: oddboard-lab-v0 has no disk, computer-lab-v0 has",
        ),
        (
            "--network-replay=x",
            "--network-replay: only computer-lab-v0 has that network",
        ),
        (
            "--frames=x",
            "--frames: oddboard-lab-v0 has no network chip",
        ),
    ] {
        let (code, _, err) = semulith(&[&run[..], &[option]].concat());
        assert!(code == 2 && err.contains(why), "{option}: {err}");
    }
}

// ---- `clockboard-lab-v0`, which has a clock of the day

/// It sets the alarm to 20 steps after it has read the time, and waits.
const WAKES: [u32; 17] = [
    0x0010_12b7, // lui x5, 0x101: the clock
    0x0c00_0337, // lui x6, 0xc000: the controller
    0x0010_0393, // addi x7, x0, 1
    0x0273_2623, // sw x7, 44(x6): the priority of source 11
    0x0c00_2437, // lui x8, 0xc002
    0x0000_14b7, // lui x9, 0x1
    0x8004_8493, // addi x9, x9, -2048
    0x0094_2023, // sw x9, 0(x8): enable it in context 0
    0x3044_a073, // csrrs x0, mie, x9: MEIE
    0x0072_a823, // sw x7, 16(x5): IRQ_ENABLED
    0x0002_a503, // lw x10, 0(x5): TIME_LOW
    0x0042_a583, // lw x11, 4(x5): TIME_HIGH
    0x7d05_0513, // addi x10, x10, 2000
    0x00b2_a623, // sw x11, 12(x5): ALARM_HIGH
    0x00a2_a423, // sw x10, 8(x5): ALARM_LOW: 20 steps after the read
    0x1050_0073, // wfi
    0x0000_006f, // jal x0, 0
];

/// It sets the date and asks for a reset, and passes if the date is still there after it.
const KEEPS: [u32; 13] = [
    0x0010_12b7, // lui x5, 0x101: the clock
    0x0010_0437, // lui x8, 0x100: the test device
    0x0000_54b7, // lui x9, 0x5
    0x5554_8493, // addi x9, x9, 0x555: passed
    0x0042_a503, // lw x10, 4(x5): TIME_HIGH: 0 at the first start, and then what was kept
    0x1230_0593, // addi x11, x0, 0x123
    0x00b5_0a63, // beq x10, x11, 20: to the last store
    0x00b2_a223, // sw x11, 4(x5): the program sets the date
    0x0002_a503, // lw x10, 0(x5): and keeps it
    0x0000_74b7, // lui x9, 0x7
    0x7774_8493, // addi x9, x9, 0x777: a reset
    0x0094_2023, // sw x9, 0(x8)
    0x0000_006f, // jal x0, 0
];

/// It fails if it finds a mark in memory or in the timer block, and else leaves both. After a "!" it has passed, and after
/// any other character it asks for a reset.
const COLD: [u32; 28] = [
    0x4008_0337, // lui x6, 0x40080
    0x0013_1313, // slli x6, x6, 1: 0x80100000, a place in memory that the program's file does not fill; LUI alone would extend its sign
    0x0200_03b7, // lui x7, 0x2000: the timer block, at the bit of the software interrupt
    0x1000_02b7, // lui x5, 0x10000: the serial port
    0x0010_0537, // lui x10, 0x100: the test device
    0x0001_3737, // lui x14, 0x13
    0x3337_0713, // addi x14, x14, 0x333: failed, with 1
    0x0003_2403, // lw x8, 0(x6)
    0x0003_a483, // lw x9, 0(x7)
    0x0094_6433, // or x8, x8, x9
    0x0404_1063, // bne x8, x0, 64: a mark of an earlier start: to the last store
    0x0010_0493, // addi x9, x0, 1
    0x0093_2023, // sw x9, 0(x6): one mark
    0x0093_a023, // sw x9, 0(x7): and the other
    0x0030_0493, // addi x9, x0, 3
    0x0092_81a3, // sb x9, 3(x5): LCR: 8 data bits; the other end sends when it knows the format
    0x0052_c483, // lbu x9, 5(x5)
    0x0014_f493, // andi x9, x9, 1
    0xfe04_8ce3, // beq x9, x0, -8: while nothing has come
    0x0002_c403, // lbu x8, 0(x5)
    0x0000_5737, // lui x14, 0x5
    0x5557_0713, // addi x14, x14, 0x555: passed
    0x0210_0493, // addi x9, x0, 33: "!"
    0x0094_0663, // beq x8, x9, 12: to the last store
    0x0000_7737, // lui x14, 0x7
    0x7777_0713, // addi x14, x14, 0x777: a reset
    0x00e5_2023, // sw x14, 0(x10)
    0x0000_006f, // jal x0, 0
];

/// `semulith board run` on `code` on that board.
fn clocked(name: &str, code: &[u32], more: &[&str]) -> (i32, String, String) {
    let bytes: Vec<u8> = code.iter().flat_map(|word| word.to_le_bytes()).collect();
    let program = elf(name, 0x8000_0000, &bytes);
    let mut args = vec!["board", "run", program.to_str().unwrap()];
    args.extend(["--board", "clockboard-lab-v0"]);
    args.extend(more);
    semulith(&args)
}

#[test]
fn an_alarm_wakes_a_program_that_waits_for_nothing_else() {
    // The time was read by step 11, so the alarm rings after step 30.
    let (code, _, err) = clocked("clock-early.elf", &WAKES, &["--steps=30"]);
    assert!(code == 3 && err.contains("still running"), "{err}");
    let (code, _, err) = clocked("clock-wakes.elf", &WAKES, &[ENOUGH]);
    assert!(code == 0 && err.contains("ended after 32 steps"), "{err}");
    // One that may not ask wakes nobody, so nothing more can happen. The step after the WFI shows it.
    let mut mute = WAKES;
    mute[9] = 0x0000_0013; // addi x0, x0, 0
    let (code, _, err) = clocked("clock-mute.elf", &mute, &[ENOUGH]);
    assert!(code == 0 && err.contains("ended after 17 steps"), "{err}");
}

#[test]
fn an_alarm_goes_on_in_another_process() {
    let file = scratch("clock.snapshot");
    let _ = std::fs::remove_file(&file);
    let file = file.to_str().unwrap();
    let stop = ["--snapshot-after=20", "--snapshot", file, ENOUGH];
    let (code, _, err) = clocked("clock-stops.elf", &WAKES, &stop);
    assert_eq!(code, 0, "{err}");
    assert!(err.contains("an alarm that rings in 10 steps"), "{err}");
    let again = ["--resume", file, ENOUGH];
    let (code, _, err) = clocked("clock-stops.elf", &WAKES, &again);
    assert!(code == 0 && err.contains("ended after 32 steps"), "{err}");
}

#[test]
fn a_date_that_a_program_has_set_outlives_a_reset() {
    let (code, _, err) = clocked("clock-keeps.elf", &KEEPS, &["--restarts=1", ENOUGH]);
    assert!(code == 0 && err.contains("restart 1"), "{err}");
    assert!(err.contains("passed, as the program says"), "{err}");
    let (code, _, err) = clocked("clock-once.elf", &KEEPS, &[ENOUGH]);
    assert!(
        code == 1 && err.contains("--restarts allows no other start"),
        "{err}"
    );
}

#[test]
fn a_reset_leaves_neither_the_memory_nor_the_timer_block_as_it_was() {
    let bytes: Vec<u8> = COLD.iter().flat_map(|word| word.to_le_bytes()).collect();
    let program = elf("cold.elf", 0x8000_0000, &bytes);
    for board in ["virtboard-lab-v0", "computer-lab-v0", "clockboard-lab-v0"] {
        let args = ["board", "run", program.to_str().unwrap(), "--board", board];
        let more = ["--serial-input=r!", "--restarts=1", ENOUGH];
        let (code, _, err) = semulith(&[&args[..], &more[..]].concat());
        assert!(code == 0 && err.contains("restart 1"), "{board}: {err}");
    }
}

#[test]
fn accesses_to_no_register_of_the_clock_are_counted() {
    let code = [
        0x0010_12b7, // lui x5, 0x101
        0x0202_a303, // lw x6, 32(x5)
        0x0202_a023, // sw x0, 32(x5)
        0x0000_006f, // jal x0, 0
    ];
    let (status, _, err) = clocked("clock-nowhere.elf", &code, &[ENOUGH]);
    let said = "accesses to the clock that reach no register: 2";
    assert!(status == 0 && err.contains(said), "{err}");
}

#[test]
fn the_program_of_the_clocks_page_sleeps_until_its_alarm() {
    the_file_on_the_page("clockboard-lab-v0", "hello-clock.s");
}

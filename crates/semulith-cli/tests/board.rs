//! `semulith board` from the outside (`P5-BOARD.16`): the firmware probes' own programs, run as
//! any user's file would be.
use semulith_board::probe::{netboard_lab_v0::PROBES, Probe};
use std::path::PathBuf;
use std::process::{Command, Output};

fn probe(name: &str) -> &'static Probe {
    PROBES.iter().find(|probe| probe.name == name).unwrap()
}

/// More than any program here needs, so that one that never ends fails its test soon.
const ENOUGH: &str = "--steps=100000";

fn scratch(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("board-{name}"))
}

/// `payload` at `entry` as an ELF the loader reads: a header, one segment, and an empty section
/// table.
fn elf(name: &str, entry: u64, payload: &[u8]) -> PathBuf {
    let text = 64 + 56;
    let sections = text + payload.len() as u64;
    let mut out = vec![0x7f, b'E', b'L', b'F', 2, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    out.extend([2, 0, 243, 0, 1, 0, 0, 0]);
    for word in [entry, 64, sections] {
        out.extend(word.to_le_bytes());
    }
    out.extend([0; 4]);
    for half in [64_u16, 56, 1, 64, 2, 1] {
        out.extend(half.to_le_bytes());
    }
    out.extend([1, 0, 0, 0, 7, 0, 0, 0]);
    let size = payload.len() as u64;
    for word in [text, entry, entry, size, size, 4096] {
        out.extend(word.to_le_bytes());
    }
    out.extend(payload);
    out.extend([0; 128]);
    let path = scratch(name);
    std::fs::write(&path, out).unwrap();
    path
}

fn semulith(args: &[&str]) -> (i32, String, String) {
    let Output {
        status,
        stdout,
        stderr,
    } = Command::new(env!("CARGO_BIN_EXE_semulith"))
        .args(args)
        .output()
        .unwrap();
    let text = |bytes| String::from_utf8(bytes).unwrap();
    (status.code().unwrap(), text(stdout), text(stderr))
}

#[test]
fn a_program_s_console_text_is_all_of_standard_output() {
    let program = elf("serial.elf", 0x8000_0000, probe("serial").image);
    let program = program.to_str().unwrap();
    let (code, out, err) = semulith(&["board", "run", program, ENOUGH, "--serial-input", "hi"]);
    assert_eq!((code, out.as_str()), (0, "ok\nhi"), "{err}");
    let report = "\nboard run: ended after 64 steps; pc = 0x800000a8, x10 = 0x0\n";
    assert_eq!(err, report, "the text ended in the middle of a line");
    // With nothing to read the same program waits, and the budget ends the run.
    let (code, out, err) = semulith(&["board", "run", program, "--steps=5000"]);
    assert_eq!((code, out.as_str()), (1, "ok\n"), "{err}");
    assert!(err.contains("still running after 5000 steps"), "{err}");
}

#[test]
fn a_recorded_frame_is_answered() {
    let network = probe("network");
    let program = elf("network.elf", 0x8000_0000, network.image);
    let list = scratch("frames.txt");
    let hex = |bytes: &[u8]| -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() };
    let without_check = &network.arrives[0][..60];
    std::fs::write(&list, format!("# one frame\n{}\n", hex(without_check))).unwrap();
    let (program, list) = (program.to_str().unwrap(), list.to_str().unwrap());
    let (code, out, err) = semulith(&["board", "run", program, ENOUGH, "--frames", list]);
    assert_eq!((code, out.as_str()), (0, ""), "{err}");
    let sent = format!("frame 1 sent, 64 bytes: {}", hex(network.sent[0]));
    assert!(err.contains(&sent), "{err}");
}

#[test]
fn a_program_may_put_the_network_chip_to_sleep() {
    // lui x5, 0x10020; lw x6, 0x64(x5); lui x7, 1; sw x7, 0x84(x5): PMT_CTRL's sleep mode D1.
    // Then lw x6, 0x84(x5); andi x6, x6, 1; bnez x6, itself: READY is clear. j itself.
    let program = words(
        "sleep.elf",
        &[
            0x1002_02b7,
            0x0642_a303,
            0x0000_13b7,
            0x0872_a223,
            0x0842_a303,
            0x0013_7313,
            0x0003_1063,
            0x0000_006f,
        ],
    );
    let (code, _, err) = semulith(&["board", "run", program.to_str().unwrap(), ENOUGH]);
    assert_eq!(code, 0, "{err}");
    assert!(err.contains("8000001c"), "{err}");
}

fn words(name: &str, code: &[u32]) -> PathBuf {
    let bytes: Vec<u8> = code.iter().flat_map(|word| word.to_le_bytes()).collect();
    elf(name, 0x8000_0000, &bytes)
}

/// The end of `semulith board run` on `code`: its exit code and the first line it reports.
fn outcome(name: &str, code: &[u32], steps: &str) -> (i32, String) {
    let program = words(name, code);
    let (code, _, err) = semulith(&["board", "run", program.to_str().unwrap(), "--steps", steps]);
    (code, err.lines().next().unwrap_or_default().to_owned())
}

#[test]
fn a_crash_is_never_an_end() {
    // lui x5, 0x40000; lw x6, 0(x5)
    let (code, said) = outcome("load.elf", &[0x4000_02b7, 0x0002_a303], "100");
    let why = "crashed after 3 steps: load access fault at 0x80000004, value 0x40000000, \
               and no handler runs at 0x0";
    assert_eq!(code, 1, "{said}");
    assert!(said.contains(why), "{said}");
    // A word with no meaning: the board delivers this trap itself.
    let (code, said) = outcome("word.elf", &[0xffff_ffff], "100");
    assert_eq!(code, 1, "{said}");
    assert!(
        said.contains("crashed after 2 steps: illegal instruction at 0x80000000"),
        "{said}"
    );
}

#[test]
fn a_program_that_waits_has_ended_when_no_interrupt_can_come() {
    const WFI: u32 = 0x1050_0073;
    const MIE_ALL: [u32; 2] = [0x0ff0_0293, 0x3042_9073]; // li x5, 255; csrw mie, x5
    const MSTATUS_MIE: u32 = 0x3004_6073; // csrsi mstatus, 8
    const LOOP: u32 = 0x0000_006f;
    let [li, csrw] = MIE_ALL;
    for (name, code, ends) in [
        ("wait.elf", &[WFI][..], true),
        ("wait-enabled.elf", &[li, csrw, WFI], false),
        ("loop.elf", &[LOOP], true),
        ("loop-masked.elf", &[li, csrw, LOOP], true),
        ("loop-enabled.elf", &[li, csrw, MSTATUS_MIE, LOOP], false),
    ] {
        let (code, said) = outcome(name, code, "50");
        let expected = if ends {
            (0, "ended after")
        } else {
            (1, "still running after 50 steps")
        };
        assert_eq!(code, expected.0, "{name}: {said}");
        assert!(said.contains(expected.1), "{name}: {said}");
    }
}

#[test]
fn the_last_step_of_the_budget_counts() {
    let (code, said) = outcome("one-step.elf", &[0x0000_006f], "1");
    assert_eq!(code, 0, "{said}");
    assert!(said.contains("ended after 1 steps"), "{said}");
}

/// The handler is the user-mode instruction that trapped. In machine mode it does not trap, so
/// the program goes on, and ends one instruction later.
#[test]
fn a_trap_that_leads_somewhere_is_no_end() {
    let code = [
        0x0000_0297, // auipc x5, 0
        0x0142_8293, // addi x5, x5, 20: the csrr below
        0x3052_9073, // csrw mtvec, x5
        0x3412_9073, // csrw mepc, x5
        0x3020_0073, // mret, to user mode: mstatus.MPP is zero
        0x3400_2373, // csrr x6, mscratch
        0x0000_006f, // jal x0, 0
    ];
    let (code, said) = outcome("own-handler.elf", &code, "100");
    assert_eq!(code, 0, "{said}");
    assert!(said.contains("pc = 0x80000018"), "{said}");
}

/// The reports beside the end: a frame nobody asked for, and what each device noted.
#[test]
fn what_the_devices_noted_is_said() {
    let list = scratch("unread.txt");
    std::fs::write(&list, "ffffffffffff 020000000002 88b5\n").unwrap();
    let code = [
        0x1001_02b7, // lui x5, 0x10010
        0x01c2_a303, // lw x6, 0x1c(x5): no register of the serial port
        0x1002_02b7, // lui x5, 0x10020
        0x0602_a303, // lw x6, 0x60(x5): a reserved offset of the network chip
        0x0000_006f, // jal x0, 0
    ];
    let program = words("notes.elf", &code);
    let program = program.to_str().unwrap();
    let list = list.to_str().unwrap();
    let (code, _, err) = semulith(&["board", "run", program, ENOUGH, "--frames", list]);
    assert_eq!(code, 0, "{err}");
    for line in [
        "\nrecorded frames that never arrived: 1\n",
        "\nthe serial port noted Notes { lost_characters: 0, off_map: 1, ",
        "\nthe network chip noted Notes {",
    ] {
        assert!(err.contains(line), "{line}: {err}");
    }
}

#[test]
fn an_assembly_file_runs() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let source = scratch("hello.s");
    std::fs::write(
        &source,
        "lui x5, 0x10010\naddi x6, x0, 1\nsw x6, 0x08, x5 # transmit on\naddi x7, x0, 0x48\n\
         sw x7, 0x00, x5\ndone: jal x0, done\n",
    )
    .unwrap();
    let run = |options: &[&str]| {
        let out = Command::new("python3")
            .args(["-B", "scripts/run_on_board.py"])
            .arg(&source)
            .args(["--semulith", env!("CARGO_BIN_EXE_semulith")])
            .args(options)
            .current_dir(&root)
            .output()
            .unwrap();
        let err = String::from_utf8(out.stderr).unwrap();
        (out.status.code().unwrap(), out.stdout, err)
    };
    let (code, out, err) = run(&[ENOUGH]);
    assert_eq!((code, out.as_slice()), (0, &b"H"[..]), "{err}");
    let (code, _, err) = run(&["--steps", "3"]);
    assert_eq!(code, 1, "{err}");
    std::fs::write(&source, "lui x5, 0x10010\nnonsense x1\n").unwrap();
    let (code, _, err) = run(&[]);
    assert_eq!(code, 2, "{err}");
    assert!(
        err.contains("run_on_board: ") && err.contains("nonsense"),
        "{err}"
    );
}

#[test]
fn what_cannot_be_run_is_refused() {
    let outside = elf("outside.elf", 0x1000, &[0; 8]);
    let outside = outside.to_str().unwrap();
    // Four bytes in the file, and 4 GiB in memory: more than the board has.
    let vast = elf("vast.elf", 0x8000_0000, &[0x6f, 0, 0, 0]);
    let mut bytes = std::fs::read(&vast).unwrap();
    bytes[104..112].copy_from_slice(&(4_u64 << 30).to_le_bytes());
    std::fs::write(&vast, bytes).unwrap();
    let vast = vast.to_str().unwrap();
    let serial = elf("refused.elf", 0x8000_0000, probe("serial").image);
    let serial = serial.to_str().unwrap();
    for (args, why) in [
        (&["board"][..], "board: run <elf> | probe"),
        (&["board", "run"], "a program is required"),
        (&["board", "run", serial, serial], "more than one program"),
        (&["board", "run", serial, "--nope"], "unknown option --nope"),
        (
            &["board", "run", serial, "--steps=x"],
            "--steps wants an integer",
        ),
        (&["board", "run", "no-such-file"], "no-such-file: "),
        (&["board", "run", outside], "lie outside RAM"),
        (
            &["board", "run", vast],
            "4294967296 bytes at 0x80000000 lie outside RAM",
        ),
        (
            &["board", "run", serial, "--frames", outside],
            "outside.elf: ",
        ),
        (&["board", "probe", "x"], "takes no operand"),
    ] {
        let (code, out, err) = semulith(&[args, &[ENOUGH]].concat());
        assert_eq!((code, out.as_str()), (2, ""), "{args:?}: {err}");
        assert!(err.contains(why), "{args:?}: {err}");
    }
}

#[test]
fn the_probes_pass_and_say_so() {
    let (code, out, err) = semulith(&["board", "probe"]);
    assert_eq!(code, 0, "{err}");
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 4, "{out}");
    assert!(
        lines.iter().all(|line| line.contains(": passed, ")),
        "{out}"
    );
}

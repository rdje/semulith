//! `semulith board` from the outside (`P5-BOARD.16`, `P5-BOARD.15`): programs run as any user's file
//! would be, the firmware probes' own among them.
use semulith_board::probe::{netboard_lab_v0::PROBES, Probe};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

#[path = "board/assembled.rs"]
mod assembled;
#[path = "board/design.rs"]
mod design;
#[path = "board/hifive1.rs"]
mod hifive1;
#[path = "board/microbit.rs"]
mod microbit;
#[path = "board/pico.rs"]
mod pico;
#[path = "board/pico2.rs"]
mod pico2;
#[path = "board/snapshot.rs"]
mod snapshot;
#[path = "board/uno.rs"]
mod uno;
#[path = "board/usb.rs"]
mod usb;
use std::sync::{Mutex, PoisonError};

fn probe(name: &str) -> &'static Probe {
    PROBES.iter().find(|probe| probe.name == name).unwrap()
}

/// More than any program here needs, so that one that never ends fails its test soon.
const ENOUGH: &str = "--steps=100000";

/// A file for a test of this name. Tests run side by side, so a name is one test's: two that shared one
/// would sometimes read what the other wrote.
fn scratch(name: &str) -> PathBuf {
    static OWNERS: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());
    if let Some(test) = std::thread::current().name() {
        let mut owners = OWNERS.lock().unwrap_or_else(PoisonError::into_inner);
        let owner = owners.entry(name.to_owned()).or_insert(test.to_owned());
        assert_eq!(owner, test, "two tests use the scratch file {name}");
    }
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("board-{name}"))
}

/// `payload` at `entry` as an ELF the loader reads.
fn elf(name: &str, entry: u64, payload: &[u8]) -> PathBuf {
    elf_of(name, entry, &[(entry, payload)])
}

/// An ELF of several segments, each at its address: a header, the segments' own headers, their
/// bytes, and an empty section table.
fn elf_of(name: &str, entry: u64, segments: &[(u64, &[u8])]) -> PathBuf {
    let mut text = 64 + 56 * segments.len() as u64;
    let total: usize = segments.iter().map(|(_, payload)| payload.len()).sum();
    let sections = text + total as u64;
    let mut out = vec![0x7f, b'E', b'L', b'F', 2, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    out.extend([2, 0, 243, 0, 1, 0, 0, 0]);
    for word in [entry, 64, sections] {
        out.extend(word.to_le_bytes());
    }
    out.extend([0; 4]);
    for half in [64, 56, segments.len() as u16, 64, 2, 1] {
        out.extend(half.to_le_bytes());
    }
    for (address, payload) in segments {
        out.extend([1, 0, 0, 0, 7, 0, 0, 0]);
        let size = payload.len() as u64;
        for word in [text, *address, *address, size, size, 4096] {
            out.extend(word.to_le_bytes());
        }
        text += size;
    }
    for (_, payload) in segments {
        out.extend(*payload);
    }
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
    assert_eq!((code, out.as_str()), (3, "ok\n"), "{err}");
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
    const DELEGATED: u32 = 0x3032_9073; // csrw mideleg, x5
    let [li, csrw] = MIE_ALL;
    let timer = |rest: &[u32]| [&TIMER_AT_200[..], &[csrw], rest].concat();
    let ended = (0, "ended after");
    let running = (3, "still running after 50 steps");
    for (name, code, steps, expected) in [
        ("wait.elf", vec![WFI], "50", ended),
        // No source outside the processor exists, and its own timer is off.
        ("wait-enabled.elf", vec![li, csrw, WFI], "50", ended),
        ("loop.elf", vec![LOOP], "50", ended),
        (
            "loop-enabled.elf",
            vec![li, csrw, MSTATUS_MIE, LOOP],
            "50",
            ended,
        ),
        // With the timer on, a wait ends when it expires, taken or not.
        ("wait-timer.elf", timer(&[WFI, LOOP]), "50", running),
        (
            "wait-timer-over.elf",
            timer(&[WFI, LOOP]),
            "300",
            (0, "ended after 20"),
        ),
        ("loop-timer-masked.elf", timer(&[LOOP]), "50", ended),
        ("loop-timer.elf", timer(&[MSTATUS_MIE, LOOP]), "50", running),
        // An interrupt handed to supervisor mode is never taken in machine mode.
        (
            "loop-delegated.elf",
            timer(&[DELEGATED, MSTATUS_MIE, LOOP]),
            "50",
            ended,
        ),
        (
            "wait-delegated.elf",
            timer(&[DELEGATED, WFI, LOOP]),
            "50",
            running,
        ),
    ] {
        let (code, said) = outcome(name, &code, steps);
        assert_eq!(code, expected.0, "{name}: {said}");
        assert!(said.contains(expected.1), "{name}: {said}");
    }
    // The timer's interrupt is taken, and no handler was set.
    let code = timer(&[MSTATUS_MIE, LOOP]);
    let (code, said) = outcome("loop-timer-taken.elf", &code, "300");
    assert_eq!(code, 1, "{said}");
    assert!(
        said.contains(": instruction access fault at 0x0, "),
        "{said}"
    );
}

/// The processor's timer on, due when its clock reads 200, and `x5` left at the bit of its
/// interrupt.
const TIMER_AT_200: [u32; 6] = [
    0x0c80_0313, // addi x6, x0, 200
    0x14d3_1073, // csrw stimecmp, x6
    0x0010_0293, // addi x5, x0, 1
    0x03f2_9293, // slli x5, x5, 63: STCE
    0x30a2_9073, // csrw menvcfg, x5
    0x0200_0293, // addi x5, x0, 32: STIE
];

/// A jump through the register it writes comes back to itself once, and not twice.
#[test]
fn a_jump_that_moves_on_is_no_end() {
    let code = [
        0x0000_0097, // auipc x1, 0
        0x0080_8093, // addi x1, x1, 8: the next instruction
        0x0000_80e7, // jalr x1, x1, 0
        0x04d0_0513, // addi x10, x0, 77
        0x0000_006f, // jal x0, 0
    ];
    let (code, said) = outcome("moves-on.elf", &code, "100");
    assert_eq!(code, 0, "{said}");
    assert!(
        said.contains("ended after 6 steps") && said.contains("x10 = 0x4d"),
        "{said}"
    );
    // The second look costs the program nothing: both of its counters read four steps.
    for counter in [0xb000_2573, 0xb020_2573] {
        let code = [0x0000_0097, 0x0080_8093, 0x0000_80e7, counter, 0x0000_006f];
        let (code, said) = outcome("counted.elf", &code, "100");
        assert_eq!(code, 0, "{said}");
        assert!(said.contains("x10 = 0x4"), "{said}");
    }
    // With an offset of -4 it does come back, every time.
    let code = [0x0000_0097, 0x00c0_8093, 0xffc0_80e7, 0x0000_0013];
    let (code, said) = outcome("comes-back.elf", &code, "100");
    assert_eq!(code, 0, "{said}");
    assert!(said.contains("pc = 0x80000008"), "{said}");
}

/// The handler is a load that a page table refuses to the mode in `mstatus.MPP`. Its first trap
/// puts machine mode there, and the second attempt succeeds.
#[test]
fn a_handler_that_works_the_second_time_is_no_crash() {
    let code = [
        0x0000_0297, // auipc x5, 0
        0x02c2_8293, // addi x5, x5, 44: the lw below
        0x3052_9073, // csrw mtvec, x5
        0x0080_0313, // addi x6, x0, 8
        0x03c3_1313, // slli x6, x6, 60: Sv39
        0x0008_03b7, // lui x7, 0x80
        0x0013_8393, // addi x7, x7, 1: the page at 0x80001000, which is empty
        0x0073_6333, // or x6, x6, x7
        0x1803_1073, // csrw satp, x6
        0x0002_03b7, // lui x7, 0x20
        0x3003_a073, // csrs mstatus, x7: MPRV
        0x0002_a403, // lw x8, 0(x5)
        0x0010_0513, // addi x10, x0, 1
        0x0000_006f, // jal x0, 0
    ];
    let (code, said) = outcome("second-time.elf", &code, "100");
    assert_eq!(code, 0, "{said}");
    assert!(
        said.contains("ended after 15 steps") && said.contains("x10 = 0x1"),
        "{said}"
    );
}

/// Both modes have the same handler, whose first instruction is for machine mode alone: it traps
/// in supervisor mode, and that trap leads to machine mode, where it works.
#[test]
fn a_handler_that_two_modes_share_is_no_crash() {
    let code = [
        0x0000_0297, // auipc x5, 0
        0x0382_8293, // addi x5, x5, 56: the csrr below
        0x3052_9073, // csrw mtvec, x5
        0x1052_9073, // csrw stvec, x5
        0x2000_0313, // addi x6, x0, 512
        0x3023_1073, // csrw medeleg, x6: a call from supervisor mode stays there
        0x0010_0313, // addi x6, x0, 1
        0x00b3_1313, // slli x6, x6, 11
        0x3003_2073, // csrs mstatus, x6: MPP is supervisor mode
        0x0000_0317, // auipc x6, 0
        0x0103_0313, // addi x6, x6, 16: the ecall below
        0x3413_1073, // csrw mepc, x6
        0x3020_0073, // mret
        0x0000_0073, // ecall
        0x3400_2373, // csrr x6, mscratch
        0x0010_0513, // addi x10, x0, 1
        0x0000_006f, // jal x0, 0
    ];
    let (code, said) = outcome("shared-handler.elf", &code, "100");
    assert_eq!(code, 0, "{said}");
    assert!(
        said.contains("ended after 18 steps") && said.contains("x10 = 0x1"),
        "{said}"
    );
}

/// Supervisor mode has no handler, but the timer belongs to machine mode, which has one.
#[test]
fn a_crash_that_the_timer_ends_is_none() {
    let mut code = vec![
        0x0000_0297, // auipc x5, 0
        0x0442_8293, // addi x5, x5, 68: the handler below
        0x3052_9073, // csrw mtvec, x5
    ];
    code.extend(TIMER_AT_200);
    code.extend([
        0x3042_9073, // csrw mie, x5
        0xfff0_0293, // addi x5, x0, -1
        0x3022_9073, // csrw medeleg, x5
        0x0010_0293, // addi x5, x0, 1
        0x00b2_9293, // slli x5, x5, 11: MPP is supervisor mode
        0x3002_a073, // csrs mstatus, x5
        0x3410_1073, // csrw mepc, x0
        0x3020_0073, // mret
        0x0010_0513, // the handler: addi x10, x0, 1
        0x0000_006f, // jal x0, 0
    ]);
    let (exit, said) = outcome("rescued.elf", &code, "400");
    assert_eq!(exit, 0, "{said}");
    assert!(said.contains("x10 = 0x1"), "{said}");
    // Without the timer's enable it is a crash like any other.
    code[9] = 0x0000_0013;
    let (exit, said) = outcome("not-rescued.elf", &code, "400");
    assert_eq!(exit, 1, "{said}");
    assert!(
        said.contains(": instruction access fault at 0x0, "),
        "{said}"
    );
}

/// The trap a crash report names is the one that began it, not one that was handled long before.
#[test]
fn a_crash_names_its_own_trap() {
    let code = [
        0x0000_0297, // auipc x5, 0
        0x01c2_8293, // addi x5, x5, 28: the handler below
        0x3052_9073, // csrw mtvec, x5
        0x0000_0073, // ecall
        0x3050_1073, // csrw mtvec, x0
        0x0000_0067, // jalr x0, x0, 0: to address zero
        0x0000_0013,
        0x3410_2373, // the handler: csrr x6, mepc
        0x0043_0313, // addi x6, x6, 4
        0x3413_1073, // csrw mepc, x6
        0x3020_0073, // mret
    ];
    let (code, said) = outcome("own-trap.elf", &code, "100");
    assert_eq!(code, 1, "{said}");
    assert!(
        said.contains(": instruction access fault at 0x0, "),
        "{said}"
    );
}

#[test]
fn an_empty_part_of_a_file_lies_nowhere() {
    let jump: &[u8] = &[0x6f, 0, 0, 0];
    let program = elf_of(
        "empty-part.elf",
        0x8000_0000,
        &[(0x8000_0000, jump), (0, &[])],
    );
    let (code, _, err) = semulith(&["board", "run", program.to_str().unwrap(), ENOUGH]);
    assert_eq!(code, 0, "{err}");
    // Two parts may touch, in either order.
    let mut parts = [(0x8000_0000, jump), (0x8000_0004, jump)];
    for name in ["touching.elf", "touching-back.elf"] {
        let program = elf_of(name, 0x8000_0000, &parts);
        let (code, _, err) = semulith(&["board", "run", program.to_str().unwrap(), ENOUGH]);
        assert_eq!(code, 0, "{err}");
        parts.reverse();
    }
}

/// A standard output that takes nothing is reported, and is never a panic. It is a socket that nothing can be
/// written to any more. The reading end of a pipe would not do: a program that another test starts at that
/// moment can hold a copy of it.
#[test]
fn a_closed_standard_output_is_said() {
    use std::{net::Shutdown, os::fd::OwnedFd, os::unix::net::UnixStream};
    let serial = elf("closed.elf", 0x8000_0000, probe("serial").image);
    let serial = serial.to_str().unwrap();
    for args in [
        &["board", "probe"][..],
        &["board", "run", serial, ENOUGH, "--serial-input", "hi"],
        &["demo", "--guest", "smoke-arith"],
    ] {
        let (writer, _reader) = UnixStream::pair().unwrap();
        writer.shutdown(Shutdown::Write).unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_semulith"))
            .args(args)
            .stdout(OwnedFd::from(writer))
            .output()
            .unwrap();
        let err = String::from_utf8(out.stderr).unwrap();
        assert_eq!(out.status.code(), Some(2), "{args:?}: {err}");
        assert!(err.contains("standard output: "), "{args:?}: {err}");
    }
}

#[test]
fn an_argument_that_is_no_text_is_refused() {
    use std::os::unix::ffi::OsStrExt;
    let out = Command::new(env!("CARGO_BIN_EXE_semulith"))
        .args(["board", "run", "x.elf", "--serial-input"])
        .arg(std::ffi::OsStr::from_bytes(&[0xff]))
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(out.status.code(), Some(2), "{err}");
    assert!(err.starts_with("not UTF-8 text: "), "{err}");
}

#[test]
fn characters_left_over_are_said() {
    let code = [
        0x1001_02b7, // lui x5, 0x10010
        0x0410_0313, // addi x6, x0, 65
        0x0062_a023, // sw x6, 0(x5): txdata, with the transmitter off
        0x0000_006f, // jal x0, 0
    ];
    let program = words("left-over.elf", &code);
    let program = program.to_str().unwrap();
    let (code, out, err) = semulith(&["board", "run", program, ENOUGH, "--serial-input", "abc"]);
    assert_eq!((code, out.as_str()), (0, ""), "{err}");
    for line in [
        "\ncharacters never sent, with the transmitter off: 1\n",
        "\ncharacters of the serial input never read: 3\n",
    ] {
        assert!(err.contains(line), "{line}: {err}");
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
    assert_eq!(code, 3, "{err}");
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
    let jump: &[u8] = &[0x6f, 0, 0, 0];
    let twice = [(0x8000_0000, &[0; 12][..]), (0x8000_0008, jump)];
    let overlap = elf_of("overlap.elf", 0x8000_0000, &twice);
    let overlap = overlap.to_str().unwrap();
    // Linked for one address and loaded at another.
    let nowhere = elf_of("nowhere.elf", 0x8000_0004, &[(0x8000_0000, jump)]);
    let nowhere = nowhere.to_str().unwrap();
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
            &["board", "run", overlap],
            "two of its parts overlap at 0x80000008",
        ),
        (
            &["board", "run", nowhere],
            "it starts at 0x80000004, where it loads nothing",
        ),
        (
            &["board", "run", serial, "--frames", outside],
            "outside.elf: ",
        ),
        (&["board", "probe", "x"], "takes --board and nothing else"),
    ] {
        let (code, out, err) = semulith(&[args, &[ENOUGH]].concat());
        assert_eq!((code, out.as_str()), (2, ""), "{args:?}: {err}");
        assert!(err.contains(why), "{args:?}: {err}");
    }
}

#[test]
fn the_probes_pass_and_say_so() {
    let first = &["loopback", "network", "refusals", "serial"][..];
    let second = &["loopback", "power-off", "refusals", "serial", "timer"][..];
    let third = &[&["bounds", "disk", "interrupts", "network"][..], second].concat()[..];
    for (args, names) in [
        (&["board", "probe"][..], first),
        (&["board", "probe", "--board", "netboard-lab-v0"], first),
        (&["board", "probe", "--board", "virtboard-lab-v0"], second),
        (&["board", "probe", "--board", "computer-lab-v0"], third),
    ] {
        let (code, out, err) = semulith(args);
        assert_eq!(code, 0, "{err}");
        let passed: Vec<&str> = out
            .lines()
            .filter_map(|line| Some(line.split_once(": passed, ")?.0))
            .collect();
        assert_eq!(passed, names, "{out}");
        assert_eq!(out.lines().count(), names.len(), "{out}");
    }
    let (code, out, err) = semulith(&["board", "probe", "--board", "x"]);
    assert_eq!((code, out.as_str()), (2, ""), "{err}");
    let why = "board probe: no board x: netboard-lab-v0, virtboard-lab-v0, computer-lab-v0, oddboard-lab-v0, clockboard-lab-v0, hifive1b-lab-v0, pico-lab-v0, pico-2-lab-v0, uno-r3-lab-v0 or microbit-v2-lab-v0";
    assert!(err.contains(why), "{err}");
}

/// Another project holds its own description of a board against the one that the program has in it.
#[test]
fn the_command_writes_what_a_board_says_of_itself() {
    for board in [
        "netboard",
        "virtboard",
        "computer",
        "oddboard",
        "clockboard",
    ] {
        let board = format!("{board}-lab-v0");
        let (code, out, err) = semulith(&["board", "hardware", "--board", &board]);
        assert_eq!((code, err.as_str()), (0, ""));
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let file = root.join(format!("generated/profiles/{board}/hardware.sexp"));
        assert_eq!(out, std::fs::read_to_string(file).unwrap());
    }
    for (args, why) in [
        (
            &["board", "hardware", "--board=x"][..],
            "board hardware: no board x: ",
        ),
        (
            &["board", "hardware"],
            "board hardware: takes --board and nothing else",
        ),
        (&["version", "x"], "version: takes nothing"),
    ] {
        let (code, out, err) = semulith(args);
        assert_eq!((code, out.as_str()), (2, ""));
        assert!(err.contains(why), "{err}");
    }
}

/// The digest is the one that any tool computes of the program's file.
#[test]
fn the_program_says_which_build_it_is() {
    let (code, out, _) = semulith(&["version"]);
    let program = std::fs::read(env!("CARGO_BIN_EXE_semulith")).unwrap();
    let digest = semulith_verify::sha256::sha256_hex(&program);
    let version = env!("CARGO_PKG_VERSION");
    let said = format!("semulith {version}\nbuild sha256:{digest}\n");
    assert_eq!((code, out), (0, said));
}

/// The line that says how a run ended begins in one of these ways, which the boards' books promise to other programs.
#[test]
fn the_verdict_has_the_form_that_the_books_promise() {
    let asks = |request: u32| {
        let upper = request.wrapping_add(0x800) & 0xFFFF_F000;
        // lui x5, 0x100; lui x6, upper; addi x6, x6, lower; sw x6, 0(x5).
        vec![
            0x0010_02B7,
            upper | 0x337,
            request << 20 | 0x0003_0313,
            0x0062_A023,
        ]
    };
    for (name, code, steps, status, line) in [
        (
            "passed",
            asks(0x5555),
            "50",
            0,
            "passed, as the program says, after 4 steps; pc = 0x",
        ),
        (
            "status",
            asks(0x7_5555),
            "50",
            1,
            "ended by the program with status 7, after 4 steps; pc = 0x",
        ),
        (
            "failed",
            asks(0x7_3333),
            "50",
            1,
            "failed, as the program says, with code 7, after 4 steps; pc = 0x",
        ),
        (
            "reset",
            asks(0x7777),
            "50",
            1,
            "stopped after 4 steps: the program asks for a reset, ",
        ),
        (
            "ended",
            vec![0x0000_006F],
            "50",
            0,
            "ended after 1 steps; pc = 0x",
        ),
        ("crashed", vec![0], "50", 1, "crashed after 2 steps: "),
        (
            "spent",
            vec![0x0000_0013; 60],
            "50",
            3,
            "still running after 50 steps; pc = 0x",
        ),
    ] {
        let (code, _, err) = second(&format!("verdict-{name}.elf"), &code, &["--steps", steps]);
        assert_eq!(code, status, "{name}: {err}");
        let line = format!("board run: {line}");
        assert!(
            err.lines().next().unwrap().starts_with(&line),
            "{name}: {err}"
        );
    }
}

// ---- `virtboard-lab-v0`, the board with a clock

/// `semulith board run` on `code` on the second board, with `more` options.
fn second(name: &str, code: &[u32], more: &[&str]) -> (i32, String, String) {
    let program = words(name, code);
    let mut args = vec!["board", "run", program.to_str().unwrap()];
    args.extend(["--board", "virtboard-lab-v0"]);
    args.extend(more);
    semulith(&args)
}

/// A program tells the test device how it ended, and nothing after that store is executed.
#[test]
fn a_program_says_how_it_ended() {
    for (request, code, said) in [
        (0x5555, 0, "passed, as the program says, after 4 steps"),
        (
            0x0007_5555,
            1,
            "ended by the program with status 7, after 4",
        ),
        (
            0x3333,
            1,
            "failed, as the program says, with code 0, after 4",
        ),
        (
            0x0002_3333,
            1,
            "failed, as the program says, with code 2, after",
        ),
        (
            0x7777,
            1,
            "stopped after 4 steps: the program asks for a reset",
        ),
        // Another status is no request. The word after the store is no instruction, and no handler runs.
        (
            0x8000,
            1,
            "crashed after 6 steps: illegal instruction at 0x80000010",
        ),
    ] {
        let program = [
            0x0010_03b7, // lui x7, 0x100: the test device
            0x0000_0717, // auipc x14, 0
            0x00c7_2703, // lw x14, 12(x14): the request
            0x00e3_a023, // sw x14, 0(x7)
            request,
        ];
        let (exit, out, err) = second("says.elf", &program, &["--steps=100"]);
        assert_eq!((exit, out.as_str()), (code, ""), "{err}");
        assert!(err.starts_with(&format!("board run: {said}")), "{err}");
        let ignored = "accesses to the test device that mean nothing: 1";
        assert_eq!(err.contains(ignored), request == 0x8000, "{err}");
    }
}

const TALK: [u32; 14] = [
    0x1000_0337, // lui x6, 0x10000: the serial port
    0x0030_0413, // addi x8, x0, 3
    0x0083_01a3, // sb x8, 3, x6: LCR: 8 data bits
    0x0053_4483, // lbu x9, x6, 5: LSR
    0x0014_f493, // andi x9, x9, 1: DR
    0xfe04_8ce3, // beq x9, x0, -8: while nothing has come
    0x0003_4403, // lbu x8, x6, 0: RBR
    0x0083_0023, // sb x8, 0, x6: THR
    0x0210_0393, // addi x7, x0, 33: "!"
    0xfe74_14e3, // bne x8, x7, -24: the last character there is
    0x0010_03b7, // lui x7, 0x100
    0x0000_5737, // lui x14, 5
    0x5557_0713, // addi x14, x14, 1365
    0x00e3_a023, // sw x14, 0, x7: 0x5555: passed
];

const WAIT: [u32; 8] = [
    0x0200_42b7, // lui x5, 0x2004: mtimecmp
    0x0c80_0313, // addi x6, x0, 200
    0x0062_b023, // sd x6, 0, x5
    0x0800_0313, // addi x6, x0, 128
    0x3043_2073, // csrrs x0, mie, x6: MTIE
    0x0000_0013, // addi x0, x0, 0: room for MIE
    0x1050_0073, // wfi
    0x0000_006f, // jal x0, 0
];

const CLOCK: [u32; 6] = [
    0x0000_0097, // auipc x1, 0
    0x0080_8093, // addi x1, x1, 8: the next instruction
    0x0000_80e7, // jalr x1, x1, 0: to itself once, and on
    0x0200_c4b7, // lui x9, 0x200c
    0xff84_b503, // ld x10, x9, -8: mtime
    0x0000_006f, // jal x0, 0
];

/// The console text is all of standard output, and what the program left unread is said.
#[test]
fn the_second_board_talks_over_its_serial_port() {
    let input = ["--serial-input", "how are you? fine!", ENOUGH];
    let (code, out, err) = second("talk.elf", &TALK, &input);
    assert_eq!((code, out.as_str()), (0, "how are you? fine!"), "{err}");
    assert!(!err.contains("never arrived"), "{err}");
    let input = ["--serial-input", "one! two", ENOUGH];
    let (code, out, err) = second("talk.elf", &TALK, &input);
    assert_eq!((code, out.as_str()), (0, "one!"), "{err}");
    let left = "characters of the serial input that never arrived: 4";
    assert!(err.contains(left), "{err}");
}

/// A script types when the console shows what it waits for, on both boards, and the same run comes
/// again. What it still waited for at the end is said.
#[test]
fn a_script_answers_what_the_console_shows() {
    let file = scratch("talk.script");
    let script = |text: &str| std::fs::write(&file, text).unwrap();
    let path = file.to_str().unwrap();
    let talk = || {
        second(
            "script.elf",
            &TALK,
            &["--serial-script", path, "--steps=1000000"],
        )
    };
    script("# a greeting\ntype hello\nwait hello\nkeys 3f\nat 300000\nkeys 21\n");
    let first = talk();
    assert_eq!((first.0, first.1.as_str()), (0, "hello\r?!"), "{}", first.2);
    let steps = first.2.split(" steps").next().unwrap();
    let steps: u64 = steps.rsplit(' ').next().unwrap().parse().unwrap();
    assert!((5 << 16..6 << 16).contains(&steps), "{}", first.2);
    assert_eq!(first, talk(), "a second run");

    script("type a!\nwait b\ntype c\n");
    let (code, out, err) = talk();
    assert_eq!((code, out.as_str()), (0, "a!"), "{err}");
    let left = "the script was still waiting for the console to show \"b\", and had 1 more act(s)";
    assert!(err.contains(left), "{err}");

    script("type a\nwayt b\n");
    let (code, out, err) = talk();
    assert_eq!((code, out.as_str()), (2, ""), "{err}");
    assert!(err.contains("talk.script: line 2 is not"), "{err}");
    std::fs::remove_file(&file).unwrap();
    let (code, _, err) = talk();
    assert!(code == 2 && err.contains("talk.script"), "{err}");
}

/// Repeats what it reads. After an "r" it asks for a reset, and after a "!" it has passed.
const AGAIN: [u32; 19] = [
    0x1000_0337, // lui x6, 0x10000
    0x0030_0413, // addi x8, x0, 3
    0x0083_01a3, // sb x8, 3, x6
    0x0010_03b7, // lui x7, 0x100
    0x0053_4483, // lbu x9, x6, 5
    0x0014_f493, // andi x9, x9, 1: DR
    0xfe04_8ce3, // beq x9, x0, -8: while nothing has come
    0x0003_4403, // lbu x8, x6, 0: RBR
    0x0083_0023, // sb x8, 0, x6: THR
    0x0000_5737, // lui x14, 5
    0x5557_0713, // addi x14, x14, 1365: 0x5555: passed
    0x0210_0493, // addi x9, x0, 33: "!"
    0x0094_0c63, // beq x8, x9, 24: to the store
    0x0000_7737, // lui x14, 7
    0x7777_0713, // addi x14, x14, 1911: 0x7777: a reset
    0x0720_0493, // addi x9, x0, 114: "r"
    0x0094_0463, // beq x8, x9, 8: to the store
    0xfcdf_f06f, // jal x0, -52: the next character
    0x00e3_a023, // sw x14, 0, x7
];

/// Each start is cold. What is outside the machine goes on: the characters that have not arrived,
/// the script, the console text and the budget.
#[test]
fn a_program_starts_again_as_often_as_it_may() {
    let again = |more: &[&str]| second("again.elf", &AGAIN, more);
    let (code, out, err) = again(&["--serial-input=arbr!", "--restarts=2", ENOUGH]);
    assert_eq!((code, out.as_str()), (0, "arbr!"), "{err}");
    let starts: Vec<&str> = err
        .lines()
        .filter(|line| line.contains("restart "))
        .collect();
    assert_eq!(starts.len(), 2, "{err}");
    assert!(
        starts[0].ends_with(": restart 1") && starts[1].ends_with(": restart 2"),
        "{err}"
    );
    assert!(!err.contains("never arrived"), "{err}");

    let (code, out, err) = again(&["--serial-input=arbr!", "--restarts=1", ENOUGH]);
    assert_eq!((code, out.as_str()), (1, "arbr"), "{err}");
    assert!(
        err.contains("asks for a reset, and --restarts allows no other start"),
        "{err}"
    );
    assert!(err.contains("never arrived: 1"), "{err}");

    // The steps before a reset count: a budget that the first start uses up leaves none.
    let step = |line: &str| -> u64 {
        let words: Vec<&str> = line.split(' ').collect();
        let at = words
            .iter()
            .position(|word| word.starts_with("steps"))
            .unwrap();
        words[at - 1].parse().unwrap()
    };
    let (first, last) = (step(starts[0]), step(starts[1]));
    assert!(first < last, "{starts:?}");
    let budget = format!("--steps={last}");
    let (code, out, err) = again(&["--serial-input=arbr!", "--restarts=2", &budget]);
    assert_eq!((code, out.as_str()), (3, "arbr"), "{err}");
    assert!(
        err.contains(&format!("still running after {last} steps")),
        "{err}"
    );

    // An "a" of the first start is none of the second's, and a `wait` goes on over a reset.
    let file = scratch("again.script");
    std::fs::write(&file, "type a\nkeys 72\nwait a\nwait a\nkeys 21\n").unwrap();
    let script = ["--serial-script", file.to_str().unwrap()];
    let (code, out, err) = again(&[&script[..], &["--restarts=1", "--steps=900000"]].concat());
    assert_eq!((code, out.as_str()), (3, "a\rr"), "{err}");
    assert!(
        err.contains("the script was still waiting for the console to show \"a\""),
        "{err}"
    );
    std::fs::write(&file, "type a\nkeys 72\nwait r\ntype b\nwait b\nkeys 21\n").unwrap();
    let (code, out, err) = again(&[&script[..], &["--restarts=1", "--steps=900000"]].concat());
    assert_eq!((code, out.as_str()), (0, "a\rrb\r!"), "{err}");

    let program = words("again.elf", &AGAIN);
    let first_board = ["board", "run", program.to_str().unwrap(), "--restarts=1"];
    let (code, _, err) = semulith(&first_board);
    assert!(
        code == 2 && err.contains("no program can ask netboard-lab-v0"),
        "{err}"
    );
}

/// What is typed while the program runs reaches it, and what was written down gives the run again,
/// over a reset too. Ctrl-] ends the run and nothing else does.
#[test]
fn what_is_typed_live_can_be_played_again() {
    let program = words("live.elf", &AGAIN);
    let record = scratch("live.script");
    let _ = std::fs::remove_file(&record);
    let run = |option: &str, budget: &str, typed: &[&[u8]]| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_semulith"));
        command.args([
            "board",
            "run",
            program.to_str().unwrap(),
            "--restarts=1",
            budget,
        ]);
        command.args(["--board=virtboard-lab-v0", option, record.to_str().unwrap()]);
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = command.spawn().unwrap();
        let mut keyboard = child.stdin.take().unwrap();
        for keys in typed {
            keyboard.write_all(keys).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        drop(keyboard);
        let done = child.wait_with_output().unwrap();
        let text = |bytes| String::from_utf8(bytes).unwrap();
        (
            done.status.code().unwrap(),
            text(done.stdout),
            text(done.stderr),
        )
    };
    let long = "--steps=100000000000";
    let first = run("--serial-live", long, &[b"ab", b"\x03r", b"c", b"d!"]);
    assert_eq!(
        (first.0, first.1.as_str()),
        (0, "ab\x03rcd!"),
        "{}",
        first.2
    );
    assert_eq!(first, run("--serial-script", long, &[]), "played again");

    // The file is a person's session, so it is never written over.
    let kept = std::fs::read(&record).unwrap();
    let (code, out, err) = run("--serial-live", long, &[]);
    assert!(
        code == 2 && out.is_empty() && err.contains("live.script"),
        "{err}"
    );
    assert_eq!(std::fs::read(&record).unwrap(), kept);

    std::fs::remove_file(&record).unwrap();
    let (code, out, err) = run("--serial-live", long, &[b"a", b"\x1d"]);
    // Both keys may be there at the first look, and then the run ends before the "a" arrives.
    assert!(code == 1 && "a".starts_with(&out), "{out:?}: {err}");
    assert!(err.contains(" steps: Ctrl-] was typed"), "{err}");
    std::fs::remove_file(&record).unwrap();
    // The end of the input ends nothing.
    let (code, _, err) = run("--serial-live", "--steps=1000000", &[]);
    assert!(
        code == 3 && err.contains("still running after 1000000 steps"),
        "{err}"
    );
}

/// The run ends before the instruction at the address, and the two files say what it left.
#[test]
fn a_run_stops_at_an_address_and_keeps_what_it_left() {
    let kept = scratch("kept");
    let _ = std::fs::remove_dir_all(&kept);
    let save = format!("--save={}", kept.to_str().unwrap());
    // The store at 0x8000_0008 has the character's format, and the load after it is not done.
    let (code, out, err) = second("kept.elf", &TALK, &["--stop-at=0x8000000c", &save, ENOUGH]);
    assert_eq!((code, out.as_str()), (0, ""), "{err}");
    let said = "board run: stopped at 0x8000000c, after 3 steps; pc = 0x8000000c";
    assert!(err.starts_with(said), "{err}");
    let processor = std::fs::read_to_string(kept.join("processor.sexp")).unwrap();
    for line in [
        "(pc \"0x8000000c\")",
        "(mode M)",
        "(x 6 \"0x10000000\")",
        "(x 8 \"0x3\")",
        "(x 9 \"0x0\")",
        "(csr satp \"0x0\")",
        "(csr minstret \"0x3\")",
        "(ram_base \"0x80000000\")",
    ] {
        assert!(processor.contains(line), "{line}: {processor}");
    }
    let ram = std::fs::read(kept.join("ram.bin")).unwrap();
    assert_eq!(ram.len(), 128 << 20);
    let program: Vec<u8> = TALK.iter().flat_map(|word| word.to_le_bytes()).collect();
    assert!(ram.starts_with(&program) && ram[program.len()..].iter().all(|&byte| byte == 0));

    // What is there is never written over, and an address that never comes ends nothing.
    let (code, _, err) = second("kept.elf", &TALK, &["--stop-at=0x8000000c", &save, ENOUGH]);
    assert!(code == 2 && err.contains("board-kept: "), "{err}");
    std::fs::remove_dir_all(&kept).unwrap();
    let (code, _, err) = second("kept.elf", &TALK, &["--stop-at=0x80000002", ENOUGH]);
    assert!(code == 3 && err.contains("still running"), "{err}");
    let (code, _, err) = second("kept.elf", &TALK, &["--stop-at=80000000", ENOUGH]);
    assert!(
        code == 2 && err.contains("--stop-at wants an address"),
        "{err}"
    );
}

/// While the board's timer can still wake a program or interrupt it, the run has not ended.
#[test]
fn a_program_that_waits_for_the_timer_has_not_ended() {
    const NOP: u32 = 0x0000_0013;
    let with = |changes: &[(usize, u32)]| {
        let mut code = WAIT.to_vec();
        for &(at, word) in changes {
            code[at] = word;
        }
        code
    };
    let (enable, room, wfi) = (4, 5, 6);
    let interrupts_on = (room, 0x3004_6073); // csrsi mstatus, 8
    for (name, code, steps, exit, said) in [
        ("asleep", with(&[]), "50", 3, "still running after 50 steps"),
        // It wakes at 200 and jumps to itself, with interrupts off.
        ("awake", with(&[]), "300", 0, "ended after 20"),
        ("deaf", with(&[(enable, NOP)]), "50", 0, "ended after 8"),
        // MSIE alone: only the program itself could raise that interrupt.
        (
            "uncalled",
            with(&[(3, 0x0080_0313)]),
            "50",
            0,
            "ended after 8",
        ),
        ("busy", with(&[(wfi, NOP)]), "50", 0, "ended after 8"),
        (
            "interruptible",
            with(&[interrupts_on, (wfi, NOP)]),
            "50",
            3,
            "still running after 50 steps",
        ),
        // The interrupt is taken, and no handler was set.
        (
            "interrupted",
            with(&[interrupts_on, (wfi, NOP)]),
            "300",
            1,
            "crashed after 20",
        ),
    ] {
        let (code, _, err) = second(&format!("{name}.elf"), &code, &["--steps", steps]);
        assert_eq!(code, exit, "{name}: {err}");
        assert!(err.contains(said), "{name}: {err}");
    }
}

/// Looking twice at a jump to itself costs the program no time.
#[test]
fn the_second_look_moves_no_clock() {
    let (code, _, err) = second("clock.elf", &CLOCK, &["--steps=100"]);
    assert_eq!(code, 0, "{err}");
    assert!(err.contains("ended after 7 steps"), "{err}");
    assert!(err.contains("x10 = 0x5"), "{err}");
}

/// The second board has 128 MiB where the first has 2 GiB, and no network chip.
#[test]
fn a_board_is_what_its_definition_says() {
    let high = elf("high.elf", 0x8800_0000, &[0x6f, 0, 0, 0]);
    let high = high.to_str().unwrap();
    let on = |board: &str| semulith(&["board", "run", high, ENOUGH, "--board", board]);
    assert_eq!(on("netboard-lab-v0").0, 0);
    let (code, _, err) = on("virtboard-lab-v0");
    assert_eq!(code, 2, "{err}");
    let why = "4 bytes at 0x88000000 lie outside RAM, 0x80000000 to 0x88000000";
    assert!(err.contains(why), "{err}");
    let (code, _, err) = on("virtboard");
    assert_eq!(code, 2, "{err}");
    assert!(
        err.contains("no board virtboard: netboard-lab-v0,"),
        "{err}"
    );
    let (code, _, err) = second("no-chip.elf", &[0x0000_006f], &["--frames", "none.txt"]);
    assert_eq!(code, 2, "{err}");
    assert!(
        err.contains("virtboard-lab-v0 has no network chip"),
        "{err}"
    );
}

/// `semulith board run`, on the second board, of a program that sends "A" and ends with `last`. Its
/// budget would last a day. The "A" has arrived when this returns, and nobody reads on.
fn that_sends_a(name: &str, last: &[u32]) -> std::process::Child {
    use std::io::Read;
    let mut program = vec![
        0x1000_0337, // lui x6, 0x10000: the serial port
        0x0030_0413, // addi x8, x0, 3
        0x0083_01a3, // sb x8, 3(x6): 8 data bits
        0x0410_0413, // addi x8, x0, 65
        0x0083_0023, // sb x8, 0(x6): "A"
        0x0000_0013, // addi x0, x0, 0
    ];
    program.extend(last);
    let program = words(name, &program);
    let mut child = Command::new(env!("CARGO_BIN_EXE_semulith"))
        .args(["board", "run", program.to_str().unwrap()])
        .args(["--board", "virtboard-lab-v0", "--steps=1000000000000"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut out = child.stdout.take().unwrap();
    let (tell, told) = std::sync::mpsc::channel();
    let reader = std::thread::spawn(move || {
        let mut first = [0];
        let read = out.read_exact(&mut first).map(|()| first);
        drop(out);
        tell.send(read).unwrap();
    });
    let first = told.recv_timeout(std::time::Duration::from_secs(20));
    if first.is_err() {
        child.kill().unwrap();
    }
    reader.join().unwrap();
    let first = first.expect("a character while the program runs");
    assert_eq!(first.unwrap(), *b"A");
    child
}

/// The console text comes while the program still runs, however little it is.
#[test]
fn the_console_is_shown_as_it_comes() {
    // jal x0, -4: nothing more is sent.
    let mut child = that_sends_a("silent.elf", &[0xffdf_f06f]);
    child.kill().unwrap();
    child.wait().unwrap();
}

/// A run that nobody reads any more stops.
#[test]
fn a_reader_that_leaves_ends_the_run() {
    // jal x0, -24: again, for ever.
    let mut child = that_sends_a("for-ever.elf", &[0xfe9f_f06f]);
    let mut left = 200;
    while child.try_wait().unwrap().is_none() && left > 0 {
        std::thread::sleep(std::time::Duration::from_millis(100));
        left -= 1;
    }
    if left == 0 {
        child.kill().unwrap();
    }
    let run = child.wait_with_output().unwrap();
    let err = String::from_utf8(run.stderr).unwrap();
    assert_eq!(run.status.code(), Some(2), "{err}");
    assert!(err.starts_with("board run: standard output: "), "{err}");
}

/// Text that was shown while the program ran is not shown again at its end.
#[test]
fn a_long_run_shows_its_text_once() {
    let program = [
        0x1000_0337, // lui x6, 0x10000: the serial port
        0x0030_0413, // addi x8, x0, 3
        0x0083_01a3, // sb x8, 3(x6): 8 data bits
        0x0410_0413, // addi x8, x0, 65
        0x0083_0023, // sb x8, 0(x6): "A"
        0x0003_02b7, // lui x5, 0x30
        0xfff2_8293, // addi x5, x5, -1
        0xfe02_9ee3, // bne x5, x0, -4: some 400,000 steps
        0x0010_04b7, // lui x9, 0x100: the test device
        0x0420_0413, // addi x8, x0, 66
        0x0083_0023, // sb x8, 0(x6): "B"
        0x0000_5737, // lui x14, 5
        0x5557_0713, // addi x14, x14, 1365
        0x00e4_a023, // sw x14, 0(x9): 0x5555, passed
    ];
    let (code, out, err) = second("long.elf", &program, &["--steps=1000000"]);
    assert_eq!((code, out.as_str()), (0, "AB"), "{err}");
}

// ---- `computer-lab-v0`, the board with a disk

/// It keeps one byte at the start of the disk, and does what each character says: `r` reads it and
/// prints it, `w` writes the next one, `f` flushes, `b` asks for a reset and `q` says that it passed.
/// `E` is a request that the disk refused. It sleeps while it waits, for a character or for the disk.
const KEEPER: [u32; 120] = [
    0x0001_0a17, // auipc x20, 0x10: the queue, 64 KiB behind the program
    0x1000_12b7, // lui x5, 0x10001: the disk
    0x1000_0337, // lui x6, 0x10000: the serial port
    0x0c20_03b7, // lui x7, 0xc200: the interrupt controller: context 0, its threshold is 0
    0x0830_0413, // addi x8, x0, 0x83
    0x0083_01a3, // sb x8, 3, x6: LCR: 8 data bits, and the divisor
    0x0010_0413, // addi x8, x0, 1
    0x0083_0023, // sb x8, 0, x6: DLL = 1
    0x0003_00a3, // sb x0, 1, x6: DLM = 0
    0x0030_0413, // addi x8, x0, 3
    0x0083_01a3, // sb x8, 3, x6: LCR: 8 data bits
    0x0010_0413, // addi x8, x0, 1
    0x0083_00a3, // sb x8, 1, x6: IER: received data
    0x0c00_04b7, // lui x9, 0xc000
    0x0084_a223, // sw x8, 4, x9: source 1, the disk, has priority 1
    0x0284_a423, // sw x8, 40, x9: source 10, the serial port, too
    0x0c00_2b37, // lui x22, 0xc002: what context 0 may take
    0x4000_0b93, // addi x23, x0, 1024
    0x017b_2023, // sw x23, 0, x22: source 10
    0x0000_1437, // lui x8, 0x1
    0x8004_0413, // addi x8, x8, -2048
    0x3044_2073, // csrrs x0, mie, x8: MEIE; no trap is taken, and wfi wakes
    0x0030_0413, // addi x8, x0, 3
    0x0682_a823, // sw x8, 0x70, x5: Status: a driver is here
    0x0102_a403, // lw x8, x5, 0x10
    0x0282_a023, // sw x8, 0x20, x5: every feature of word 0
    0x0010_0413, // addi x8, x0, 1
    0x0282_a223, // sw x8, 0x24, x5
    0x0282_a023, // sw x8, 0x20, x5: VIRTIO_F_VERSION_1
    0x00b0_0413, // addi x8, x0, 11
    0x0682_a823, // sw x8, 0x70, x5: FEATURES_OK
    0x0080_0413, // addi x8, x0, 8
    0x0282_ac23, // sw x8, 0x38, x5: a queue of 8
    0x0942_a023, // sw x20, 0x80, x5: its descriptors
    0x100a_0413, // addi x8, x20, 0x100
    0x0882_a823, // sw x8, 0x90, x5: what is available
    0x200a_0413, // addi x8, x20, 0x200
    0x0a82_a023, // sw x8, 0xa0, x5: what is used
    0x0010_0413, // addi x8, x0, 1
    0x0482_a223, // sw x8, 0x44, x5: QueueReady
    0x00f0_0413, // addi x8, x0, 15
    0x0682_a823, // sw x8, 0x70, x5: DRIVER_OK
    0x300a_0413, // addi x8, x20, 0x300: descriptor 0: the header, 16 bytes
    0x008a_3023, // sd x8, 0, x20
    0x0100_0413, // addi x8, x0, 16
    0x008a_2423, // sw x8, 8, x20
    0x0010_0413, // addi x8, x0, 1
    0x008a_1623, // sh x8, 12, x20
    0x400a_0413, // addi x8, x20, 0x400: descriptor 1: a sector
    0x008a_3823, // sd x8, 16, x20
    0x2000_0413, // addi x8, x0, 512
    0x008a_2c23, // sw x8, 24, x20
    0x0020_0413, // addi x8, x0, 2
    0x008a_1f23, // sh x8, 30, x20
    0x310a_0413, // addi x8, x20, 0x310: descriptor 2: the status, which the disk writes
    0x028a_3023, // sd x8, 32, x20
    0x0010_0413, // addi x8, x0, 1
    0x028a_2423, // sw x8, 40, x20
    0x0020_0413, // addi x8, x0, 2
    0x028a_1623, // sh x8, 44, x20
    0x1050_0073, // wfi: until a character is there
    0x0043_a403, // lw x8, x7, 4: the claim
    0xfe04_0ce3, // beq x8, x0, next
    0x0003_4483, // lbu x9, x6, 0: RBR
    0x0083_a223, // sw x8, 4, x7: the completion
    0x0720_0413, // addi x8, x0, 0x72
    0x0284_8a63, // beq x9, x8, read: r
    0x0770_0413, // addi x8, x0, 0x77
    0x0484_8663, // beq x9, x8, write: w
    0x0660_0413, // addi x8, x0, 0x66
    0x0684_8463, // beq x9, x8, flush: f
    0x0000_7537, // lui x10, 0x7
    0x7775_0513, // addi x10, x10, 0x777
    0x0620_0413, // addi x8, x0, 0x62
    0x0084_8663, // beq x9, x8, ask: b: a reset
    0x0000_5537, // lui x10, 0x5
    0x5555_0513, // addi x10, x10, 0x555: anything else: passed
    0x0010_0437, // lui x8, 0x100
    0x00a4_2023, // sw x10, 0, x8
    0x0000_0513, // addi x10, x0, 0
    0x0030_0593, // addi x11, x0, 3: the disk writes the sector
    0x0010_0613, // addi x12, x0, 1
    0x0540_00ef, // jal x1, serve
    0x400a_4483, // lbu x9, x20, 0x400
    0x0406_9063, // bne x13, x0, error
    0x0093_0023, // sb x9, 0, x6: THR: the first byte of the sector
    0xf99f_f06f, // jal x0, next
    0x400a_4483, // lbu x9, x20, 0x400
    0x0014_8493, // addi x9, x9, 1
    0x409a_0023, // sb x9, 0x400, x20: one more
    0x0010_0513, // addi x10, x0, 1
    0x0010_0593, // addi x11, x0, 1: the disk reads the sector
    0x0010_0613, // addi x12, x0, 1
    0x0280_00ef, // jal x1, serve
    0x0006_9c63, // bne x13, x0, error
    0xf75f_f06f, // jal x0, next
    0x0040_0513, // addi x10, x0, 4
    0x0020_0613, // addi x12, x0, 2: no sector in between
    0x0140_00ef, // jal x1, serve
    0xf606_82e3, // beq x13, x0, next
    0x0450_0493, // addi x9, x0, 0x45
    0x0093_0023, // sb x9, 0, x6: E
    0xf59f_f06f, // jal x0, next
    0x30aa_2023, // sw x10, 0x300, x20: the request, for sector 0
    0x00ba_1e23, // sh x11, 28, x20
    0x00ca_1723, // sh x12, 14, x20
    0x001a_8a93, // addi x21, x21, 1
    0x115a_1123, // sh x21, 0x102, x20: one more is available, always descriptor 0
    0x0020_0413, // addi x8, x0, 2
    0x008b_2023, // sw x8, 0, x22: context 0 may take source 1 now
    0x0402_a823, // sw x0, 0x50, x5: QueueNotify
    0x1050_0073, // wfi: until the disk has done it
    0x0043_a403, // lw x8, x7, 4: the claim
    0xfe04_0ce3, // beq x8, x0, busy
    0x0602_a483, // lw x9, x5, 0x60
    0x0692_a223, // sw x9, 0x64, x5: its line falls
    0x0083_a223, // sw x8, 4, x7: the completion
    0x017b_2023, // sw x23, 0, x22: source 10 again
    0x310a_4683, // lbu x13, x20, 0x310
    0x0000_8067, // jalr x0, x1, 0
];

/// `semulith board run` on [`KEEPER`] on the third board, which finds `disk` in a file: what the
/// command gives, and what the file holds then.
fn keeper(name: &str, disk: &[u8], more: &[&str]) -> ((i32, String, String), Vec<u8>) {
    let file = scratch(&format!("{name}.img"));
    std::fs::write(&file, disk).unwrap();
    let image = format!("--disk={}", file.to_str().unwrap());
    let done = third(&format!("{name}.elf"), &[&[image.as_str()], more].concat());
    (done, std::fs::read(&file).unwrap())
}

fn third(name: &str, more: &[&str]) -> (i32, String, String) {
    let program = words(name, &KEEPER);
    let mut args = vec!["board", "run", program.to_str().unwrap()];
    args.extend(["--board", "computer-lab-v0", "--steps=1000000"]);
    args.extend(more);
    semulith(&args)
}

/// Three sectors of `a`.
fn a_disk() -> Vec<u8> {
    vec![b'a'; 3 * 512]
}

/// The program writes back the sector that it read, so its first byte is all that changes.
fn with_first(byte: u8) -> Vec<u8> {
    let mut disk = a_disk();
    disk[0] = byte;
    disk
}

/// The file has what the program made stable, and nothing else of what it wrote.
#[test]
fn the_file_keeps_what_was_flushed() {
    const LOST: &str = "sectors that the program wrote and never flushed, lost with the power: 1";
    for (keys, said, first, lost) in [
        ("rwfq", "a", b'b', false),
        ("rwq", "a", b'a', true),
        ("rwfwrq", "ac", b'b', true),
        ("rwfwfrq", "ac", b'c', false),
        ("rq", "a", b'a', false),
    ] {
        let input = format!("--serial-input={keys}");
        let ((code, out, err), left) = keeper(&format!("keeps-{keys}"), &a_disk(), &[&input]);
        assert_eq!((code, out.as_str()), (0, said), "{keys}: {err}");
        assert!(left == with_first(first), "{keys}: {}", left[0]);
        assert_eq!(err.contains(LOST), lost, "{keys}: {err}");
    }
    // The next run finds what the last one left.
    let (_, left) = keeper("next", &a_disk(), &["--serial-input=rwfq"]);
    let ((_, out, err), left) = keeper("next", &left, &["--serial-input=rwfq"]);
    assert_eq!((out.as_str(), left[0]), ("b", b'c'), "{err}");
}

/// A reset leaves the disk its power, whether the machine starts again or not.
#[test]
fn a_reset_takes_nothing_from_the_disk() {
    let once = ["--serial-input=rwbrq", "--restarts=1"];
    let ((code, out, err), left) = keeper("again-lost", &a_disk(), &once);
    assert_eq!((code, out.as_str(), left[0]), (0, "ab", b'a'), "{err}");
    let once = ["--serial-input=rwbrfq", "--restarts=1"];
    let ((code, out, err), left) = keeper("again-kept", &a_disk(), &once);
    assert_eq!((code, out.as_str(), left[0]), (0, "ab", b'b'), "{err}");
    let ((code, out, err), left) = keeper("no-more", &a_disk(), &["--serial-input=rwb"]);
    assert_eq!((code, out.as_str(), left[0]), (1, "a", b'b'), "{err}");
    assert!(!err.contains("lost with the power"), "{err}");
}

/// A program that sleeps has not ended while the disk works for it, a character is on its way, or
/// somebody may still type one. It has ended when nothing of that can come.
#[test]
fn a_program_that_waits_for_a_device_has_not_ended() {
    let ((code, out, err), _) = keeper("sleeps", &a_disk(), &["--serial-input=rrr"]);
    assert_eq!((code, out.as_str()), (0, "aaa"), "{err}");
    assert!(err.contains("board run: ended after "), "{err}");
    let file = scratch("sleeps.script");
    std::fs::write(
        &file,
        "keys 72\nwait a\nat 200000\nkeys 7772\nwait b\nkeys 71\n",
    )
    .unwrap();
    let script = ["--serial-script", file.to_str().unwrap()];
    let ((code, out, err), _) = keeper("typed", &a_disk(), &script);
    assert_eq!((code, out.as_str()), (0, "ab"), "{err}");
    assert!(err.contains("passed, as the program says"), "{err}");
}

/// A disk that can only be read refuses the write, and its file stays as it is. Without a file the
/// disk has no sectors, so it refuses the read.
#[test]
fn a_disk_may_be_read_only_or_absent() {
    let file = scratch("read-only.img");
    std::fs::write(&file, a_disk()).unwrap();
    let before = std::fs::metadata(&file).unwrap().modified().unwrap();
    let option = format!("--disk-read-only={}", file.to_str().unwrap());
    let (code, out, err) = third("read-only.elf", &[&option, "--serial-input=rwfq"]);
    assert_eq!((code, &out[..2]), (0, "aE"), "{err}");
    assert!(std::fs::read(&file).unwrap() == a_disk());
    let after = std::fs::metadata(&file).unwrap().modified().unwrap();
    assert_eq!(before, after);
    let (code, out, err) = third("absent.elf", &["--serial-input=rq"]);
    assert_eq!((code, out.as_str()), (0, "E"), "{err}");
}

#[test]
fn a_file_that_is_no_disk_is_refused() {
    let ((code, out, err), left) = keeper("odd", &[0; 513], &[]);
    assert_eq!((code, out.as_str(), left.len()), (2, "", 513), "{err}");
    let why = "513 bytes: a disk is a whole number of sectors of 512";
    assert!(err.contains(why), "{err}");
    let (code, _, err) = third("no-such-disk.elf", &["--disk=nowhere.img"]);
    assert!(code == 2 && err.contains("nowhere.img: "), "{err}");
    let (code, _, err) = third("two.elf", &["--disk=a.img", "--disk-read-only=b.img"]);
    assert!(code == 2 && err.contains("more than one disk"), "{err}");
    let (code, _, err) = second("no-disk.elf", &[0x0000_006f], &["--disk", "a.img"]);
    assert_eq!(code, 2, "{err}");
    let why = "virtboard-lab-v0 has no disk, computer-lab-v0 has";
    assert!(err.contains(why), "{err}");
    let (code, _, err) = third("frames.elf", &["--frames=none.txt"]);
    assert!(code == 2 && err.contains("has no network chip"), "{err}");
}

/// What the devices noted is said, and the text of the second board's devices with it.
#[test]
fn what_the_third_board_s_devices_noted_is_said() {
    // It reads DeviceFeaturesSel, which can only be written, and writes the priority of source 0,
    // which there is not: lui x5; lw x6, x5, 0x14; the same of the network card; lui x7; sw x0, 0, x7; and
    // a jump to itself.
    let code = [
        0x1000_12b7,
        0x0142_a303,
        0x1000_22b7,
        0x0142_a303,
        0x0c00_03b7,
        0x0003_a023,
        0x0000_006f,
    ];
    let program = words("noted.elf", &code);
    let args = [
        "board",
        "run",
        program.to_str().unwrap(),
        "--board=computer-lab-v0",
        ENOUGH,
    ];
    let (_, _, err) = semulith(&args);
    for what in [
        "the interrupt controller that reach no register",
        "the disk that a driver must not make",
        "the network card that a driver must not make",
    ] {
        assert!(err.contains(&format!("accesses to {what}: 1")), "{err}");
    }
}

// ---- the network of `computer-lab-v0`

/// It sends a packet with the letter `a`, prints the letter of each packet that arrives, and sends the
/// next letter. It has passed when a `d` arrives, and asks for a reset at an `r`. It resets the card as soon
/// as a packet has left, so that nothing but the answer is under way, and sleeps while it waits.
const TALKER: [u32; 105] = [
    0x0001_0a17, // auipc x20, 0x10: the queues, 64 KiB behind the program
    0x1000_22b7, // lui x5, 0x10002: the network card
    0x1000_0337, // lui x6, 0x10000: the serial port
    0x0c20_03b7, // lui x7, 0xc200: the interrupt controller: context 0, its threshold is 0
    0x0830_0413, // addi x8, x0, 0x83
    0x0083_01a3, // sb x8, 3, x6: LCR: 8 data bits, and the divisor
    0x0010_0413, // addi x8, x0, 1
    0x0083_0023, // sb x8, 0, x6: DLL = 1
    0x0003_00a3, // sb x0, 1, x6: DLM = 0
    0x0030_0413, // addi x8, x0, 3
    0x0083_01a3, // sb x8, 3, x6: LCR: 8 data bits
    0x0c00_04b7, // lui x9, 0xc000
    0x0010_0413, // addi x8, x0, 1
    0x0084_a423, // sw x8, 8, x9: source 2, the card, has priority 1
    0x0c00_24b7, // lui x9, 0xc002
    0x0040_0413, // addi x8, x0, 4
    0x0084_a023, // sw x8, 0, x9: and context 0 may take it
    0x0000_1437, // lui x8, 0x1
    0x8004_0413, // addi x8, x8, -2048
    0x3044_2073, // csrrs x0, mie, x8: MEIE; no trap is taken, and wfi wakes
    0x700a_0993, // addi x19, x20, 0x700
    0x1009_8993, // addi x19, x19, 0x100: queue 1 in the next 2 KiB
    0x0610_0493, // addi x9, x0, 0x61: the first letter: a
    0x0000_0813, // addi x16, x0, 0: nothing has been sent
    0x0602_a823, // sw x0, 0x70, x5: the card is reset
    0x100a_2023, // sw x0, 0x100, x20: and both queues are empty
    0x200a_2023, // sw x0, 0x200, x20
    0x2009_a023, // sw x0, 0x200, x19
    0x0010_0413, // addi x8, x0, 1
    0x1089_a023, // sw x8, 0x100, x19: no interrupt when a packet has left
    0x0030_0413, // addi x8, x0, 3
    0x0682_a823, // sw x8, 0x70, x5: Status: a driver is here
    0x0010_0413, // addi x8, x0, 1
    0x0282_a223, // sw x8, 0x24, x5
    0x0282_a023, // sw x8, 0x20, x5: VIRTIO_F_VERSION_1, and nothing else
    0x00b0_0413, // addi x8, x0, 11
    0x0682_a823, // sw x8, 0x70, x5: FEATURES_OK
    0x0080_0413, // addi x8, x0, 8
    0x0282_ac23, // sw x8, 0x38, x5: queue 0, which receives, has 8 places
    0x0942_a023, // sw x20, 0x80, x5: its descriptors
    0x100a_0413, // addi x8, x20, 0x100
    0x0882_a823, // sw x8, 0x90, x5: what is available
    0x200a_0413, // addi x8, x20, 0x200
    0x0a82_a023, // sw x8, 0xa0, x5: what is used
    0x0010_0413, // addi x8, x0, 1
    0x0482_a223, // sw x8, 0x44, x5: QueueReady
    0x0282_a823, // sw x8, 0x30, x5: QueueSel: queue 1, which sends
    0x0080_0413, // addi x8, x0, 8
    0x0282_ac23, // sw x8, 0x38, x5
    0x0932_a023, // sw x19, 0x80, x5
    0x1009_8413, // addi x8, x19, 0x100
    0x0882_a823, // sw x8, 0x90, x5
    0x2009_8413, // addi x8, x19, 0x200
    0x0a82_a023, // sw x8, 0xa0, x5
    0x0010_0413, // addi x8, x0, 1
    0x0482_a223, // sw x8, 0x44, x5
    0x00f0_0413, // addi x8, x0, 15
    0x0682_a823, // sw x8, 0x70, x5: DRIVER_OK
    0x400a_0913, // addi x18, x20, 0x400: the buffer for a packet, behind a header of 12 bytes
    0x012a_3023, // sd x18, 0, x20
    0x5f60_0413, // addi x8, x0, 1526
    0x008a_2423, // sw x8, 8, x20
    0x0020_0413, // addi x8, x0, 2
    0x008a_1623, // sh x8, 12, x20: the card writes it
    0x4009_8893, // addi x17, x19, 0x400: the packet that leaves, behind its header
    0x0119_b023, // sd x17, 0, x19
    0x0480_0413, // addi x8, x0, 72
    0x0089_a423, // sw x8, 8, x19: 60 bytes of packet
    0xfff0_0413, // addi x8, x0, -1
    0x0088_a623, // sw x8, 12, x17: to everybody
    0x0088_9823, // sh x8, 16, x17
    0x0010_0413, // addi x8, x0, 1
    0x108a_1123, // sh x8, 0x102, x20: one buffer is available
    0x0402_a823, // sw x0, 0x50, x5: QueueNotify: queue 0
    0x0208_1063, // bne x16, x0, wait
    0x0010_0813, // addi x16, x0, 1
    0x0098_8d23, // sb x9, 26, x17: the letter, behind the two addresses and the type
    0x1109_9123, // sh x16, 0x102, x19: one packet to send
    0x0502_a823, // sw x16, 0x50, x5: QueueNotify: queue 1
    0x2029_d503, // lhu x10, x19, 0x202
    0xfe05_0ee3, // beq x10, x0, left: until it has left
    0xf1df_f06f, // jal x0, again
    0x1050_0073, // wfi: until a packet is there
    0x0043_a403, // lw x8, x7, 4: the claim
    0xfe04_0ce3, // beq x8, x0, wait
    0x0602_a503, // lw x10, x5, 0x60
    0x06a2_a223, // sw x10, 0x64, x5: its line falls
    0x0083_a223, // sw x8, 4, x7: the completion
    0x202a_5503, // lhu x10, x20, 0x202
    0xfe05_02e3, // beq x10, x0, wait
    0x01a9_4483, // lbu x9, x18, 26
    0x0093_0023, // sb x9, 0, x6: THR: the letter that came
    0x0000_5537, // lui x10, 0x5
    0x5555_0513, // addi x10, x10, 0x555
    0x0640_0413, // addi x8, x0, 0x64
    0x0284_8063, // beq x9, x8, ask: d: passed
    0x0000_7537, // lui x10, 0x7
    0x7775_0513, // addi x10, x10, 0x777
    0x0720_0413, // addi x8, x0, 0x72
    0x0084_8863, // beq x9, x8, ask: r: a reset
    0x0014_8493, // addi x9, x9, 1: and the next letter
    0x0000_0813, // addi x16, x0, 0
    0xec9f_f06f, // jal x0, again
    0x0010_0437, // lui x8, 0x100
    0x00a4_2023, // sw x10, 0, x8
];

/// The other machine sends each packet back, 1,000 ticks after it left.
const ECHO: &str = r#"
while read -r what tick packet; do
  case $what in
    packet) echo "packet $((tick + 1000)) $packet" ;;
    now) echo wait ;;
  esac
done
"#;

/// The packet with the letter `d`, in the shell's words.
const D: &str = "ffffffffffff0200000000020800$(printf 64; printf '%090d' 0)";

/// An option that makes the shell the other machine, with `script` to follow.
fn other(name: &str, script: &str) -> String {
    let path = scratch(&format!("{name}.sh"));
    std::fs::write(&path, script).unwrap();
    format!("--other-machine=sh {}", path.to_str().unwrap())
}

/// `semulith board run` on [`TALKER`] on the third board.
fn talker(name: &str, more: &[&str]) -> (i32, String, String) {
    let program = words(&format!("{name}.elf"), &TALKER);
    let mut args = vec!["board", "run", program.to_str().unwrap()];
    args.extend(["--board", "computer-lab-v0", "--steps=1000000"]);
    args.extend(more);
    semulith(&args)
}

/// A new recording's path, with nothing there.
fn recording(name: &str) -> PathBuf {
    let path = scratch(&format!("{name}.network"));
    let _ = std::fs::remove_file(&path);
    path
}

/// The packets that a recording has, each as what it did, its tick and its letter.
fn passed(path: &PathBuf) -> Vec<(String, u64, u8)> {
    let text = std::fs::read_to_string(path).unwrap();
    text.lines()
        .filter(|line| !line.starts_with("start"))
        .map(|line| {
            let words: Vec<&str> = line.split(' ').collect();
            assert_eq!(words[2].len(), 120, "60 bytes: {line}");
            let letter = u8::from_str_radix(&words[2][28..30], 16).unwrap();
            (words[0].to_owned(), words[1].parse().unwrap(), letter)
        })
        .collect()
}

/// Another program is the other machine, and what passed can be played again without it.
#[test]
fn another_program_answers_over_the_network() {
    let record = recording("echo");
    let path = record.to_str().unwrap();
    let echo = other("echo", ECHO);
    let (code, out, live) = talker("echo", &[&echo, "--network-record", path]);
    assert_eq!((code, out.as_str()), (0, "abcd"), "{live}");
    assert!(live.contains("passed, as the program says"), "{live}");
    let passed = passed(&record);
    assert_eq!(passed.len(), 8, "four each way");
    for (pair, letter) in passed.chunks(2).zip(b'a'..) {
        let [(sent, left, first), (arrives, came, second)] = pair else {
            panic!("one without the other: {pair:?}");
        };
        assert_eq!((sent.as_str(), arrives.as_str()), ("sent", "arrives"));
        assert_eq!((*first, *second, *came), (letter, letter, left + 1000));
    }
    let again = talker("echo-again", &["--network-replay", path]);
    assert_eq!(again, (0, "abcd".to_owned(), live.clone()));
    // Neither side sees the other's clock.
    let slow = other("slow", &ECHO.replace("now)", "now) sleep 0.05;"));
    assert_eq!(talker("slow", &[&slow]), (0, "abcd".to_owned(), live));
}

/// Whoever is there may speak first, as late as it likes. A machine that has nothing to say, or none, keeps
/// no program waiting.
#[test]
fn the_other_machine_may_begin() {
    let late = format!(
        r#"
while read -r what tick packet; do
  case $what in
    now) if [ "$tick" -gt 2500 ]; then echo "packet $((tick + 1)) {D}"; echo wait; else echo wait 50000; fi ;;
  esac
done
"#
    );
    let record = recording("late");
    let options = ["--network-record", record.to_str().unwrap()];
    let (code, out, err) = talker(
        "late",
        &[&[other("late", &late).as_str()], &options[..]].concat(),
    );
    assert_eq!((code, out.as_str()), (0, "d"), "{err}");
    let came = passed(&record)[1].clone();
    assert_eq!(
        came,
        ("arrives".to_owned(), 50001, b'd'),
        "asked when it wished"
    );
    let gives_up = r#"
while read -r what tick packet; do
  [ $what != now ] || if [ "$tick" -ge 5000 ]; then echo wait; else echo wait 5000; fi
done
"#;
    let (code, out, err) = talker("gives-up", &[&other("gives-up", gives_up)]);
    assert_eq!((code, out.as_str()), (0, ""), "{err}");
    assert!(err.contains("board run: ended after 500"), "{err}");
    let silent = "while read -r what rest; do [ $what != now ] || echo wait; done\n";
    let (code, out, err) = talker("silent-peer", &[&other("silent-peer", silent)]);
    assert_eq!((code, out.as_str()), (0, ""), "{err}");
    assert!(err.contains("board run: ended after "), "{err}");
    let (code, out, err) = talker("nobody", &[]);
    assert_eq!((code, out.as_str()), (0, ""), "{err}");
    assert!(err.contains("board run: ended after "), "{err}");
    let said = "packets sent, and nobody was at the other end: 1";
    assert!(err.contains(said), "{err}");
}

/// What leaves the machine in its last moments is told, and what the other machine makes of it counts.
#[test]
fn the_last_packet_is_told() {
    let twice = |second: &str| {
        format!(
            r#"
while read -r what tick packet; do
  case $what in
    packet) count=$((count + 1))
      if [ $count = 1 ]; then echo "packet $((tick + 1000)) $packet"; echo "packet $((tick + 2400)) {D}"; else {second}; fi ;;
    now) echo wait ;;
  esac
done
"#
        )
    };
    let record = recording("last");
    let options = [
        &other("last", &twice(":")),
        "--network-record",
        record.to_str().unwrap(),
    ];
    let (code, out, err) = talker("last", &options);
    assert_eq!((code, out.as_str()), (0, "ad"), "{err}");
    let letters: Vec<u8> = passed(&record).iter().map(|(.., letter)| *letter).collect();
    assert_eq!(letters, *b"aadb", "the last is told when the run is over");
    let (code, out, err) = talker("last-gone", &[&other("last-gone", &twice("exit 0"))]);
    assert_eq!((code, out.as_str()), (1, "ad"), "{err}");
    assert!(
        err.contains("board run: the other machine has ended, asked at tick "),
        "{err}"
    );
}

/// The other machine hears of each start, and a recording has them apart.
#[test]
fn the_other_machine_hears_of_a_restart() {
    let script = r#"
while read -r what tick packet; do
  case $what in
    start) start=$tick ;;
    packet) if [ $start = 1 ]; then echo "packet $((tick + 1000)) ${packet%61*}72$(printf '%090d' 0)"; else echo "packet $((tick + 1000)) $packet"; fi ;;
    now) echo wait ;;
  esac
done
"#;
    let record = recording("starts");
    let path = record.to_str().unwrap();
    let options = [
        &other("starts", script),
        "--restarts=1",
        "--network-record",
        path,
    ];
    let live = talker("starts", &options);
    assert_eq!((live.0, live.1.as_str()), (0, "rabcd"), "{}", live.2);
    let text = std::fs::read_to_string(&record).unwrap();
    let starts: Vec<&str> = text
        .lines()
        .filter(|line| line.starts_with("start"))
        .collect();
    assert_eq!(starts, ["start 1", "start 2"]);
    let again = talker("starts-again", &["--restarts=1", "--network-replay", path]);
    assert_eq!(again, live);
}

/// What the machine sends has to be what was recorded.
#[test]
fn a_replay_finds_what_is_different() {
    let record = recording("other-letters");
    let path = record.to_str().unwrap();
    let options = [&other("other-letters", ECHO), "--network-record", path];
    assert_eq!(talker("other-letters", &options).0, 0);
    let text = std::fs::read_to_string(&record).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let play = |name: &str, lines: &[&str]| {
        let changed = scratch(&format!("{name}.network"));
        std::fs::write(&changed, lines.join("\n")).unwrap();
        talker(name, &["--network-replay", changed.to_str().unwrap()])
    };
    // The second packet that left, one tick later.
    let mut words: Vec<String> = lines[3].split(' ').map(str::to_owned).collect();
    let tick: u64 = words[1].parse().unwrap();
    words[1] = (tick + 1).to_string();
    let moved = words.join(" ");
    let mut changed = lines.clone();
    changed[3] = &moved;
    let (code, out, err) = play("moved", &changed);
    assert_eq!((code, out.as_str()), (1, "a"), "{err}");
    let said = format!("packet 2, sent at tick {tick}, is not in the recording");
    assert!(err.contains(&said), "{err}");
    let more = [&lines[..], &[lines[3]]].concat();
    let (code, out, err) = play("more", &more);
    assert_eq!((code, out.as_str()), (0, "abcd"), "{err}");
    assert!(
        err.contains("recorded packets that were not sent: 1"),
        "{err}"
    );
}

/// A machine that breaks the rules ends the run, and one that is not content says so with its status.
#[test]
fn an_other_machine_that_fails_is_said() {
    let answer = |answer: &str| ECHO.replace("echo wait", answer);
    let too_soon = ECHO.replace("tick + 1000", "tick + 1");
    let short = ECHO.replace("$packet\"", "00112233\"");
    for (name, script, why) in [
        (
            "words",
            answer("echo hello there"),
            "the other machine says \"hello there\", which means nothing",
        ),
        (
            "no-tick",
            answer("echo wait soon"),
            "the other machine says \"wait soon\", which means nothing",
        ),
        (
            "no-digits",
            answer("echo packet 5000 0x"),
            "which means nothing",
        ),
        (
            "gone",
            answer("exit 0"),
            "the other machine has ended, asked at tick 0",
        ),
        ("too-soon", too_soon, "comes too late: it is tick "),
        ("short", short, "has 4 bytes, not 14 to 1514"),
    ] {
        let (code, _, err) = talker(name, &[&other(name, &script)]);
        assert_eq!(code, 1, "{name}: {err}");
        assert!(
            err.contains("board run: stopped after ") && err.contains(why),
            "{name}: {err}"
        );
    }
    let (code, out, err) = talker("status", &[&other("status", &format!("{ECHO}exit 3"))]);
    assert_eq!((code, out.as_str()), (1, "abcd"), "{err}");
    assert!(err.contains("passed, as the program says"), "{err}");
    let said = "the other machine is not content: exit status: 3";
    assert!(err.contains(said), "{err}");
}

/// What the options cannot mean is refused before the run.
#[test]
fn a_network_that_cannot_be_is_refused() {
    let there = scratch("there.network");
    std::fs::write(&there, "start 1\nsent 5 xy\n").unwrap();
    let there = there.to_str().unwrap();
    let echo = other("no-network", ECHO);
    for (options, why) in [
        (
            vec!["--other-machine=/no/such/program"],
            "/no/such/program: ",
        ),
        (vec!["--other-machine="], "board run: "),
        (vec!["--network-replay", "/no/such/file"], "/no/such/file: "),
        (
            vec!["--network-replay", there],
            "line 2: no packet of a recording",
        ),
        (vec!["--network-record", there], "File exists"),
        (
            vec!["--network-replay", there, &echo],
            "--network-replay: the recording is all there is to it",
        ),
        (
            vec![&echo, "--board", "virtboard-lab-v0"],
            "--other-machine: only computer-lab-v0 has that network",
        ),
    ] {
        let (code, out, err) = talker("no-network", &options);
        assert_eq!((code, out.as_str()), (2, ""), "{options:?}: {err}");
        assert!(err.contains(why), "{options:?}: {err}");
    }
}

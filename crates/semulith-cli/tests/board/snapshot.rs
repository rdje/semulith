//! A run that stops in the middle and goes on in another process (`P7-COMPUTER.6`), against the one that
//! nobody stopped.
use super::*;
use semulith_verify::sha256::sha256_hex;

/// A new snapshot's path, with nothing there.
fn snapshot(name: &str) -> PathBuf {
    let path = scratch(&format!("{name}.snapshot"));
    let _ = std::fs::remove_file(&path);
    path
}

/// `semulith board run` with `always`, first with `first` too, in a process for each of `moments` and one
/// more. Each stops after that many steps, and the next one goes on from its snapshot. What they say is put
/// together, without the line that each has for its snapshot. What was under way then comes beside it.
fn in_pieces(
    name: &str,
    always: &[&str],
    first: &[&str],
    moments: &[u64],
) -> ((i32, String, String), Vec<String>) {
    let (mut out, mut err) = (String::new(), String::new());
    let mut begun = Vec::new();
    let mut resume = None;
    for (number, moment) in moments.iter().enumerate() {
        let next = snapshot(&format!("{name}-{number}"));
        let options = [
            format!("--snapshot-after={moment}"),
            format!("--snapshot={}", next.to_str().unwrap()),
        ];
        let begin = resume.as_ref().map_or(first, std::slice::from_ref);
        let all = [always, begin, &[&options[0], &options[1]]].concat();
        let (code, said, report) = semulith(&all);
        let stop = format!("board run: stopped after {moment} steps, to go on from ");
        let (before, line) = report.split_at(report.find(&stop).expect(&report));
        assert_eq!((code, line.lines().count()), (0, 1), "{report}");
        out += &said;
        err += before;
        let (_, after) = line.trim_end().split_once("; pc = 0x").unwrap();
        begun.push(
            after
                .split_once("; ")
                .map_or("", |(_, what)| what)
                .to_owned(),
        );
        resume = Some(&*format!("--resume={}", next.to_str().unwrap()).leak());
    }
    let (code, said, report) = semulith(&[always, &[resume.unwrap()]].concat());
    ((code, out + &said, err + &report), begun)
}

/// The steps that a report's line speaks of.
fn steps(report: &str) -> u64 {
    let before = report.rsplit_once(" steps").unwrap().0;
    before.rsplit(' ').next().unwrap().parse().unwrap()
}

/// Packets are on the wire when it stops, and the machine starts again once.
#[test]
fn packets_under_way_arrive_after_a_stop() {
    let program = words("pieces-talker.elf", &TALKER);
    let always = [
        "board",
        "run",
        program.to_str().unwrap(),
        "--board=computer-lab-v0",
        "--steps=1000000",
        "--restarts=1",
    ];
    let record = recording("pieces");
    let path = record.to_str().unwrap();
    // The first `b` that comes back has become an `r`, which asks for a reset.
    let once = ECHO.replace(
        "packet) echo",
        "packet) case $done$packet in ????????????????????????????62*) done=1
            packet=$(echo $packet | sed 's/^\\(.\\{28\\}\\)62/\\172/');; esac; echo",
    );
    let live = [&other("pieces", &once), "--network-record", path];
    let live = semulith(&[&always[..], &live].concat());
    assert_eq!(live.0, 0, "{}", live.2);
    assert!(live.2.contains("restart 1"), "{}", live.2);
    let replay = format!("--network-replay={path}");
    let whole = semulith(&[&always[..], &[&replay]].concat());
    assert_eq!(whole, live);
    let reset = whole.2.lines().find(|line| line.contains("restart 1"));
    let reset = steps(reset.unwrap().split(": restart").next().unwrap());
    // The ticks of the first start are steps, and those of the second begin at the reset.
    let text = std::fs::read_to_string(&record).unwrap();
    let mut began = 0;
    // The first packet has not left yet, though the recording has the answer to it.
    let mut moments = vec![5];
    for line in text.lines() {
        let words: Vec<&str> = line.split(' ').collect();
        match words[..] {
            ["start", "2"] => {
                moments.push(reset);
                began = reset;
            }
            ["sent", tick, _] => moments.push(began + tick.parse::<u64>().unwrap() + 500),
            _ => {}
        }
    }
    assert!(moments.len() > 5, "{text}");
    let (pieces, begun) = in_pieces("talker", &always, &[&replay], &moments);
    assert_eq!(pieces, whole);
    let waits = |what: &&String| what.as_str() == "a packet that arrives in 500 steps";
    assert_eq!(
        begun.iter().filter(waits).count(),
        moments.len() - 2,
        "{begun:?}"
    );
    assert_eq!(begun[0], "", "{begun:?}");
}

/// Requests are under way at the disk, and written sectors are not flushed. The file is written once, by
/// the process that ends the run.
#[test]
fn a_disk_goes_on_with_its_requests() {
    let file = scratch("pieces.img");
    let disk = format!("--disk={}", file.to_str().unwrap());
    let program = words("pieces-keeper.elf", &KEEPER);
    let always = [
        "board",
        "run",
        program.to_str().unwrap(),
        "--board=computer-lab-v0",
        "--steps=1000000",
        "--restarts=1",
        &disk,
    ];
    let first = ["--serial-input=rwrfwrbrwrq"];
    std::fs::write(&file, a_disk()).unwrap();
    let whole = semulith(&[&always[..], &first].concat());
    assert_eq!((whole.0, whole.1.as_str()), (0, "abccd"), "{}", whole.2);
    assert_eq!(std::fs::read(&file).unwrap(), with_first(b'b'));
    std::fs::write(&file, a_disk()).unwrap();
    // A request takes up to 1,000 steps, so some of these moments are in the middle of one.
    let end = steps(&whole.2);
    let moments: Vec<u64> = (1..).map(|n| n * 701).take_while(|m| *m < end).collect();
    assert!(moments.len() > 8, "{end}");
    let (pieces, begun) = in_pieces("keeper", &always, &first, &moments);
    assert_eq!(pieces, whole);
    let asked = begun.iter().filter(|what| *what == "a request to the disk");
    assert!(asked.count() > 3, "{begun:?}");
    assert_eq!(std::fs::read(&file).unwrap(), with_first(b'b'));
    // Without the file it goes on as well, and says that nobody keeps the disk.
    std::fs::write(&file, a_disk()).unwrap();
    let last = scratch(&format!("keeper-{}.snapshot", moments.len() - 1));
    let resume = format!("--resume={}", last.to_str().unwrap());
    let (code, _, err) = semulith(&[&always[..6], &[&resume]].concat());
    assert_eq!(code, 0, "{err}");
    assert!(err.contains("the disk is not kept"), "{err}");
    assert_eq!(std::fs::read(&file).unwrap(), a_disk());
}

/// The script goes on where it was, over a reset and between two looks at the console.
#[test]
fn a_script_goes_on_after_a_stop() {
    let program = words("pieces-again.elf", &AGAIN);
    let always = [
        "board",
        "run",
        program.to_str().unwrap(),
        "--board=virtboard-lab-v0",
        "--steps=2000000",
        "--restarts=1",
    ];
    let file = scratch("pieces.script");
    let acts = "type a\nkeys 72\nwait r\ntype b\nat 500000\nwait b\nkeys 63\nwait c\nkeys 21\n";
    std::fs::write(&file, acts).unwrap();
    let script = format!("--serial-script={}", file.to_str().unwrap());
    let whole = semulith(&[&always[..], &[&script]].concat());
    assert_eq!((whole.0, whole.1.as_str()), (0, "a\rrb\rc!"), "{}", whole.2);
    // At a look, beside one, where nothing happens, and where the script waits for a step.
    let moments = [0, 1, 65_535, 65_536, 65_537, 131_071, 300_000, 524_288];
    assert_eq!(in_pieces("again", &always, &[&script], &moments).0, whole);
}

/// It sleeps until its timer expires, whoever set it: the machine's own or the supervisor's.
#[test]
fn a_timer_that_is_set_expires_after_a_stop() {
    let machine = WAIT.to_vec();
    let supervisor = SUPERVISOR_WAITS.to_vec();
    for (name, code) in [("machine", machine), ("supervisor", supervisor)] {
        let program = words(&format!("pieces-{name}.elf"), &code);
        let board = "--board=virtboard-lab-v0";
        let always = [
            "board",
            "run",
            program.to_str().unwrap(),
            board,
            "--steps=1000",
        ];
        let whole = semulith(&always);
        assert!(whole.2.contains("ended after 20"), "{}", whole.2);
        let (pieces, begun) = in_pieces(name, &always, &[], &[2, 50, 199, 200]);
        assert_eq!(pieces, whole);
        let timer = |steps| format!("a timer that expires in {steps} steps");
        assert_eq!(begun, [String::new(), timer(150), timer(1), String::new()]);
    }
}

/// [`WAIT`] with the supervisor's timer.
const SUPERVISOR_WAITS: [u32; 10] = [
    0x0010_0393, // addi x7, x0, 1
    0x03f3_9393, // slli x7, x7, 63
    0x30a3_a073, // csrs menvcfg, x7: STCE, which gives the supervisor its timer
    0x0c80_0293, // addi x5, x0, 200
    0x14d2_9073, // csrw stimecmp, x5
    0x0200_0313, // addi x6, x0, 0x20
    0x3043_1073, // csrw mie, x6: STIE
    0x0000_0013, // nop
    0x1050_0073, // wfi
    0x0000_006f, // j .
];

/// Another script may follow one that is done, and none that is not.
#[test]
fn a_run_goes_on_with_another_script() {
    let program = words("then.elf", &AGAIN);
    let always = [
        "board",
        "run",
        program.to_str().unwrap(),
        "--board=virtboard-lab-v0",
        "--steps=2000000",
    ];
    let file = scratch("then.script");
    let script = format!("--serial-script={}", file.to_str().unwrap());
    let stop = |name: &str, acts: &str| {
        std::fs::write(&file, acts).unwrap();
        let path = snapshot(name);
        let into = format!("--snapshot={}", path.to_str().unwrap());
        let options = [script.as_str(), "--snapshot-after=200000", &into];
        let (code, out, err) = semulith(&[&always[..], &options].concat());
        assert_eq!((code, out.as_str()), (0, "a\r"), "{err}");
        format!("--resume={}", path.to_str().unwrap())
    };
    let done = stop("then-done", "type a\nwait a\n");
    let waits = stop("then-waits", "type a\nwait a\nwait b\n");
    // The `a` that the first script has found is behind it.
    std::fs::write(&file, "wait a\nkeys 21\n").unwrap();
    let (code, out, err) = semulith(&[&always[..], &[&done, &script]].concat());
    assert_eq!((code, out.as_str()), (3, ""), "{err}");
    assert!(
        err.contains("still waiting for the console to show \"a\""),
        "{err}"
    );
    std::fs::write(&file, "type b\nwait b\nkeys 21\n").unwrap();
    let (code, out, err) = semulith(&[&always[..], &[&done, &script]].concat());
    assert_eq!((code, out.as_str()), (0, "b\r!"), "{err}");
    let (code, out, err) = semulith(&[&always[..], &[&waits, &script]].concat());
    assert_eq!((code, out.as_str()), (2, ""), "{err}");
    assert!(
        err.contains("to show \"b\"") && err.contains("comes too early"),
        "{err}"
    );
}

/// Each snapshot that does not fit is refused with its reason, and nothing runs.
#[test]
fn a_snapshot_that_does_not_fit_is_refused() {
    let image = scratch("unfit.img");
    std::fs::write(&image, a_disk()).unwrap();
    let disk = format!("--disk={}", image.to_str().unwrap());
    let read_only = format!("--disk-read-only={}", image.to_str().unwrap());
    let program = words("unfit.elf", &KEEPER);
    let program = program.to_str().unwrap();
    let (third, enough) = ("--board=computer-lab-v0", "--steps=1000000");
    let path = snapshot("unfit");
    let into = format!("--snapshot={}", path.to_str().unwrap());
    let save = |more: &[&str]| {
        let args = [
            "board",
            "run",
            program,
            third,
            enough,
            "--snapshot-after=900",
        ];
        semulith(&[&args[..], more].concat())
    };
    let input = "--serial-input=rwfq";
    let (code, _, err) = save(&[&into, &disk, input]);
    assert_eq!(code, 0, "{err}");
    let good = std::fs::read(&path).unwrap();
    let changed = scratch("unfit-changed.snapshot");
    let resume = format!("--resume={}", changed.to_str().unwrap());
    let go_on = |bytes: &[u8], more: &[&str]| {
        std::fs::write(&changed, bytes).unwrap();
        semulith(&[&["board", "run"], more, &[&resume]].concat())
    };
    let refused = |bytes: &[u8], more: &[&str], why: &str| {
        let (code, out, err) = go_on(bytes, more);
        assert_eq!((code, out.as_str()), (2, ""), "{why}: {err}");
        assert!(err.contains(why), "not {why}: {err}");
        assert_eq!(std::fs::read(&image).unwrap(), a_disk(), "{why}");
    };
    let fits = [program, third, enough, disk.as_str()];

    // The file is damaged: cut short, longer, or with one bit changed.
    for length in [0, 17, 18, 50, 82, 83, good.len() / 2, good.len() - 1] {
        let why = if length < 18 {
            "it is no snapshot"
        } else {
            "it is damaged"
        };
        refused(&good[..length], &fits, why);
    }
    refused(&[&good[..], &[0]].concat(), &fits, "it is damaged");
    for place in [18, 81, 82, 90, 200, good.len() / 2, good.len() - 1] {
        let mut bytes = good.clone();
        bytes[place] ^= 1;
        refused(&bytes, &fits, "it is damaged");
    }
    refused(b"{}", &fits, "it is no snapshot");

    // It is whole, and of something else.
    let mut other = good[82..].to_vec();
    other[8] ^= 1; // the first digit of the build's digest, behind its length
    let digest = sha256_hex(&other);
    let other = [&good[..18], digest.as_bytes(), &other].concat();
    refused(&other, &fits, "it was written by another build of semulith");
    let second = [program, "--board=virtboard-lab-v0", enough];
    let boards = "it is of computer-lab-v0, and this is virtboard-lab-v0";
    refused(&good, &second, boards);
    let talker = words("unfit-talker.elf", &TALKER);
    let talks = [talker.to_str().unwrap(), third, enough, &disk];
    refused(&good, &talks, "it is of another program");
    refused(
        &good,
        &[program, third, enough, &read_only],
        "its disk can be written",
    );
    let another = scratch("unfit-other.img");
    std::fs::write(&another, with_first(b'x')).unwrap();
    let another = format!("--disk={}", another.to_str().unwrap());
    let why = "the disk is not as it was when the run began";
    refused(&good, &[program, third, enough, &another], why);

    // The options ask for what has passed, or for what nothing can give.
    refused(
        &good,
        &[program, third, "--steps=900", &disk],
        "it is after 900 steps, and --steps allows 900",
    );
    let into_new = format!("--snapshot={}", scratch("never.snapshot").to_str().unwrap());
    let again = [&fits[..], &["--snapshot-after=900", &into_new]].concat();
    refused(&good, &again, "--snapshot-after wants to stop after 900");
    for (option, why) in [
        (
            "--serial-input=x",
            "--serial-input: that arrived when the run began",
        ),
        (
            "--network-replay=x",
            "the snapshot has what is left of its recording",
        ),
        (
            "--other-machine=x",
            "a snapshot cannot hold the other machine",
        ),
        (
            "--network-record=x",
            "a snapshot cannot hold the other machine",
        ),
        (
            "--snapshot=x",
            "--snapshot and --snapshot-after belong together",
        ),
        (
            "--snapshot-after=5",
            "--snapshot and --snapshot-after belong together",
        ),
        ("--snapshot-after=x", "--snapshot-after wants an integer"),
    ] {
        refused(&good, &[&fits[..], &[option]].concat(), why);
    }
    for (more, why) in [
        (
            ["--other-machine=x", &into],
            "a snapshot cannot hold the other machine",
        ),
        (
            ["--save=x", &into],
            "--save: a run that stops for --snapshot has not ended",
        ),
        (
            ["--board=netboard-lab-v0", &into],
            "netboard-lab-v0 has no snapshots",
        ),
    ] {
        let (code, out, err) = save(&more);
        assert!(code == 2 && out.is_empty() && err.contains(why), "{err}");
    }
    let (code, _, err) = save(&[&into, &disk, input]);
    assert!(
        code == 2 && err.contains("exists"),
        "an old snapshot stays: {err}"
    );
    assert!(std::fs::read(&path).unwrap() == good);

    // As it is it goes on, and one without a disk takes none.
    let (code, out, err) = go_on(&good, &fits);
    assert_eq!((code, out.as_str()), (0, "a"), "{err}");
    std::fs::write(&image, a_disk()).unwrap();
    let bare = snapshot("unfit-bare");
    let into_bare = format!("--snapshot={}", bare.to_str().unwrap());
    assert_eq!(save(&[&into_bare, input]).0, 0);
    let bare = std::fs::read(&bare).unwrap();
    refused(&bare, &fits, "its run began without a disk");
}

/// A run that ends first leaves no snapshot, and says so.
#[test]
fn a_run_that_ends_first_leaves_no_snapshot() {
    let path = snapshot("ends-first");
    let into = format!("--snapshot={}", path.to_str().unwrap());
    let options = ["--serial-input=!", "--snapshot-after=90000", &into];
    let (code, out, err) = second("ends-first.elf", &AGAIN, &options);
    assert_eq!((code, out.as_str()), (0, "!"), "{err}");
    assert!(err.contains("no snapshot: the run ended first"), "{err}");
    assert!(!path.exists());
    // So does one whose budget is spent first.
    let options = ["--steps=1000", "--snapshot-after=90000", &into];
    let (code, _, err) = second("ends-first.elf", &AGAIN, &options);
    assert!(
        code == 3 && err.contains("still running after 1000 steps"),
        "{err}"
    );
    assert!(
        err.contains("no snapshot: the run ended first") && !path.exists(),
        "{err}"
    );
}

//! A session's own arms: stepped in any chunks it hands out the lines one whole observed run writes,
//! it stops at its limit, and an ELF session runs a guest's image as the guest's session does.

use super::*;
use crate::events::{render, run_guest_observed};
use crate::guests_rv64gc::GUESTS;
use crate::run_rv64gc::guest;

/// A one-segment ELF64 RISC-V executable carrying `image` at `entry` (the CLI tests' builder).
fn elf(image: &[u8], entry: u64) -> Vec<u8> {
    let mut bytes = vec![0; 120];
    bytes[..7].copy_from_slice(b"\x7fELF\x02\x01\x01");
    for (offset, value) in [(16, 2u16), (18, 243), (52, 64), (54, 56), (56, 1)] {
        bytes[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
    }
    bytes[20..24].copy_from_slice(&1u32.to_le_bytes());
    for (offset, value) in [
        (24, entry),
        (32, 64),
        (72, 120),
        (80, entry),
        (88, entry),
        (96, image.len() as u64),
        (104, image.len() as u64),
        (112, 2),
    ] {
        bytes[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
    }
    bytes[64..68].copy_from_slice(&1u32.to_le_bytes());
    bytes[68..72].copy_from_slice(&7u32.to_le_bytes());
    bytes.extend_from_slice(image);
    bytes
}

/// The session's whole stream, stepped `chunk` steps a call until it hands out nothing.
fn stepped(session: &mut Session, chunk: usize) -> String {
    let mut out = session.header();
    out.push('\n');
    loop {
        let lines = session.step(chunk);
        if lines.is_empty() {
            return out;
        }
        out.push_str(&lines);
    }
}

#[test]
fn a_session_in_any_chunks_is_the_whole_observed_run() {
    for g in GUESTS {
        let (_, events) = run_guest_observed(g);
        let whole = render(PROFILE, g.name, &guest_regions(g), &events);
        for chunk in [1, 7, usize::MAX] {
            let mut session = Session::guest(g);
            assert_eq!(
                stepped(&mut session, chunk),
                whole,
                "{} in chunks of {chunk}",
                g.name
            );
            assert!(session.over, "{} over", g.name);
            assert_eq!(session.done, g.executed_steps, "{} ran its count", g.name);
        }
    }
}

#[test]
fn a_session_stops_at_its_limit_and_says_so() {
    let g = guest("sv39-straddle");
    let mut session = Session::guest(g);
    assert!(session
        .registers()
        .contains("\"steps\":0,\"of\":52,\"over\":false"));
    assert!(!session.step(51).is_empty());
    assert!(session
        .registers()
        .contains("\"steps\":51,\"of\":52,\"over\":false"));
    let last = session.step(1000);
    assert_eq!(
        last.lines()
            .filter(|l| l.contains("\"event\":\"retire\""))
            .count(),
        1
    );
    assert!(session
        .registers()
        .contains("\"steps\":52,\"of\":52,\"over\":true"));
    assert_eq!(session.step(1), "");
    assert_eq!(session.step(0), "");
}

#[test]
fn an_elf_session_runs_a_guests_image_as_the_guests_session_does() {
    // A guest with no fault injection that crosses nothing outside its 64 KiB runs the same in the
    // ELF's 16 MiB laboratory: every line after the header is equal.
    let mut compared = 0;
    for g in GUESTS
        .iter()
        .filter(|g| g.refusals.is_empty() && g.entry == ELF_BASE)
    {
        let (_, events) = run_guest_observed(g);
        let regions = guest_regions(g);
        if events
            .iter()
            .any(|e| events::line(e, &regions).contains("\"to\":\"unmapped\""))
        {
            continue;
        }
        let mut by_guest = Session::guest(g);
        let mut by_elf = Session::elf(g.name, &elf(g.image, g.entry)).unwrap();
        let mut steps = 0;
        while steps < g.executed_steps {
            let n = 13.min(g.executed_steps - steps);
            assert_eq!(
                by_elf.step(n),
                by_guest.step(n),
                "{} at step {steps}",
                g.name
            );
            steps += n;
        }
        compared += 1;
    }
    // 188 of the 210: of the other 22, 6 inject a fault and 16 reach outside their 64 KiB (LB-0007).
    assert_eq!(compared, 188, "guests compared");
    let header = Session::elf("a.elf", &elf(&[0x13, 0, 0, 0], ELF_BASE))
        .unwrap()
        .header();
    assert_eq!(
        header,
        "{\"format\":\"semulith-events-v1\",\"profile\":\"rv64gc-lab-v0\",\"guest\":\"a.elf\",\"participants\":[\"hart\",\"memory\",\"unmapped\"],\"regions\":[{\"name\":\"memory\",\"base\":\"0x0000000080000000\",\"size\":\"0x0000000001000000\"}]}"
    );
}

#[test]
fn an_elf_session_refuses_what_it_cannot_place_naming_why() {
    let Err(why) = Session::elf("short.elf", b"\x7fELF") else {
        panic!("a truncated image is refused");
    };
    assert!(why.starts_with("short.elf: refused — "), "{why}");
    let Err(why) = Session::elf(
        "high.elf",
        &elf(&[0x13, 0, 0, 0], ELF_BASE + ELF_REGION_BYTES),
    ) else {
        panic!("a segment past the laboratory is refused");
    };
    assert!(
        why.contains("lies outside the laboratory [0x0000000080000000, 0x0000000081000000)"),
        "{why}"
    );
    let Err(why) = Session::elf("low.elf", &elf(&[0x13, 0, 0, 0], 0x1000)) else {
        panic!("a segment below the laboratory is refused");
    };
    assert!(
        why.starts_with("low.elf: segment at 0x0000000000001000"),
        "{why}"
    );
}

#[test]
fn an_elf_session_runs_to_its_budget() {
    // `j .` (0x0000006f) at the entry loops forever: the session runs until its limit.
    let mut session = Session::elf("loop.elf", &elf(&[0x6f, 0, 0, 0], ELF_BASE)).unwrap();
    let lines = session.step(1000);
    assert_eq!(
        lines
            .lines()
            .filter(|l| l.contains("\"event\":\"retire\""))
            .count(),
        1000
    );
    assert!(session
        .registers()
        .contains(&format!("\"steps\":1000,\"of\":{ELF_STEPS},\"over\":false")));
    session.done = ELF_STEPS - 1;
    assert!(!session.step(5).is_empty());
    assert!(session.registers().contains("\"over\":true"));
    assert_eq!(session.step(5), "");
}

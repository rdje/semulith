//! The stream read back: refusals by line, the cause table, the summary of a reviewed guest's stream,
//! and a Chrome trace that parses and puts every event on a named track.

use super::*;
use crate::events::{guest_regions, render, run_guest_observed};
use crate::run_rv64gc::guest;

fn stream_of(name: &str) -> String {
    let g = guest(name);
    let (_, events) = run_guest_observed(g);
    render("rv64gc-lab-v0", g.name, &guest_regions(g), &events)
}

#[test]
fn anything_but_a_stream_refuses_by_line() {
    assert_eq!(read("").err().unwrap(), "the stream is empty");
    assert!(read("{\"format\":\"other\"}\n")
        .err()
        .unwrap()
        .starts_with("line 1: not a"));
    let header = stream_of("smoke-trap").lines().next().unwrap().to_owned();
    assert!(read(&format!("{header}\nnot json\n"))
        .err()
        .unwrap()
        .starts_with("line 2:"));
    assert_eq!(
        read(&format!("{header}\n{{\"event\":\"retire\"}}\n"))
            .err()
            .unwrap(),
        "line 2: an event wants a step and an event name"
    );
    assert_eq!(
        summary(&format!(
            "{header}\n{{\"step\":0,\"event\":\"teleport\"}}\n"
        ))
        .err()
        .unwrap(),
        "step 0: an unknown event `teleport`"
    );
}

#[test]
fn causes_are_named_as_the_specification_names_them() {
    assert_eq!(cause_name("0x0000000000000009"), "ecall from S");
    assert_eq!(cause_name("0x000000000000000d"), "load page fault");
    assert_eq!(cause_name("0x8000000000000007"), "machine timer interrupt");
    assert_eq!(cause_name("0x000000000000000a"), "?");
    assert_eq!(cause_name("nonsense"), "?");
}

/// `sv39-straddle`'s summary, read against its stream (reviewed at slice b): 104 parcel fetches,
/// the guest's 4 page-table stores, 6 walk reads; 52 steps; its mret into S and its ecall to M.
#[test]
fn a_reviewed_guests_summary() {
    assert_eq!(
        summary(&stream_of("sv39-straddle")).unwrap(),
        SV39_STRADDLE_SUMMARY
    );
}

const SV39_STRADDLE_SUMMARY: &str = concat!(
    "semulith-events-v1: rv64gc-lab-v0, guest sv39-straddle, 52 step(s) retired\n",
    "who talked to whom (from -> to: kind count, steps first..last):\n",
    "  hart -> memory: fetch-parcel 104 (0..51)\n",
    "  hart -> memory: store 4 (8..29)\n",
    "  hart -> memory: walk 6 (44..44)\n",
    "steps retired in each mode: M 49 S 3\n",
    "the hart's own events (count, steps first..last):\n",
    "  trap S->M 0x0000000000000009 (ecall from S): 1 (46..46)\n",
    "  xret M->S: 1 (43..43)\n",
);

#[test]
fn the_chrome_trace_parses_and_puts_every_event_on_a_named_track() {
    for name in ["sv39-straddle", "svade-forms", "w-timer"] {
        let stream = stream_of(name);
        let trace = json::parse(&chrome_trace(&stream).unwrap()).unwrap();
        let items = trace.get("traceEvents").and_then(Json::as_arr).unwrap();
        let named: Vec<i128> = items
            .iter()
            .filter(|i| i.get("ph").and_then(Json::as_str) == Some("M"))
            .filter_map(|i| match i.get("tid") {
                Some(Json::Int(t)) => Some(*t),
                _ => None,
            })
            .collect();
        assert_eq!(
            named,
            [1, 2, 3, 4],
            "{name}: the mode, the hart's events, memory, unmapped"
        );
        for item in items {
            assert!(
                matches!(item.get("tid"), Some(Json::Int(t)) if named.contains(t)),
                "{name}: an event on an unnamed track: {item:?}"
            );
        }
        let events = stream.lines().count() - 1;
        let retires = stream
            .lines()
            .filter(|l| l.contains("\"event\":\"retire\""))
            .count();
        let instants = items
            .iter()
            .filter(|i| i.get("ph").and_then(Json::as_str) == Some("i"))
            .count();
        assert_eq!(
            instants,
            events - retires,
            "{name}: every crossing and hart event is one instant"
        );
        let slices: i128 = items
            .iter()
            .filter(|i| i.get("ph").and_then(Json::as_str) == Some("X"))
            .map(|i| match i.get("dur") {
                Some(Json::Int(d)) => *d,
                _ => 0,
            })
            .sum();
        assert_eq!(
            slices, retires as i128,
            "{name}: the mode slices cover every retired step once"
        );
    }
}

//! The event stream's own arms: each request kind and answer maps to its crossing, the lines
//! are the fixed-order JSON the header promises, and the observer forwards every request
//! untouched (the corpus-wide equality of observed and unobserved traces is `run_rv64gc`'s).

use super::*;
use crate::fixtures::FlatMemory;
use crate::guests_rv64gc::GUESTS;
use crate::run_rv64gc::{guest, run_guest, Watched};
use semulith_core::env::ContractViolation;
use semulith_core::env::Environment;

const BASE: u64 = 0x8000_0000;
const MEMORY: Region = Region {
    name: "memory",
    base: BASE,
    size: 0x1000,
};

/// The address a request names, read off the request itself.
fn request_addr(request: Request) -> u64 {
    match request {
        Request::Fetch { addr }
        | Request::FetchParcel { addr }
        | Request::Load { addr, .. }
        | Request::AtomicLoad { addr, .. }
        | Request::LoadReserved { addr, .. }
        | Request::Store { addr, .. }
        | Request::StorePermission { addr, .. }
        | Request::WalkAccess { addr } => addr,
    }
}

#[test]
fn each_request_kind_maps_to_its_crossing() {
    let cases = [
        (
            Request::Fetch { addr: BASE },
            Ok(Response::Fetch(0x0000_0013)),
            Kind::Fetch,
            32,
            None,
            Answer::Value(0x13),
        ),
        (
            Request::FetchParcel { addr: BASE + 2 },
            Ok(Response::FetchParcel(0x4501)),
            Kind::FetchParcel,
            16,
            None,
            Answer::Value(0x4501),
        ),
        (
            Request::Load {
                width: AccessWidth::H,
                addr: BASE + 8,
            },
            Ok(Response::Load(0xbeef)),
            Kind::Load,
            16,
            None,
            Answer::Value(0xbeef),
        ),
        (
            Request::AtomicLoad {
                width: AccessWidth::D,
                addr: BASE + 16,
            },
            Ok(Response::Load(7)),
            Kind::AtomicLoad,
            64,
            None,
            Answer::Value(7),
        ),
        (
            Request::LoadReserved {
                width: AccessWidth::W,
                addr: BASE + 20,
            },
            Ok(Response::Load(9)),
            Kind::LoadReserved,
            32,
            None,
            Answer::Value(9),
        ),
        (
            Request::Store {
                width: AccessWidth::B,
                addr: BASE + 1,
                data: 0x1ff,
            },
            Ok(Response::StoreDone),
            Kind::Store,
            8,
            Some(0xff),
            Answer::Done,
        ),
        (
            Request::Store {
                width: AccessWidth::D,
                addr: BASE + 24,
                data: u64::MAX,
            },
            Ok(Response::StoreDone),
            Kind::Store,
            64,
            Some(u64::MAX),
            Answer::Done,
        ),
        (
            Request::StorePermission {
                width: AccessWidth::W,
                addr: BASE + 32,
            },
            Ok(Response::StorePermitted),
            Kind::StorePermission,
            32,
            None,
            Answer::Permitted,
        ),
        (
            Request::WalkAccess { addr: BASE + 40 },
            Ok(Response::WalkAccess(0xcf)),
            Kind::Walk,
            64,
            None,
            Answer::Value(0xcf),
        ),
        (
            Request::Load {
                width: AccessWidth::W,
                addr: 0x10,
            },
            Err(BoundaryError::Target(Failure::AccessFault)),
            Kind::Load,
            32,
            None,
            Answer::AccessFault,
        ),
        (
            Request::Load {
                width: AccessWidth::W,
                addr: BASE + 1,
            },
            Err(BoundaryError::Target(Failure::Misaligned)),
            Kind::Load,
            32,
            None,
            Answer::Misaligned,
        ),
        (
            Request::Fetch { addr: BASE },
            Err(BoundaryError::Violation(ContractViolation::ScriptExhausted)),
            Kind::Fetch,
            32,
            None,
            Answer::Violation,
        ),
    ];
    for (request, response, kind, bits, data, answer) in cases {
        let got = crossing(5, request, &response);
        assert_eq!(
            got,
            Crossing {
                step: 5,
                kind,
                addr: request_addr(request),
                bits,
                data,
                answer
            },
            "{request:?}"
        );
    }
}

#[test]
fn the_header_names_the_format_the_participants_and_the_region_map() {
    assert_eq!(
        header("rv64gc-lab-v0", "guest \"a\".elf", &[MEMORY]),
        "{\"format\":\"semulith-events-v1\",\"profile\":\"rv64gc-lab-v0\",\"guest\":\"guest \\\"a\\\".elf\",\
         \"participants\":[\"hart\",\"memory\",\"unmapped\"],\
         \"regions\":[{\"name\":\"memory\",\"base\":\"0x0000000080000000\",\"size\":\"0x0000000000001000\"}]}"
    );
}

#[test]
fn each_event_is_one_fixed_order_line() {
    let regions = [MEMORY];
    let load = Event::Crossing(crossing(
        3,
        Request::Load {
            width: AccessWidth::D,
            addr: BASE + 8,
        },
        &Ok(Response::Load(42)),
    ));
    assert_eq!(
        line(&load, &regions),
        "{\"step\":3,\"event\":\"crossing\",\"kind\":\"load\",\"from\":\"hart\",\"to\":\"memory\",\
         \"addr\":\"0x0000000080000008\",\"bits\":64,\"answer\":\"value\",\"value\":\"0x000000000000002a\"}"
    );
    let store = Event::Crossing(crossing(
        4,
        Request::Store {
            width: AccessWidth::B,
            addr: BASE,
            data: 0x1ff,
        },
        &Ok(Response::StoreDone),
    ));
    assert_eq!(
        line(&store, &regions),
        "{\"step\":4,\"event\":\"crossing\",\"kind\":\"store\",\"from\":\"hart\",\"to\":\"memory\",\
         \"addr\":\"0x0000000080000000\",\"bits\":8,\"data\":\"0x00000000000000ff\",\"answer\":\"done\"}"
    );
    let fault = Event::Crossing(crossing(
        5,
        Request::Load {
            width: AccessWidth::W,
            addr: 0x10,
        },
        &Err(Failure::AccessFault.into()),
    ));
    assert_eq!(
        line(&fault, &regions),
        "{\"step\":5,\"event\":\"crossing\",\"kind\":\"load\",\"from\":\"hart\",\"to\":\"unmapped\",\
         \"addr\":\"0x0000000000000010\",\"bits\":32,\"answer\":\"access-fault\"}"
    );
    let retire = Event::Retire {
        step: 6,
        pc: BASE + 4,
        mode: PrivilegeMode::S,
        writes: vec![(5, 1), (10, u64::MAX)],
    };
    assert_eq!(
        line(&retire, &regions),
        "{\"step\":6,\"event\":\"retire\",\"pc\":\"0x0000000080000004\",\"mode\":\"S\",\"writes\":[\
         {\"reg\":\"x5\",\"value\":\"0x0000000000000001\"},{\"reg\":\"x10\",\"value\":\"0xffffffffffffffff\"}]}"
    );
    let failed = Event::Failed {
        step: 7,
        error: "Missing(\"x\")".to_owned(),
    };
    assert_eq!(
        line(&failed, &regions),
        "{\"step\":7,\"event\":\"failed\",\"error\":\"Missing(\\\"x\\\")\"}"
    );
}

#[test]
fn the_observer_forwards_every_request_untouched_and_records_it() {
    let image = [0x13, 0x00, 0x00, 0x00, 0xef, 0xbe, 0xad, 0xde];
    let mut plain = FlatMemory::with_fetch_align(BASE, 0x1000, 2);
    plain.load_image(0, &image);
    let mut observed = FlatMemory::with_fetch_align(BASE, 0x1000, 2);
    observed.load_image(0, &image);
    let requests = [
        Request::Fetch { addr: BASE },
        Request::Load {
            width: AccessWidth::W,
            addr: BASE + 4,
        },
        Request::Store {
            width: AccessWidth::H,
            addr: BASE + 8,
            data: 0x1234_5678,
        },
        Request::Load {
            width: AccessWidth::H,
            addr: BASE + 8,
        },
        Request::Load {
            width: AccessWidth::W,
            addr: BASE + 2,
        },
        Request::Load {
            width: AccessWidth::D,
            addr: 0,
        },
        Request::WalkAccess { addr: BASE },
    ];
    let mut events = Vec::new();
    for (step, request) in requests.into_iter().enumerate() {
        let want = plain.request(request);
        let got = Watched::new(&mut observed, step as u64, &mut events).request(request);
        assert_eq!(got, want, "{request:?}");
    }
    assert_eq!(events.len(), requests.len());
    let answers: Vec<&str> = events
        .iter()
        .map(|event| match event {
            Event::Crossing(c) => c.answer.name(),
            other => panic!("not a crossing: {other:?}"),
        })
        .collect();
    assert_eq!(
        answers,
        [
            "value",
            "value",
            "done",
            "value",
            "misaligned",
            "access-fault",
            "value"
        ]
    );
}

#[test]
fn the_stream_is_the_header_then_one_line_per_event() {
    let events = [
        Event::Crossing(crossing(
            0,
            Request::Fetch { addr: BASE },
            &Ok(Response::Fetch(0x13)),
        )),
        Event::Retire {
            step: 0,
            pc: BASE,
            mode: PrivilegeMode::M,
            writes: Vec::new(),
        },
    ];
    let stream = render("rv64gc-lab-v0", "g", &[MEMORY], &events);
    let lines: Vec<&str> = stream.lines().collect();
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[0], header("rv64gc-lab-v0", "g", &[MEMORY]));
    assert!(lines[2].ends_with("\"mode\":\"M\",\"writes\":[]}"));
    assert!(stream.ends_with('\n'));
    assert_eq!(stream, render("rv64gc-lab-v0", "g", &[MEMORY], &events));
}

/// `LAB-BENCH.2` a: observing a run changes nothing it does. Over the whole corpus, the observed
/// run's trace equals the unobserved one, its fetch crossings are the fetch witness's own count
/// (an independent tally), and it retires exactly the trace's steps.
#[test]
fn every_observed_run_equals_the_unobserved_one() {
    for g in GUESTS {
        let (plain, _) = run_guest(g);
        let (observed, events) = run_guest_observed(g);
        assert_eq!(observed, plain, "{}", g.name);
        let fetches = events
            .iter()
            .filter(|e| matches!(e, Event::Crossing(c) if matches!(c.kind, Kind::Fetch | Kind::FetchParcel)))
            .count() as u64;
        assert_eq!(fetches, plain.fetches, "{}", g.name);
        let retired = events
            .iter()
            .filter(|e| matches!(e, Event::Retire { .. }))
            .count();
        assert_eq!(retired, plain.steps.len(), "{}", g.name);
    }
}

/// `LAB-BENCH.2` a: one small guest's stream, reviewed by hand when the stream was built: its
/// kinds counted, its first lines spelled out, and the whole stream pinned by its digest.
#[test]
fn a_small_guests_stream_is_its_reviewed_bytes() {
    let g = guest(STREAM_GUEST);
    let (_, events) = run_guest_observed(g);
    let stream = render("rv64gc-lab-v0", g.name, &guest_regions(g), &events);
    let lines: Vec<&str> = stream.lines().collect();
    assert_eq!(&lines[..STREAM_HEAD.len()], STREAM_HEAD);
    let count = |kind: &str| {
        lines
            .iter()
            .filter(|l| l.contains(&format!("\"kind\":\"{kind}\"")))
            .count()
    };
    assert_eq!(
        STREAM_KINDS.map(|(kind, _)| (kind, count(kind))),
        STREAM_KINDS
    );
    assert_eq!(crate::sha256::sha256_hex(stream.as_bytes()), STREAM_SHA256);
}

const STREAM_GUEST: &str = "sv39-straddle";
/// The header and the first step, reviewed: two parcel fetches of the `auipc`, then its retirement.
const STREAM_HEAD: &[&str] = &[
    "{\"format\":\"semulith-events-v1\",\"profile\":\"rv64gc-lab-v0\",\"guest\":\"sv39-straddle\",\"participants\":[\"hart\",\"memory\",\"unmapped\"],\"regions\":[{\"name\":\"memory\",\"base\":\"0x0000000080000000\",\"size\":\"0x0000000000010000\"}]}",
    "{\"step\":0,\"event\":\"crossing\",\"kind\":\"fetch-parcel\",\"from\":\"hart\",\"to\":\"memory\",\"addr\":\"0x0000000080000000\",\"bits\":16,\"answer\":\"value\",\"value\":\"0x0000000000000097\"}",
    "{\"step\":0,\"event\":\"crossing\",\"kind\":\"fetch-parcel\",\"from\":\"hart\",\"to\":\"memory\",\"addr\":\"0x0000000080000002\",\"bits\":16,\"answer\":\"value\",\"value\":\"0x0000000000000000\"}",
    "{\"step\":0,\"event\":\"retire\",\"pc\":\"0x0000000080000000\",\"mode\":\"M\",\"writes\":[{\"reg\":\"x1\",\"value\":\"0x0000000080000000\"}]}",
];
/// Each kind's count in the stream: a C-enabled fetch is parcels only.
const STREAM_KINDS: [(&str, usize); 7] = [
    ("fetch", 0),
    ("fetch-parcel", 104),
    ("load", 0),
    ("atomic-load", 0),
    ("store", 4),
    ("store-permission", 0),
    ("walk", 6),
];
/// The whole stream (169 lines): the guest's four page-table stores, the `mret` into S at the straddling
/// instruction (step 43), its two three-level walks reading exactly the entries the guest stored, and
/// the `ecall` from S trapping to M at the handler the guest set (step 46).
const STREAM_SHA256: &str = "dd10b10a3d7c4b510f265b6507d445f172b93217de82b1ff908cfe1f2a2229ca";

#[test]
fn each_hart_event_is_one_fixed_order_line() {
    use semulith_core::exec_rv64gc::HartEvent;
    let regions = [MEMORY];
    let hart = |event| line(&Event::Hart { step: 9, event }, &regions);
    assert_eq!(
        hart(HartEvent::Trap {
            cause: 8,
            tval: 0,
            epc: BASE + 4,
            from: PrivilegeMode::U,
            to: PrivilegeMode::S,
            handler: BASE + 0x100,
        }),
        "{\"step\":9,\"event\":\"trap\",\"cause\":\"0x0000000000000008\",\"tval\":\"0x0000000000000000\",\
         \"epc\":\"0x0000000080000004\",\"from\":\"U\",\"to\":\"S\",\"handler\":\"0x0000000080000100\"}"
    );
    assert_eq!(
        hart(HartEvent::Interrupt {
            cause: (1 << 63) | 7,
            epc: BASE,
            from: PrivilegeMode::S,
            to: PrivilegeMode::M,
            handler: BASE + 0x200,
        }),
        "{\"step\":9,\"event\":\"interrupt\",\"cause\":\"0x8000000000000007\",\"epc\":\"0x0000000080000000\",\
         \"from\":\"S\",\"to\":\"M\",\"handler\":\"0x0000000080000200\"}"
    );
    assert_eq!(
        hart(HartEvent::Xret {
            from: PrivilegeMode::M,
            to: PrivilegeMode::U,
            target: BASE + 8,
        }),
        "{\"step\":9,\"event\":\"xret\",\"from\":\"M\",\"to\":\"U\",\"target\":\"0x0000000080000008\"}"
    );
    assert_eq!(
        hart(HartEvent::Wait { pc: BASE + 12 }),
        "{\"step\":9,\"event\":\"wait\",\"pc\":\"0x000000008000000c\"}"
    );
    assert_eq!(hart(HartEvent::Wake), "{\"step\":9,\"event\":\"wake\"}");
}

/// `LAB-BENCH.2` b: the hart's events agree with the trace they came from. A step's last
/// transfer (trap, interrupt or xRET) entered the mode its retirement records, and the next
/// step starts where the transfer went; every kind occurs somewhere in the corpus.
#[test]
fn every_hart_event_agrees_with_the_trace() {
    use semulith_core::exec_rv64gc::HartEvent;
    let mut kinds = [0usize; 5];
    for g in GUESTS {
        let (trace, events) = run_guest_observed(g);
        let mut last: Option<(u64, PrivilegeMode, u64)> = None; // (step, entered mode, next pc)
        for event in &events {
            match event {
                Event::Hart { step, event } => {
                    let transfer = match *event {
                        HartEvent::Trap { to, handler, .. } => {
                            kinds[0] += 1;
                            Some((to, handler))
                        }
                        HartEvent::Interrupt { to, handler, .. } => {
                            kinds[1] += 1;
                            Some((to, handler))
                        }
                        HartEvent::Xret { to, target, .. } => {
                            kinds[2] += 1;
                            Some((to, target))
                        }
                        HartEvent::Wait { .. } => {
                            kinds[3] += 1;
                            None
                        }
                        HartEvent::Wake => {
                            kinds[4] += 1;
                            None
                        }
                    };
                    if let Some((to, next)) = transfer {
                        last = Some((*step, to, next));
                    }
                }
                Event::Retire { step, mode, .. } => {
                    if let Some((at, to, _)) = last {
                        if at == *step {
                            assert_eq!(
                                *mode, to,
                                "{}: step {step} retired in another mode",
                                g.name
                            );
                        }
                    }
                }
                _ => {}
            }
            if let (Some((at, _, next)), Event::Retire { step, pc, .. }) = (last, event) {
                if *step == at + 1 {
                    assert_eq!(
                        *pc, next,
                        "{}: step {step} does not start where step {at} went",
                        g.name
                    );
                    last = None;
                }
            }
        }
        assert_eq!(
            events
                .iter()
                .filter(|e| matches!(e, Event::Retire { .. }))
                .count(),
            trace.steps.len(),
            "{}",
            g.name
        );
    }
    eprintln!(
        "hart events over the corpus: trap {}, interrupt {}, xret {}, wait {}, wake {}",
        kinds[0], kinds[1], kinds[2], kinds[3], kinds[4]
    );
    assert!(
        kinds.iter().all(|&n| n > 0),
        "a kind never occurs: {kinds:?}"
    );
}

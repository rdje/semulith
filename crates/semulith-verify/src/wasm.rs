//! The browser bench's wasm exports — `LAB-BENCH.1`. Std-only `extern "C"` surface: the page
//! (`bench/index.html`) imports the module this file compiles into and calls these five
//! functions; there is no wasm-bindgen and no foreign dependency (RUST-01). The engine behind
//! every export is the same `run`/`mutate` code the commit gate tests — the bench re-implements
//! nothing.
//!
//! Their string results are NUL-terminated and leaked: the bench page lives for one browser session
//! and calls each function a handful of times, so a free protocol would be ceremony without a
//! beneficiary.
//!
//! - `bench_guest_count() -> usize` — how many tracked guests exist.
//! - `bench_guest_name(i) -> *const c_char` — the guest's name (NUL-terminated).
//! - `bench_mutation_count() -> usize` — how many named models exist (see `mutate::MUTATIONS`).
//! - `bench_mutation_name(i) -> *const c_char` — the mutation's name.
//! - `bench_mutation_story(i) -> *const c_char` — the mutation's one-line story for the page.
//! - `bench_run_guest(guest, mutation) -> *mut c_char` — `report::to_json` of the run, or a
//!   JSON `{"error": …}` object naming the reason a run could not be judged.
//!
//! The runtime view (`LAB-BENCH.2` d, `bench/runtime.html`) steps one rv64gc program in a
//! [`Session`] the page drives, and reads back exactly the `semulith-events-v1` lines
//! `semulith run --events` writes for it. Its string results are not leaked: each is the page's one
//! reply buffer, valid until the next `bench_gc_*` call, which the page reads at once (a session is
//! stepped thousands of times).
//!
//! - `bench_gc_guest_count() -> usize` / `bench_gc_guest_name(i) -> *const c_char`.
//! - `bench_gc_open(i) -> *const c_char` — a cold session at tracked guest `i`'s entry; its stream's
//!   header line.
//! - `bench_gc_input(len) -> *mut u8` — the input buffer, `len` bytes, for the page to fill with a
//!   name's UTF-8 bytes followed by an ELF's bytes.
//! - `bench_gc_open_elf(name_len) -> *const c_char` — a cold session at that ELF's entry
//!   ([`crate::session::Session::elf`]); its header line, or `{"error":…}` naming why it was refused.
//! - `bench_gc_step(n) -> *const c_char` — up to `n` more steps, never past the session's limit:
//!   their event lines, newline-terminated; empty once the run is over.
//! - `bench_gc_registers() -> *const c_char` — `{"pc":…,"mode":…,"steps":…,"of":…,"over":…,"x":[…32]}`.
//! - `bench_gc_cause_name(cause) -> *const c_char` — an xcause value's name, as `semulith events summary`
//!   names it ([`crate::events::summary::cause_name`]).

use std::cell::RefCell;
use std::os::raw::c_char;

use crate::guests::GUESTS;
use crate::guests_rv64gc::GUESTS as GC_GUESTS;
use crate::mutate::MUTATIONS;
use crate::report;
use crate::session::Session;

/// Leak a NUL-terminated copy of `s` — see the module docs for why leaking is right here.
fn leaked_cstr(s: &str) -> *mut c_char {
    let mut bytes = s.as_bytes().to_vec();
    bytes.push(0);
    let leaked: &'static mut [u8] = Box::leak(bytes.into_boxed_slice());
    leaked.as_mut_ptr().cast::<c_char>()
}

#[no_mangle]
pub extern "C" fn bench_guest_count() -> usize {
    GUESTS.len()
}

#[no_mangle]
pub extern "C" fn bench_guest_name(index: usize) -> *const c_char {
    match GUESTS.get(index) {
        Some(guest) => leaked_cstr(guest.name),
        None => std::ptr::null(),
    }
}

#[no_mangle]
pub extern "C" fn bench_mutation_count() -> usize {
    MUTATIONS.len()
}

#[no_mangle]
pub extern "C" fn bench_mutation_name(index: usize) -> *const c_char {
    match MUTATIONS.get(index) {
        Some((name, _)) => leaked_cstr(name),
        None => std::ptr::null(),
    }
}

#[no_mangle]
pub extern "C" fn bench_mutation_story(index: usize) -> *const c_char {
    match MUTATIONS.get(index) {
        Some((_, story)) => leaked_cstr(story),
        None => std::ptr::null(),
    }
}

#[no_mangle]
pub extern "C" fn bench_run_guest(guest: usize, mutation: usize) -> *mut c_char {
    let json = match (GUESTS.get(guest), MUTATIONS.get(mutation)) {
        (Some(g), Some((m, _))) => match report::run_guest(g.name, m) {
            Ok(run) => report::to_json(&run),
            Err(why) => format!("{{\"error\":\"{why}\"}}"),
        },
        _ => "{\"error\":\"unknown guest or mutation index\"}".to_string(),
    };
    leaked_cstr(&json)
}

thread_local! {
    /// The page's one stepping session.
    static SESSION: RefCell<Option<Session>> = const { RefCell::new(None) };
    /// The last `bench_gc_*` string result, NUL-terminated.
    static REPLY: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    /// The bytes the page hands in: a name, then an ELF.
    static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// `s`, NUL-terminated, in the reply buffer: valid until the next `bench_gc_*` call.
fn reply(s: &str) -> *const c_char {
    REPLY.with(|buffer| {
        let mut buffer = buffer.borrow_mut();
        buffer.clear();
        buffer.extend_from_slice(s.as_bytes());
        buffer.push(0);
        buffer.as_ptr().cast::<c_char>()
    })
}

/// `f` over the open session, or `none` when the page has opened none.
fn with_session(f: impl FnOnce(&mut Session) -> String, none: &str) -> *const c_char {
    let out = SESSION.with(|session| session.borrow_mut().as_mut().map(f));
    reply(out.as_deref().unwrap_or(none))
}

#[no_mangle]
pub extern "C" fn bench_gc_guest_count() -> usize {
    GC_GUESTS.len()
}

#[no_mangle]
pub extern "C" fn bench_gc_guest_name(index: usize) -> *const c_char {
    match GC_GUESTS.get(index) {
        Some(guest) => reply(guest.name),
        None => std::ptr::null(),
    }
}

#[no_mangle]
pub extern "C" fn bench_gc_open(index: usize) -> *const c_char {
    let Some(guest) = GC_GUESTS.get(index) else {
        return reply("{\"error\":\"unknown rv64gc guest index\"}");
    };
    let session = Session::guest(guest);
    let header = session.header();
    SESSION.with(|s| *s.borrow_mut() = Some(session));
    reply(&header)
}

#[no_mangle]
pub extern "C" fn bench_gc_input(len: usize) -> *mut u8 {
    INPUT.with(|input| {
        let mut input = input.borrow_mut();
        input.clear();
        input.resize(len, 0);
        input.as_mut_ptr()
    })
}

#[no_mangle]
pub extern "C" fn bench_gc_open_elf(name_len: usize) -> *const c_char {
    let opened = INPUT.with(|input| {
        let input = std::mem::take(&mut *input.borrow_mut());
        if name_len > input.len() {
            return Err("the name is longer than the input".to_owned());
        }
        let (name, bytes) = input.split_at(name_len);
        let name = std::str::from_utf8(name).map_err(|_| "the name is not UTF-8".to_owned())?;
        Session::elf(name, bytes)
    });
    match opened {
        Ok(session) => {
            let header = session.header();
            SESSION.with(|s| *s.borrow_mut() = Some(session));
            reply(&header)
        }
        Err(why) => {
            let mut out = String::from("{\"error\":\"");
            report::push_escaped(&mut out, &why);
            out.push_str("\"}");
            reply(&out)
        }
    }
}

#[no_mangle]
pub extern "C" fn bench_gc_step(n: usize) -> *const c_char {
    with_session(|s| s.step(n), "")
}

#[no_mangle]
pub extern "C" fn bench_gc_registers() -> *const c_char {
    with_session(|s| s.registers(), "{\"error\":\"no session\"}")
}

#[no_mangle]
pub extern "C" fn bench_gc_cause_name(cause: u64) -> *const c_char {
    reply(crate::events::summary::cause_name(&format!("{cause:#x}")))
}

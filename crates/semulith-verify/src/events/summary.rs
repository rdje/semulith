//! A recorded stream read back (`LAB-BENCH.2` slice c): [`summary`] says who talked to whom, and
//! [`chrome_trace`] turns the same stream into a timeline that Perfetto (`ui.perfetto.dev`, which
//! opens the file locally) or `chrome://tracing` shows.
//!
//! Both read a `semulith-events-v1` stream as [`super::render`] writes it and refuse anything else,
//! naming the line. Both are pure: the CLI reads the file and prints what they return.

use std::collections::BTreeMap;

use super::{FORMAT, HART};
use crate::json::{self, Json};
use crate::report::push_escaped;

/// A stream read back: its header and its events, each a JSON object.
pub struct Stream {
    /// The header line.
    pub header: Json,
    /// Every event line, in order.
    pub events: Vec<Json>,
}

/// Read a stream: the first line a `semulith-events-v1` header, then one JSON object per line, each
/// with a `step` and an `event`. Blank lines are skipped; anything else refuses, naming its line.
pub fn read(text: &str) -> Result<Stream, String> {
    let mut lines = text
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty());
    let (_, first) = lines.next().ok_or("the stream is empty")?;
    let header = json::parse(first).map_err(|e| format!("line 1: {e}"))?;
    if header.get("format").and_then(Json::as_str) != Some(FORMAT) {
        return Err(format!("line 1: not a {FORMAT} header"));
    }
    let mut events = Vec::new();
    for (i, line) in lines {
        let event = json::parse(line).map_err(|e| format!("line {}: {e}", i + 1))?;
        if step_of(&event).is_none() || event.get("event").and_then(Json::as_str).is_none() {
            return Err(format!(
                "line {}: an event wants a step and an event name",
                i + 1
            ));
        }
        events.push(event);
    }
    Ok(Stream { header, events })
}

fn step_of(event: &Json) -> Option<u64> {
    match event.get("step") {
        Some(Json::Int(n)) => u64::try_from(*n).ok(),
        _ => None,
    }
}

fn text<'a>(event: &'a Json, key: &str) -> &'a str {
    event.get(key).and_then(Json::as_str).unwrap_or("")
}

/// A JSON string literal.
fn quoted(value: &str) -> String {
    let mut out = String::from("\"");
    push_escaped(&mut out, value);
    out.push('"');
    out
}

/// The name of an exception or interrupt cause (the privileged specification's xcause table), from
/// the stream's `0x`-prefixed hex; `?` for a code the table does not name.
#[must_use]
pub fn cause_name(cause: &str) -> &'static str {
    let Ok(value) = u64::from_str_radix(cause.trim_start_matches("0x"), 16) else {
        return "?";
    };
    match (value >> 63 == 1, value & !(1u64 << 63)) {
        (false, 0) => "instruction address misaligned",
        (false, 1) => "instruction access fault",
        (false, 2) => "illegal instruction",
        (false, 3) => "breakpoint",
        (false, 4) => "load address misaligned",
        (false, 5) => "load access fault",
        (false, 6) => "store/AMO address misaligned",
        (false, 7) => "store/AMO access fault",
        (false, 8) => "ecall from U",
        (false, 9) => "ecall from S",
        (false, 11) => "ecall from M",
        (false, 12) => "instruction page fault",
        (false, 13) => "load page fault",
        (false, 15) => "store/AMO page fault",
        (true, 1) => "supervisor software interrupt",
        (true, 3) => "machine software interrupt",
        (true, 5) => "supervisor timer interrupt",
        (true, 7) => "machine timer interrupt",
        (true, 9) => "supervisor external interrupt",
        (true, 11) => "machine external interrupt",
        _ => "?",
    }
}

/// One row of the summary: how many, and the first and last step.
#[derive(Default)]
struct Tally {
    count: u64,
    first: u64,
    last: u64,
}

impl Tally {
    fn add(&mut self, step: u64) {
        if self.count == 0 {
            self.first = step;
        }
        self.count += 1;
        self.last = step;
    }
}

/// The summary of a stream: who talked to whom (`from -> to: kind`, with the count and the first and
/// last step), the steps each privilege mode retired, and the hart's own events by kind, modes and
/// cause. Rows are in a fixed order, so two summaries of one stream are the same bytes.
pub fn summary(text: &str) -> Result<String, String> {
    let stream = read(text)?;
    let mut talk: BTreeMap<(String, String, String), Tally> = BTreeMap::new();
    let mut modes: BTreeMap<String, u64> = BTreeMap::new();
    let mut hart: BTreeMap<String, Tally> = BTreeMap::new();
    let mut retired = 0u64;
    let mut failed = None;
    for event in &stream.events {
        let step = step_of(event).unwrap_or(0);
        match self::text(event, "event") {
            "crossing" => talk
                .entry((
                    self::text(event, "from").to_owned(),
                    self::text(event, "to").to_owned(),
                    self::text(event, "kind").to_owned(),
                ))
                .or_default()
                .add(step),
            "retire" => {
                retired += 1;
                *modes
                    .entry(self::text(event, "mode").to_owned())
                    .or_default() += 1;
            }
            kind @ ("trap" | "interrupt") => {
                let cause = self::text(event, "cause");
                let key = format!(
                    "{kind} {}->{} {cause} ({})",
                    self::text(event, "from"),
                    self::text(event, "to"),
                    cause_name(cause)
                );
                hart.entry(key).or_default().add(step);
            }
            "xret" => hart
                .entry(format!(
                    "xret {}->{}",
                    self::text(event, "from"),
                    self::text(event, "to")
                ))
                .or_default()
                .add(step),
            kind @ ("wait" | "wake") => hart.entry(kind.to_owned()).or_default().add(step),
            "failed" => failed = Some((step, self::text(event, "error").to_owned())),
            other => return Err(format!("step {step}: an unknown event `{other}`")),
        }
    }
    let mut out = format!(
        "{FORMAT}: {}, guest {}, {retired} step(s) retired\n",
        self::text(&stream.header, "profile"),
        self::text(&stream.header, "guest")
    );
    out.push_str("who talked to whom (from -> to: kind count, steps first..last):\n");
    for ((from, to, kind), t) in &talk {
        out.push_str(&format!(
            "  {from} -> {to}: {kind} {} ({}..{})\n",
            t.count, t.first, t.last
        ));
    }
    out.push_str("steps retired in each mode:");
    for (mode, n) in &modes {
        out.push_str(&format!(" {mode} {n}"));
    }
    out.push('\n');
    out.push_str("the hart's own events (count, steps first..last):\n");
    if hart.is_empty() {
        out.push_str("  none\n");
    }
    for (key, t) in &hart {
        out.push_str(&format!("  {key}: {} ({}..{})\n", t.count, t.first, t.last));
    }
    if let Some((step, error)) = failed {
        out.push_str(&format!(
            "the run ended on a model error at step {step}: {error}\n"
        ));
    }
    Ok(out)
}

/// The track of the hart's privilege mode, and of its own events.
const MODE_TRACK: usize = 1;
const HART_TRACK: usize = 2;

/// The stream as a Chrome Trace Event Format document (its JSON object form): one track for the
/// hart's privilege mode (a slice per run of steps retired in one mode), one for its own events
/// (traps, interrupts, xRETs, waits, wakes), and one per participant the header names besides the
/// hart, where each crossing is an instant; a step is one microsecond. Nothing is fetched to view it.
pub fn chrome_trace(text: &str) -> Result<String, String> {
    let stream = read(text)?;
    let named: Vec<&str> = stream
        .header
        .get("participants")
        .and_then(Json::as_arr)
        .unwrap_or(&[])
        .iter()
        .filter_map(Json::as_str)
        .filter(|name| *name != HART)
        .collect();
    if named.is_empty() {
        return Err("line 1: the header names no participant besides the hart".to_owned());
    }
    let track = |name: &str| named.iter().position(|n| *n == name).map(|i| i + 3);
    let mut items = vec![
        meta(MODE_TRACK, "hart: privilege mode"),
        meta(HART_TRACK, "hart: traps and returns"),
    ];
    for (i, name) in named.iter().enumerate() {
        items.push(meta(i + 3, name));
    }
    let mut run: Option<(String, u64, u64)> = None; // (mode, first step, last step)
    for event in &stream.events {
        let step = step_of(event).unwrap_or(0);
        match self::text(event, "event") {
            "crossing" => {
                let to = self::text(event, "to");
                let Some(tid) = track(to) else {
                    return Err(format!(
                        "step {step}: a crossing to `{to}`, which the header does not name"
                    ));
                };
                items.push(format!(
                    "{{\"name\":{},\"ph\":\"i\",\"s\":\"t\",\"pid\":1,\"tid\":{tid},\"ts\":{step},\"args\":{{\"addr\":{},\"answer\":{}}}}}",
                    quoted(self::text(event, "kind")),
                    quoted(self::text(event, "addr")),
                    quoted(self::text(event, "answer"))
                ));
            }
            "retire" => {
                let mode = self::text(event, "mode");
                if run.as_ref().is_some_and(|(current, _, _)| current == mode) {
                    if let Some((_, _, last)) = run.as_mut() {
                        *last = step;
                    }
                } else {
                    if let Some((current, first, last)) = run.take() {
                        items.push(slice(&current, first, last));
                    }
                    run = Some((mode.to_owned(), step, step));
                }
            }
            kind @ ("trap" | "interrupt") => {
                let cause = self::text(event, "cause");
                items.push(format!(
                    "{{\"name\":{},\"ph\":\"i\",\"s\":\"t\",\"pid\":1,\"tid\":{HART_TRACK},\"ts\":{step},\"args\":{{\"from\":{},\"to\":{},\"epc\":{},\"handler\":{}}}}}",
                    quoted(&format!("{kind}: {}", cause_name(cause))),
                    quoted(self::text(event, "from")),
                    quoted(self::text(event, "to")),
                    quoted(self::text(event, "epc")),
                    quoted(self::text(event, "handler"))
                ));
            }
            "xret" => items.push(format!(
                "{{\"name\":{},\"ph\":\"i\",\"s\":\"t\",\"pid\":1,\"tid\":{HART_TRACK},\"ts\":{step},\"args\":{{\"target\":{}}}}}",
                quoted(&format!(
                    "xret {}->{}",
                    self::text(event, "from"),
                    self::text(event, "to")
                )),
                quoted(self::text(event, "target"))
            )),
            kind @ ("wait" | "wake" | "failed") => items.push(format!(
                "{{\"name\":{},\"ph\":\"i\",\"s\":\"t\",\"pid\":1,\"tid\":{HART_TRACK},\"ts\":{step}}}",
                quoted(kind)
            )),
            other => return Err(format!("step {step}: an unknown event `{other}`")),
        }
    }
    if let Some((mode, first, last)) = run {
        items.push(slice(&mode, first, last));
    }
    Ok(format!(
        "{{\"displayTimeUnit\":\"ns\",\"traceEvents\":[\n{}\n]}}\n",
        items.join(",\n")
    ))
}

/// A track's name (a metadata event).
fn meta(tid: usize, name: &str) -> String {
    format!(
        "{{\"name\":\"thread_name\",\"ph\":\"M\",\"pid\":1,\"tid\":{tid},\"args\":{{\"name\":{}}}}}",
        quoted(name)
    )
}

/// A run of steps retired in one mode, as a complete slice on the mode track.
fn slice(mode: &str, first: u64, last: u64) -> String {
    format!(
        "{{\"name\":{},\"ph\":\"X\",\"pid\":1,\"tid\":{MODE_TRACK},\"ts\":{first},\"dur\":{}}}",
        quoted(mode),
        last - first + 1
    )
}

#[cfg(test)]
mod tests;

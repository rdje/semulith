//! The timer of the book's chapter "A design beside a model" as a design: signals and registers, one step at each rising edge.
//!
//! It is written from that text and not from the model, and it says the same thing in another way: what each register gets is worked out from
//! what all of them held before the edge. No register has a value until the first edge with a reset.
use super::{Design, Reaction};
use crate::{Port, Value, Way};

/// What the registers hold.
#[derive(Clone, Copy)]
struct Registers {
    count: u32,
    compare: u32,
    en: bool,
    ie: bool,
    hit: bool,
    ready: bool,
    rdata: u32,
}

/// The inputs at an edge, without the clock.
#[derive(Clone, Copy)]
struct Inputs {
    rst_n: bool,
    req: bool,
    we: bool,
    addr: u32,
    wdata: u32,
}

/// The design.
#[derive(Default)]
pub struct Timer {
    /// The clock as it was last. None if it had no level.
    clk: Option<bool>,
    held: Option<Registers>,
}

/// The names of the ports, which way they go, and their widths.
const PORTS: [(&str, Way, u32); 9] = [
    ("clk", Way::In, 1),
    ("rst_n", Way::In, 1),
    ("req", Way::In, 1),
    ("we", Way::In, 1),
    ("addr", Way::In, 2),
    ("wdata", Way::In, 32),
    ("ready", Way::Out, 1),
    ("rdata", Way::Out, 32),
    ("irq", Way::Out, 1),
];

/// What the registers hold behind an edge, if every input has a level.
fn next(held: Option<Registers>, inputs: Inputs) -> Option<Registers> {
    if !inputs.rst_n {
        return Some(Registers {
            count: 0,
            compare: 0xFFFF_FFFF,
            en: false,
            ie: false,
            hit: false,
            ready: false,
            rdata: 0,
        });
    }
    let old = held?;
    let takes = inputs.req && !old.ready;
    let writes = |addr| takes && inputs.we && inputs.addr == addr;
    let counted = old.count.wrapping_add(old.en.into());
    let is_match = old.en && !writes(0) && counted == old.compare;
    let read = match inputs.addr {
        0 => old.count,
        1 => old.compare,
        2 => u32::from(old.ie) * 2 + u32::from(old.en),
        _ => old.hit.into(),
    };
    Some(Registers {
        count: if writes(0) { inputs.wdata } else { counted },
        compare: if writes(1) { inputs.wdata } else { old.compare },
        en: if writes(2) {
            inputs.wdata & 1 == 1
        } else {
            old.en
        },
        ie: if writes(2) {
            inputs.wdata >> 1 & 1 == 1
        } else {
            old.ie
        },
        hit: is_match || old.hit && !(writes(3) && inputs.wdata & 1 == 1),
        ready: takes,
        rdata: if takes && !inputs.we { read } else { 0 },
    })
}

/// The inputs behind the clock, if each has a level.
fn levels(values: &[Value]) -> Option<Inputs> {
    let number = |at: usize| values.get(at)?.number().map(|number| number as u32);
    Some(Inputs {
        rst_n: number(1)? == 1,
        req: number(2)? == 1,
        we: number(3)? == 1,
        addr: number(4)?,
        wdata: number(5)?,
    })
}

impl Design for Timer {
    fn ports(&self) -> Vec<Port> {
        let port = |(name, way, width): (&str, Way, u32)| Port {
            name: name.to_owned(),
            way,
            width,
        };
        PORTS.into_iter().map(port).collect()
    }

    fn react(&mut self, _: u64, inputs: &[Value]) -> Reaction {
        let clk = inputs[0].number().map(|level| level == 1);
        if clk == Some(true) && self.clk == Some(false) {
            self.held = levels(inputs).and_then(|inputs| next(self.held, inputs));
        }
        self.clk = clk;
        let outputs = match self.held {
            Some(held) => vec![
                Value::bit(held.ready),
                Value::of(32, held.rdata.into()).unwrap_or(Value::unknown(32)),
                Value::bit(held.hit && held.ie),
            ],
            None => vec![Value::unknown(1), Value::unknown(32), Value::unknown(1)],
        };
        Reaction {
            outputs,
            wakes: None,
            ends: None,
        }
    }
}

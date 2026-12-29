//! The design that shows in which order a simulator does things: `examples/cosimulation/order.sv` in Rust.
use super::{Design, Reaction};
use crate::{Port, Value, Way};

/// Its own clock changes every 5 ns.
const HALF: u64 = 5_000_000;

/// Two inputs that have to change together, and one that its own clock takes.
#[derive(Clone, Debug)]
pub struct Order {
    apart: bool,
    beat: bool,
    /// When its own clock changes next.
    next: u64,
    taken: Value,
}

impl Default for Order {
    fn default() -> Self {
        Self {
            apart: false,
            beat: false,
            next: HALF,
            taken: Value::unknown(1),
        }
    }
}

impl Design for Order {
    fn ports(&self) -> Vec<Port> {
        let port = |(name, way): (&str, Way)| Port {
            name: name.to_owned(),
            way,
            width: 1,
        };
        [
            ("a", Way::In),
            ("b", Way::In),
            ("d", Way::In),
            ("apart", Way::Out),
            ("beat", Way::Out),
            ("taken", Way::Out),
            ("follows", Way::Out),
        ]
        .map(port)
        .to_vec()
    }

    fn react(&mut self, time: u64, inputs: &[Value]) -> Reaction {
        let [a, b, d] = [inputs[0], inputs[1], inputs[2]];
        self.apart |= a != b;
        if time == self.next {
            self.next += HALF;
            self.beat = !self.beat;
            if self.beat {
                self.taken = d;
            }
        }
        Reaction {
            outputs: vec![Value::bit(self.apart), Value::bit(self.beat), self.taken, d],
            wakes: Some(self.next),
            ends: None,
        }
    }
}

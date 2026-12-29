//! The check against the stand-in, and against stand-ins that break one of the rules.
use super::{check, Broken, Kept, TRIES};
use crate::standin::{Design, Entry, Order, Reaction, Server};
use crate::{Error, Link, Port, Simulator, Value};
use std::collections::VecDeque;

struct Direct {
    server: Server,
    answers: VecDeque<String>,
}

impl Link for Direct {
    fn send(&mut self, line: &str) -> Result<(), Error> {
        self.answers.extend(self.server.answer(line));
        Ok(())
    }

    fn receive(&mut self) -> Result<String, Error> {
        self.answers.pop_front().ok_or(Error::Ended)
    }
}

fn checks(make: fn() -> Box<dyn Design>) -> Result<Kept, Broken> {
    let entry: Entry = ("order", make);
    let link = Direct {
        server: Server::new(vec![entry]),
        answers: VecDeque::new(),
    };
    check(Simulator::open(link, "order").unwrap())
}

const TORN: usize = 1;
const TORN_AT_THE_BEAT: usize = 2;
const EARLY: usize = 3;
const DEAF: usize = 4;
const BLIND: usize = 5;

/// What a design sees in a simulator that breaks a rule.
#[derive(Default)]
struct Bent<const N: usize> {
    order: Order,
    last: Option<Vec<Value>>,
}

impl<const N: usize> Design for Bent<N> {
    fn ports(&self) -> Vec<Port> {
        self.order.ports()
    }

    fn react(&mut self, time: u64, inputs: &[Value]) -> Reaction {
        let is_beat = time % 10_000_000 == 5_000_000;
        let last = self
            .last
            .replace(inputs.to_vec())
            .unwrap_or(inputs.to_vec());
        let both = last[0] != inputs[0] && last[1] != inputs[1] && time > 0;
        if both && (N == TORN || N == TORN_AT_THE_BEAT && is_beat) {
            self.order.react(time, &[inputs[0], last[1], inputs[2]]);
        }
        let mut reaction = match N {
            BLIND => self.order.react(time, &[inputs[0], inputs[0], inputs[2]]),
            _ => self.order.react(time, inputs),
        };
        match N {
            EARLY if is_beat => reaction.outputs[2] = inputs[2],
            DEAF if is_beat => reaction.outputs[3] = last[2],
            _ => {}
        }
        reaction
    }
}

fn bent<const N: usize>() -> Box<dyn Design> {
    Box::new(Bent::<N>::default())
}

#[test]
fn the_rules_are_kept_or_not() {
    let kept = Kept {
        together: TRIES,
        behind: TRIES,
    };
    assert_eq!(checks(|| Box::new(Order::default())), Ok(kept));
    assert_eq!(checks(bent::<0>), Ok(kept));
    assert_eq!(checks(bent::<TORN>), Err(Broken::Apart(2)));
    assert_eq!(checks(bent::<TORN_AT_THE_BEAT>), Err(Broken::Apart(3)));
    assert_eq!(checks(bent::<EARLY>), Err(Broken::Early(1)));
    assert_eq!(checks(bent::<DEAF>), Err(Broken::Early(1)));
    assert_eq!(checks(bent::<BLIND>), Err(Broken::Blind));
}

/// Another design with the name has none of the ports.
#[test]
fn a_design_of_that_name_only() {
    let why = checks(|| Box::new(crate::standin::Timer::default())).unwrap_err();
    assert!(matches!(why, Broken::Failed(Error::Asked(_))), "{why}");
}

//! Pairs of designs in the stand-in: the same one twice, and one beside another that has a mistake.
use super::*;
use crate::standin::{Design, Reaction, Register, Timer};
use crate::tests::{serves, Direct};

fn port(name: &str, way: Way, width: u32) -> Port {
    let name = name.to_owned();
    Port { name, way, width }
}

/// A design with another one inside, whose inputs or outputs are changed on the way.
struct Around<D> {
    inner: D,
    ports: fn(&mut Vec<Port>),
    inputs: fn(&mut [Value]),
    outputs: fn(&mut Vec<Value>),
}

impl<D: Design> Design for Around<D> {
    fn ports(&self) -> Vec<Port> {
        let mut ports = self.inner.ports();
        (self.ports)(&mut ports);
        ports
    }

    fn react(&mut self, time: u64, inputs: &[Value]) -> Reaction {
        let mut inputs = inputs.to_vec();
        (self.inputs)(&mut inputs);
        let mut reaction = self.inner.react(time, &inputs);
        (self.outputs)(&mut reaction.outputs);
        reaction
    }
}

fn opens(name: &str, make: fn() -> Box<dyn Design>) -> Simulator<Direct> {
    let name: &'static str = if name == "timer" { "timer" } else { "register" };
    Simulator::open(serves(vec![(name, make)]), name).unwrap()
}

fn timer() -> Box<dyn Design> {
    Box::new(Timer::default())
}

fn register() -> Box<dyn Design> {
    Box::new(Register::default())
}

fn plan(seed: u64, edges: u64) -> Plan {
    Plan {
        clock: Clock::new(16_000_000).unwrap(),
        pin: "clk".to_owned(),
        reset: Some(("rst_n".to_owned(), false)),
        edges,
        seed,
    }
}

fn timers(other: fn() -> Box<dyn Design>, seed: u64, edges: u64) -> Result<Agreed, Apart> {
    compare(
        [opens("timer", timer), opens("timer", other)],
        &plan(seed, edges),
    )
}

fn registers(other: fn() -> Box<dyn Design>, plan: &Plan) -> Result<Agreed, Apart> {
    compare(
        [opens("register", register), opens("register", other)],
        plan,
    )
}

/// Every output of the timer changes, the interrupt line too, for which a counter of 32 bits has to meet a number.
#[test]
fn the_same_design_twice() {
    for seed in 0..8 {
        let agreed = timers(timer, seed, 2_000).unwrap();
        assert_eq!(agreed.edges, 1_998);
        let names: Vec<&str> = agreed.outputs.iter().map(|it| it.name.as_str()).collect();
        assert_eq!(names, ["ready", "rdata", "irq"]);
        for output in &agreed.outputs {
            assert!(output.changes >= 4, "seed {seed}: {output:?}");
            assert_eq!(output.unknown, 0);
        }
        assert_eq!(timers(timer, seed, 2_000), Ok(agreed));
    }
    assert_ne!(timers(timer, 1, 2_000), timers(timer, 2, 2_000));
}

/// A mistake in one bit of a register, and one that shows only when the counter meets its number.
#[test]
fn a_mistake_is_found() {
    fn unchanged<T: ?Sized>(_: &mut T) {}
    let no_line = || -> Box<dyn Design> {
        Box::new(Around {
            inner: Timer::default(),
            ports: unchanged,
            inputs: unchanged,
            outputs: |outputs| outputs[2] = Value::bit(false),
        })
    };
    let one_bit = || -> Box<dyn Design> {
        Box::new(Around {
            inner: Timer::default(),
            ports: unchanged,
            // Bit 7 of what is written never arrives.
            inputs: |inputs| {
                let data = inputs.last_mut().unwrap();
                *data = data
                    .number()
                    .map_or(*data, |number| Value::of(32, number & !0x80).unwrap());
            },
            outputs: unchanged,
        })
    };
    for seed in 0..8 {
        for (other, name) in [
            (no_line as fn() -> Box<dyn Design>, "irq"),
            (one_bit, "rdata"),
        ] {
            let Err(Apart::Outputs(moments)) = timers(other, seed, 2_000) else {
                panic!("seed {seed}: {name}");
            };
            let (last, before) = moments.split_last().unwrap();
            let is_apart = |moment: &Moment| moment.outputs.iter().any(|(_, [a, b])| a != b);
            assert!(is_apart(last) && !before.iter().any(is_apart));
            assert!(before.len() == 3 && before[0].edge + 3 == last.edge);
            let apart: Vec<&str> = last
                .outputs
                .iter()
                .filter(|(_, [a, b])| a != b)
                .map(|(name, _)| name.as_str())
                .collect();
            assert!(
                apart.contains(&name) || name == "rdata" && apart == ["irq"],
                "{apart:?}"
            );
        }
    }
}

/// What is told of a difference: the inputs of the edge, all outputs, and both sides of the one that differs.
#[test]
fn a_difference_in_words() {
    let off = || -> Box<dyn Design> {
        Box::new(Around {
            inner: Register::default(),
            ports: |_| {},
            inputs: |_| {},
            outputs: |outputs| {
                if outputs[0].number().is_some_and(|number| number > 0x7F) {
                    outputs[0] = Value::unknown(8);
                }
            },
        })
    };
    let apart = registers(off, &plan(1, 500)).unwrap_err();
    let Apart::Outputs(moments) = &apart else {
        panic!("{apart}");
    };
    let last = moments.last().unwrap();
    let (held, [a, b]) = &last.outputs[0];
    assert!(held == "held" && a.number().unwrap() > 0x7F && *b == Value::unknown(8));
    // The number came in at the edge before.
    let earlier = &moments[moments.len() - 2];
    assert_eq!(earlier.inputs[1], ("next".to_owned(), *a));
    let text = apart.to_string();
    let edge = last.edge;
    assert!(
        text.starts_with(&format!("the two differ just before edge {edge}\nedge ")),
        "{text}"
    );
    let number = a.number().unwrap();
    assert!(
        text.contains(&format!(
            "\n  * held = {number:#x} in a, xxxxxxxx in b\n    sum = 0x"
        )),
        "{text}"
    );
    assert!(
        text.contains(&format!("\nedge {edge}: rst_n=1 next=0x")),
        "{text}"
    );
    assert_eq!(
        Apart::Simulator(1, Error::Ended).to_string(),
        format!("b: {}", Error::Ended)
    );
}

/// What a register holds before the first reset is not compared, and without a reset everything is.
#[test]
fn before_and_behind_the_first_reset() {
    let early = || -> Box<dyn Design> {
        Box::new(Around {
            inner: Register::default(),
            ports: |_| {},
            inputs: |_| {},
            // A simulator without unknown bits.
            outputs: |outputs| {
                for output in outputs {
                    *output = Value::of(8, output.number().unwrap_or(0)).unwrap();
                }
            },
        })
    };
    assert_eq!(registers(early, &plan(3, 300)).unwrap().edges, 298);
    // Then `rst_n` is an input as any other, and the register unknown until the first edge.
    let free = Plan {
        reset: None,
        ..plan(3, 300)
    };
    let Err(Apart::Outputs(moments)) = registers(early, &free) else {
        panic!("a register that was never set");
    };
    assert_eq!((moments.len(), moments[0].edge), (1, 1));
    let agreed = registers(register, &free).unwrap();
    assert_eq!((agreed.edges, agreed.outputs[0].unknown), (300, 1));
}

/// Its output says whether the reset was ever off before the clock rose for the first time.
#[derive(Default)]
struct Early {
    has_begun: bool,
    was_off: bool,
    is_deaf: bool,
}

impl Design for Early {
    fn ports(&self) -> Vec<Port> {
        vec![
            port("clk", Way::In, 1),
            port("rst_n", Way::In, 1),
            port("early", Way::Out, 1),
        ]
    }

    fn react(&mut self, _: u64, inputs: &[Value]) -> Reaction {
        self.has_begun |= inputs[0].number() == Some(1);
        self.was_off |= !self.has_begun && inputs[1].number() == Some(1);
        let outputs = vec![Value::bit(self.was_off && !self.is_deaf)];
        Reaction {
            outputs,
            wakes: None,
            ends: None,
        }
    }
}

/// The reset is on from the start, and not only from shortly before the first edge.
#[test]
fn the_first_reset_begins_at_once() {
    let sees = || -> Box<dyn Design> { Box::new(Early::default()) };
    let deaf = || -> Box<dyn Design> {
        Box::new(Early {
            is_deaf: true,
            ..Early::default()
        })
    };
    let agreed = compare(
        [opens("register", sees), opens("register", deaf)],
        &plan(1, 40),
    );
    assert_eq!(agreed.unwrap().edges, 38);
}

/// A reset that is on at the other level.
#[test]
fn a_reset_that_is_on_at_1() {
    let turned = || -> Box<dyn Design> {
        Box::new(Around {
            inner: Register::default(),
            ports: |ports| ports[1].name = "rst".to_owned(),
            inputs: |inputs| {
                inputs[1] = inputs[1]
                    .number()
                    .map_or(inputs[1], |it| Value::bit(it == 0))
            },
            outputs: |_| {},
        })
    };
    let high = Plan {
        reset: Some(("rst".to_owned(), true)),
        ..plan(5, 2_000)
    };
    let agreed = compare(
        [opens("register", turned), opens("register", turned)],
        &high,
    )
    .unwrap();
    assert_eq!((agreed.edges, agreed.outputs[0].unknown), (1_998, 0));
    // It is off for most of the time, or the register would hardly change.
    assert!(agreed.outputs[0].changes > 800, "{agreed:?}");
    let low = Plan {
        reset: Some(("rst".to_owned(), false)),
        ..high
    };
    let agreed = compare([opens("register", turned), opens("register", turned)], &low).unwrap();
    assert!(agreed.outputs[0].changes < 100, "{agreed:?}");
}

/// The reset comes back, for one edge and for two.
#[test]
fn resets_in_the_middle() {
    let mut inputs = Inputs {
        random: Random::new(1),
        ports: Vec::new(),
        densities: Vec::new(),
        seen: Vec::new(),
        reset: 3,
    };
    let on: Vec<bool> = (1..=20_000).map(|edge| inputs.next(edge)).collect();
    assert_eq!(on[..3], [true, true, false]);
    let mut lengths = [0; 4];
    for run in on[2..].split(|it| !it).filter(|run| !run.is_empty()) {
        lengths[run.len().min(3)] += 1;
    }
    assert!(lengths[1] > 20 && lengths[2] > 20, "{lengths:?}");
    let count = on.iter().filter(|it| **it).count();
    assert!((60..200).contains(&count), "{count}");
}

/// The numbers for a wide port, and the phases of a single bit.
#[test]
fn what_the_inputs_get() {
    let mut inputs = Inputs {
        random: Random::new(7),
        ports: vec![
            (port("bit", Way::In, 1), 0),
            (port("wide", Way::In, 128), 0),
            (port("three", Way::In, 3), 0),
        ],
        densities: vec![8; 3],
        seen: vec![1_000_000],
        reset: 0,
    };
    let (mut ones, mut kept, mut near, mut small, mut large, mut single, mut last) =
        (Vec::new(), 0, [0; 7], 0, 0, 0, 0);
    let mut threes = [0; 8];
    for edge in 1..=32_000 {
        inputs.next(edge);
        ones.push(inputs.ports[0].1);
        let wide = inputs.ports[1].1;
        kept += u32::from(wide == last);
        if let Some(count) = wide
            .wrapping_add(3)
            .checked_sub(1_000_000)
            .and_then(|at| near.get_mut(at as usize))
        {
            *count += 1;
        }
        small += u32::from(wide < 8);
        large += u32::from(wide > u128::MAX - 4);
        single += u32::from(wide.is_power_of_two() && wide > 8);
        threes[inputs.ports[2].1 as usize] += 1;
        last = wide;
    }
    assert!((8_000..14_000).contains(&kept), "{kept}");
    assert!(
        near.iter().all(|count| *count > 300) && near[3] > 5_000,
        "{near:?}"
    );
    assert!(
        small > 3_000 && large > 1_500 && single > 1_500,
        "{small} {large} {single}"
    );
    assert!(threes.iter().all(|count| *count > 1_000), "{threes:?}");
    // Some phases have only one level, and others both.
    let phases: Vec<u128> = ones.chunks(32).map(|phase| phase.iter().sum()).collect();
    let [never, always] = [0, 32].map(|all| phases.iter().filter(|sum| **sum == all).count());
    assert!(
        never > 80 && always > 80 && never + always < 600,
        "{never} {always}"
    );
}

#[test]
fn ports_that_do_not_fit() {
    let [clk, rst, held] = [
        port("clk", Way::In, 1),
        port("rst_n", Way::In, 1),
        port("held", Way::Out, 8),
    ];
    let both = [clk.clone(), rst.clone(), held.clone()];
    let more = [
        port("count_q", Way::Out, 4),
        held.clone(),
        rst.clone(),
        clk.clone(),
    ];
    let fits = shared([&both, &more]).unwrap();
    assert_eq!(fits.inputs, [clk.clone(), rst.clone()]);
    assert_eq!(fits.outputs, std::slice::from_ref(&held));
    assert_eq!(fits.alone, [vec![], vec![port("count_q", Way::Out, 4)]]);
    let turned_round = shared([&more, &both]).unwrap();
    assert_eq!(
        turned_round.alone,
        [vec![port("count_q", Way::Out, 4)], vec![]]
    );
    let why = |a: &[Port], b: &[Port]| shared([a, b]).unwrap_err().to_string();
    assert_eq!(
        why(&both, &[clk.clone(), held.clone()]),
        "the input rst_n is only in a"
    );
    assert_eq!(
        why(&[clk.clone(), held.clone()], &both),
        "the input rst_n is only in b"
    );
    let narrow = [clk.clone(), rst.clone(), port("held", Way::Out, 7)];
    assert_eq!(
        why(&both, &narrow),
        "held is no port of the same kind in both designs: Out of 8 bits in a, Out of 7 bits in b"
    );
    let turned = [clk.clone(), rst.clone(), port("held", Way::In, 8)];
    assert_eq!(
        why(&both, &turned),
        "held is no port of the same kind in both designs: Out of 8 bits in a, In of 8 bits in b"
    );
    assert_eq!(
        why(&both, &[clk, rst, port("other", Way::Out, 8)]),
        "no output is in both designs"
    );
    for (pin, reset, name) in [
        ("clock", "rst_n", "clock"),
        ("clk", "reset", "reset"),
        ("clk", "next", "next"),
        ("held", "rst_n", "held"),
    ] {
        let plan = Plan {
            pin: pin.to_owned(),
            reset: Some((reset.to_owned(), false)),
            ..plan(1, 10)
        };
        assert_eq!(
            registers(register, &plan).unwrap_err().to_string(),
            format!("there is no input {name} of one bit")
        );
    }
}

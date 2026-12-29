//! The stand-in for an event-driven simulator as a program: requests on stdin, answers on stdout.
//!
//! `semulith-standin` serves. With `silent N`, `ends N` or `noise N` it misbehaves at request number N: it says nothing any more,
//! it ends without a word, or it writes bytes that are no text. With `fails 0` it reports a failure behind the farewell. With `restless 1`
//! its greeting is another one in each process, with `deaf 0` its timer never interrupts, and with `torn 0`
//! the design `order` sees two inputs of one time apart.
//! The tests of the limits need that.
use semulith_cosim::standin::{designs, Design, Order, Reaction, Server, Timer};
use semulith_cosim::{Port, Value};
use std::io::{BufRead, Write};
use std::process::ExitCode;

/// The timer without its interrupt.
struct Deaf(Timer);

impl Design for Deaf {
    fn ports(&self) -> Vec<Port> {
        self.0.ports()
    }

    fn react(&mut self, time: u64, inputs: &[Value]) -> Reaction {
        let mut reaction = self.0.react(time, inputs);
        reaction.outputs[2] = Value::bit(false);
        reaction
    }
}

/// The design for the order, whose second input is always late.
struct Torn(Order);

impl Design for Torn {
    fn ports(&self) -> Vec<Port> {
        self.0.ports()
    }

    fn react(&mut self, time: u64, inputs: &[Value]) -> Reaction {
        self.0
            .react(time, &[inputs[0], Value::bit(false), inputs[2]]);
        self.0.react(time, inputs)
    }
}

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let fault = match words[..] {
        [] => None,
        [kind @ ("silent" | "ends" | "noise" | "fails" | "restless" | "deaf" | "torn"), at] => {
            match at.parse::<usize>() {
                Ok(at) => Some((kind, at)),
                Err(_) => return ExitCode::from(2),
            }
        }
        _ => return ExitCode::from(2),
    };
    let mut server = Server::new(match fault {
        Some(("deaf", _)) => vec![("timer", || Box::new(Deaf(Timer::default())))],
        Some(("torn", _)) => vec![("order", || Box::new(Torn(Order::default())))],
        _ => designs(),
    });
    let mut output = std::io::stdout().lock();
    for (number, request) in std::io::stdin().lock().lines().enumerate() {
        let Ok(request) = request else {
            return ExitCode::FAILURE;
        };
        let mut answer = Vec::new();
        match fault.filter(|(_, at)| *at == number + 1) {
            Some(("silent", _)) => loop {
                std::thread::park();
            },
            Some(("ends", _)) => return ExitCode::SUCCESS,
            Some(("noise", _)) => answer.extend([0xFF, 0x00, b'\n']),
            _ => {}
        }
        for mut line in server.answer(&request) {
            if fault == Some(("restless", number + 1)) {
                line += &format!(".{}", std::process::id());
            }
            answer.extend(line.bytes().chain([b'\n']));
        }
        let written = output.write_all(&answer).and_then(|()| output.flush());
        if written.is_err() {
            return ExitCode::FAILURE;
        }
        if server.is_done {
            return ExitCode::from(u8::from(fault == Some(("fails", 0))));
        }
    }
    ExitCode::FAILURE
}

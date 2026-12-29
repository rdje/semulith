//! The stand-in for an event-driven simulator as a program: requests on stdin, answers on stdout.
//!
//! `semulith-standin` serves. With `silent N`, `ends N` or `noise N` it misbehaves at request number N: it says nothing any more,
//! it ends without a word, or it writes bytes that are no text. With `fails 0` it reports a failure behind the farewell.
//! The tests of the limits need that.
use semulith_cosim::standin::{designs, Server};
use std::io::{BufRead, Write};
use std::process::ExitCode;

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let fault = match words[..] {
        [] => None,
        [kind @ ("silent" | "ends" | "noise" | "fails"), at] => match at.parse::<usize>() {
            Ok(at) => Some((kind, at)),
            Err(_) => return ExitCode::from(2),
        },
        _ => return ExitCode::from(2),
    };
    let mut server = Server::new(designs());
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
            Some(_) => answer.extend([0xFF, 0x00, b'\n']),
            None => {}
        }
        for line in server.answer(&request) {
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

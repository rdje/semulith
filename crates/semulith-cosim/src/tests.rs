//! The messages against a stand-in that keeps the rules, and against one that breaks each of them.
use crate::standin::{designs, Design, Entry, Reaction, Server};
use crate::{
    Answers, Bus, Change, Clock, Clocked, Done, Error, Link, Port, Ran, Repeated, Request, Rule,
    Signals, Simulator, Value, Way,
};
use std::collections::VecDeque;

/// Changes the lines of an answer before it arrives.
type Spoils = fn(&mut Vec<String>);

/// The stand-in without a process.
pub(crate) struct Direct {
    server: Server,
    /// The request whose answer is spoiled, and how.
    spoils: Option<(&'static str, Spoils)>,
    lines: VecDeque<String>,
}

/// The stand-in with these designs.
pub(crate) fn serves(designs: Vec<Entry>) -> Direct {
    Direct {
        server: Server::new(designs),
        spoils: None,
        lines: VecDeque::new(),
    }
}

fn direct(spoils: Option<(&'static str, Spoils)>) -> Direct {
    let more: [Entry; 9] = [
        ("blinker", || Box::new(Blinker(0))),
        ("pair", || Box::new(Pair)),
        ("endless", || Box::new(Endless)),
        ("ends", || Box::new(Ends(false))),
        ("fails", || Box::new(Ends(true))),
        ("slow", || Box::new(Slow::default())),
        ("wide", || Box::new(Wide)),
        ("mute", || Box::new(Mute)),
        ("keeps", || Box::new(Keeps(None))),
    ];
    Direct {
        spoils,
        ..serves([designs(), more.to_vec()].concat())
    }
}

impl Link for Direct {
    fn send(&mut self, line: &str) -> Result<(), Error> {
        let mut lines = self.server.answer(line);
        if let Some((_, spoils)) = self.spoils.filter(|(request, _)| *request == line) {
            spoils(&mut lines);
        }
        self.lines.extend(lines);
        Ok(())
    }

    fn receive(&mut self) -> Result<String, Error> {
        self.lines.pop_front().ok_or(Error::Ended)
    }
}

fn port(name: &str, way: Way, width: u32) -> Port {
    Port {
        name: name.to_owned(),
        way,
        width,
    }
}

fn still(outputs: Vec<Value>) -> Reaction {
    Reaction {
        outputs,
        wakes: None,
        ends: None,
    }
}

fn byte(number: u128) -> Value {
    Value::of(8, number).unwrap()
}

/// It counts by itself, every 1,000 femtoseconds.
struct Blinker(u64);

impl Design for Blinker {
    fn ports(&self) -> Vec<Port> {
        vec![port("add", Way::In, 8), port("count", Way::Out, 8)]
    }

    fn react(&mut self, time: u64, inputs: &[Value]) -> Reaction {
        self.0 = time / 1_000;
        let count = u128::from(self.0) + inputs[0].number().unwrap_or(0);
        Reaction {
            wakes: Some((self.0 + 1) * 1_000),
            ..still(vec![byte(count & 0xFF)])
        }
    }
}

/// By itself it looks at its input at 100, once, and keeps what it saw.
struct Keeps(Option<Value>);

impl Design for Keeps {
    fn ports(&self) -> Vec<Port> {
        vec![port("in", Way::In, 1), port("kept", Way::Out, 1)]
    }

    fn react(&mut self, time: u64, inputs: &[Value]) -> Reaction {
        if time >= 100 {
            self.0.get_or_insert(inputs[0]);
        }
        Reaction {
            wakes: (time < 100).then_some(100),
            ..still(vec![self.0.unwrap_or(Value::unknown(1))])
        }
    }
}

/// It says nothing.
struct Mute;

impl Design for Mute {
    fn ports(&self) -> Vec<Port> {
        vec![port("clk", Way::In, 1)]
    }

    fn react(&mut self, _: u64, _: &[Value]) -> Reaction {
        still(Vec::new())
    }
}

/// It turns every bit of the widest port around.
struct Wide;

impl Design for Wide {
    fn ports(&self) -> Vec<Port> {
        vec![port("in", Way::In, 128), port("out", Way::Out, 128)]
    }

    fn react(&mut self, _: u64, inputs: &[Value]) -> Reaction {
        let number = inputs[0].number().map(|number| !number);
        let turned = number.and_then(|number| Value::of(128, number));
        still(vec![turned.unwrap_or(Value::unknown(128))])
    }
}

/// Two inputs that somebody promised to change together. It says whether they are equal, and takes no unknown bit.
struct Pair;

impl Design for Pair {
    fn ports(&self) -> Vec<Port> {
        let names = [("one", Way::In), ("other", Way::In), ("equal", Way::Out)];
        names.map(|(name, way)| port(name, way, 1)).to_vec()
    }

    fn react(&mut self, _: u64, inputs: &[Value]) -> Reaction {
        still(vec![Value::bit(inputs[0] == inputs[1])])
    }

    fn has_two_states(&self) -> bool {
        true
    }
}

/// From 50 on it never comes to rest.
struct Endless;

impl Design for Endless {
    fn ports(&self) -> Vec<Port> {
        vec![port("out", Way::Out, 1)]
    }

    fn react(&mut self, time: u64, _: &[Value]) -> Reaction {
        Reaction {
            wakes: Some(time.max(50)),
            ..still(vec![Value::bit(true)])
        }
    }
}

/// It ends itself at 70, as a failure or not.
struct Ends(bool);

impl Design for Ends {
    fn ports(&self) -> Vec<Port> {
        vec![port("clk", Way::In, 1), port("out", Way::Out, 1)]
    }

    fn react(&mut self, time: u64, _: &[Value]) -> Reaction {
        Reaction {
            outputs: vec![Value::bit(time >= 70)],
            wakes: (time < 70).then_some(70),
            ends: (time == 70).then_some(self.0),
        }
    }
}

/// A memory of 16 bytes on a bus, and nobody knows what is in it at first. An access takes as many edges more as its address says.
#[derive(Default)]
struct Slow {
    was_high: bool,
    bytes: [Option<u128>; 16],
    waits: Option<u128>,
    ready: bool,
    answer: Option<u128>,
}

impl Design for Slow {
    fn ports(&self) -> Vec<Port> {
        vec![
            port("clk", Way::In, 1),
            port("req", Way::In, 1),
            port("we", Way::In, 1),
            port("addr", Way::In, 4),
            port("wdata", Way::In, 8),
            port("ready", Way::Out, 1),
            port("rdata", Way::Out, 8),
        ]
    }

    fn react(&mut self, _: u64, inputs: &[Value]) -> Reaction {
        let number = |at: usize| inputs[at].number().unwrap_or(0);
        let is_high = number(0) == 1;
        if is_high && !self.was_high {
            let at = number(3);
            let left = self.waits.map_or(at, |left| left - 1);
            let is_asked = number(1) == 1 && !self.ready;
            self.waits = (is_asked && left > 0).then_some(left);
            self.ready = is_asked && left == 0;
            self.answer = None;
            if self.ready && number(2) == 1 {
                self.bytes[at as usize] = Some(number(4));
            } else if self.ready {
                self.answer = self.bytes[at as usize];
            }
        }
        self.was_high = is_high;
        let answer = self.answer.map_or(Value::unknown(8), byte);
        still(vec![Value::bit(self.ready), answer])
    }
}

#[test]
fn values_and_their_text() {
    for text in ["0", "1", "x", "z", "10xz01", &"1".repeat(128)] {
        assert_eq!(Value::parse(text).unwrap().to_string(), *text);
    }
    for text in ["", "2", "X", "1 0", &"0".repeat(129)] {
        assert_eq!(Value::parse(text), None, "{text}");
    }
    let value = Value::parse("0101").unwrap();
    assert_eq!((value.width(), value.number()), (4, Some(5)));
    for text in ["010x", "z101"] {
        assert_eq!(Value::parse(text).unwrap().number(), None);
    }
    assert_eq!(Value::of(4, 5), Some(value));
    assert_eq!(Value::of(4, 16), None);
    assert_eq!((Value::of(0, 0), Value::of(129, 0)), (None, None));
    assert_eq!(Value::of(128, u128::MAX).unwrap().number(), Some(u128::MAX));
    assert_eq!(Value::bit(true).to_string(), "1");
    assert_eq!(Value::unknown(3).to_string(), "xxx");
}

#[test]
fn the_times_of_the_edges() {
    let at = |hertz: u64, number: u64| Clock::new(hertz).unwrap().edge(number);
    assert_eq!(at(16_000_000, 1), Ok(62_500_000));
    // A third of a femtosecond is lost at each edge, and never adds up.
    assert_eq!(at(48_000_000, 1), Ok(20_833_333));
    assert_eq!(at(48_000_000, 2), Ok(41_666_666));
    assert_eq!(at(48_000_000, 3), Ok(62_500_000));
    assert_eq!(at(48_000_000, 48_000_000), Ok(1_000_000_000_000_000));
    assert_eq!(at(250_000_000_000_000, 1), Ok(4));
    assert_eq!(at(1, 18_446), Ok(18_446_000_000_000_000_000));
    assert!(matches!(at(1, 18_447), Err(Error::Asked(_))));
    assert_eq!(Clock::new(0), None);
    assert_eq!(Clock::new(250_000_000_000_001), None);
}

/// The first design with the text of every message.
#[test]
fn a_conversation_word_by_word() {
    let mut it = Simulator::open(Repeated::first(direct(None)), "register").unwrap();
    assert_eq!(it.program(), "semulith-standin 0.1.0");
    let [clk, reset, next, held, sum] = [0, 1, 2, 3, 4];
    assert_eq!(it.port("held"), Ok(held));
    let first = [(clk, Value::bit(false)), (reset, Value::bit(false))];
    it.set(0, &first).unwrap();
    it.set(0, &[(next, byte(3))]).unwrap();
    let ran = it.run(10).unwrap();
    let unknown = |port| Change {
        time: 0,
        port,
        value: Value::unknown(8),
    };
    assert_eq!(ran.changes, [unknown(held), unknown(sum)]);
    assert_eq!((ran.next, ran.finished, it.now()), (None, None, 10));
    it.set(20, &[(clk, Value::bit(true))]).unwrap();
    assert_eq!(it.run(15).unwrap().next, Some(20));
    it.run(20).unwrap();
    assert_eq!(
        it.get(&[sum, next, clk]),
        Ok(vec![byte(3), byte(3), Value::bit(true)])
    );
    let said = it.bye().unwrap().said;
    let wanted = [
        ">hello 0",
        "<ok 0 semulith-standin 0.1.0",
        ">open register",
        "<port clk in 1",
        "<port rst_n in 1",
        "<port next in 8",
        "<port held out 8",
        "<port sum out 8",
        "<ok",
        ">set 0 clk=0 rst_n=0",
        "<ok",
        ">set 0 next=00000011",
        "<ok",
        ">run 10",
        "<change 0 held xxxxxxxx",
        "<change 0 sum xxxxxxxx",
        "<ok now 10 next none",
        ">set 20 clk=1",
        "<ok",
        ">run 15",
        "<ok now 15 next 20",
        ">run 20",
        "<change 20 held 00000000",
        "<change 20 sum 00000011",
        "<ok now 20 next none",
        ">get sum next clk",
        "<value sum 00000011",
        "<value next 00000011",
        "<value clk 1",
        "<ok now 20",
        ">bye",
        "<ok",
    ];
    assert_eq!(said, wanted);
}

/// A conversation that reaches every kind of answer.
fn talk<L: Link>(link: L) -> Result<Vec<Ran>, Error> {
    let mut it = Simulator::open(link, "register")?;
    it.set(0, &[(0, Value::bit(false)), (1, Value::bit(false))])?;
    it.set(0, &[(2, byte(3))])?;
    let mut all = vec![it.run(10)?];
    it.set(20, &[(0, Value::bit(true))])?;
    it.set(30, &[(2, byte(4))])?;
    all.push(it.run(20)?);
    it.get(&[2, 3, 4])?;
    all.push(it.run(40)?);
    it.bye()?;
    Ok(all)
}

fn swap(lines: &mut [String], from: &str, to: &str) {
    for line in lines {
        *line = line.replace(from, to);
    }
}

/// One answer at a time is spoiled, and the rule that it breaks is named.
#[test]
fn every_rule_has_somebody_who_breaks_it() {
    assert_eq!(talk(direct(None)).unwrap().len(), 3);
    let cases: &[(Rule, &'static str, Spoils)] = &[
        (Rule::Version, "hello 0", |lines| {
            swap(lines, "ok 0", "ok 1")
        }),
        (Rule::Form, "hello 0", |lines| swap(lines, "ok 0", "ok")),
        (Rule::Form, "hello 0", |lines| lines.insert(0, "hi".into())),
        (Rule::Form, "open register", |lines| {
            swap(lines, " in ", " into ")
        }),
        (Rule::Form, "open register", |lines| {
            swap(lines, " 8", " 08")
        }),
        (Rule::Form, "open register", |lines| {
            swap(lines, "port", "Port")
        }),
        (Rule::Form, "open register", |lines| lines[5] += " ports"),
        (Rule::Ports, "open register", |lines| {
            swap(lines, "held", "sum")
        }),
        (Rule::Ports, "open register", |lines| {
            swap(lines, "held", "he=ld")
        }),
        (Rule::Ports, "open register", |lines| {
            swap(lines, "held", "")
        }),
        (Rule::Ports, "open register", |lines| {
            swap(lines, " 8", " 0")
        }),
        (Rule::Ports, "open register", |lines| {
            swap(lines, " 8", " 129")
        }),
        (Rule::Form, "set 20 clk=1", |lines| {
            lines.insert(0, "x".into())
        }),
        (Rule::Form, "set 20 clk=1", |lines| lines[0] += " 20"),
        (Rule::First, "run 10", |lines| drop(lines.remove(1))),
        (Rule::Width, "run 10", |lines| swap(lines, "xxxxxxxx", "x")),
        (Rule::Outputs, "run 10", |lines| swap(lines, "sum", "next")),
        (Rule::Form, "run 10", |lines| swap(lines, "sum", "some")),
        (Rule::Form, "run 10", |lines| {
            swap(lines, "xxxxxxxx", "XXXXXXXX")
        }),
        (Rule::Form, "run 10", |lines| {
            swap(lines, "change", "changed")
        }),
        (Rule::Form, "run 10", |lines| {
            swap(lines, "change 0", "change 00")
        }),
        (Rule::Order, "run 10", |lines| lines.swap(0, 1)),
        (Rule::Order, "run 10", |lines| {
            swap(lines, "change 0", "change 11")
        }),
        (Rule::Order, "run 20", |lines| {
            swap(lines, "change 20", "change 9")
        }),
        (Rule::Order, "run 20", |lines| {
            swap(lines, "change 20 sum", "change 19 sum");
        }),
        (Rule::Order, "run 20", |lines| {
            let again = lines[1].replace("11", "10");
            lines.insert(2, again);
        }),
        (Rule::Differs, "run 20", |lines| {
            swap(lines, "held 00000000", "held xxxxxxxx");
        }),
        (Rule::Now, "run 10", |lines| swap(lines, "now 10", "now 9")),
        (Rule::Next, "run 20", |lines| {
            swap(lines, "next 30", "next 20")
        }),
        (Rule::Form, "run 20", |lines| {
            swap(lines, "next 30", "next never")
        }),
        (Rule::Form, "run 20", |lines| swap(lines, "next 30", "")),
        (Rule::Finish, "run 40", |lines| {
            swap(lines, "ok now 40 next none", "ok now 41 finished");
        }),
        (Rule::Finish, "run 40", |lines| {
            swap(lines, "ok now 40 next none", "ok now 29 finished");
        }),
        (Rule::Same, "get next held sum", |lines| {
            swap(lines, "held 00000000", "held 00000001");
        }),
        (Rule::Same, "get next held sum", |lines| {
            swap(lines, "next 00000011", "next 0000001x");
        }),
        (Rule::Width, "get next held sum", |lines| {
            swap(lines, "sum 00000011", "sum 11");
        }),
        (Rule::Form, "get next held sum", |lines| lines.swap(0, 1)),
        (Rule::Form, "get next held sum", |lines| {
            drop(lines.remove(2))
        }),
        (Rule::Now, "get next held sum", |lines| {
            swap(lines, "now 20", "now 21")
        }),
        (Rule::Form, "bye", |lines| lines.insert(0, "good".into())),
        (Rule::Form, "bye", |lines| lines[0] += " bye"),
    ];
    for (number, (rule, request, spoils)) in cases.iter().enumerate() {
        match talk(direct(Some((*request, *spoils)))) {
            Err(Error::Breaks(found, _)) => assert_eq!(found, *rule, "case {number}"),
            other => panic!("case {number}, {rule:?}: {other:?}"),
        }
    }
    let kinds: std::collections::HashSet<Rule> = cases.iter().map(|(rule, _, _)| *rule).collect();
    // The rule that the same requests give the same answers has a test of its own.
    assert_eq!(kinds.len(), 12);
}

/// The same requests give the same answers, or it is noticed at the first line that differs.
#[test]
fn a_run_that_is_repeated() {
    let link = |spoils| Repeated::again(direct(spoils), first_said());
    assert!(talk(link(None)).is_ok());
    let spoiled = link(Some(("run 20", |lines| {
        lines[1] = lines[1].replace("11", "10")
    })));
    let line = "<change 20 sum 00000010".to_owned();
    assert_eq!(talk(spoiled), Err(Error::Breaks(Rule::Repeats, line)));
    // Another question is no repetition either.
    let mut other = Simulator::open(link(None), "register").unwrap();
    let why = other.set(0, &[(0, Value::bit(true))]);
    let line = ">set 0 clk=1".to_owned();
    assert_eq!(why, Err(Error::Breaks(Rule::Repeats, line)));
    // Less than the first time is noticed too, when more was expected.
    let mut short = first_said();
    short.truncate(3);
    let link = Repeated::again(direct(None), short);
    assert!(matches!(talk(link), Err(Error::Breaks(Rule::Repeats, _))));
}

fn first_said() -> Vec<String> {
    let mut said = Vec::new();
    let mut it = Repeated::first(direct(None));
    let _ = talk(Tee(&mut it, &mut said));
    said
}

/// A link that is still there when the conversation is over.
struct Tee<'a>(&'a mut Repeated<Direct>, &'a mut Vec<String>);

impl Link for Tee<'_> {
    fn send(&mut self, line: &str) -> Result<(), Error> {
        self.0.send(line)
    }

    fn receive(&mut self) -> Result<String, Error> {
        let line = self.0.receive();
        self.1.clone_from(&self.0.said);
        line
    }
}

/// What the stand-in answers to a request that it cannot obey, and that it takes nothing but a farewell afterwards.
#[test]
fn every_code_of_an_error() {
    let ready = ["hello 0", "open pair"];
    let cases: &[(&[&str], &str)] = &[
        (&["hello 1"], "version"),
        (&["open pair"], "syntax"),
        (&["hello 0", "hello 0"], "syntax"),
        (&["hello 0", "open nothing"], "name"),
        (&["hello 0", "run 5"], "syntax"),
        (&["set 0 one=0 third=1"], "name"),
        (&["set 0 equal=0"], "direction"),
        (&["set 0 one=00"], "width"),
        (&["set 0 one=x"], "state"),
        (&["set 0 one=2"], "syntax"),
        (&["set 0 one"], "syntax"),
        (&["set 0"], "syntax"),
        (&["set -1 one=0"], "syntax"),
        (&["set 18446744073709551616 one=0"], "limit"),
        (&["set 9 one=0", "set 8 one=0"], "past"),
        (&["run 9", "set 8 one=0"], "past"),
        (&["run 9", "run 8"], "past"),
        (&["get"], "syntax"),
        (&["get third"], "name"),
        (&["dance"], "syntax"),
    ];
    for (requests, code) in cases {
        let mut server = direct(None).server;
        if !["hello", "open"].contains(&requests[0].split(' ').next().unwrap()) {
            ready
                .iter()
                .for_each(|request| drop(server.answer(request)));
        }
        let (last, before) = requests.split_last().unwrap();
        for request in before {
            let lines = server.answer(request);
            assert!(
                lines.last().unwrap().starts_with("ok"),
                "{request}: {lines:?}"
            );
        }
        let lines = server.answer(last);
        assert_eq!(lines.len(), 1, "{requests:?}");
        assert!(lines[0].starts_with(&format!("error {code} ")), "{lines:?}");
        assert!(server.answer("run 100")[0].starts_with("error syntax"));
        assert_eq!(
            (server.answer("bye"), server.is_done),
            (vec!["ok".to_owned()], true)
        );
    }
}

/// An error of the simulator reaches the caller with its code, and then only a farewell is possible.
#[test]
fn a_refusal_and_what_follows() {
    assert!(
        matches!(Simulator::open(direct(None), "nothing"), Err(Error::Refused(code, _)) if code == "name")
    );
    let mut it = Simulator::open(direct(None), "pair").unwrap();
    let why = it.set(0, &[(0, Value::unknown(1))]);
    assert!(matches!(why, Err(Error::Refused(code, _)) if code == "state"));
    assert_eq!(it.run(5), Err(Error::Over));
    assert!(it.bye().is_ok());
}

/// What makes no sense is not sent at all, and the conversation goes on.
#[test]
fn questions_that_are_not_asked() {
    let mut it = Simulator::open(Repeated::first(direct(None)), "register").unwrap();
    let count = it.link().said.len();
    let bit = Value::bit(false);
    assert!(matches!(it.port("nothing"), Err(Error::Asked(_))));
    assert!(
        matches!(it.get(&[3]), Err(Error::Asked(_))),
        "nothing has run"
    );
    for (number, value) in [(3, byte(0)), (9, bit), (0, byte(0))] {
        assert!(matches!(
            it.set(0, &[(number, value)]),
            Err(Error::Asked(_))
        ));
    }
    assert_eq!(it.link().said.len(), count);
    it.set(20, &[(0, bit)]).unwrap();
    assert!(matches!(it.set(19, &[(0, bit)]), Err(Error::Asked(_))));
    it.run(30).unwrap();
    let count = it.link().said.len();
    assert!(matches!(it.run(29), Err(Error::Asked(_))));
    assert!(matches!(it.set(29, &[(0, bit)]), Err(Error::Asked(_))));
    assert!(matches!(it.get(&[]), Err(Error::Asked(_))));
    assert!(matches!(it.get(&[5]), Err(Error::Asked(_))));
    assert_eq!(it.link().said.len(), count);
    assert!(it.set(30, &[(0, bit)]).is_ok());
    for name in ["", "two words"] {
        let why = Simulator::open(direct(None), name).err();
        assert!(matches!(why, Some(Error::Asked(_))));
    }
}

/// A design works by itself, and is told of an input behind its own work at the same time.
#[test]
fn a_design_with_events_of_its_own() {
    let mut it = Simulator::open(direct(None), "blinker").unwrap();
    let ran = it.run(2_500).unwrap();
    // Nobody has set the input yet, and it counts as 0 there.
    let told: Vec<(u64, u128)> = ran
        .changes
        .iter()
        .map(|change| (change.time, change.value.number().unwrap()))
        .collect();
    assert_eq!(told, [(0, 0), (1_000, 1), (2_000, 2)]);
    assert_eq!(ran.next, Some(3_000));
    it.set(3_000, &[(0, byte(4))]).unwrap();
    let ran = it.run(3_000).unwrap();
    let told: Vec<(u64, u128)> = ran
        .changes
        .iter()
        .map(|change| (change.time, change.value.number().unwrap()))
        .collect();
    assert_eq!(told, [(3_000, 7)], "one settled value, and not 3 before it");
    assert_eq!(ran.next, Some(4_000));
}

/// Several requests are answered as if each had been asked alone.
#[test]
fn requests_that_are_sent_together() {
    let (low, high) = ([(0, Value::bit(false))], [(0, Value::bit(true))]);
    let requests = [
        Request::Set(5, &low),
        Request::Run(10),
        Request::Get(&[2, 0]),
        Request::Set(20, &high),
        Request::Run(20),
        Request::Get(&[2]),
    ];
    let open = |spoils| Simulator::open(direct(spoils), "pair").unwrap();
    let mut alone = open(None);
    alone.set(0, &[(1, Value::bit(true))]).unwrap();
    let mut together = open(None);
    together.set(0, &[(1, Value::bit(true))]).unwrap();
    let mut answers = Answers::default();
    for request in &requests {
        let one = alone.ask_all(std::slice::from_ref(request)).unwrap();
        answers.ran.extend(one.ran);
        answers.values.extend(one.values);
    }
    assert_eq!((answers.ran.len(), answers.values.len()), (2, 3));
    assert_eq!(together.ask_all(&requests), Ok(answers));
    assert_eq!((alone.now(), together.now()), (20, 20));
    assert!(together.bye().is_ok());

    // An answer that breaks a rule, in the middle. The farewell still finds its own answer.
    for (at, rule) in [
        ("run 10", Rule::Now),
        ("get equal one", Rule::Now),
        ("run 20", Rule::Now),
    ] {
        let spoils: Spoils = |lines| *lines.last_mut().unwrap() = "ok now 7 next none".to_owned();
        let mut it = open(Some((at, spoils)));
        it.set(0, &[(1, Value::bit(true))]).unwrap();
        let why = it.ask_all(&requests).unwrap_err();
        assert!(
            matches!(&why, Error::Breaks(broken, _) if *broken == rule),
            "{at}: {why:?}"
        );
        assert_eq!(it.run(30), Err(Error::Over));
        assert!(it.bye().is_ok(), "{at}");
    }
    // One that is refused, and all behind it.
    let unknown = [(0, Value::unknown(1))];
    let mut it = open(None);
    let refused = [
        Request::Run(5),
        Request::Set(6, &unknown),
        Request::Run(7),
        Request::Get(&[2]),
    ];
    assert!(matches!(it.ask_all(&refused), Err(Error::Refused(code, _)) if code == "state"));
    assert_eq!(
        (it.now(), it.ask_all(&[Request::Run(8)])),
        (5, Err(Error::Over))
    );
    assert!(it.bye().is_ok());
}

/// What cannot be asked behind an earlier request is seen before anything is sent.
#[test]
fn requests_together_that_are_not_asked() {
    let mut it = Simulator::open(Repeated::first(direct(None)), "pair").unwrap();
    let count = it.link().said.len();
    let low = [(0, Value::bit(false))];
    let set = |at| Request::Set(at, &low);
    for requests in [
        &[Request::Run(30), set(29)][..],
        &[Request::Run(30), Request::Run(29)],
        &[set(20), Request::Run(10), set(19)],
        &[set(20), set(19)],
        &[Request::Get(&[2]), Request::Run(10)],
        &[Request::Run(10), Request::Get(&[3])],
        &[Request::Run(10), Request::Get(&[])],
    ] {
        let why = it.ask_all(requests);
        assert!(matches!(why, Err(Error::Asked(_))), "{requests:?}: {why:?}");
    }
    assert_eq!((it.link().said.len(), it.now()), (count, 0));
    assert_eq!(it.ask_all(&[]), Ok(Answers::default()));
    let good = [
        Request::Run(10),
        Request::Get(&[2]),
        set(20),
        Request::Run(15),
        set(20),
        Request::Run(30),
        set(30),
    ];
    assert_eq!(it.ask_all(&good).unwrap().ran.len(), 3);
    // Eight are few enough that nobody waits for the other side's reading.
    assert_eq!(it.ask_all(&[Request::Run(40); 8]).unwrap().ran.len(), 8);
    let why = it.ask_all(&[Request::Run(40); 9]);
    assert!(matches!(why, Err(Error::Asked(_))), "{why:?}");
}

/// A design ends itself in the middle of several requests, or at the last one.
#[test]
fn an_end_in_the_middle() {
    let high = [(0, Value::bit(true))];
    let open = || Simulator::open(direct(None), "ends").unwrap();
    let mut it = open();
    let answers = it.ask_all(&[
        Request::Run(100),
        Request::Get(&[1]),
        Request::Set(100, &high),
        Request::Run(100),
    ]);
    let answers = answers.unwrap();
    assert_eq!((answers.ran.len(), answers.ran[0].finished), (1, Some(70)));
    assert_eq!((answers.values, it.now()), (vec![], 70));
    assert_eq!(it.get(&[1]), Err(Error::Over));
    assert!(it.bye().is_ok());
    let mut it = open();
    it.ask_all(&[Request::Run(60), Request::Run(100)]).unwrap();
    assert_eq!(it.get(&[1]), Ok(vec![Value::bit(true)]));
}

/// Inputs of one time change together, whether one request names them or two.
#[test]
fn inputs_that_change_together() {
    let mut it = Simulator::open(direct(None), "pair").unwrap();
    let both = |level| [(0, Value::bit(level)), (1, Value::bit(level))];
    it.set(0, &both(false)).unwrap();
    assert_eq!(it.run(5).unwrap().changes.len(), 1);
    it.set(10, &both(true)).unwrap();
    it.set(20, &both(false)[..1]).unwrap();
    it.set(20, &both(false)[1..]).unwrap();
    assert_eq!(it.run(30).unwrap().changes, []);
    it.set(40, &both(true)[..1]).unwrap();
    assert_eq!(it.run(50).unwrap().changes.len(), 1);
}

/// An input that changes at the time of the design's own work comes behind that work.
#[test]
fn an_input_that_comes_behind() {
    for (at, kept) in [(99, true), (100, false), (101, false)] {
        let mut it = Simulator::open(direct(None), "keeps").unwrap();
        it.set(0, &[(0, Value::bit(false))]).unwrap();
        it.set(at, &[(0, Value::bit(true))]).unwrap();
        it.run(200).unwrap();
        assert_eq!(it.get(&[1]), Ok(vec![Value::bit(kept)]), "{at}");
    }
}

/// Behind the end of its design the stand-in tells values and takes the farewell, and time does not go on.
#[test]
fn a_design_that_has_ended() {
    let mut link = direct(None);
    let mut says = |request: &str| {
        link.send(request).unwrap();
        std::mem::take(&mut link.lines).pop_back().unwrap()
    };
    assert!(says("hello 0").starts_with("ok"));
    assert_eq!(says("open ends"), "ok");
    assert_eq!(says("run 100"), "ok now 70 finished");
    assert_eq!(says("run 100"), "error syntax the design has ended");
}

#[test]
fn a_design_that_does_not_go_on() {
    let mut it = Simulator::open(direct(None), "endless").unwrap();
    assert_eq!(it.run(49).unwrap().next, Some(50));
    assert!(matches!(it.run(50), Err(Error::Refused(code, _)) if code == "unsettled"));

    let mut it = Simulator::open(direct(None), "ends").unwrap();
    let ran = it.run(100).unwrap();
    assert_eq!((ran.finished, it.now()), (Some(70), 70));
    assert_eq!(it.get(&[1]), Ok(vec![Value::bit(true)]));
    assert!(matches!(it.run(100), Err(Error::Asked(_))));
    assert!(matches!(
        it.set(100, &[(0, Value::bit(true))]),
        Err(Error::Asked(_))
    ));
    assert!(it.bye().is_ok());

    let mut it = Simulator::open(direct(None), "fails").unwrap();
    assert!(it.run(69).is_ok());
    assert!(matches!(it.run(100), Err(Error::Refused(code, _)) if code == "fatal"));
}

/// The design is asked for what it had before an edge, and gets its inputs a quarter of a period behind one.
#[test]
fn what_an_edge_consists_of() {
    let it = Simulator::open(Repeated::first(direct(None)), "register").unwrap();
    let count = it.link().said.len();
    let clock = Clock::new(1_000_000_000_000).unwrap();
    let first = [("rst_n", Value::bit(false)), ("next", byte(3))];
    let mut it = Clocked::new(it, clock, "clk", &first).unwrap();
    assert!(matches!(it.number("held"), Err(Error::Asked(_))));
    it.edge().unwrap();
    // Before the first edge the register has nothing.
    assert_eq!(it.seen("held"), Ok(Value::unknown(8)));
    let why = Error::Unknown("held".to_owned(), Value::unknown(8), 1);
    assert_eq!(it.number("held"), Err(why));
    it.drive("rst_n", Value::bit(true)).unwrap();
    it.drive("next", byte(9)).unwrap();
    it.drive("next", byte(5)).unwrap();
    it.edge().unwrap();
    assert_eq!((it.number("held"), it.number("sum")), (Ok(0), Ok(5)));
    it.edge().unwrap();
    assert_eq!((it.number("held"), it.number("sum")), (Ok(5), Ok(10)));
    assert_eq!(it.edges(), 3);
    let requests: Vec<&str> = it.simulator().link().said[count..]
        .iter()
        .filter_map(|line| line.strip_prefix('>'))
        .collect();
    let wanted = [
        "set 0 clk=0 rst_n=0 next=00000011",
        "run 999",
        "get held sum",
        "set 1000 clk=1",
        "run 1000",
        "set 1250 rst_n=1 next=00000101",
        "set 1500 clk=0",
        "run 1999",
        "get held sum",
        "set 2000 clk=1",
        "run 2000",
        "set 2500 clk=0",
        "run 2999",
        "get held sum",
        "set 3000 clk=1",
        "run 3000",
    ];
    assert_eq!(requests, wanted);
    // All five of the last edge were sent before an answer to one of them was taken.
    let said = &it.simulator().link().said;
    let last = said
        .iter()
        .position(|line| line == ">set 2500 clk=0")
        .unwrap();
    let signs: String = said[last..].iter().map(|line| &line[..1]).collect();
    assert_eq!(signs, ">>>>><<<<<<<", "{said:?}");
    for (name, value) in [("clk", 1), ("held", 8), ("rst_n", 8), ("nothing", 1)] {
        assert!(matches!(
            it.drive(name, Value::unknown(value)),
            Err(Error::Asked(_))
        ));
    }
    assert!(matches!(it.seen("next"), Err(Error::Asked(_))));
    assert!(it.bye().is_ok());
}

#[test]
fn a_clocked_design_needs_all_its_inputs() {
    let clock = Clock::new(1_000_000).unwrap();
    let open = |name| Simulator::open(direct(None), name).unwrap();
    let (reset, next) = (("rst_n", Value::bit(false)), ("next", byte(3)));
    for inputs in [
        &[reset][..],
        &[reset, next, next],
        &[reset, next, ("clk", Value::bit(true))],
    ] {
        let why = Clocked::new(open("register"), clock, "clk", inputs).err();
        assert!(matches!(why, Some(Error::Asked(_))), "{inputs:?}");
    }
    let inputs = [reset, next, ("held", byte(3))];
    assert!(Clocked::new(open("register"), clock, "clk", &inputs).is_err());
    assert!(Clocked::new(open("register"), clock, "clock", &[reset, next]).is_err());
    // Their order is free.
    assert!(Clocked::new(open("register"), clock, "clk", &[next, reset]).is_ok());
    let mute = Clocked::new(open("mute"), clock, "clk", &[]).err();
    assert!(matches!(mute, Some(Error::Asked(_))), "nobody could see it");
    // This one ends itself at 70, long before the first edge.
    let mut it = Clocked::new(open("ends"), clock, "clk", &[]).unwrap();
    assert_eq!(it.edge(), Err(Error::Finished(70)));
    assert!(it.bye().is_ok());
    // And here 70 is the first edge, and not before it.
    let clock = Clock::new(14_285_714_285_714).unwrap();
    assert_eq!(clock.edge(1), Ok(70));
    let mut it = Clocked::new(open("ends"), clock, "clk", &[]).unwrap();
    assert_eq!(it.edge(), Err(Error::Finished(70)));
    assert!(it.bye().is_ok());
}

const SIGNALS: Signals<'static> = Signals {
    request: "req",
    write: "we",
    address: "addr",
    data: "wdata",
    ready: "ready",
    answer: "rdata",
};

fn slow(most: u32) -> Bus<'static, Direct> {
    let simulator = Simulator::open(direct(None), "slow").unwrap();
    let low = |name| (name, Value::bit(false));
    let first = [
        low("req"),
        low("we"),
        ("addr", Value::of(4, 0).unwrap()),
        ("wdata", byte(0)),
    ];
    let pins = Clocked::new(simulator, Clock::new(16_000_000).unwrap(), "clk", &first).unwrap();
    Bus::new(pins, SIGNALS, most)
}

/// An access takes two edges, and as many more as the design makes it wait. The next one follows at once.
#[test]
fn accesses_and_their_edges() {
    let mut bus = slow(20);
    for address in 0..16 {
        let edges = address as u32 + 2;
        let done = bus.access(address, Some(0xA0 | address)).unwrap();
        assert_eq!(done, Done { data: 0, edges });
    }
    assert_eq!(bus.pins.edges(), (2..18).sum::<u64>());
    for address in (0..16).rev() {
        let edges = address as u32 + 2;
        let done = bus.access(address, None).unwrap();
        assert_eq!(
            done,
            Done {
                data: 0xA0 | address,
                edges
            }
        );
    }
    // Without a request nothing is ready.
    for _ in 0..5 {
        bus.pins.edge().unwrap();
        assert_eq!(bus.pins.number("ready"), Ok(0));
    }
    assert!(matches!(bus.access(16, None), Err(Error::Asked(_))));
    assert!(matches!(bus.access(0, Some(256)), Err(Error::Asked(_))));
}

#[test]
fn an_access_that_takes_too_long() {
    let mut bus = slow(6);
    assert_eq!(bus.access(4, Some(9)), Ok(Done { data: 0, edges: 6 }));
    assert_eq!(bus.access(4, None), Ok(Done { data: 9, edges: 6 }));
    assert_eq!(bus.access(5, None), Err(Error::NoReady(6)));
}

/// The design is ready, and the byte is one that nobody has written.
#[test]
fn a_read_without_a_level() {
    let found = slow(6).access(1, None);
    let unknown = Error::Unknown("rdata".to_owned(), Value::unknown(8), 3);
    assert_eq!(found, Err(unknown));
}

/// Each error says what happened, for people.
#[test]
fn the_words_of_the_errors() {
    let value = Value::unknown(2);
    let cases = [
        (
            Error::Start("no such file".to_owned()),
            "the simulator does not start: no such file",
        ),
        (Error::Ended, "the simulator has ended"),
        (
            Error::Silent(std::time::Duration::from_secs(5)),
            "the simulator said nothing for 5s",
        ),
        (
            Error::Refused("name".to_owned(), "abc".to_owned()),
            "the simulator refuses (name): abc",
        ),
        (
            Error::Breaks(Rule::Order, "change 1".to_owned()),
            "the answer breaks the rule Order: change 1",
        ),
        (
            Error::Asked("a port".to_owned()),
            "this cannot be asked: a port",
        ),
        (Error::Over, "nothing goes on after an error or an end"),
        (Error::Finished(70), "the design ended itself at 70 fs"),
        (
            Error::Unknown("rdata".to_owned(), value, 4),
            "rdata is xx at edge 4",
        ),
        (Error::NoReady(6), "no answer from the design in 6 edges"),
    ];
    for (error, words) in cases {
        assert_eq!(error.to_string(), words);
    }
}

#[test]
fn a_port_of_128_bits() {
    let mut it = Simulator::open(direct(None), "wide").unwrap();
    let number = 0x0123_4567_89AB_CDEF_0011_2233_4455_6677;
    it.set(0, &[(0, Value::of(128, number).unwrap())]).unwrap();
    it.run(0).unwrap();
    assert_eq!(it.get(&[1]).unwrap()[0].number(), Some(!number));
}

/// It answers with line after line, and none of them is the last one.
struct Babbles(u32);

impl Link for Babbles {
    fn send(&mut self, _: &str) -> Result<(), Error> {
        Ok(())
    }

    fn receive(&mut self) -> Result<String, Error> {
        self.0 += 1;
        // The test ends too, if nobody stops this.
        if self.0 > 1 << 21 {
            return Err(Error::Ended);
        }
        Ok("more".to_owned())
    }
}

#[test]
fn an_answer_without_an_end() {
    let found = Simulator::open(Babbles(0), "register").map(|_| ());
    assert_eq!(found, Err(Error::Breaks(Rule::Form, "more".to_owned())));
}

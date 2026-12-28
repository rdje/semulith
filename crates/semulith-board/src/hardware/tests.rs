use super::*;
use crate::bus::Region;
use crate::{computer, netboard, oddboard, virtboard};

/// The value of `(name value)` or `(name "value")` in `line`.
fn field<'a>(line: &'a str, name: &str) -> &'a str {
    let (_, rest) = line.split_once(&format!("({name} ")).expect(line);
    rest.split(')').next().unwrap().trim_matches('"')
}

fn number(text: &str) -> u64 {
    let digits = text.replace('_', "");
    match digits.strip_prefix("0x") {
        Some(digits) => u64::from_str_radix(digits, 16).unwrap(),
        None => digits.parse().unwrap(),
    }
}

fn regions(text: &str) -> Vec<(String, Region)> {
    let lines = text.lines().filter(|line| line.starts_with("  (region "));
    lines
        .map(|line| {
            let [base, size] = ["base", "size"].map(|name| number(field(line, name)));
            assert_eq!(number(field(line, "end")), base + size);
            (field(line, "name").to_owned(), Region { base, size })
        })
        .collect()
}

#[test]
fn a_description_is_of_its_board() {
    for (board, text) in DESCRIPTIONS {
        assert_eq!(field(text, "board"), *board);
        assert!(text.contains(&format!("profiles/{board}/board.sexp (sha256 ")));
        assert_eq!(description(board), Some(*text));
    }
    assert_eq!(description("nosuch"), None);
}

/// Every region of the description is where the machine has it, and the machine has no others.
#[test]
fn a_description_has_the_places_of_the_machine() {
    for plan in [
        &virtboard::map::PLAN,
        &computer::map::PLAN,
        &oddboard::map::PLAN,
    ] {
        let text = description(plan.board).unwrap();
        let mut described = regions(text);
        let mut there: Vec<(String, Region)> = Vec::new();
        there.extend(
            plan.places
                .iter()
                .map(|place| (place.name.to_owned(), place.region)),
        );
        let by_base = |place: &(String, Region)| place.1.base;
        described.sort_by_key(by_base);
        there.sort_by_key(by_base);
        assert_eq!(described, there, "{}", plan.board);
        // A board says how many steps make a tick, or how many ticks a step.
        let steps = if text.contains("(ticks-per-step ") {
            assert_eq!(field(text, "ticks-per-step"), "1");
            1
        } else {
            number(field(text, "steps-per-tick"))
        };
        assert_eq!(steps, plan.steps_per_tick);
    }
    let map = netboard::map::RAM0;
    let described = regions(description("netboard-lab-v0").unwrap());
    let there = [
        ("ram0", map),
        ("uart0", netboard::map::UART0),
        ("eth0", netboard::map::ETH0),
    ];
    assert_eq!(
        described,
        there.map(|(name, region)| (name.to_owned(), region))
    );
}

//! The interconnect against its dossier's expected reads, against its table of registers, and against a second account
//! of its rules.
//!
//! The values come from the expectation file, which was derived from the product specification by hand. Only the
//! stimulus, prose there, is written here.
use super::*;
use crate::nrf52_bus::tests::{every_place, offset_of, replay};
use semulith_core::env::AccessWidth::W;

const CHANNEL: &str =
    include_str!("../../../../profiles/nrf52833-ppi-lab-v0/expectations/channel.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/nrf52833-ppi-lab-v0/registers.sexp");

/// What a program, a device or the clock does. A register goes by its name in the dossier.
enum Act {
    Store(&'static str, u32),
    Event(u32),
    Cycle,
}
use Act::{Cycle, Event, Store};

#[test]
fn a_timer_starts_two_tasks_of_an_event_generator() {
    let stimulus: [&[Act]; 7] = [
        &[Cycle],
        &[
            Store("eep3", 0x4000_A140),
            Store("tep3", 0x4001_4000),
            Store("fork3", 0x4001_4004),
            Event(0x4000_A140),
            Cycle,
        ],
        &[Store("chenset", 8), Event(0x4000_A140)],
        &[Cycle],
        &[Cycle],
        &[
            Store("chg1", 0x0010_0008),
            Store("disable1", 1),
            Event(0x4000_A140),
            Cycle,
        ],
        &[
            Store("enable1", 1),
            Event(0x4000_A140),
            Event(0x4000_8140),
            Cycle,
        ],
    ];
    replay(
        REGISTERS,
        CHANNEL,
        &mut Interconnect::default(),
        &stimulus,
        |interconnect, act| {
            match act {
                Store(name, data) => interconnect
                    .store(offset_of(REGISTERS, name), W, (*data).into())
                    .unwrap(),
                Event(event) => interconnect.notice(*event),
                Cycle => return Some(("starts", interconnect.tick())),
            }
            None
        },
    );
}

#[test]
fn every_place_of_the_block() {
    every_place(REGISTERS, Interconnect::new);
}

/// One channel of the second account.
#[derive(Clone, Default)]
struct Channel {
    event: u32,
    tasks: [u32; 2],
    is_enabled: bool,
    /// Groups that have it.
    groups: [bool; 6],
    waits: bool,
    /// A group has enabled it in this period.
    is_safe: bool,
}

/// The rules once more in another way: a list of channels, and each knows its groups.
#[test]
fn twenty_thousand_steps_beside_a_second_account() {
    let mut seed = 0x5283_3015_u64;
    let mut next = move |below: u32| {
        seed = seed
            .wrapping_mul(0x5851_F42D_4C95_7F2D)
            .wrapping_add(0x1405_7B7E_F767_814F);
        (seed >> 33) as u32 % below
    };
    // A few addresses, so that they meet. The first six belong to the fixed channels.
    let events = [
        0x8140, 0x8144, 0x1128, 0x1100, 0x1104, 0xB140, 0x9140, 0xA144,
    ]
    .map(|low| 0x4000_0000 + low);
    let mut interconnect = Interconnect::new();
    let mut channels = vec![Channel::default(); 32];
    for (channel, (event, task)) in channels[20..].iter_mut().zip([
        (events[0], 0x4000_1000),
        (events[0], 0x4000_1004),
        (events[1], 0x4000_1010),
        (events[2], 0x4000_F000),
        (events[3], 0x4000_F000),
        (events[4], 0x4000_F004),
        (events[4], 0x4000_8044),
        (0x4000_110C, 0x4000_8048),
        (events[5], 0x4000_1000),
        (events[5], 0x4000_1004),
        (events[5], 0x4000_800C),
        (events[5], 0x4000_8000),
    ]) {
        (channel.event, channel.tasks[0]) = (event, task);
    }
    let mut starts = 0;
    for step in 0..20_000 {
        let (what, index, bits) = (
            next(16),
            next(20) as usize,
            next(1 << 16) << 16 | next(1 << 16),
        );
        let group = next(6) as usize;
        let mut store = |name: String, data: u32| {
            interconnect
                .store(offset_of(REGISTERS, &name), W, data.into())
                .unwrap();
        };
        let of = |channel: usize| bits >> channel & 1 != 0;
        match what {
            0 | 1 => {
                channels[index].event = events[next(8) as usize];
                store(format!("eep{index}"), channels[index].event);
            }
            2 => {
                channels[index].tasks[0] = 0x4001_4000 + 4 * next(16);
                store(format!("tep{index}"), channels[index].tasks[0]);
            }
            3 => {
                let index = next(32) as usize;
                channels[index].tasks[1] = 0x4001_5000 + 4 * next(16);
                store(format!("fork{index}"), channels[index].tasks[1]);
            }
            4 => {
                (0..32).for_each(|channel| channels[channel].is_enabled = of(channel));
                store("chen".to_owned(), bits);
            }
            5 => {
                (0..32)
                    .filter(|channel| of(*channel))
                    .for_each(|channel| channels[channel].is_enabled = true);
                store("chenset".to_owned(), bits);
            }
            6 => {
                (0..32)
                    .filter(|channel| of(*channel))
                    .for_each(|channel| channels[channel].is_enabled = false);
                store("chenclr".to_owned(), bits);
            }
            7 => {
                (0..32).for_each(|channel| channels[channel].groups[group] = of(channel));
                store(format!("chg{group}"), bits);
            }
            8 => {
                for channel in channels.iter_mut().filter(|channel| channel.groups[group]) {
                    (channel.is_enabled, channel.is_safe) = (true, true);
                }
                store(format!("enable{group}"), 1);
            }
            9 => {
                for channel in channels
                    .iter_mut()
                    .filter(|channel| channel.groups[group] && !channel.is_safe)
                {
                    channel.is_enabled = false;
                }
                store(format!("disable{group}"), 1);
            }
            10..=12 => {
                let event = events[next(8) as usize];
                interconnect.notice(event);
                for channel in channels
                    .iter_mut()
                    .filter(|channel| channel.is_enabled && channel.event == event)
                {
                    channel.waits = true;
                }
            }
            _ => {
                let found = interconnect.tick();
                for (index, channel) in channels.iter_mut().enumerate() {
                    let has_started = found >> index & 1 != 0;
                    assert_eq!(has_started, channel.waits, "step {step}, channel {index}");
                    assert_eq!(
                        interconnect.tasks(index as u32),
                        channel.tasks,
                        "step {step}, channel {index}"
                    );
                    starts += u32::from(has_started);
                    (channel.waits, channel.is_safe) = (false, false);
                }
            }
        }
        let wanted = channels
            .iter()
            .rev()
            .fold(0, |bits, channel| bits << 1 | u32::from(channel.is_enabled));
        assert_eq!(interconnect.enabled(), wanted, "step {step}");
    }
    assert!(starts > 5000, "{starts} channels have started their tasks");
}

//! The network card against its dossier's expected values, then as drivers use it, well and badly.
//!
//! The values come from the expectation files, which were derived from the specification and not from this
//! model. Only the stimulus, prose there, is written here.
use super::bench::{
    packet, Bench, ADDRESS, AVAILABLE, BASE, BOTH, HEADER_AT, INCOMING, NEXT, OUT, OUTGOING, ROOM,
    TABLE, USED,
};
use super::*;
use crate::expectations::{steps, Pinned};

const START: &str =
    include_str!("../../../../profiles/virtio-net-lab-v0/expectations/start.expected.sexp");
const SENDS: &str =
    include_str!("../../../../profiles/virtio-net-lab-v0/expectations/send.expected.sexp");
const RECEIVES: &str =
    include_str!("../../../../profiles/virtio-net-lab-v0/expectations/receive.expected.sexp");

type Machine = Bench<VirtioNet>;

fn machine() -> Machine {
    Bench::new(VirtioNet::new(ADDRESS))
}

fn number(text: &str) -> u32 {
    match text.strip_prefix("0x") {
        Some(digits) => u32::from_str_radix(digits, 16).unwrap(),
        None => text.parse().unwrap(),
    }
}

/// Numbers with a space between them.
fn numbers(text: &str) -> Vec<u32> {
    text.split(' ').map(number).collect()
}

/// The length of a packet, its first and its last byte.
fn ends(packet: &[u8]) -> Vec<u32> {
    let [first, last] = [packet[0], packet[packet.len() - 1]].map(u32::from);
    vec![packet.len() as u32, first, last]
}

/// Header and packet in the buffer that was used last. It may lie in several parts.
fn arrived(machine: &Machine) -> Vec<u8> {
    let used = machine.used(RECEIVE);
    let (head, len) = machine.entry(RECEIVE, u64::from((used - 1) % machine.size));
    let mut bytes = Vec::new();
    let mut place = TABLE[0] + 16 * u64::from(head);
    while bytes.len() < len as usize {
        let descriptor = u128::from_le_bytes(machine.ram.get(place, 16).try_into().unwrap());
        let part = ((descriptor >> 64) as u32).min(len - bytes.len() as u32);
        bytes.extend(machine.ram.get(descriptor as u64, part as usize));
        place = TABLE[0] + 16 * (descriptor >> 112) as u64;
    }
    bytes
}

/// Hold everything a step names to its value.
fn observe(machine: &mut Machine, step: usize, pinned: &[Pinned<'_>]) {
    assert!(!pinned.is_empty(), "step {step} pins nothing");
    for (name, value) in pinned {
        let entry = [("sends-", SEND), ("receives-", RECEIVE)]
            .into_iter()
            .find_map(|(prefix, queue)| Some((queue, name.strip_prefix(prefix)?)));
        let found = match (*name, entry) {
            (_, Some((queue, "idx"))) => vec![machine.used(queue).into()],
            (_, Some((queue, entry))) => {
                let (head, len) = machine.entry(queue, number(entry).into());
                vec![head, len]
            }
            ("packets", _) => vec![machine.wire.len() as u32],
            ("sent", _) => ends(machine.wire.last().unwrap()),
            ("got", _) => ends(&arrived(machine)[HEADER..]),
            ("flags", _) => vec![arrived(machine)[0].into()],
            ("gso_type", _) => vec![arrived(machine)[1].into()],
            ("num_buffers", _) => {
                let header = arrived(machine);
                vec![u16::from_le_bytes([header[10], header[11]]).into()]
            }
            ("line", _) => vec![machine.device.interrupts().into()],
            ("feature-32", _) => vec![machine.reads(DEVICE_FEATURES) & 1],
            (register, _) => vec![machine.reads(match register {
                "MagicValue" => MAGIC_VALUE,
                "Version" => VERSION,
                "DeviceID" => DEVICE_ID,
                "Status" => STATUS,
                "InterruptStatus" => INTERRUPT_STATUS,
                "QueueReady" => QUEUE_READY,
                "QueueNumMax" => QUEUE_NUM_MAX,
                other => panic!("no such name: {other}"),
            })],
        };
        assert_eq!(found, numbers(value), "step {step}: {name}");
    }
}

/// Run a file: `stimulus` is what happens before the reads of each of its steps.
fn hold(file: &str, stimulus: &[&dyn Fn(&mut Machine)]) {
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    let mut machine = machine();
    for (index, happens) in stimulus.iter().enumerate() {
        happens(&mut machine);
        observe(&mut machine, index + 1, &steps[index]);
    }
}

/// Registers written one after another.
fn stores(pairs: &'static [(u64, u32)]) -> impl Fn(&mut Machine) {
    move |machine| {
        for (offset, data) in pairs {
            machine.writes(*offset, *data);
        }
    }
}

#[test]
fn the_start_goes_as_the_specification_says() {
    hold(
        START,
        &[
            &stores(&[]),
            &stores(&[(STATUS, 1), (STATUS, 3)]),
            &stores(&[(DEVICE_FEATURES_SEL, 1)]),
            &stores(&[(DRIVER_FEATURES_SEL, 1), (DRIVER_FEATURES, 1), (STATUS, 11)]),
            &stores(&[(QUEUE_SEL, 2)]),
            &|machine| {
                machine.place_queues();
                machine.writes(STATUS, 15);
            },
            &stores(&[(STATUS, 0)]),
            &|machine| {
                machine.negotiate([1 << 4, 1]);
            },
        ],
    );
}

#[test]
fn packets_are_sent_as_the_specification_says() {
    hold(
        SENDS,
        &[
            &|machine| {
                machine.start([0, 1]);
                machine.send(&[0x11; 60]);
            },
            &stores(&[(INTERRUPT_ACK, 1)]),
            &|machine| {
                machine.ram.put(AVAILABLE[1], &[1]);
                machine.lay_out(&[0x22; 1514]);
                machine.ram.put(OUTGOING - 2, &[0; 2]);
                machine.describe(SEND, 3, (HEADER_AT, 10), NEXT, 0);
                machine.describe(SEND, 0, (OUTGOING - 2, 102), NEXT, 1);
                machine.describe(SEND, 1, (OUTGOING + 100, 1414), 0, 0);
                machine.offer(SEND, 3);
                machine.notify();
            },
            &Machine::notify,
            &|machine| {
                machine.lay_out(&[0x33; 60]);
                machine
                    .ram
                    .put(HEADER_AT, &[0x80, 0, 0, 0, 0, 0, 1, 1, 1, 1, 0, 0]);
                machine.offer(SEND, 0);
                machine.notify();
            },
        ],
    );
}

#[test]
fn packets_arrive_as_the_specification_says() {
    hold(
        RECEIVES,
        &[
            &|machine| {
                machine.start([0, 1]);
                machine.make_room(2, 1526);
                machine.make_room(0, 1526);
                machine.writes(QUEUE_NOTIFY, RECEIVE);
                machine.work();
            },
            &|machine| {
                machine.arrives(&[0x44; 60]);
            },
            &|machine| {
                machine.writes(INTERRUPT_ACK, 1);
                machine.ram.put(AVAILABLE[0], &[1]);
                machine.arrives(&[0x55; 1514]);
            },
            &|machine| {
                machine.describe(RECEIVE, 1, (INCOMING + 0x800, 5), NEXT | OUT, 3);
                machine.describe(RECEIVE, 3, (INCOMING + 0x1800, 1521), OUT, 0);
                machine.offer(RECEIVE, 1);
                machine.arrives(&[0x66; 100]);
            },
        ],
    );
}

/// Numbers that look random and are the same in every run.
struct Dice(u64);

impl Dice {
    /// A number below `sides`.
    fn roll(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % sides
    }
}

/// Traffic in both directions, cut in all ways, against a wire kept beside it.
#[test]
fn traffic_in_both_directions_arrives_whole() {
    let mut dice = Dice(0x9E37_79B9_7F4A_7C15);
    let mut machine = machine();
    machine.size = 8;
    machine.start(BOTH);
    let (mut sent, mut free, mut lost) = (Vec::new(), 0_u16, 0);
    for round in 0..20_000 {
        match dice.roll(3) {
            0 => {
                let packet = packet(14 + dice.roll(1501), round as u8);
                machine.lay_out(&packet);
                machine.ram.put(OUTGOING - 12, &[0; 12]);
                // Header and packet lie behind each other, cut at three places.
                let mut cuts = [0; 3].map(|_| dice.roll(packet.len() + 13) as u64);
                cuts.sort_unstable();
                let ends = [cuts[0], cuts[1], cuts[2], packet.len() as u64 + 12];
                let mut from = 0;
                for (number, end) in (0..).zip(ends) {
                    let part = (OUTGOING - 12 + from, (end - from) as u32);
                    let flags = if number == 3 { 0 } else { NEXT };
                    machine.describe(SEND, number, part, flags, number + 1);
                    from = end;
                }
                machine.offer(SEND, 0);
                machine.notify();
                sent.push(packet);
            }
            1 if free < 2 => {
                machine.make_room(machine.offered[0] % 2, ROOM);
                free += 1;
            }
            _ => {
                let packet = packet(14 + dice.roll(1501), !(round as u8));
                let before = machine.ram.clone();
                let taken = machine.arrives(&packet);
                assert_eq!(taken, free > 0, "round {round}");
                if taken {
                    free -= 1;
                    let found = arrived(&machine);
                    assert_eq!(found[..12], [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0]);
                    assert!(found[12..] == packet, "round {round}");
                } else {
                    lost += 1;
                    assert!(machine.ram == before, "round {round}");
                }
            }
        }
    }
    assert!(machine.wire == sent);
    assert!(sent.len() > 5_000 && lost > 1_000, "{} {lost}", sent.len());
    assert_eq!(
        (machine.device.lost(), machine.device.forbidden()),
        (lost, 0)
    );
    assert_eq!(machine.reads(STATUS), 15);
}

/// Descriptors and rings full of nonsense, in both queues: the card stops and says so, or carries out what
/// happens to be a packet. It never fails itself, and a reset always brings it back.
#[test]
fn nonsense_in_the_queues_is_survived() {
    let mut dice = Dice(0x2545_F491_4F6C_DD1D);
    let mut machine = machine();
    let mut stopped = [0; 2];
    for _ in 0..20_000 {
        machine.start(BOTH);
        machine.wire.clear();
        let queue = [RECEIVE, SEND][dice.roll(2)];
        for number in 0..4 {
            let addr = [
                HEADER_AT,
                OUTGOING,
                INCOMING,
                TABLE[1],
                USED[0],
                0,
                BASE - 1,
                u64::MAX,
                BASE + 0xFFFF,
            ];
            let len = [0, 1, 11, 12, 13, 26, 60, 1526, 0x8000, u32::MAX];
            let among = [5, 5, 5, 9][dice.roll(4)];
            let part = (addr[dice.roll(among)], len[dice.roll(10)]);
            let mut flags = dice.roll(2) as u16;
            if dice.roll(8) == 0 {
                flags |= dice.roll(8) as u16;
            } else if queue == RECEIVE {
                flags |= OUT;
            }
            machine.describe(queue, number, part, flags, dice.roll(5) as u16);
        }
        machine.offer(queue, dice.roll(5) as u16);
        if dice.roll(8) == 0 {
            let ring = AVAILABLE[queue as usize];
            machine.ram.put(ring + 2, &[dice.roll(256) as u8, 0]);
        }
        machine.notify();
        machine.arrives(&packet(60, 0));
        let status = machine.reads(STATUS);
        assert!(
            [15, 15 | DEVICE_NEEDS_RESET].contains(&status),
            "{status:#x}"
        );
        assert!(machine
            .wire
            .iter()
            .all(|p| PACKET.contains(&(p.len() as u64))));
        stopped[queue as usize] += u32::from(status != 15);
    }
    assert!(
        stopped.iter().all(|n| (1_000..9_900).contains(n)),
        "{stopped:?}"
    );
    machine.start(BOTH);
    machine.wire.clear();
    machine.send(&packet(60, 1));
    machine.make_room(0, ROOM);
    assert!(machine.arrives(&packet(60, 2)));
    assert_eq!(machine.wire, [packet(60, 1)]);
}

/// Both indexes of each queue are 16 bits wide and go round.
#[test]
fn the_indexes_wrap() {
    let mut machine = machine();
    machine.start(BOTH);
    machine.lay_out(&[7; 14]);
    machine.make_room(0, 26);
    for number in 1..=0x1_0003_u32 {
        machine.offer(SEND, 0);
        machine.notify();
        assert!(machine.arrives(&[8; 14]));
        machine.offer(RECEIVE, 0);
        for queue in [SEND, RECEIVE] {
            assert_eq!(machine.used(queue), number as u16);
        }
    }
    assert_eq!(machine.wire.len(), 0x1_0003);
    assert_eq!(machine.entry(RECEIVE, 2), (0, 26));
}

/// The queue at its greatest, and a packet in as many parts as it has.
#[test]
fn a_packet_can_fill_the_queue() {
    let mut machine = machine();
    machine.size = QUEUE_MAX as u16;
    machine.start(BOTH);
    let packet = packet(12 + 127 * 11 - 12, 5);
    machine.lay_out(&packet);
    for number in 1..128 {
        let place = OUTGOING + 11 * u64::from(number - 1);
        let flags = if number == 127 { 0 } else { NEXT };
        machine.describe(SEND, number, (place, 11), flags, number + 1);
    }
    machine.offer(SEND, 0);
    machine.notify();
    assert_eq!(machine.wire, [packet]);
}

/// Both rings full to their last entry.
#[test]
fn the_rings_can_be_full() {
    let mut machine = machine();
    machine.start(BOTH);
    machine.lay_out(&packet(60, 1));
    for number in 0..4 {
        machine.offer(SEND, 0);
        machine.make_room(number, ROOM);
    }
    machine.notify();
    for number in 0..5 {
        assert_eq!(machine.arrives(&packet(60, number)), number < 4);
    }
    assert_eq!((machine.used(SEND), machine.used(RECEIVE)), (4, 4));
    assert_eq!((machine.reads(STATUS), machine.device.lost()), (15, 1));
}

/// A machine that is copied goes on in both copies alike: nothing of the card lies outside it.
#[test]
fn a_copy_goes_on_alike() {
    let mut machine = machine();
    machine.start(BOTH);
    machine.lay_out(&packet(60, 1));
    machine.offer(SEND, 0);
    machine.make_room(0, ROOM);
    machine.writes(QUEUE_NOTIFY, SEND);
    let (mut card, mut ram) = (machine.device.clone(), machine.ram.clone());
    machine.work();
    machine.arrives(&packet(60, 2));
    assert_eq!(card.send(&mut ram), Some(packet(60, 1)));
    assert_eq!(card.send(&mut ram), None);
    assert!(card.receive(&mut ram, &packet(60, 2)));
    assert!(machine.ram == ram && machine.device == card);
}

/// Only a packet to be sent is work that waits for the machine.
#[test]
fn the_card_tells_that_a_packet_waits() {
    let mut machine = machine();
    machine.start(BOTH);
    machine.lay_out(&packet(60, 1));
    machine.offer(SEND, 0);
    machine.writes(QUEUE_NOTIFY, RECEIVE);
    assert!(!machine.device.is_notified());
    machine.writes(QUEUE_NOTIFY, SEND);
    assert!(machine.device.is_notified());
    machine.work();
    assert!(!machine.device.is_notified());
}

/// A driver that knows the specification's numbers and none of this model's names. The other tests use the
/// names, and would agree with a wrong number behind one.
#[test]
fn a_driver_in_plain_numbers_sends_and_receives() {
    let mut machine = machine();
    let seen = [0x000, 0x004, 0x008].map(|offset| machine.reads(offset));
    assert_eq!(seen, [0x7472_6976, 2, 1]);
    let address = [0u64, 1, 2, 3, 4, 5].map(|at| machine.device.load(0x100 + at, AccessWidth::B));
    assert_eq!(address, ADDRESS.map(|byte| Ok(byte.into())));
    for (word, offered) in [(0, 1 << 5), (1, 1)] {
        machine.writes(0x014, word);
        assert_eq!(machine.reads(0x010), offered);
    }
    let agree = [
        (0x070, 1),
        (0x070, 3),
        (0x024, 0),
        (0x020, 1 << 5),
        (0x024, 1),
        (0x020, 1),
        (0x070, 11),
    ];
    // Queue 0, for what arrives, has its three parts at 0x1000, 0x2000 and 0x3000, and queue 1 at 0x4000.
    let arriving = [
        (0x030, 0),
        (0x038, 4),
        (0x080, 0x8000_1000),
        (0x084, 1),
        (0x090, 0x8000_2000),
    ];
    let more = [(0x094, 1), (0x0a0, 0x8000_3000), (0x0a4, 1), (0x044, 1)];
    let sending = [
        (0x030, 1),
        (0x038, 4),
        (0x080, 0x8000_4000),
        (0x084, 1),
        (0x090, 0x8000_5000),
    ];
    let last = [
        (0x094, 1),
        (0x0a0, 0x8000_6000),
        (0x0a4, 1),
        (0x044, 1),
        (0x070, 15),
    ];
    let stores = agree
        .into_iter()
        .chain(arriving)
        .chain(more)
        .chain(sending)
        .chain(last);
    for (offset, data) in stores {
        machine.writes(offset, data);
    }
    assert_eq!(machine.reads(0x070), 15);

    // One buffer in each queue: a descriptor has the address, the length, the flags and the next one.
    const RAM: u64 = 0x1_8000_0000;
    let [out, back] = [packet(60, 1), packet(77, 2)];
    let room = 12 + 1514;
    machine.ram.put(RAM + 0x1000, &(RAM + 0xA000).to_le_bytes());
    machine
        .ram
        .put(RAM + 0x1008, &(room | 2u64 << 32).to_le_bytes());
    machine.ram.put(RAM + 0x4000, &(RAM + 0x7000).to_le_bytes());
    machine.ram.put(RAM + 0x4008, &72u64.to_le_bytes());
    machine.ram.put(RAM + 0x7000, &[0; 12]);
    machine.ram.put(RAM + 0x700C, &out);
    for available in [0x2002, 0x5002] {
        machine.ram.put(RAM + available, &[1, 0]);
    }

    machine.writes(0x050, 1);
    machine.work();
    assert_eq!(machine.wire, [out]);
    assert_eq!(
        machine.ram.get(RAM + 0x6002, 10),
        [1, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    );
    assert!(machine.reads(0x060) == 1 && machine.device.interrupts());
    machine.writes(0x064, 1);
    assert!(machine.reads(0x060) == 0 && !machine.device.interrupts());

    assert!(machine.arrives(&back));
    assert_eq!(
        machine.ram.get(RAM + 0x3002, 10),
        [1, 0, 0, 0, 0, 0, 12 + 77, 0, 0, 0]
    );
    assert_eq!(
        machine.ram.get(RAM + 0xA000, 12),
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0]
    );
    assert_eq!(machine.ram.get(RAM + 0xA00C, 77), back);
    assert!(machine.reads(0x060) == 1 && machine.device.interrupts());
}

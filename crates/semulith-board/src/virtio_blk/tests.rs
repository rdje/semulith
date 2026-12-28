//! The disk against its dossier's expected values, then as drivers use it, well and badly.
//!
//! The values come from the expectation files, which were derived from the specification before this
//! model existed. Only the stimulus, prose there, is written here.
use super::bench::{
    image, Bench, Data, Device, ANSWER, AVAILABLE, BASE, BOTH, DATA, HEADER_AT, NEXT, OUT, TABLE,
    USED,
};
use super::*;
use crate::expectations::{steps, Pinned};

const START: &str =
    include_str!("../../../../profiles/virtio-blk-lab-v0/expectations/start.expected.sexp");
const READS: &str =
    include_str!("../../../../profiles/virtio-blk-lab-v0/expectations/read.expected.sexp");
const REQUESTS: &str =
    include_str!("../../../../profiles/virtio-blk-lab-v0/expectations/requests.expected.sexp");
const POWER: &str =
    include_str!("../../../../profiles/virtio-blk-lab-v0/expectations/power.expected.sexp");

const READ_ONLY: &str =
    include_str!("../../../../profiles/virtio-blk-lab-v0/expectations/read-only.expected.sexp");

type Machine = Bench<VirtioBlk>;

fn number(text: &str) -> u32 {
    match text.strip_prefix("0x") {
        Some(digits) => u32::from_str_radix(digits, 16).unwrap(),
        None => text.parse().unwrap(),
    }
}

/// Hold everything a step names to its value. `len` is the length of the last request's data.
fn observe(machine: &mut Machine, step: usize, len: usize, pinned: &[Pinned<'_>]) {
    assert!(!pinned.is_empty(), "step {step} pins nothing");
    for (name, value) in pinned {
        if let Some(entry) = name.strip_prefix("used-").filter(|rest| *rest != "idx") {
            let (head, length) = value.split_once(' ').unwrap();
            let wanted = (number(head), number(length));
            let found = machine.entry(number(entry).into());
            assert_eq!(found, wanted, "step {step}: {name}");
            continue;
        }
        let found = match *name {
            "MagicValue" => machine.reads(MAGIC_VALUE),
            "Version" => machine.reads(VERSION),
            "DeviceID" => machine.reads(DEVICE_ID),
            "Status" => machine.reads(STATUS),
            "InterruptStatus" => machine.reads(INTERRUPT_STATUS),
            "QueueReady" => machine.reads(QUEUE_READY),
            "QueueNumMax" => machine.reads(QUEUE_NUM_MAX),
            "feature-5" => machine.reads(DEVICE_FEATURES) >> 5 & 1,
            "feature-9" => machine.reads(DEVICE_FEATURES) >> 9 & 1,
            "feature-32" => machine.reads(DEVICE_FEATURES) & 1,
            "line" => machine.device.interrupts().into(),
            "used-idx" => machine.used().into(),
            "answer" => machine.answer().into(),
            "first" => machine.ram.get(DATA, 1)[0].into(),
            "last" => machine.ram.get(DATA + len as u64 - 1, 1)[0].into(),
            other => panic!("no such name: {other}"),
        };
        assert_eq!(found, number(value), "step {step}: {name}");
    }
}

/// Run a file: `stimulus` is what happens before the reads of each of its steps, and returns the
/// length of the data.
fn hold(file: &str, stimulus: &[&dyn Fn(&mut Machine) -> usize]) {
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    let mut machine = Bench::new(VirtioBlk::new(image()));
    for (index, happens) in stimulus.iter().enumerate() {
        let len = happens(&mut machine);
        observe(&mut machine, index + 1, len, &steps[index]);
    }
}

/// Registers written one after another.
fn stores(pairs: &'static [(u64, u32)]) -> impl Fn(&mut Machine) -> usize {
    move |machine| {
        for (offset, data) in pairs {
            machine.writes(*offset, *data);
        }
        0
    }
}

fn read(machine: &mut Machine, sector: u64, len: u32) -> usize {
    machine.ask(READ, sector, &Data::Room(len));
    len as usize
}

#[test]
fn the_start_goes_as_the_specification_says() {
    hold(
        START,
        &[
            &stores(&[]),
            &stores(&[(STATUS, 1), (STATUS, 3)]),
            &stores(&[(DEVICE_FEATURES_SEL, 1)]),
            &stores(&[(DEVICE_FEATURES_SEL, 0)]),
            &stores(&[
                (DRIVER_FEATURES_SEL, 0),
                (DRIVER_FEATURES, 1 << 9),
                (DRIVER_FEATURES_SEL, 1),
                (DRIVER_FEATURES, 1),
                (STATUS, 11),
            ]),
            &stores(&[(QUEUE_SEL, 1)]),
            &|machine| {
                machine.place_queue();
                machine.writes(QUEUE_READY, 1);
                machine.writes(STATUS, 15);
                0
            },
            &stores(&[(STATUS, 0)]),
            &|machine| {
                machine.negotiate([1 << 9 | 1 << 3, 1]);
                0
            },
        ],
    );
}

#[test]
fn reads_go_as_the_specification_says() {
    hold(
        READS,
        &[
            &|machine| {
                machine.start(BOTH);
                read(machine, 2, 1024)
            },
            &stores(&[(INTERRUPT_ACK, 1)]),
            &|machine| {
                machine.ram.put(AVAILABLE, &[1, 0]);
                machine.header(READ, 5);
                machine.ram.put(DATA, &[0x55; 512]);
                machine.describe(3, HEADER_AT, 10, NEXT, 0);
                machine.describe(0, HEADER_AT + 10, 6, NEXT, 1);
                machine.describe(1, DATA, 513, OUT, 0);
                machine.offer(3);
                machine.notify();
                // The status lies behind the data, and `answer` looks where it is otherwise.
                let status = machine.ram.get(DATA + 512, 1)[0];
                machine.ram.put(ANSWER, &[status]);
                512
            },
            &|machine| {
                machine.ram.put(AVAILABLE, &[0, 0]);
                machine.notify();
                0
            },
            &|machine| read(machine, 7, 1024),
        ],
    );
}

#[test]
fn the_other_requests_go_as_the_specification_says() {
    let ask = |kind, sector, data: Data<'static>| {
        move |machine: &mut Machine| {
            machine.ask(kind, sector, &data);
            512
        }
    };
    hold(
        REQUESTS,
        &[
            &|machine| {
                machine.start(BOTH);
                machine.ask(GET_ID, 0, &Data::Room(20));
                20
            },
            &ask(11, 0, Data::Bytes(&[0; 16])),
            &ask(FLUSH, 0, Data::Nothing),
            &ask(WRITE, 1, Data::Bytes(&[0x5A; 512])),
            &ask(READ, 1, Data::Room(512)),
        ],
    );
}

#[test]
fn a_loss_of_power_goes_as_the_specification_says() {
    hold(
        POWER,
        &[
            &|machine| {
                machine.start(BOTH);
                machine.ask(WRITE, 3, &Data::Bytes(&[0x11; 512]));
                read(machine, 3, 512)
            },
            &|machine| {
                machine.ask(FLUSH, 0, &Data::Nothing);
                machine.device.restart();
                machine.start(BOTH);
                read(machine, 3, 512)
            },
            &|machine| {
                machine.start([0, F_VERSION_1]);
                machine.ask(WRITE, 4, &Data::Bytes(&[0x22; 512]));
                machine.device.restart();
                machine.start(BOTH);
                read(machine, 4, 512)
            },
            &|machine| read(machine, 5, 512),
        ],
    );
}

#[test]
fn a_read_only_disk_goes_as_the_specification_says() {
    hold(
        READ_ONLY,
        &[
            &|machine| {
                machine.device = VirtioBlk::read_only(image());
                stores(&[(STATUS, 1), (STATUS, 3), (DEVICE_FEATURES_SEL, 0)])(machine)
            },
            &|machine| {
                machine.start([1 << 9 | 1 << 5, 1]);
                machine.ask(WRITE, 2, &Data::Bytes(&[0x33; 512]));
                0
            },
            &|machine| read(machine, 2, 512),
        ],
    );
}

struct Dice(u64);

impl Dice {
    /// A number below `limit`.
    fn roll(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 20) as usize % limit
    }

    /// `len` cut into at most `most` pieces, some of which may be empty.
    fn cut(&mut self, len: usize, most: usize) -> Vec<usize> {
        let mut cuts: Vec<usize> = (0..self.roll(most)).map(|_| self.roll(len + 1)).collect();
        cuts.sort_unstable();
        cuts.push(len);
        let mut start = 0;
        cuts.iter()
            .map(|end| end - std::mem::replace(&mut start, *end))
            .collect()
    }
}

/// A disk of sixteen sectors under random use: requests of every kind, cut into random descriptors at
/// random places, with resets and losses of power between them. The account beside it is plain: two
/// copies of the disk, and the memory as it should be after each request, compared whole.
#[test]
fn random_use_agrees_with_a_plain_account() {
    const SECTORS: usize = 16;
    let mut dice = Dice(0x9E37_79B9_7F4A_7C15);
    let mut now: Vec<u8> = (0..SECTORS * SECTOR)
        .map(|_| dice.roll(256) as u8)
        .collect();
    let mut stable = now.clone();
    let mut machine = Bench::new(VirtioBlk::new(now.clone()));
    machine.size = 16;
    machine.start(BOTH);
    let (mut flushes, mut pending) = (true, false);
    let mut seen = [0; 6];
    for round in 0..20_000 {
        match dice.roll(40) {
            0 => {
                machine.device.restart();
                now.clone_from(&stable);
                (flushes, pending) = (true, false);
                machine.start(BOTH);
            }
            1 => {
                flushes = dice.roll(2) == 0;
                pending = false;
                machine.start([if flushes { F_FLUSH | F_SEG_MAX } else { 0 }, F_VERSION_1]);
            }
            2 => {
                machine.writes(INTERRUPT_ACK, 1);
                pending = false;
            }
            3 => {
                let flags = dice.roll(2) as u8;
                machine.ram.put(AVAILABLE, &[flags, 0]);
            }
            _ => {}
        }

        // The request, as a run of bytes to read and a run of bytes to write.
        let kind = [READ, READ, WRITE, WRITE, FLUSH, GET_ID, 13][dice.roll(7)];
        let sector = dice.roll(SECTORS + 1);
        let mut len = SECTOR * dice.roll(5);
        if dice.roll(16) == 0 {
            len += dice.roll(SECTOR);
        }
        if kind == GET_ID && dice.roll(8) != 0 {
            len = ID.len();
        }
        let mut input = [&kind.to_le_bytes()[..], &[0xEE; 4]].concat();
        input.extend((sector as u64).to_le_bytes());
        let mut room = 1;
        if kind == READ || kind == GET_ID {
            room += len;
        } else if kind == WRITE {
            input.extend((0..len).map(|_| dice.roll(256) as u8));
        }

        // Its descriptors, in any order, for parts anywhere behind the queue.
        let mut numbers: Vec<u16> = (0..16).collect();
        for at in (1..16).rev() {
            numbers.swap(at, dice.roll(at + 1));
        }
        let mut place = HEADER_AT + dice.roll(64) as u64;
        let mut out = Vec::new();
        let parts: Vec<(usize, u16)> = [(input.len(), 0), (room, OUT)]
            .into_iter()
            .flat_map(|(len, flag)| dice.cut(len, 7).into_iter().map(move |part| (part, flag)))
            .collect();
        let mut sent = input.as_slice();
        for (at, (part, flag)) in parts.iter().enumerate() {
            if *flag == OUT {
                out.extend(place..place + *part as u64);
            } else {
                let (first, rest) = sent.split_at(*part);
                machine.ram.put(place, first);
                sent = rest;
            }
            let next = if at + 1 < parts.len() { NEXT } else { 0 };
            machine.describe(
                numbers[at],
                place,
                *part as u32,
                flag | next,
                numbers[at + 1],
            );
            place += (*part + dice.roll(64)) as u64;
        }
        let entry = u64::from(machine.offered % 16);
        machine.offer(numbers[0]);

        // What the plain account says.
        let mut wanted = machine.ram.clone();
        let start = sector * SECTOR;
        let fits = len.is_multiple_of(SECTOR) && start + len <= now.len();
        let (status, filled): (u8, &[u8]) = match kind {
            READ if fits => (0, &now[start..start + len]),
            WRITE if fits => {
                now[start..start + len].copy_from_slice(&input[16..]);
                (0, &[])
            }
            FLUSH => (0, &[]),
            GET_ID if len == ID.len() => (0, &ID),
            READ | WRITE | GET_ID => (1, &[]),
            _ => (2, &[]),
        };
        for (addr, byte) in out.iter().zip(filled) {
            wanted.put(*addr, &[*byte]);
        }
        wanted.put(out[room - 1], &[status]);
        let written = if filled.len() + 1 == room { room } else { 0 };
        wanted.put(USED + 4 + 8 * entry, &u32::from(numbers[0]).to_le_bytes());
        wanted.put(USED + 8 + 8 * entry, &(written as u32).to_le_bytes());
        wanted.put(USED + 2, &machine.offered.to_le_bytes());
        if kind == FLUSH || kind == WRITE && !flushes {
            stable.clone_from(&now);
        }
        pending |= machine.ram.get(AVAILABLE, 1) == [0];
        seen[usize::from(status)] += 1;
        seen[3] += usize::from(room > 1 && filled.is_empty());

        machine.notify();
        assert!(
            machine.ram.bytes == wanted.bytes,
            "round {round}: the memory"
        );
        assert_eq!(machine.device.interrupts(), pending, "round {round}");
        assert_eq!(machine.reads(STATUS), 15, "round {round}");
    }
    assert_eq!(machine.device.forbidden(), 0);
    assert!(seen[..4].iter().all(|count| *count > 500), "{seen:?}");
    assert_eq!(machine.device.power_off(), stable);
}

/// A part of no length has no byte that could lie outside the memory, so its address does not matter.
#[test]
fn a_part_of_no_length_may_be_anywhere() {
    for at in [0, BASE - 1, u64::MAX] {
        let mut machine = Bench::new(VirtioBlk::new(image()));
        machine.start(BOTH);
        machine.lay_out(READ, 2, &Data::Room(512));
        machine.describe(0, HEADER_AT, 16, NEXT, 3);
        machine.describe(3, at, 0, NEXT, 1);
        machine.offer(0);
        machine.notify();
        assert_eq!((machine.used(), machine.answer()), (1, 0), "{at:#x}");
    }
}

/// Descriptors and rings full of nonsense: the device stops and says so, or carries out what happens to
/// be a request. It never fails itself, and a reset always brings it back.
#[test]
fn nonsense_in_the_queue_is_survived() {
    let mut dice = Dice(0x2545_F491_4F6C_DD1D);
    let mut machine = Bench::new(VirtioBlk::new(image()));
    let mut stopped = 0;
    for _ in 0..20_000 {
        machine.start(BOTH);
        machine.header(
            [READ, WRITE, FLUSH, GET_ID, 9][dice.roll(5)],
            dice.roll(10) as u64,
        );
        for number in 0..4 {
            let addr = [
                HEADER_AT,
                DATA,
                ANSWER,
                TABLE,
                USED,
                0,
                BASE - 1,
                u64::MAX,
                BASE + 0xFFFF,
            ];
            let len = [0, 1, 15, 16, 20, 512, 513, 0x8000, u32::MAX];
            let among = [5, 5, 5, 9][dice.roll(4)];
            let (addr, len) = (addr[dice.roll(among)], len[dice.roll(9)]);
            let kinds = if dice.roll(4) == 0 { 8 } else { 4 };
            let flags = dice.roll(kinds);
            machine.describe(number, addr, len, flags as u16, dice.roll(5) as u16);
        }
        machine.offer(dice.roll(5) as u16);
        if dice.roll(8) == 0 {
            machine.ram.put(AVAILABLE + 2, &[dice.roll(256) as u8, 0]);
        }
        machine.notify();
        let status = machine.reads(STATUS);
        assert!(
            status == 15 || status == 15 | DEVICE_NEEDS_RESET,
            "{status:#x}"
        );
        stopped += u32::from(status != 15);
    }
    assert!((1_000..19_900).contains(&stopped), "{stopped}");
    machine.start(BOTH);
    machine.ask(FLUSH, 0, &Data::Nothing);
    assert_eq!((machine.used(), machine.answer()), (1, 0));
}

/// Both indexes are 16 bits wide and go round.
#[test]
fn the_indexes_wrap() {
    let mut machine = Bench::new(VirtioBlk::new(image()));
    machine.start(BOTH);
    machine.lay_out(FLUSH, 0, &Data::Nothing);
    for number in 1..=0x1_0003_u32 {
        machine.offer(0);
        machine.notify();
        assert_eq!(machine.used(), number as u16);
    }
    machine.ask(READ, 3, &Data::Room(512));
    assert_eq!(machine.used(), 4);
    assert_eq!(machine.entry(3), (0, 513));
    assert_eq!(machine.ram.get(DATA, 512), [0xA3; 512]);
}

/// The queue at its greatest, and a request as long as it: 126 parts of data, half a sector each.
#[test]
fn a_request_can_fill_the_queue() {
    let mut machine = Bench::new(VirtioBlk::new(vec![0x3C; 128 * SECTOR]));
    machine.size = QUEUE_MAX as u16;
    machine.start(BOTH);
    machine.header(READ, 2);
    machine.describe(0, HEADER_AT, 16, NEXT, 1);
    for number in 1..127 {
        let place = DATA + 256 * u64::from(number - 1);
        machine.describe(number, place, 256, NEXT | OUT, number + 1);
    }
    machine.describe(127, DATA + 126 * 256, 1, OUT, 0);
    machine.offer(0);
    machine.notify();
    assert_eq!(machine.entry(0), (0, 126 * 256 + 1));
    let mut wanted = vec![0x3C; 126 * 256];
    wanted.push(0);
    assert_eq!(machine.ram.get(DATA, wanted.len()), wanted);
}

/// The ring full to its last entry, with one notification for all.
#[test]
fn the_ring_can_be_full() {
    let mut machine = Bench::new(VirtioBlk::new(image()));
    machine.start(BOTH);
    machine.lay_out(FLUSH, 0, &Data::Nothing);
    for _ in 0..4 {
        machine.offer(0);
    }
    machine.notify();
    assert_eq!((machine.used(), machine.reads(STATUS)), (4, 15));
}

/// A field of the configuration read in parts: 0x102 sectors.
#[test]
fn a_part_of_a_field_is_that_part() {
    use AccessWidth::{B, H};
    let mut disk = VirtioBlk::new(vec![0; 0x102 * SECTOR]);
    for (offset, width, wanted) in [(0, B, 2), (1, B, 1), (2, B, 0), (0, H, 0x102), (2, H, 0)] {
        assert_eq!(disk.load(CONFIG + offset, width), Ok(wanted));
    }
}

/// After a flush everything is in the stable part, once.
#[test]
fn a_flush_leaves_nothing_behind() {
    let mut machine = Bench::new(VirtioBlk::new(image()));
    machine.start(BOTH);
    machine.ask(WRITE, 3, &Data::Bytes(&[0x11; 512]));
    machine.ask(FLUSH, 0, &Data::Nothing);
    let mut wanted = image();
    wanted[3 * SECTOR..4 * SECTOR].fill(0x11);
    assert!(machine.device.disk == Disk::new(wanted));
}

/// A machine that is copied goes on in both copies alike: nothing of the disk lies outside it.
#[test]
fn a_copy_goes_on_alike() {
    let mut machine = Bench::new(VirtioBlk::new(image()));
    machine.start(BOTH);
    machine.ask(WRITE, 3, &Data::Bytes(&[0x11; 512]));
    machine.lay_out(READ, 3, &Data::Room(512));
    machine.offer(0);
    machine.writes(QUEUE_NOTIFY, 0);
    let mut copy = (machine.device.clone(), machine.ram.clone());
    machine.work();
    while copy.0.serve(&mut copy.1) {}
    assert_eq!(machine.ram.get(DATA, 512), [0x11; 512]);
    assert!(machine.ram == copy.1 && machine.device == copy.0);
}

#[test]
#[should_panic(expected = "513 bytes are not a whole number of sectors")]
fn a_disk_has_whole_sectors() {
    let _ = VirtioBlk::new(vec![0; 513]);
}

/// One request of the driver below: the parts of its chain (address, length, flags), then the kind and the
/// sector in its header. `turn` is the number of requests before it.
fn ask_plainly(
    machine: &mut Machine,
    turn: u16,
    parts: &[(u64, u32, u16)],
    kind: u128,
    sector: u128,
) {
    const RAM: u64 = 0x1_8000_0000;
    for (number, (addr, len, flags)) in (1u16..).zip(parts) {
        let next = if flags & 1 == 1 { number } else { 0 };
        let high = u64::from(*len) | u64::from(*flags) << 32 | u64::from(next) << 48;
        let at = RAM + 0x1000 + 16 * u64::from(number - 1);
        machine.ram.put(at, &addr.to_le_bytes());
        machine.ram.put(at + 8, &high.to_le_bytes());
    }
    machine
        .ram
        .put(parts[0].0, &(kind | sector << 64).to_le_bytes());
    let answer = parts[parts.len() - 1].0;
    machine.ram.put(answer, &[0xFF]);
    machine.ram.put(RAM + 0x2004 + 2 * u64::from(turn), &[0, 0]);
    machine.ram.put(RAM + 0x2002, &(turn + 1).to_le_bytes());
    machine.writes(0x050, 0);
    machine.work();
    assert_eq!(machine.ram.get(answer, 1), [0], "kind {kind}");
    assert_eq!(machine.ram.get_16(RAM + 0x3002), turn + 1);
    assert!(machine.reads(0x060) == 1 && machine.device.interrupts());
    machine.writes(0x064, 1);
    assert!(machine.reads(0x060) == 0 && !machine.device.interrupts());
}

/// A driver that knows the specification's numbers and none of this model's names. The other tests use the
/// names, and would agree with a wrong number behind one.
#[test]
fn a_driver_in_plain_numbers_is_served() {
    let mut machine = Bench::new(VirtioBlk::new(image()));
    let seen = [0x000, 0x004, 0x008, 0x100, 0x104, 0x10c].map(|offset| machine.reads(offset));
    assert_eq!(seen, [0x7472_6976, 2, 2, 8, 0, 126]);
    for (word, offered) in [(0, 1 << 2 | 1 << 9), (1, 1)] {
        machine.writes(0x014, word);
        assert_eq!(machine.reads(0x010), offered);
    }
    let agree = [
        (0x070, 1),
        (0x070, 3),
        (0x024, 0),
        (0x020, 1 << 9),
        (0x024, 1),
        (0x020, 1),
        (0x070, 11),
    ];
    let first = [
        (0x030, 0),
        (0x038, 4),
        (0x080, 0x8000_1000),
        (0x084, 1),
        (0x090, 0x8000_2000),
    ];
    let then = [
        (0x094, 1),
        (0x0a0, 0x8000_3000),
        (0x0a4, 1),
        (0x044, 1),
        (0x070, 15),
    ];
    for (offset, data) in agree.into_iter().chain(first).chain(then) {
        machine.writes(offset, data);
    }
    let seen = [0x034, 0x044, 0x070].map(|offset| machine.reads(offset));
    assert_eq!(seen, [128, 1, 15]);

    let [header, data, answer] = [0x1_8000_4000, 0x1_8000_5000, 0x1_8000_9000];
    let [header, answer] = [(header, 16, 1), (answer, 1, 2)];
    machine.ram.put(data, &[0x77; 512]);
    ask_plainly(&mut machine, 0, &[header, (data, 512, 1), answer], 1, 5);
    ask_plainly(&mut machine, 1, &[header, answer], 4, 0);
    let stable = machine.device.clone().power_off();
    assert_eq!(stable[5 * 512..6 * 512], [0x77; 512]);
    machine.ram.put(data, &[0; 512]);
    ask_plainly(&mut machine, 2, &[header, (data, 512, 3), answer], 0, 5);
    assert_eq!(machine.ram.get(data, 512), [0x77; 512]);

    let mut read_only = Bench::new(VirtioBlk::read_only(image()));
    read_only.writes(0x014, 0);
    assert_eq!(read_only.reads(0x010), 1 << 2 | 1 << 5 | 1 << 9);
}

/// `QueueReady` knows 0 and 1. A store of anything else is noted and changes nothing.
#[test]
fn a_queue_is_ready_or_it_is_not() {
    let mut machine = Bench::new(VirtioBlk::new(image()));
    machine.start(BOTH);
    for (ready, noted) in [(1, 3), (0, 6)] {
        machine.writes(QUEUE_READY, ready);
        for data in [2, 3, u32::MAX] {
            machine.writes(QUEUE_READY, data);
            assert_eq!(machine.reads(QUEUE_READY), ready, "{data}");
        }
        assert_eq!(machine.device.forbidden(), noted);
    }
}

//! What passes between the chip and the wire: the MAC, the PHY, both FIFO paths and their errors.
use super::super::narrow::Narrow;
use super::super::tests::{counting, ethernet, EVERYONE, STATION};
use super::super::*;
use super::chip::{words, Chip, EVERYTHING};
use super::Wrong;
use crate::contract::held;

type Verdict = Result<(), String>;

/// Two groups, with their place in the hash table as computed apart from the model: the upper six
/// bits of the CRC register, 31 and 62.
const LOW_GROUP: [u8; 6] = [0x01, 0, 0x5E, 0, 0, 1];
const HIGH_GROUP: [u8; 6] = [0x33, 0x33, 0, 0, 0, 1];
/// `MAC_CR` bits: runts are accepted, and groups by the hash table.
const RUNTS: u32 = 1 << 16;
const GROUPS_BY_HASH: u32 = 1 << 13;
/// Command A: the packet's first and last buffer, and its completion interrupt.
const FIRST: u32 = 1 << 13;
const LAST: u32 = 1 << 12;
const ON_COMPLETION: u32 = 1 << 31;

/// The status word of the one frame that arrives, or zero when the chip takes no notice of it.
fn status(chip: &mut Chip, frame: &[u8]) -> Result<u32, String> {
    chip.model.arriving.push_back(frame.to_vec());
    chip.read(INT_STS)?;
    chip.read(RX_STATUS_PEEK)
}

/// Hold what the filter does with one frame under `control`.
fn passes(chip: &mut Chip, to: [u8; 6], wanted: bool, why: &str) -> Verdict {
    chip.read(INT_STS)?;
    let before = chip.read(RX_FIFO_INF)? >> 16;
    chip.model
        .arriving
        .push_back(ethernet(to, 0x0800, &counting(46)));
    chip.read(RX_FIFO_INF)?;
    let after = chip.read(RX_FIFO_INF)? >> 16;
    held((after == before + 1) == wanted, || {
        format!("{why}: {before} frames held, then {after}")
    })
}

/// Write one buffer: its two commands, then its bytes from offset zero.
fn buffer(chip: &mut Chip, a: u32, b: u32, bytes: &[u8]) -> Verdict {
    chip.write(TX_DATA, a | bytes.len() as u32)?;
    chip.write(TX_DATA, b)?;
    words(bytes)
        .into_iter()
        .try_for_each(|word| chip.write(TX_DATA, word))
}

pub fn mac_cr(wrong: Option<Wrong>) -> Verdict {
    const EVERY_GROUP: u32 = 1 << 19;
    const PROMISCUOUS: u32 = 1 << 18;
    const INVERSE: u32 = 1 << 17;
    const NO_BROADCAST: u32 = 1 << 11;
    const STRIP: u32 = 1 << 8;
    let mut chip = Chip::awake(&[], wrong)?;
    chip.mac_reads(1, PROMISCUOUS, "PRMS alone is set at reset")?;
    chip.set_mac(2, 0x3020)?;
    chip.set_mac(3, 0x105E_0002)?;
    let other = [2, 0, 0, 0, 0, 1];
    for (mode, to, wanted, why) in [
        (0, other, false, "another station's frame"),
        (PROMISCUOUS, other, true, "PRMS accepts every address"),
        (
            INVERSE,
            other,
            true,
            "INVFILT accepts what the filter refuses",
        ),
        (INVERSE, STATION, false, "and refuses what it accepts"),
        (
            1 << 31,
            other,
            true,
            "RXALL passes on what the filter refuses",
        ),
        (0, LOW_GROUP, false, "a group that no filter names"),
        (EVERY_GROUP, LOW_GROUP, true, "MCPAS accepts every group"),
        (0, EVERYONE, true, "a broadcast"),
        (NO_BROADCAST, EVERYONE, false, "BCAST refuses broadcasts"),
    ] {
        chip.set_mac(1, mode | RXEN)?;
        passes(&mut chip, to, wanted, why)?;
    }
    let short = ethernet(STATION, 10, &counting(46));
    let runt = ethernet(STATION, 0x0800, &counting(20));
    for (mode, frame, length, why) in [
        (0, &short, 64, "a filled frame, whole"),
        (STRIP, &short, 24, "PADSTR strips the fill and the check"),
        (0, &runt, 0, "a runt is not taken"),
        (RUNTS, &runt, 38, "PASSBAD takes it"),
    ] {
        let mut chip = Chip::awake(&[], wrong)?;
        chip.set_mac(1, mode | PROMISCUOUS | RXEN)?;
        let status = status(&mut chip, frame)?;
        held(status >> 16 == length, || {
            format!("{why}: status {status:#010x}, not {length} bytes")
        })?;
    }
    // Internal loopback: both directions are off when it is set, as §5.4.1 asks.
    let mut chip = Chip::awake(&[], wrong)?;
    chip.set_mac(1, EVERYTHING | LOOPBK)?;
    chip.set_mac(1, EVERYTHING | LOOPBK | TXEN | RXEN)?;
    chip.write(TX_CFG, TX_ON)?;
    chip.queue(1, &counting(60))?;
    chip.read(TX_FIFO_INF)?;
    chip.sends(&[], "LOOPBK keeps the frame off the wire")?;
    chip.reads(RX_FIFO_INF, 1 << 16 | 64, "and gives it to the receiver")?;
    chip.reads(TX_STATUS, 1 << 16, "it was sent all the same")?;
    for word in words(&frame::sent(counting(60), true, true)) {
        chip.reads(RX_DATA, word, "whole, with its check sequence")?;
    }
    chip.mac_reads(1, EVERYTHING | LOOPBK | TXEN | RXEN, "its fields hold")
}

/// The PAUSE frame of `source` for `time` slot times (§3.2.1).
fn pause(source: [u8; 6], time: u16) -> Vec<u8> {
    let group = [0x01, 0x80, 0xC2, 0x00, 0x00, 0x01];
    let bytes = [
        &group[..],
        &source,
        &[0x88, 0x08, 0, 1],
        &time.to_be_bytes(),
    ]
    .concat();
    frame::sent(bytes, true, true)
}

pub fn afc_cfg(wrong: Option<Wrong>) -> Verdict {
    const ANY_AT_128_AND_64: u32 = 2 << 16 | 1 << 8 | FCANY;
    let full = ethernet(STATION, 0x88B5, &counting(110));
    let mut chip = Chip::started(&[full.clone(), full.clone()], wrong)?;
    chip.reads(AFC_CFG, 0, "at reset")?;
    chip.set_mac(2, 0x3020)?;
    chip.set_mac(3, 0x105E_0002)?;
    chip.set_mac(8, 0x0102_0000)?;
    chip.write(AFC_CFG, ANY_AT_128_AND_64)?;
    chip.sends(&[], "an empty FIFO is below AFC_HI")?;
    chip.read(RX_FIFO_INF)?;
    let asks = pause(STATION, 0x0102);
    chip.sends(std::slice::from_ref(&asks), "one PAUSE frame at AFC_HI")?;
    chip.read(RX_STATUS)?;
    for _ in 0..16 {
        chip.read(RX_DATA)?;
    }
    chip.sends(std::slice::from_ref(&asks), "64 bytes are not below 64")?;
    chip.read(RX_DATA)?;
    let both = [asks, pause(STATION, 0)];
    chip.sends(&both, "below AFC_LO the other station may go on")?;
    let control = chip.mac(1)?;
    chip.set_mac(1, control & !TXEN)?;
    chip.read(RX_FIFO_INF)?;
    chip.shows(RX_FIFO_INF, 0xFF << 16, 1 << 16, "a second frame is in")?;
    chip.sends(&both, "no PAUSE frame without a transmitter")?;
    // Half duplex: the frame AFC_CFG names is kept out while the FIFO is above AFC_HI.
    let mut chip = Chip::started(&[full.clone(), full], wrong)?;
    chip.set_mac(2, 0x3020)?;
    chip.set_mac(3, 0x105E_0002)?;
    let control = chip.mac(1)?;
    chip.set_mac(1, control & !FDPX)?;
    chip.set_mac(8, FCEN)?;
    chip.write(AFC_CFG, 2 << 16 | 1 << 8 | 0xF << 4 | FCADD)?;
    for _ in 0..3 {
        chip.shows(RX_FIFO_INF, 0xFE << 16, 0, "at most one frame is taken")?;
    }
    chip.sends(&[], "and no PAUSE frame in half duplex")?;
    chip.write(AFC_CFG, 0x0012_34F0)?;
    chip.reads(AFC_CFG, 0x0012_34F0, "its fields hold")
}

pub fn flow(wrong: Option<Wrong>) -> Verdict {
    const RXALL: u32 = 1 << 31;
    let other = [2, 0, 0, 0, 0, 9];
    for (setting, time, held_back) in [
        (FCEN, 7, true),
        (FCEN | FCPASS, 7, true),
        (FCEN, 0, false),
        (0, 7, false),
    ] {
        let mut chip = Chip::started(&[pause(other, time)], wrong)?;
        chip.mac_reads(8, 0, "at reset")?;
        chip.set_mac(1, FDPX | TXEN | RXEN)?;
        chip.set_mac(8, setting)?;
        chip.queue(1, &counting(60))?;
        chip.read(RX_FIFO_INF)?;
        chip.shows(RX_FIFO_INF, 0xFF << 16, 0, "it is not for this station")?;
        chip.read(TX_FIFO_INF)?;
        let sent = chip.model.sent().len();
        held(sent == usize::from(!held_back), || {
            format!("FLOW {setting:#x}, a pause of {time}: {sent} packets have left")
        })?;
        chip.read(TX_FIFO_INF)?;
        chip.reads(TX_STATUS, 1 << 16, "the packet leaves after the pause")?;
        chip.mac_reads(8, setting, "its fields hold, and FCBSY is clear")?;
    }
    // FCPASS is about the status of a pause, never about which frames the host gets.
    for (setting, failed) in [(FCEN, 1 << 30), (FCEN | FCPASS, 0)] {
        let mut chip = Chip::started(&[pause(other, 7)], wrong)?;
        chip.set_mac(1, FDPX | TXEN | RXEN | RXALL)?;
        chip.set_mac(8, setting)?;
        chip.read(RX_FIFO_INF)?;
        chip.shows(RX_STATUS, 1 << 30, failed, "Filtering Fail, as FCPASS says")?;
    }
    Ok(())
}

pub fn wake(wrong: Option<Wrong>) -> Verdict {
    // Filter 0: bytes 12 and 13 of a frame to one address are 08 06, whose CRC-16 is 614Eh.
    let arp: [u32; 8] = [0b11, 0, 0, 0, 1, 12, 0x614E, 0];
    let filler = [0; 6];
    let magic = [&[0xFF; 6][..], &STATION.repeat(16)].concat();
    let frames = [
        ethernet(STATION, 0x0800, &counting(46)),
        ethernet(STATION, 0x0806, &counting(46)),
        ethernet(STATION, 0x88B5, &magic),
        ethernet(STATION, 0x88B5, &counting(46)),
    ];
    let mut chip = Chip::started(&frames, wrong)?;
    chip.mac_reads(12, 0, "at reset")?;
    chip.set_mac(2, 0x3020)?;
    chip.set_mac(3, 0x105E_0002)?;
    for word in [&filler[..], &[0, 0], &arp].concat() {
        chip.set_mac(11, word)?;
    }
    chip.set_mac(12, WUEN)?;
    chip.read(RX_FIFO_INF)?;
    chip.mac_reads(12, WUEN, "a frame no filter passes")?;
    chip.read(RX_FIFO_INF)?;
    chip.mac_reads(12, WUEN | WUFR, "the ninth word is filter 0's mask")?;
    chip.set_mac(12, MPEN | WUFR)?;
    chip.mac_reads(12, MPEN, "writing a one clears WUFR (the board's decision)")?;
    chip.read(RX_FIFO_INF)?;
    chip.mac_reads(12, MPEN | MPR, "a Magic Packet")?;
    chip.set_mac(12, WUEN | GUE | MPR)?;
    chip.read(RX_FIFO_INF)?;
    chip.mac_reads(12, WUEN | GUE | WUFR, "GUE: any frame for this station")?;
    chip.reads(RX_FIFO_INF, 0, "none of them is received")
}

pub fn mac_addr(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::awake(&[], wrong)?;
    chip.mac_reads(2, 0xFFFF, "ADDRH as Table 5-6 lists it")?;
    chip.mac_reads(3, u32::MAX, "ADDRL as Table 5-6 lists it")?;
    // 02:00:5E:10:20:30, in the order it is received: ADDRL first, from its low byte.
    chip.set_mac(2, 0x3020)?;
    chip.set_mac(3, 0x105E_0002)?;
    chip.set_mac(1, RXEN)?;
    passes(&mut chip, STATION, true, "the station's own address")?;
    for byte in 0..6 {
        let mut other = STATION;
        other[byte] ^= 4;
        passes(&mut chip, other, false, "one byte of six differs")?;
    }
    Ok(())
}

pub fn hash(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::awake(&[], wrong)?;
    chip.mac_reads(4, 0, "HASHH at reset")?;
    chip.mac_reads(5, 0, "HASHL at reset")?;
    chip.set_mac(1, GROUPS_BY_HASH | RXEN)?;
    for group in [LOW_GROUP, HIGH_GROUP] {
        passes(&mut chip, group, false, "an empty table accepts no group")?;
    }
    chip.set_mac(4, 1 << (62 - 32))?;
    passes(&mut chip, HIGH_GROUP, true, "bit 30 of HASHH is place 62")?;
    passes(&mut chip, LOW_GROUP, false, "place 31 is still clear")?;
    chip.set_mac(5, 1 << 31)?;
    passes(&mut chip, LOW_GROUP, true, "bit 31 of HASHL is place 31")?;
    chip.set_mac(4, 0)?;
    chip.set_mac(5, 0)?;
    chip.set_mac(1, GROUPS_BY_HASH | 1 << 19 | RXEN)?;
    passes(&mut chip, LOW_GROUP, true, "MCPAS accepts every group")
}

pub fn mii(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::awake(&[], wrong)?;
    chip.mac_reads(6, 0, "MII_ACC at reset")?;
    chip.mac_reads(7, 0, "MII_DATA at reset")?;
    chip.set_phy(4, 0x0DE1)?;
    chip.phy_reads(4, u16::MAX, 0x0DE1, "a write cycle reaches the PHY")?;
    chip.phy_reads(2, u16::MAX, 0x0007, "a read cycle names its register")?;
    chip.set_mac(7, 0x01E1)?;
    chip.set_mac(6, 1 << 11 | 4 << 6 | 0b10)?;
    chip.phy_reads(4, u16::MAX, 0x0DE1, "without MIIBZY no cycle starts")
}

pub fn vlan(wrong: Option<Wrong>) -> Verdict {
    const TOO_LONG: u32 = 1 << 7;
    let long = |kind, length: usize| ethernet(STATION, kind, &counting(length - 18));
    for index in [9, 10] {
        for (kind, length, flagged) in [
            (0x8100, 1518, false),
            (0x8100, 1522, false),
            (0x8100, 1523, true),
            (0x0800, 1519, true),
        ] {
            let mut chip = Chip::awake(&[], wrong)?;
            chip.mac_reads(index, 0, "at reset")?;
            chip.set_mac(index, 0x8100)?;
            chip.set_mac(1, EVERYTHING | RXEN)?;
            let status = status(&mut chip, &long(kind, length))?;
            held((status & TOO_LONG != 0) == flagged, || {
                format!("{length} bytes of type {kind:#06x}: status {status:#010x}")
            })?;
        }
    }
    Ok(())
}

pub fn phy_map(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::awake(&[], wrong)?;
    // The thirteen registers of §5.5, each told from the others by what it reads at reset.
    let registers = [
        (0, 0x3000),
        (1, 0x782D),
        (2, 0x0007),
        (3, 0xC0D1),
        (4, 0x01E1),
        (5, 0x01E1),
        (6, 0x0001),
        (17, 0x0002),
        (18, 0x00E1),
        (27, 0x000B),
        (29, 0),
        (30, 0),
        (31, 0x1058),
    ];
    for (index, value) in registers {
        chip.phy_reads(index, u16::MAX, value, "a PHY register at its index")?;
    }
    held(chip.model.notes().off_map == 0, || {
        "one of the thirteen is taken for no register".to_owned()
    })?;
    for index in (7..17).chain(19..27).chain([28]) {
        chip.phy(index)?;
    }
    let off_map = chip.model.notes().off_map;
    held(off_map == 19, || {
        format!("nineteen indexes name no register, {off_map} are noted")
    })
}

pub fn phy_id(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::awake(&[], wrong)?;
    for _ in 0..2 {
        chip.phy_reads(2, u16::MAX, 0x0007, "bits 3 to 18 of the OUI")?;
        chip.phy_reads(3, 0xFC00, 0xC000, "bits 19 to 24 of the OUI")?;
        chip.set_phy(2, 0)?;
        chip.set_phy(3, 0)?;
    }
    Ok(())
}

pub fn phy_basic(wrong: Option<Wrong>) -> Verdict {
    const LINK_AND_NEGOTIATION: u16 = 1 << 5 | 1 << 2;
    let mut chip = Chip::started(&[], wrong)?;
    chip.phy_reads(
        0,
        u16::MAX,
        0x3000,
        "100 Mb/s and negotiation, by the strap",
    )?;
    chip.phy_reads(
        1,
        !LINK_AND_NEGOTIATION,
        0x7809,
        "every ability but 100BASE-T4",
    )?;
    chip.phy_reads(
        1,
        LINK_AND_NEGOTIATION,
        LINK_AND_NEGOTIATION,
        "the link is up",
    )?;
    for value in [0x0000, 0x2000, 0x0100, 0x1000, 0x4100, 0x0080] {
        chip.set_phy(0, value)?;
        chip.phy_reads(0, u16::MAX, value, "a field holds what is written")?;
    }
    for (value, speed) in [
        (0, 0b001),
        (1 << 8, 0b101),
        (1 << 13, 0b010),
        (0x2100, 0b110),
    ] {
        chip.set_phy(0, value)?;
        chip.phy_reads(1, LINK_AND_NEGOTIATION, 1 << 2, "a link, not negotiated")?;
        chip.phy_reads(
            31,
            1 << 12 | 0b111 << 2,
            speed << 2,
            "it has the forced speed",
        )?;
    }
    chip.set_phy(0, 0x3200)?;
    chip.phy_reads(0, u16::MAX, 0x3000, "bit 9 clears itself")?;
    chip.set_phy(0, 0x0100)?;
    chip.set_phy(0, 1 << 15)?;
    chip.phy_reads(0, u16::MAX, 0x3000, "bit 15 resets, and clears itself")?;
    // The PHY's loopback: nothing on the wire, and the frame comes back.
    chip.set_phy(0, 0x4100)?;
    chip.queue(1, &counting(60))?;
    chip.read(INT_STS)?;
    chip.sends(&[], "bit 14 keeps the frame off the wire")?;
    chip.shows(RX_FIFO_INF, 0xFF << 16, 1 << 16, "and gives it back")?;
    // Its collision test, which half duplex alone listens to.
    let control = chip.mac(1)?;
    chip.set_phy(0, 0x0080)?;
    chip.set_mac(1, control & !FDPX)?;
    chip.read(TX_STATUS)?;
    chip.queue(2, &counting(60))?;
    chip.read(INT_STS)?;
    chip.reads(TX_STATUS, 0x0002_8100, "16 collisions end the packet")?;
    chip.sends(&[], "and none of it is a frame")?;
    // Power down: the management interface alone answers, and no packet moves.
    chip.set_mac(1, control)?;
    chip.set_phy(0, 0x3800)?;
    chip.phy_reads(0, u16::MAX, 0x3800, "the management interface answers")?;
    chip.phy_reads(1, u16::MAX, 0x7809, "no link and no negotiation")?;
    chip.queue(3, &counting(60))?;
    chip.read(INT_STS)?;
    chip.shows(TX_FIFO_INF, 0xFF << 16, 0, "no packet leaves")?;
    chip.set_phy(0, 0x3000)?;
    chip.phy_reads(1, u16::MAX, 0x782D, "the link comes back")?;
    chip.read(INT_STS)?;
    chip.reads(TX_STATUS, 3 << 16, "and the packet leaves")
}

pub fn phy_ext(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::awake(&[], wrong)?;
    chip.phy_reads(4, 0x011F, 0x0101, "100BASE-TX, and the selector field")?;
    chip.phy_reads(5, 1 << 15, 0, "never a next page")?;
    chip.phy_reads(6, 1 << 4, 0, "no fault in the detection")?;
    chip.phy_reads(17, 1 << 1, 1 << 1, "ENERGYON after a hardware reset")?;
    chip.phy_reads(31, 1 << 12, 1 << 12, "the negotiation is done")?;
    chip.phy_reads(29, u16::MAX, 0, "no interrupt source")?;
    // ENERGYON, bit 1 of register 17, is read-only and stays set.
    for (index, value) in [(17, 1 << 13 | 1 << 1), (18, 0b011 << 5 | 1), (30, 0x00FE)] {
        chip.set_phy(index, value)?;
        chip.phy_reads(index, u16::MAX, value, "it holds what is written")?;
    }
    chip.set_phy(0, 1 << 15)?;
    chip.phy_reads(18, 0x00FF, 0b011 << 5 | 1, "MODE and PHYAD outlive a reset")?;
    chip.phy_reads(0, 0x3500, 0x2100, "and MODE chooses what it leaves")?;
    chip.phy_reads(30, u16::MAX, 0, "the interrupt mask does not")?;
    chip.phy_reads(17, 1 << 1, 1 << 1, "ENERGYON is left alone by it")
}

pub fn tx_cmd(wrong: Option<Wrong>) -> Verdict {
    const NO_CHECK: u32 = 1 << 13;
    const NO_FILL: u32 = 1 << 12;
    let mut chip = Chip::started(&[], wrong)?;
    // Ten bytes from offset 5, in a buffer that ends on 16 bytes, then the rest of the packet.
    let packet = counting(70);
    chip.write(TX_DATA, 1 << 24 | 5 << 16 | FIRST | 10)?;
    chip.write(TX_DATA, 7 << 16 | 70)?;
    let padded: Vec<u8> = [&[0xEE; 5][..], &packet[..10], &[0xEE; 1]].concat();
    for word in words(&padded) {
        chip.write(TX_DATA, word)?;
    }
    chip.shows(INT_STS, interrupt::TX_IOC, 0, "no buffer asked for it")?;
    buffer(&mut chip, ON_COMPLETION | LAST, 7 << 16 | 70, &packet[10..])?;
    let asked = interrupt::TX_IOC;
    chip.shows(
        INT_STS,
        asked | interrupt::TXE,
        asked,
        "the last buffer did",
    )?;
    buffer(&mut chip, FIRST | LAST, NO_CHECK | 70, &packet)?;
    buffer(&mut chip, FIRST | LAST, NO_FILL | 20, &packet[..20])?;
    buffer(&mut chip, FIRST | LAST, 20, &packet[..20])?;
    let short = |fill| frame::sent(packet[..20].to_vec(), fill, true);
    let whole = frame::sent(packet.clone(), true, true);
    held((short(false).len(), short(true).len()) == (24, 64), || {
        "a filled frame has 64 bytes".to_owned()
    })?;
    let sent = [whole, packet.clone(), short(false), short(true)];
    chip.sends(&sent, "offset, padding, check and fill as commanded")
}

pub fn tx_status(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::started(&[], wrong)?;
    for tag in [0xBEEF, 0x0001] {
        chip.queue(tag, &counting(60))?;
    }
    for _ in 0..2 {
        chip.read(INT_STS)?;
    }
    chip.reads(TX_STATUS, 0xBEEF_0000, "the tag, and no error on this wire")?;
    chip.reads(TX_STATUS, 0x0001_0000, "one word for each packet")?;
    chip.write(TX_CFG, TX_ON | TXSAO)?;
    for tag in 0..129 {
        chip.queue(tag, &counting(4))?;
        chip.read(INT_STS)?;
    }
    let sent = chip.model.sent().len();
    held(sent == 131, || {
        format!("with TXSAO set it goes on: {sent} sent, not 131")
    })?;
    chip.shows(TX_FIFO_INF, 0xFF << 16, 0, "TXSUSED stays at zero")?;
    chip.shows(INT_STS, interrupt::TXE, 0, "and the overrun is no TXE")
}

pub fn tx_fifo_usage(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::awake(&[], wrong)?;
    let free = |chip: &mut Chip, taken: u32, why: &str| chip.reads(TX_FIFO_INF, 4608 - taken, why);
    let packet = counting(24);
    // Two whole words of offset are not stored, nor is the end padding.
    chip.write(TX_DATA, 1 << 24 | 8 << 16 | FIRST | 7)?;
    chip.write(TX_DATA, 24)?;
    free(&mut chip, 8, "both commands of the first buffer")?;
    let padded = [&[0xEE; 8][..], &packet[..7], &[0xEE; 1]].concat();
    for word in words(&padded) {
        chip.write(TX_DATA, word)?;
    }
    free(&mut chip, 8 + 8, "seven bytes keep two words")?;
    buffer(&mut chip, 0, 24, &packet[7..11])?;
    free(
        &mut chip,
        16 + 4 + 4,
        "a middle buffer stores command A alone",
    )?;
    buffer(&mut chip, LAST, 24, &packet[11..])?;
    free(&mut chip, 24 + 4 + 16, "and so does the last")?;
    chip.set_mac(1, TXEN)?;
    chip.write(TX_CFG, TX_ON)?;
    let sent = frame::sent(packet, true, true);
    chip.sends(&[sent], "the three buffers are one packet")?;
    chip.reads(TX_FIFO_INF, 1 << 16 | 4608, "and give their space back")?;
    // §3.12.3.1: 2036 bytes at the most.
    buffer(&mut chip, FIRST | LAST, 2036, &counting(2036))?;
    chip.shows(INT_STS, interrupt::TXE, 0, "a packet as large as allowed")?;
    let last = chip.model.finish().last().map(Vec::len);
    held(last == Some(2040), || format!("it leaves whole: {last:?}"))
}

pub fn tx_errors(wrong: Option<Wrong>) -> Verdict {
    let raised = interrupt::TXE;
    let bytes = counting(80);
    let after = |chip: &mut Chip, why: &str| {
        chip.shows(INT_STS, raised, raised, why)?;
        chip.write(INT_STS, raised)?;
        chip.write(TX_CFG, TX_ON | TXD_DUMP)?;
        chip.queue(9, &counting(80))?;
        chip.shows(INT_STS, raised, 0, "a good packet follows")?;
        let sent = chip.model.finish().len();
        held(sent == 1, || {
            format!("{why}: the transmitter goes on, {sent} sent")
        })
    };
    let mut chip = Chip::started(&[], wrong)?;
    buffer(&mut chip, FIRST | LAST, 81, &bytes)?;
    after(&mut chip, "the length does not match")?;
    let mut chip = Chip::started(&[], wrong)?;
    buffer(&mut chip, FIRST, 1 << 16 | 160, &bytes)?;
    buffer(&mut chip, LAST, 2 << 16 | 160, &bytes)?;
    after(&mut chip, "the commands B differ")?;
    let mut chip = Chip::started(&[], wrong)?;
    chip.write(TX_CFG, 0)?;
    for first in [FIRST, 0, 0] {
        buffer(&mut chip, first, 2000, &counting(2000))?;
    }
    chip.shows(
        INT_STS,
        interrupt::TDFO,
        interrupt::TDFO,
        "6000 bytes for 4608",
    )?;
    after(&mut chip, "the host overruns the data FIFO")
}

pub fn rx_status(wrong: Option<Wrong>) -> Verdict {
    let frame = |kind, length: usize| ethernet(STATION, kind, &counting(length));
    let mut spoiled = frame(0x0800, 100);
    spoiled[30] ^= 4;
    let to = |group| ethernet(group, 0x0800, &counting(46));
    let (error, kind) = (1 << 15, 1 << 5);
    let cases = [
        ("a frame with a type", frame(0x0800, 46), 64 << 16 | kind),
        ("one with a length", frame(60, 60), 78 << 16),
        ("a wrong length", frame(60, 61), 79 << 16 | 1 << 12),
        ("a broadcast", to(EVERYONE), 64 << 16 | kind | 1 << 13),
        ("a group", to(LOW_GROUP), 64 << 16 | kind | 1 << 10),
        (
            "a runt",
            frame(0x0800, 20),
            38 << 16 | error | 1 << 11 | kind,
        ),
        (
            "over 1518 bytes",
            frame(0x0800, 1501),
            1519 << 16 | error | 1 << 7 | kind,
        ),
        ("a wrong check", spoiled, 118 << 16 | error | kind | 1 << 1),
    ];
    for (what, frame, wanted) in cases {
        let mut chip = Chip::started(&[], wrong)?;
        chip.set_mac(1, EVERYTHING | RUNTS | RXEN)?;
        let found = status(&mut chip, &frame)?;
        held(found == wanted, || {
            format!("{what}: {found:#010x}, not {wanted:#010x}")
        })?;
    }
    let mut chip = Chip::awake(&[], wrong)?;
    chip.set_mac(1, 1 << 31 | RXEN)?;
    let found = status(&mut chip, &frame(0x0800, 46))?;
    held(found == 1 << 30 | 64 << 16 | kind, || {
        format!("a frame that fails the filter under RXALL: {found:#010x}")
    })
}

pub fn rx_errors(wrong: Option<Wrong>) -> Verdict {
    let raised = interrupt::RXE;
    let good = ethernet(STATION, 0x0800, &counting(46));
    for port in [RX_DATA, RX_STATUS] {
        let mut chip = Chip::started(&[], wrong)?;
        chip.shows(INT_STS, raised, 0, "no underrun yet")?;
        chip.read(port)?;
        chip.shows(INT_STS, raised, raised, "the host underruns a FIFO")?;
        let status = status(&mut chip, &good)?;
        held(status == 64 << 16 | 1 << 5, || {
            format!("the receiver goes on: {status:#010x}")
        })?;
    }
    // 14 KB for the transmitter leave 32 words of status; the data is skipped.
    let mut chip = Chip::awake(&vec![good; 33], wrong)?;
    chip.write(HW_CFG, MBO | 14 << 16)?;
    chip.set_mac(1, EVERYTHING | RXEN)?;
    for _ in 0..32 {
        chip.read(RX_FIFO_INF)?;
        chip.write(RX_DP_CTL, 1 << 31)?;
    }
    chip.shows(INT_STS, raised, 0, "32 words fit")?;
    chip.shows(INT_STS, raised, raised, "the status FIFO overruns")
}

pub fn resets(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::started(&[], wrong)?;
    chip.write(IRQ_CFG, 0x0100_0111)?;
    chip.write(FIFO_INT, 0x1234_0056)?;
    chip.set_phy(30, 0x00FE)?;
    chip.read(RX_DATA)?;
    chip.shows(INT_STS, interrupt::RXE, interrupt::RXE, "an error to clear")?;
    chip.write(HW_CFG, SRST)?;
    chip.shows(HW_CFG, SRST, 0, "a soft reset clears its bit")?;
    chip.reads(IRQ_CFG, 0x11, "it keeps the bits marked NASR")?;
    chip.reads(FIFO_INT, 0x4800_0000, "and no others")?;
    chip.reads(INT_STS, 0, "RXE goes with it")?;
    chip.mac_reads(1, 0x0004_0000, "the MAC is reset")?;
    chip.phy_reads(30, u16::MAX, 0x00FE, "the PHY is not")?;
    chip.write(PMT_CTRL, 1 << 10)?;
    chip.reads(PMT_CTRL, 1, "PHY_RST clears itself, and the chip is ready")?;
    chip.phy_reads(30, u16::MAX, 0, "it resets the PHY")?;
    chip.set_phy(30, 0x00FE)?;
    chip.set_phy(0, 1 << 15)?;
    chip.phy_reads(0, 1 << 15, 0, "the PHY's own reset clears itself")?;
    chip.phy_reads(30, u16::MAX, 0, "and resets it too")
}

pub fn reserved(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::awake(&[], wrong)?;
    // The board's choice: a reserved bit is ignored, noted, and reads zero.
    let registers = [
        (FIFO_INT, 0xFFFF_00FF),
        (INT_EN, interrupt::ALL),
        (GPT_CFG, TIMER_EN | 0xFFFF),
        (AFC_CFG, 0x00FF_FFF0),
    ];
    for (count, (offset, fields)) in (1..).zip(registers) {
        chip.write(offset, !0xF | (fields & 0xF))?;
        chip.reads(offset, fields, "its reserved bits read zero")?;
        let noted = chip.model.notes().undefined_bits;
        held(noted == count, || {
            format!("{count} such writes, {noted} are noted")
        })?;
    }
    let before = chip.model.clone();
    let places = [0x60, 0x94].into_iter().chain((0xB8..=0xFC).step_by(4));
    for offset in places.clone() {
        chip.write(offset, u32::MAX)?;
        chip.reads(offset, 0, "a reserved location")?;
    }
    let noted = chip.model.notes().off_map;
    held(noted == 2 * places.count() as u64, || {
        format!("{noted} accesses to reserved locations are noted")
    })?;
    chip.model.notes = before.notes();
    held(chip.model == before, || {
        "an access to a reserved location changed the chip".to_owned()
    })
}

pub fn hbi(wrong: Option<Wrong>) -> Verdict {
    // A 32-bit bus moves a word in one access, which every other examination here relies on.
    Chip::started(&[], wrong)?.reads(BYTE_TEST, 0x8765_4321, "one 32-bit transfer")?;
    let full = ethernet(STATION, 0x88B5, &counting(46));
    let mut chip = Narrow::new(std::slice::from_ref(&full));
    let mut last = None;
    let mut access = |chip: &mut Narrow, offset: u64, wanted: Result<u64, u64>, why: &str| {
        let half = AccessWidth::H;
        let answer = match wanted {
            Ok(_) => chip.load(offset, half),
            Err(data) => {
                let again = last.replace(offset) == Some(offset);
                let taken = again && wrong == Some(Wrong::PairsAnyTwoWrites);
                let place = if taken { offset ^ 2 } else { offset };
                chip.store(place, half, data).map(|()| data)
            }
        };
        held(answer == Ok(wanted.unwrap_or_else(|data| data)), || {
            format!("{why}: {offset:#04x} answers {answer:x?}, not {wanted:x?}")
        })
    };
    for (offset, wanted, why) in [
        (BYTE_TEST, Ok(0x4321), "the low half first"),
        (BYTE_TEST + 2, Ok(0x8765), "then the high half"),
        (BYTE_TEST + 2, Ok(0x8765), "or the other way round"),
        (BYTE_TEST, Ok(0x4321), "or the other way round"),
        (BYTE_TEST, Ok(0x4321), "a new transfer"),
        (
            BYTE_TEST,
            Ok(0),
            "the same half again is invalid (zero is the board's choice)",
        ),
        (BYTE_TEST, Ok(0x4321), "and is read again"),
        (BYTE_TEST + 2, Ok(0x8765), "to the end"),
        (HW_CFG, Ok(0), "the strap reads zero"),
        (HW_CFG + 2, Ok(5), "beside the reset value"),
        (FIFO_INT, Err(0x0056), "a half"),
        (FIFO_INT, Err(0x0078), "the same half again is disregarded"),
        (FIFO_INT + 2, Err(0x1234), "the other half"),
        (FIFO_INT, Ok(0x0056), "the first write of the half counts"),
        (FIFO_INT + 2, Ok(0x1234), "with the other half"),
    ] {
        access(&mut chip, offset, wanted, why)?;
    }
    // The receiver on, through MAC_CSR_DATA and MAC_CSR_CMD, and one frame word by word.
    let control = EVERYTHING | RXEN;
    for (offset, word) in [(MAC_CSR_DATA, control), (MAC_CSR_CMD, BUSY | 1)] {
        access(&mut chip, offset, Err(u64::from(word & 0xFFFF)), "a write")?;
        access(&mut chip, offset + 2, Err(u64::from(word >> 16)), "a write")?;
    }
    access(&mut chip, RX_FIFO_INF, Ok(0), "no frame yet")?;
    access(&mut chip, RX_FIFO_INF + 2, Ok(0), "no frame yet")?;
    for (count, word) in words(&full).into_iter().enumerate() {
        let port = 4 * (count as u64 % 8);
        access(&mut chip, port, Ok(u64::from(word & 0xFFFF)), "the frame")?;
        access(&mut chip, port + 2, Ok(u64::from(word >> 16)), "the frame")?;
    }
    Ok(())
}

pub fn width(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::started(&[], wrong)?;
    let before = chip.model.clone();
    let refused = |chip: &mut Chip, offset, width, failure| {
        let answers = (
            chip.load(offset, width),
            chip.store(offset, width, u64::MAX),
        );
        held(answers == (Err(failure), Err(failure)), || {
            format!("{width:?} at {offset:#04x} is answered: {answers:?}")
        })
    };
    // The board's choice: only a whole, aligned word reaches the chip.
    for register in (0..0x100).step_by(4) {
        for other in [AccessWidth::B, AccessWidth::H, AccessWidth::D] {
            refused(&mut chip, register, other, Failure::AccessFault)?;
        }
        for within in 1..4 {
            refused(
                &mut chip,
                register + within,
                AccessWidth::W,
                Failure::Misaligned,
            )?;
        }
    }
    held(chip.model == before, || {
        "a refused access changed the chip".to_owned()
    })
}

pub fn levels(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::awake(&[], wrong)?;
    // The board's choice: the bit follows the level for as long as the level holds.
    chip.write(FIFO_INT, 0x4700_0000)?;
    chip.reads(INT_STS, interrupt::TDFA, "4608 bytes are free, above 4544")?;
    chip.write(INT_STS, interrupt::TDFA)?;
    chip.reads(
        INT_STS,
        interrupt::TDFA,
        "clearing it while the level holds",
    )?;
    chip.write(FIFO_INT, 0x4800_0000)?;
    chip.reads(
        INT_STS,
        interrupt::TDFA,
        "it is sticky once the level is gone",
    )?;
    chip.write(INT_STS, interrupt::TDFA)?;
    chip.reads(INT_STS, 0, "and then it clears")
}

pub fn bad_packet(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::started(&[], wrong)?;
    // The board's choice: such a packet is dropped whole, and noted.
    buffer(&mut chip, FIRST | LAST, 5 << 16 | 81, &counting(80))?;
    chip.queue(6, &counting(80))?;
    let good = frame::sent(counting(80), true, true);
    chip.sends(
        &[good],
        "nothing leaves for a packet that contradicts itself",
    )?;
    chip.reads(TX_FIFO_INF, 1 << 16 | 4608, "nor is a status word queued")?;
    chip.reads(TX_STATUS, 6 << 16, "the one there is the good packet's")?;
    let noted = chip.model.notes().unsendable;
    held(noted == 1, || format!("one is dropped, {noted} are noted"))
}

pub fn empty_reads(wrong: Option<Wrong>) -> Verdict {
    let frame = ethernet(STATION, 0x0800, &counting(47));
    let mut chip = Chip::started(&[], wrong)?;
    // The board's choice: zero, but for the EEPROM's data line, which a strap holds high.
    for port in [
        RX_DATA,
        RX_STATUS,
        RX_STATUS_PEEK,
        TX_STATUS,
        TX_STATUS_PEEK,
    ] {
        chip.reads(port, 0, "an empty FIFO")?;
    }
    chip.write(E2P_CMD, BUSY)?;
    chip.reads(E2P_DATA, 0xFF, "an EEPROM that is not there")?;
    chip.set_mac(6, 2 << 11 | 1 << 6 | 1)?;
    chip.mac_reads(7, 0, "a PHY that is not there")?;
    chip.write(RX_CFG, 4 << 8)?;
    chip.model.arriving.push_back(frame);
    chip.read(RX_FIFO_INF)?;
    chip.reads(RX_DATA, 0, "the bytes before a frame")?;
    for _ in 0..16 {
        chip.read(RX_DATA)?;
    }
    chip.shows(RX_DATA, 0xFFFF_FF00, 0, "the bytes after it")
}

pub fn strap_resets(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::awake(&[], wrong)?;
    // The board's choice: a 32-bit bus, and SPEED_SEL high.
    chip.shows(HW_CFG, 1 << 2, 1 << 2, "D32/nD16 is strapped to 32 bits")?;
    chip.phy_reads(0, 0b11 << 12, 0b11 << 12, "100 Mb/s, with negotiation")?;
    chip.phy_reads(4, 0b1111 << 5, 0b1111 << 5, "every ability is advertised")?;
    chip.phy_reads(31, 0b111 << 2, 0b110 << 2, "100BASE-TX, full duplex")
}

pub fn time_sources(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::started(&[], wrong)?;
    chip.write(GPT_CFG, TIMER_EN | 2)?;
    chip.write(IRQ_CFG, 0x0100_0000)?;
    chip.write(INT_EN, interrupt::SW)?;
    // The board's choice: no counter moves, however often a guest looks.
    for _ in 0..70 {
        chip.reads(GPT_CNT, 2, "the timer stands still")?;
        chip.reads(FREE_RUN, 0, "so does the free-running counter")?;
        chip.shows(IRQ_CFG, 1 << 13, 0, "no deassertion interval is under way")?;
    }
    chip.reads(INT_STS, interrupt::SW, "and the timer never expires")
}

pub fn phy_link(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::awake(&[], wrong)?;
    // The board's declared scene: up from before the first access, and never down.
    for why in ["at first", "again", "after a PHY reset"] {
        chip.phy_reads(
            1,
            0b10_0100,
            0b10_0100,
            &format!("link up, negotiated, {why}"),
        )?;
        chip.phy_reads(17, 1 << 1, 1 << 1, "the line has energy")?;
        chip.phy_reads(31, 0b111 << 2, 0b110 << 2, "100BASE-TX, full duplex")?;
        chip.phy_reads(29, u16::MAX, 0, "nothing changed, so nothing interrupts")?;
        if why == "again" {
            chip.write(PMT_CTRL, 1 << 10)?;
        }
    }
    Ok(())
}

pub fn gpio_pins(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::awake(&[], wrong)?;
    // The board's choice: no pin is wired, and each reads zero, even one the guest drives.
    for directions in [0, 0b111 << 8] {
        chip.write(GPIO_CFG, directions | 0b1_1111)?;
        chip.reads(
            GPIO_CFG,
            directions | 0b1_1000,
            "GPIO0 to GPIO2 read their tie-off",
        )?;
    }
    Ok(())
}

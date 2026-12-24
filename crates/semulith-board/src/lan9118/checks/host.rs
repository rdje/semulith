//! What the host sees of the chip itself: its registers, its FIFO ports and its interrupts.
use super::super::tests::{counting, ethernet, STATION};
use super::super::*;
use super::chip::{words, Chip, EVERYTHING};
use super::Wrong;
use crate::contract::held;

type Verdict = Result<(), String>;

/// A frame with `length` data bytes, for the station.
fn frame(length: usize) -> Vec<u8> {
    ethernet(STATION, 0x0800, &counting(length))
}

pub fn map(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::awake(&[], wrong)?;
    // Table 5-1, in its order. HW_CFG bit 2 is the board's 32-bit strap and PMT_CTRL bit 0 READY.
    let registers = [
        (ID_REV, 0x0118_0001),
        (IRQ_CFG, 0),
        (INT_STS, 0),
        (INT_EN, 0),
        (BYTE_TEST, 0x8765_4321),
        (FIFO_INT, 0x4800_0000),
        (RX_CFG, 0),
        (TX_CFG, 0),
        (HW_CFG, 0x0005_0004),
        (RX_DP_CTL, 0),
        (RX_FIFO_INF, 0),
        (TX_FIFO_INF, 0x1200),
        (PMT_CTRL, 1),
        (GPIO_CFG, 0),
        (GPT_CFG, 0xFFFF),
        (GPT_CNT, 0xFFFF),
        (WORD_SWAP, 0),
        (FREE_RUN, 0),
        (RX_DROP, 0),
        (MAC_CSR_CMD, 0),
        (MAC_CSR_DATA, 0),
        (AFC_CFG, 0),
        (E2P_CMD, 0),
        (E2P_DATA, 0),
    ];
    for (offset, value) in registers {
        chip.reads(
            offset,
            value,
            "a register at its offset, as reset leaves it",
        )?;
    }
    let off_map = |chip: &Chip| chip.model.notes().off_map;
    held(off_map(&chip) == 0, || {
        "a named register is taken for a reserved one".to_owned()
    })?;
    let reserved = [0x60, 0x94].into_iter().chain((0xB8..=0xFC).step_by(4));
    for (count, offset) in (1..).zip(reserved) {
        chip.read(offset)?;
        held(off_map(&chip) == count, || {
            format!("{offset:#04x} is not taken for a reserved location")
        })?;
    }
    Ok(())
}

pub fn rxdata_port(wrong: Option<Wrong>) -> Verdict {
    let frame = frame(47);
    let mut chip = Chip::started(std::slice::from_ref(&frame), wrong)?;
    chip.read(RX_FIFO_INF)?;
    let aliases = (RX_DATA..TX_DATA).step_by(4).cycle();
    for (offset, word) in aliases.zip(words(&frame)) {
        chip.reads(offset, word, "each location pops the next word")?;
    }
    chip.reads(RX_FIFO_INF, 1 << 16, "every word is taken")
}

pub fn txdata_port(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::started(&[], wrong)?;
    let packet = counting(64);
    let commands = [0b11 << 12 | 64, 64];
    let mut aliases = (TX_DATA..RX_STATUS).step_by(4).cycle();
    for word in commands.into_iter().chain(words(&packet)) {
        chip.write(aliases.next().unwrap(), word)?;
    }
    for offset in (TX_DATA..RX_STATUS).step_by(4) {
        chip.reads(offset, 0, "the port is write-only")?;
    }
    let sent = frame::sent(packet, true, true);
    chip.sends(&[sent], "the eight locations are one FIFO")
}

pub fn status_ports(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::started(&[frame(46), frame(60)], wrong)?;
    chip.queue(1, &counting(60))?;
    chip.queue(2, &counting(60))?;
    for _ in 0..2 {
        chip.read(INT_STS)?;
    }
    let received = |length: u32| length << 16 | 1 << 5;
    let ports = [
        (RX_STATUS, RX_STATUS_PEEK, [received(64), received(78)]),
        (TX_STATUS, TX_STATUS_PEEK, [1 << 16, 2 << 16]),
    ];
    for (port, peek, held) in ports {
        for status in held {
            chip.reads(peek, status, "the peek shows the oldest")?;
            chip.reads(peek, status, "and leaves it")?;
            chip.reads(port, status, "the port takes the oldest")?;
        }
    }
    Ok(())
}

pub fn fifo_sizes(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::awake(&[], wrong)?;
    chip.reads(
        TX_FIFO_INF,
        4608,
        "the default, 5, leaves 4608 bytes of data",
    )?;
    for size in 2..=14 {
        chip.write(HW_CFG, MBO | size << 16)?;
        chip.reads(TX_FIFO_INF, size * 1024 - 512, "the status FIFO is inside")?;
    }
    // Table 5-3, its last row: 1920 bytes and 32 words are left for the receiver.
    for (length, used) in [(1904, 1 << 16 | 1904), (1905, 0)] {
        let mut chip = Chip::awake(&[frame(length - 18)], wrong)?;
        chip.write(HW_CFG, MBO | 14 << 16)?;
        chip.set_mac(1, EVERYTHING | RXEN)?;
        chip.read(RX_FIFO_INF)?;
        chip.reads(RX_FIFO_INF, used, "full four words before its end")?;
    }
    Ok(())
}

pub fn id_rev(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::awake(&[], wrong)?;
    chip.reads(ID_REV, 0x0118_0001, "chip 0118h, revision 0001h")?;
    chip.write(ID_REV, u32::MAX)?;
    chip.reads(ID_REV, 0x0118_0001, "read-only")
}

pub fn irq_cfg(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::awake(&[], wrong)?;
    chip.reads(IRQ_CFG, 0, "at reset")?;
    chip.write(IRQ_CFG, 0x1200_4111)?;
    chip.reads(
        IRQ_CFG,
        0x1200_0111,
        "its fields hold and INT_DEAS_CLR clears itself",
    )?;
    chip.write(IRQ_CFG, 0)?;
    chip.write(INT_EN, interrupt::SW)?;
    chip.reads(
        IRQ_CFG,
        1 << 12,
        "IRQ_INT shows the line, whatever IRQ_EN says",
    )?;
    chip.write(INT_STS, interrupt::SW)?;
    chip.reads(IRQ_CFG, 0, "and falls with its source")
}

pub fn int_sts(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::awake(&[], wrong)?;
    chip.reads(INT_STS, 0, "at reset")?;
    chip.write(INT_EN, interrupt::SW)?;
    chip.write(TX_CFG, STOP_TX)?;
    let both = interrupt::SW | interrupt::TXSTOP;
    chip.reads(INT_STS, both, "two sources")?;
    chip.write(INT_STS, 0)?;
    chip.reads(INT_STS, both, "writing zeros has no effect")?;
    chip.write(INT_STS, interrupt::TXSTOP)?;
    chip.reads(INT_STS, interrupt::SW, "a one clears its bit and no other")
}

pub fn int_en(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::awake(&[], wrong)?;
    chip.reads(INT_EN, 0, "at reset")?;
    chip.write(TX_CFG, STOP_TX)?;
    chip.reads(
        INT_STS,
        interrupt::TXSTOP,
        "a source shows without its enable",
    )?;
    chip.shows(IRQ_CFG, 1 << 12, 0, "but raises no line")?;
    chip.write(INT_EN, interrupt::TXSTOP)?;
    chip.reads(INT_EN, interrupt::TXSTOP, "the enable holds")?;
    chip.shows(IRQ_CFG, 1 << 12, 1 << 12, "the enable raises the line")
}

pub fn fifo_int(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::started(&[frame(46), frame(46)], wrong)?;
    chip.reads(FIFO_INT, 0x4800_0000, "at reset")?;
    // TDFA above 72 * 64 = 4608 bytes, the whole FIFO; TSFL above 1 and RSFL above 1.
    chip.write(FIFO_INT, 0x4801_0001)?;
    let levels = interrupt::TDFA | interrupt::TSFL | interrupt::RSFL;
    chip.queue(1, &counting(60))?;
    chip.read(INT_STS)?;
    chip.shows(TX_FIFO_INF, u32::MAX, 1 << 16 | 4608, "one packet has left")?;
    chip.shows(INT_STS, levels, 0, "no level is passed at its own value")?;
    chip.queue(2, &counting(60))?;
    chip.read(INT_STS)?;
    chip.write(FIFO_INT, 0x4701_0001)?;
    chip.shows(INT_STS, levels, levels, "each level is passed by one")
}

pub fn rx_cfg(wrong: Option<Wrong>) -> Verdict {
    // 65 bytes: 17 words, or 20 when the last transfer ends on 16 bytes.
    let frames = [frame(47), frame(60)];
    let mut chip = Chip::started(&frames, wrong)?;
    chip.reads(RX_CFG, 0, "at reset")?;
    chip.write(RX_CFG, 1 << 30 | 2 << 16)?;
    for _ in 0..2 {
        chip.read(RX_FIFO_INF)?;
    }
    chip.read(RX_DATA)?;
    chip.shows(INT_STS, interrupt::RXD, 0, "one of two words is read")?;
    chip.read(RX_DATA)?;
    chip.shows(
        INT_STS,
        interrupt::RXD,
        interrupt::RXD,
        "RX_DMA_CNT words are read",
    )?;
    for _ in 2..20 {
        chip.read(RX_DATA)?;
    }
    let next = words(&frames[1])[0];
    chip.reads(RX_DATA, next, "the frame before ended on 16 bytes")?;
    chip.set_mac(1, 0)?;
    chip.write(RX_CFG, RX_DUMP)?;
    chip.reads(RX_CFG, 0, "RX_DUMP clears itself")?;
    chip.reads(RX_FIFO_INF, 0, "a dump empties both FIFOs")?;
    let mut chip = Chip::started(&frames, wrong)?;
    chip.write(RX_CFG, 4 << 8)?;
    chip.read(RX_FIFO_INF)?;
    chip.read(RX_DATA)?;
    chip.reads(
        RX_DATA,
        words(&frames[0])[0],
        "RXDOFF moves the frame by 4 bytes",
    )
}

pub fn tx_cfg(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::awake(&[], wrong)?;
    chip.reads(TX_CFG, 0, "at reset")?;
    chip.set_mac(1, TXEN)?;
    chip.queue(1, &counting(60))?;
    chip.sends(&[], "nothing leaves while TX_ON is clear")?;
    chip.write(TX_CFG, TXD_DUMP)?;
    chip.reads(TX_FIFO_INF, 4608, "TXD_DUMP empties the data FIFO")?;
    chip.queue(2, &counting(60))?;
    chip.write(TX_CFG, TX_ON)?;
    let sent = frame::sent(counting(60), true, true);
    chip.sends(std::slice::from_ref(&sent), "TX_ON sends what is queued")?;
    chip.reads(TX_FIFO_INF, 1 << 16 | 4608, "and leaves a status word")?;
    chip.write(TX_CFG, TX_ON | TXS_DUMP)?;
    chip.reads(TX_FIFO_INF, 4608, "TXS_DUMP empties the status FIFO")?;
    for tag in 0..129 {
        chip.queue(tag, &counting(4))?;
        chip.read(INT_STS)?;
    }
    let left = chip.model.sent().len() - 1;
    held(left == 128, || {
        format!("with TXSAO clear a full status FIFO stops it: {left} left, not 128")
    })?;
    chip.write(TX_CFG, TX_ON | STOP_TX)?;
    chip.reads(TX_CFG, 0, "STOP_TX clears TX_ON, then itself")?;
    chip.shows(INT_STS, interrupt::TXSTOP, interrupt::TXSTOP, "and says so")
}

pub fn hw_cfg(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::awake(&[], wrong)?;
    chip.reads(HW_CFG, 0x0005_0004, "at reset, on a 32-bit bus")?;
    chip.write(HW_CFG, MBO | 7 << 16)?;
    chip.reads(HW_CFG, MBO | 7 << 16 | 4, "MBO and TX_FIF_SZ hold")?;
    chip.write(INT_EN, interrupt::TXE)?;
    chip.set_mac(9, 0x8100)?;
    chip.write(HW_CFG, SRST)?;
    chip.reads(
        HW_CFG,
        0x0005_0004,
        "a soft reset is over, and SRST_TO is clear",
    )?;
    chip.reads(INT_EN, 0, "it resets the system registers")?;
    chip.mac_reads(9, 0, "and the MAC's")
}

pub fn rx_dp_ctrl(wrong: Option<Wrong>) -> Verdict {
    let frames = [frame(46), frame(60)];
    let mut chip = Chip::started(&frames, wrong)?;
    chip.reads(RX_DP_CTL, 0, "at reset")?;
    for _ in 0..2 {
        chip.read(RX_FIFO_INF)?;
    }
    chip.read(RX_DATA)?;
    chip.write(RX_DP_CTL, 1 << 31)?;
    chip.reads(RX_DP_CTL, 0, "the fast-forward is over")?;
    chip.reads(RX_FIFO_INF, 2 << 16 | 80, "it leaves the status words")?;
    chip.reads(
        RX_DATA,
        words(&frames[1])[0],
        "the next frame is at the head",
    )
}

pub fn fifo_inf(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::awake(&[frame(47)], wrong)?;
    chip.reads(RX_FIFO_INF, 0, "empty at reset")?;
    chip.reads(TX_FIFO_INF, 0x1200, "empty at reset")?;
    chip.set_mac(1, EVERYTHING | TXEN | RXEN)?;
    chip.read(RX_FIFO_INF)?;
    chip.reads(RX_FIFO_INF, 1 << 16 | 68, "65 bytes take 17 words")?;
    chip.read(RX_DATA)?;
    chip.reads(RX_FIFO_INF, 1 << 16 | 64, "one word is read")?;
    chip.queue(1, &counting(60))?;
    chip.reads(TX_FIFO_INF, 4608 - 68, "two commands and 15 words")?;
    chip.write(TX_CFG, TX_ON)?;
    chip.read(TX_FIFO_INF)?;
    chip.reads(TX_FIFO_INF, 1 << 16 | 4608, "a status word for the packet")
}

pub fn byte_test(wrong: Option<Wrong>) -> Verdict {
    const ORDER: u32 = 0x8765_4321;
    let mut chip = Chip::started(&[], wrong)?;
    for data in [0, ORDER, u32::MAX] {
        for state in [0, D1, D2] {
            chip.write(PMT_CTRL, state)?;
            chip.shows(PMT_CTRL, PM_MODE, state, "PM_MODE holds")?;
            chip.write(BYTE_TEST, data)?;
            chip.reads(BYTE_TEST, ORDER, "a write leaves it")?;
            chip.shows(PMT_CTRL, PM_MODE | READY, READY, "a write wakes the chip")?;
        }
    }
    Ok(())
}

pub fn pmt_ctrl(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::started(&[], wrong)?;
    chip.reads(PMT_CTRL, READY, "at reset")?;
    chip.set_phy(17, 1 << 13)?;
    let configured = chip.read(HW_CFG)?;
    for (state, cause) in [(D1, 0), (D2, WOKEN_BY_ENERGY)] {
        chip.write(PMT_CTRL, state | WOL_EN | ED_EN)?;
        chip.reads(PMT_CTRL, state | WOL_EN | ED_EN | cause, "asleep")?;
        chip.reads(HW_CFG, configured, "asleep")?;
        chip.write(PMT_CTRL, 0)?;
        chip.reads(PMT_CTRL, state | WOL_EN | ED_EN | cause, "no such write")?;
        chip.write(BYTE_TEST, 0)?;
        chip.reads(PMT_CTRL, WOL_EN | ED_EN | cause | READY, "awake again")?;
    }
    chip.shows(INT_STS, interrupt::PME, interrupt::PME, "energy, and ED_EN")?;
    chip.write(PMT_CTRL, ED_EN | WOKEN_BY_ENERGY)?;
    chip.reads(PMT_CTRL, ED_EN | READY, "writing a one clears WUPS")?;
    chip.shows(INT_STS, interrupt::PME, interrupt::PME, "PME_INT stays")?;
    chip.write(INT_STS, interrupt::PME)?;
    chip.shows(INT_STS, interrupt::PME, 0, "until it is written")?;
    chip.write(PMT_CTRL, D2)?;
    chip.write(BYTE_TEST, 0)?;
    chip.reads(
        PMT_CTRL,
        WOKEN_BY_ENERGY | READY,
        "the cause needs no enable",
    )?;
    chip.shows(INT_STS, interrupt::PME, 0, "the interrupt needs ED_EN")?;
    // PME_TYPE and PME_POL alone outlive a soft reset.
    chip.write(PMT_CTRL, 0x034E | WOKEN_BY_ENERGY)?;
    chip.reads(PMT_CTRL, 0x034F, "its fields hold")?;
    chip.write(HW_CFG, MBO | SRST)?;
    chip.reads(PMT_CTRL, 0x45, "after a soft reset")
}

pub fn first_read(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::new(&[], wrong);
    for why in ["after power-up", "after a soft reset"] {
        chip.write(FIFO_INT, 0x1200_0000)?;
        chip.reads(FIFO_INT, 0x4800_0000, &format!("no write works {why}"))?;
        chip.write(FIFO_INT, 0x1200_0000)?;
        chip.reads(FIFO_INT, 0x1200_0000, "and one works after a read")?;
        chip.write(HW_CFG, SRST)?;
    }
    Ok(())
}

pub fn gpio_cfg(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::awake(&[], wrong)?;
    chip.reads(GPIO_CFG, 0, "at reset")?;
    chip.write(INT_EN, 0b111)?;
    let pins = |chip: &mut Chip, configuration, wanted, why| {
        chip.write(GPIO_CFG, 0x0700_0000)?;
        chip.write(INT_STS, 0b111)?;
        chip.write(GPIO_CFG, configuration)?;
        chip.shows(INT_STS, 0b111, wanted, why)
    };
    // The board holds every pin low.
    pins(&mut chip, 0x0500_0000, 0b010, "polarity 0 is active low")?;
    pins(&mut chip, 0x1000_0000, 0b110, "an LED output is no input")?;
    chip.write(GPIO_CFG, 0x7777_0718)?;
    chip.reads(GPIO_CFG, 0x7777_0718, "its fields hold")
}

pub fn gpt(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::awake(&[], wrong)?;
    chip.reads(GPT_CFG, 0xFFFF, "at reset")?;
    chip.reads(GPT_CNT, 0xFFFF, "at reset")?;
    chip.write(GPT_CFG, TIMER_EN | 0x1234)?;
    chip.reads(GPT_CFG, TIMER_EN | 0x1234, "it holds")?;
    chip.reads(GPT_CNT, 0x1234, "TIMER_EN loads the count")?;
    chip.write(GPT_CFG, 0x1234)?;
    chip.reads(GPT_CFG, 0xFFFF, "clearing TIMER_EN presets the load")?;
    chip.reads(GPT_CNT, 0xFFFF, "and the count")
}

pub fn free_run(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::awake(&[], wrong)?;
    chip.reads(FREE_RUN, 0, "it starts at zero")?;
    chip.write(FREE_RUN, 5)?;
    for _ in 0..3 {
        chip.reads(FREE_RUN, 0, "time stands still on this board, so it stays")?;
    }
    Ok(())
}

pub fn word_swap(wrong: Option<Wrong>) -> Verdict {
    let frame = frame(46);
    let mut chip = Chip::started(std::slice::from_ref(&frame), wrong)?;
    chip.reads(WORD_SWAP, 0, "at reset")?;
    chip.write(WORD_SWAP, u32::MAX)?;
    chip.reads(WORD_SWAP, u32::MAX, "it holds")?;
    chip.read(RX_FIFO_INF)?;
    for word in words(&frame) {
        chip.reads(RX_DATA, word, "it has no effect on a 32-bit bus")?;
    }
    chip.write(HW_CFG, SRST)?;
    chip.reads(WORD_SWAP, u32::MAX, "a soft reset keeps it")
}

pub fn rx_drop(wrong: Option<Wrong>) -> Verdict {
    // With 14 KB for the transmitter, one frame of 1018 bytes fits and no second one.
    let mut chip = Chip::awake(&vec![frame(1000); 4], wrong)?;
    chip.reads(RX_DROP, 0, "at reset")?;
    chip.write(HW_CFG, MBO | 14 << 16)?;
    chip.set_mac(1, EVERYTHING | RXEN)?;
    for _ in 0..3 {
        chip.read(RX_FIFO_INF)?;
    }
    chip.reads(RX_DROP, 2, "two frames found no room")?;
    chip.reads(RX_DROP, 0, "a read clears it")?;
    chip.shows(INT_STS, interrupt::RXDFH, 0, "far from halfway")?;
    chip.model.registers.rx_drop = 0x7FFF_FFFF;
    chip.model.arriving.push_back(frame(1000));
    chip.read(RX_FIFO_INF)?;
    chip.shows(
        INT_STS,
        interrupt::RXDFH,
        interrupt::RXDFH,
        "halfway is passed",
    )
}

pub fn mac_sync(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::awake(&[], wrong)?;
    chip.reads(MAC_CSR_CMD, 0, "at reset")?;
    chip.reads(MAC_CSR_DATA, 0, "at reset")?;
    chip.set_mac(9, 0x8100)?;
    chip.write(MAC_CSR_DATA, 0x1111)?;
    chip.write(MAC_CSR_CMD, 9)?;
    chip.write(MAC_CSR_DATA, 0)?;
    chip.mac_reads(9, 0x8100, "a command without Busy does nothing")?;
    chip.reads(MAC_CSR_CMD, MAC_READ | 9, "R/nW and the address hold")
}

pub fn e2p(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::awake(&[], wrong)?;
    chip.reads(E2P_CMD, 0, "at reset")?;
    chip.reads(E2P_DATA, 0, "at reset")?;
    chip.write(E2P_DATA, 0x5A)?;
    chip.reads(E2P_DATA, 0x5A, "its data byte holds")?;
    // The board's choice: no EEPROM is fitted, and the strap holds the data line high.
    for command in 0..8 {
        chip.write(E2P_CMD, BUSY | command << 28 | 0x21)?;
        chip.reads(
            E2P_CMD,
            command << 28 | 0x21,
            "a command is over, without a time-out",
        )?;
        chip.reads(E2P_DATA, 0xFF, "the first of them, READ, finds ones")?;
    }
    Ok(())
}

pub fn eeprom_autoload(wrong: Option<Wrong>) -> Verdict {
    let mut chip = Chip::awake(&[], wrong)?;
    for why in ["after power-up", "after a soft reset"] {
        chip.shows(E2P_CMD, BUSY, 0, &format!("the attempt is over {why}"))?;
        chip.shows(E2P_CMD, 1 << 8, 0, &format!("no address is loaded {why}"))?;
        chip.mac_reads(2, 0xFFFF, "ADDRH keeps its default")?;
        chip.mac_reads(3, u32::MAX, "ADDRL keeps its default")?;
        chip.set_mac(2, 0x3020)?;
        chip.set_mac(3, 0x105E_0002)?;
        chip.mac_reads(2, 0x3020, "the driver programs ADDRH")?;
        chip.mac_reads(3, 0x105E_0002, "the driver programs ADDRL")?;
        chip.write(HW_CFG, SRST)?;
    }
    Ok(())
}

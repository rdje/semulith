//! The network chip's contract checks, realized (`P5-BOARD.17` slice b).
//!
//! [`crate::contract`] says what a check is. [`chip`] makes the wrong chips, [`host`] examines
//! what the host sees of the chip itself, and `network` what passes between it and the wire.
//! Where the datasheet is silent, an examination holds the model to the board's own decision and
//! its message says so; that is not a fact about the part.
use crate::contract::{declared, realized, run, ContractCheck, Evidence};

mod chip;
mod host;
mod network;

/// A chip that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// `FIFO_INT` and `RX_CFG` are at each other's offset.
    Swapped,
    /// The receive port answers at its first location alone.
    OnlyTheFirstAlias,
    /// The transmit port reads back what was written last.
    ReadsBackTheLastWrite,
    /// A peek takes the status word it shows.
    PeekTakes,
    /// The transmit status FIFO is not taken out of `TX_FIF_SZ`.
    StatusBesideTheAllocation,
    /// The chip reports the next revision.
    NextRevision,
    /// `IRQ_INT` shows the line only while `IRQ_EN` is set.
    LineNeedsItsEnable,
    /// A write to `INT_STS` replaces it.
    WritesTheStatus,
    /// `INT_STS` shows the enabled sources alone.
    MasksTheStatus,
    /// The receive status level counts when it is reached.
    LevelReached,
    /// Every frame ends on four bytes, whatever is asked.
    EndsOnAWord,
    /// `STOP_TX` leaves `TX_ON` set.
    StaysOn,
    /// A soft reset leaves `INT_EN`.
    KeepsTheEnables,
    /// A fast-forward takes a status word.
    SkipsTheStatusToo,
    /// `RXDUSED` counts words, not bytes.
    UsedInWords,
    /// Writes work before the first read.
    WritesAtOnce,
    /// `LEDx_EN` cannot be set.
    NoLedPins,
    /// Clearing `TIMER_EN` leaves the pre-load.
    KeepsTheLoad,
    /// `FREE_RUN` counts the reads of itself.
    CountsReads,
    /// `WORD_SWAP` swaps the halves of a 32-bit word.
    SwapsHalves,
    /// A read leaves `RX_DROP` as it was.
    KeepsItsCount,
    /// `MAC_CSR_CMD` stays busy.
    StaysBusy,
    /// Every EEPROM command times out.
    TimesOut,
    /// The chip says it has loaded an address.
    LoadsAnAddress,
    /// `LOOPBK` is ignored, and the frame leaves on the wire.
    LoopsToTheWire,
    /// The filter compares the first four bytes of an address.
    MatchesTheLowHalf,
    /// The filter looks in `HASHL` for every address.
    LowHashAlone,
    /// `MIIWnR` is ignored, so every cycle reads.
    MiiNeverWrites,
    /// A tagged frame gets no longer limit.
    TagsMeanNothing,
    /// PHY registers 17 and 18 are at each other's index.
    PhySwapped,
    /// PHY register 2 has another identifier.
    AnotherMaker,
    /// A reset through PHY register 0 restores register 18.
    ForgetsItsMode,
    /// `TX_IOC` never rises.
    NoCompletion,
    /// A transmit status word carries no tag.
    LosesTheTag,
    /// Each buffer's command B takes space.
    StoresEveryCommand,
    /// `TXE` never rises.
    HidesTxErrors,
    /// The length in a receive status word leaves the check sequence out.
    LengthWithoutCheck,
    /// `RXE` never rises.
    HidesRxErrors,
    /// A soft reset clears the bits marked NASR in `IRQ_CFG`.
    ForgetsTheKeptBits,
    /// `FIFO_INT` keeps its reserved bits.
    KeepsReservedBits,
    /// An access of another width is answered.
    AnswersAnyWidth,
    /// A level interrupt stays clear once it is cleared.
    LevelIsAnEdge,
    /// Something leaves for a packet that contradicts itself.
    SendsItAnyway,
    /// The receive data port reads all ones when it is empty.
    OnesWhenEmpty,
    /// `HW_CFG` says the bus has 16 bits.
    StrappedTo16Bits,
    /// `GPT_CNT` falls with each read of itself.
    TimerCountsReads,
    /// `AFC_LO` is taken as zero, so no PAUSE frame ends the pause.
    NeverSaysGoOn,
    /// `FCEN` is ignored, and so is a PAUSE frame that arrives.
    IgnoresAPause,
    /// On a 16-bit bus, a second write of the same half completes the transfer.
    PairsAnyTwoWrites,
    /// A write to `BYTE_TEST` does not wake the chip.
    SleepsOn,
    /// `READY` is set in every power state.
    AlwaysReady,
    /// The pointer of `WUFF` stops behind the eighth word.
    LoadsItsFilterOnce,
    /// A PHY that is powered down still says that its link is up.
    LinkOutlivesPower,
    /// The first read of the link status finds the link down.
    LinkFlickers,
    /// The pin values read back what was written.
    PinsReadWhatWasWritten,
}

/// Every check realized, in the contract's order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-NIC-MAP-POS",
        obligation: "OB-NIC-MAP",
        evidence: Evidence::Keeps(host::map),
    },
    ContractCheck {
        id: "CHK-NIC-MAP-NEG",
        obligation: "OB-NIC-MAP",
        evidence: Evidence::Refuses(host::map, Wrong::Swapped),
    },
    ContractCheck {
        id: "CHK-NIC-HBI-POS",
        obligation: "OB-NIC-HBI",
        evidence: Evidence::Keeps(network::hbi),
    },
    ContractCheck {
        id: "CHK-NIC-HBI-NEG",
        obligation: "OB-NIC-HBI",
        evidence: Evidence::Refuses(network::hbi, Wrong::PairsAnyTwoWrites),
    },
    ContractCheck {
        id: "CHK-NIC-RXDATA-PORT-POS",
        obligation: "OB-NIC-RXDATA-PORT",
        evidence: Evidence::Keeps(host::rxdata_port),
    },
    ContractCheck {
        id: "CHK-NIC-RXDATA-PORT-NEG",
        obligation: "OB-NIC-RXDATA-PORT",
        evidence: Evidence::Refuses(host::rxdata_port, Wrong::OnlyTheFirstAlias),
    },
    ContractCheck {
        id: "CHK-NIC-TXDATA-PORT-POS",
        obligation: "OB-NIC-TXDATA-PORT",
        evidence: Evidence::Keeps(host::txdata_port),
    },
    ContractCheck {
        id: "CHK-NIC-TXDATA-PORT-NEG",
        obligation: "OB-NIC-TXDATA-PORT",
        evidence: Evidence::Refuses(host::txdata_port, Wrong::ReadsBackTheLastWrite),
    },
    ContractCheck {
        id: "CHK-NIC-STATUS-PORTS-POS",
        obligation: "OB-NIC-STATUS-PORTS",
        evidence: Evidence::Keeps(host::status_ports),
    },
    ContractCheck {
        id: "CHK-NIC-STATUS-PORTS-NEG",
        obligation: "OB-NIC-STATUS-PORTS",
        evidence: Evidence::Refuses(host::status_ports, Wrong::PeekTakes),
    },
    ContractCheck {
        id: "CHK-NIC-FIFO-SIZES-POS",
        obligation: "OB-NIC-FIFO-SIZES",
        evidence: Evidence::Keeps(host::fifo_sizes),
    },
    ContractCheck {
        id: "CHK-NIC-FIFO-SIZES-NEG",
        obligation: "OB-NIC-FIFO-SIZES",
        evidence: Evidence::Refuses(host::fifo_sizes, Wrong::StatusBesideTheAllocation),
    },
    ContractCheck {
        id: "CHK-NIC-ID-REV-POS",
        obligation: "OB-NIC-ID-REV",
        evidence: Evidence::Keeps(host::id_rev),
    },
    ContractCheck {
        id: "CHK-NIC-ID-REV-NEG",
        obligation: "OB-NIC-ID-REV",
        evidence: Evidence::Refuses(host::id_rev, Wrong::NextRevision),
    },
    ContractCheck {
        id: "CHK-NIC-BYTE-TEST-POS",
        obligation: "OB-NIC-BYTE-TEST",
        evidence: Evidence::Keeps(host::byte_test),
    },
    ContractCheck {
        id: "CHK-NIC-BYTE-TEST-NEG",
        obligation: "OB-NIC-BYTE-TEST",
        evidence: Evidence::Refuses(host::byte_test, Wrong::SleepsOn),
    },
    ContractCheck {
        id: "CHK-NIC-IRQ-CFG-POS",
        obligation: "OB-NIC-IRQ-CFG",
        evidence: Evidence::Keeps(host::irq_cfg),
    },
    ContractCheck {
        id: "CHK-NIC-IRQ-CFG-NEG",
        obligation: "OB-NIC-IRQ-CFG",
        evidence: Evidence::Refuses(host::irq_cfg, Wrong::LineNeedsItsEnable),
    },
    ContractCheck {
        id: "CHK-NIC-INT-STS-POS",
        obligation: "OB-NIC-INT-STS",
        evidence: Evidence::Keeps(host::int_sts),
    },
    ContractCheck {
        id: "CHK-NIC-INT-STS-NEG",
        obligation: "OB-NIC-INT-STS",
        evidence: Evidence::Refuses(host::int_sts, Wrong::WritesTheStatus),
    },
    ContractCheck {
        id: "CHK-NIC-INT-EN-POS",
        obligation: "OB-NIC-INT-EN",
        evidence: Evidence::Keeps(host::int_en),
    },
    ContractCheck {
        id: "CHK-NIC-INT-EN-NEG",
        obligation: "OB-NIC-INT-EN",
        evidence: Evidence::Refuses(host::int_en, Wrong::MasksTheStatus),
    },
    ContractCheck {
        id: "CHK-NIC-FIFO-INT-POS",
        obligation: "OB-NIC-FIFO-INT",
        evidence: Evidence::Keeps(host::fifo_int),
    },
    ContractCheck {
        id: "CHK-NIC-FIFO-INT-NEG",
        obligation: "OB-NIC-FIFO-INT",
        evidence: Evidence::Refuses(host::fifo_int, Wrong::LevelReached),
    },
    ContractCheck {
        id: "CHK-NIC-RX-CFG-POS",
        obligation: "OB-NIC-RX-CFG",
        evidence: Evidence::Keeps(host::rx_cfg),
    },
    ContractCheck {
        id: "CHK-NIC-RX-CFG-NEG",
        obligation: "OB-NIC-RX-CFG",
        evidence: Evidence::Refuses(host::rx_cfg, Wrong::EndsOnAWord),
    },
    ContractCheck {
        id: "CHK-NIC-TX-CFG-POS",
        obligation: "OB-NIC-TX-CFG",
        evidence: Evidence::Keeps(host::tx_cfg),
    },
    ContractCheck {
        id: "CHK-NIC-TX-CFG-NEG",
        obligation: "OB-NIC-TX-CFG",
        evidence: Evidence::Refuses(host::tx_cfg, Wrong::StaysOn),
    },
    ContractCheck {
        id: "CHK-NIC-HW-CFG-POS",
        obligation: "OB-NIC-HW-CFG",
        evidence: Evidence::Keeps(host::hw_cfg),
    },
    ContractCheck {
        id: "CHK-NIC-HW-CFG-NEG",
        obligation: "OB-NIC-HW-CFG",
        evidence: Evidence::Refuses(host::hw_cfg, Wrong::KeepsTheEnables),
    },
    ContractCheck {
        id: "CHK-NIC-RX-DP-CTRL-POS",
        obligation: "OB-NIC-RX-DP-CTRL",
        evidence: Evidence::Keeps(host::rx_dp_ctrl),
    },
    ContractCheck {
        id: "CHK-NIC-RX-DP-CTRL-NEG",
        obligation: "OB-NIC-RX-DP-CTRL",
        evidence: Evidence::Refuses(host::rx_dp_ctrl, Wrong::SkipsTheStatusToo),
    },
    ContractCheck {
        id: "CHK-NIC-FIFO-INF-POS",
        obligation: "OB-NIC-FIFO-INF",
        evidence: Evidence::Keeps(host::fifo_inf),
    },
    ContractCheck {
        id: "CHK-NIC-FIFO-INF-NEG",
        obligation: "OB-NIC-FIFO-INF",
        evidence: Evidence::Refuses(host::fifo_inf, Wrong::UsedInWords),
    },
    ContractCheck {
        id: "CHK-NIC-PMT-CTRL-POS",
        obligation: "OB-NIC-PMT-CTRL",
        evidence: Evidence::Keeps(host::pmt_ctrl),
    },
    ContractCheck {
        id: "CHK-NIC-PMT-CTRL-NEG",
        obligation: "OB-NIC-PMT-CTRL",
        evidence: Evidence::Refuses(host::pmt_ctrl, Wrong::AlwaysReady),
    },
    ContractCheck {
        id: "CHK-NIC-FIRST-READ-POS",
        obligation: "OB-NIC-FIRST-READ",
        evidence: Evidence::Keeps(host::first_read),
    },
    ContractCheck {
        id: "CHK-NIC-FIRST-READ-NEG",
        obligation: "OB-NIC-FIRST-READ",
        evidence: Evidence::Refuses(host::first_read, Wrong::WritesAtOnce),
    },
    ContractCheck {
        id: "CHK-NIC-GPIO-CFG-POS",
        obligation: "OB-NIC-GPIO-CFG",
        evidence: Evidence::Keeps(host::gpio_cfg),
    },
    ContractCheck {
        id: "CHK-NIC-GPIO-CFG-NEG",
        obligation: "OB-NIC-GPIO-CFG",
        evidence: Evidence::Refuses(host::gpio_cfg, Wrong::NoLedPins),
    },
    ContractCheck {
        id: "CHK-NIC-GPT-POS",
        obligation: "OB-NIC-GPT",
        evidence: Evidence::Keeps(host::gpt),
    },
    ContractCheck {
        id: "CHK-NIC-GPT-NEG",
        obligation: "OB-NIC-GPT",
        evidence: Evidence::Refuses(host::gpt, Wrong::KeepsTheLoad),
    },
    ContractCheck {
        id: "CHK-NIC-FREE-RUN-POS",
        obligation: "OB-NIC-FREE-RUN",
        evidence: Evidence::Keeps(host::free_run),
    },
    ContractCheck {
        id: "CHK-NIC-FREE-RUN-NEG",
        obligation: "OB-NIC-FREE-RUN",
        evidence: Evidence::Refuses(host::free_run, Wrong::CountsReads),
    },
    ContractCheck {
        id: "CHK-NIC-WORD-SWAP-POS",
        obligation: "OB-NIC-WORD-SWAP",
        evidence: Evidence::Keeps(host::word_swap),
    },
    ContractCheck {
        id: "CHK-NIC-WORD-SWAP-NEG",
        obligation: "OB-NIC-WORD-SWAP",
        evidence: Evidence::Refuses(host::word_swap, Wrong::SwapsHalves),
    },
    ContractCheck {
        id: "CHK-NIC-RX-DROP-POS",
        obligation: "OB-NIC-RX-DROP",
        evidence: Evidence::Keeps(host::rx_drop),
    },
    ContractCheck {
        id: "CHK-NIC-RX-DROP-NEG",
        obligation: "OB-NIC-RX-DROP",
        evidence: Evidence::Refuses(host::rx_drop, Wrong::KeepsItsCount),
    },
    ContractCheck {
        id: "CHK-NIC-MAC-SYNC-POS",
        obligation: "OB-NIC-MAC-SYNC",
        evidence: Evidence::Keeps(host::mac_sync),
    },
    ContractCheck {
        id: "CHK-NIC-MAC-SYNC-NEG",
        obligation: "OB-NIC-MAC-SYNC",
        evidence: Evidence::Refuses(host::mac_sync, Wrong::StaysBusy),
    },
    ContractCheck {
        id: "CHK-NIC-AFC-CFG-POS",
        obligation: "OB-NIC-AFC-CFG",
        evidence: Evidence::Keeps(network::afc_cfg),
    },
    ContractCheck {
        id: "CHK-NIC-AFC-CFG-NEG",
        obligation: "OB-NIC-AFC-CFG",
        evidence: Evidence::Refuses(network::afc_cfg, Wrong::NeverSaysGoOn),
    },
    ContractCheck {
        id: "CHK-NIC-E2P-POS",
        obligation: "OB-NIC-E2P",
        evidence: Evidence::Keeps(host::e2p),
    },
    ContractCheck {
        id: "CHK-NIC-E2P-NEG",
        obligation: "OB-NIC-E2P",
        evidence: Evidence::Refuses(host::e2p, Wrong::TimesOut),
    },
    ContractCheck {
        id: "CHK-NIC-EEPROM-AUTOLOAD-POS",
        obligation: "OB-NIC-EEPROM-AUTOLOAD",
        evidence: Evidence::Keeps(host::eeprom_autoload),
    },
    ContractCheck {
        id: "CHK-NIC-EEPROM-AUTOLOAD-NEG",
        obligation: "OB-NIC-EEPROM-AUTOLOAD",
        evidence: Evidence::Refuses(host::eeprom_autoload, Wrong::LoadsAnAddress),
    },
    ContractCheck {
        id: "CHK-NIC-MAC-CR-POS",
        obligation: "OB-NIC-MAC-CR",
        evidence: Evidence::Keeps(network::mac_cr),
    },
    ContractCheck {
        id: "CHK-NIC-MAC-CR-NEG",
        obligation: "OB-NIC-MAC-CR",
        evidence: Evidence::Refuses(network::mac_cr, Wrong::LoopsToTheWire),
    },
    ContractCheck {
        id: "CHK-NIC-MAC-ADDR-POS",
        obligation: "OB-NIC-MAC-ADDR",
        evidence: Evidence::Keeps(network::mac_addr),
    },
    ContractCheck {
        id: "CHK-NIC-MAC-ADDR-NEG",
        obligation: "OB-NIC-MAC-ADDR",
        evidence: Evidence::Refuses(network::mac_addr, Wrong::MatchesTheLowHalf),
    },
    ContractCheck {
        id: "CHK-NIC-HASH-POS",
        obligation: "OB-NIC-HASH",
        evidence: Evidence::Keeps(network::hash),
    },
    ContractCheck {
        id: "CHK-NIC-HASH-NEG",
        obligation: "OB-NIC-HASH",
        evidence: Evidence::Refuses(network::hash, Wrong::LowHashAlone),
    },
    ContractCheck {
        id: "CHK-NIC-MII-POS",
        obligation: "OB-NIC-MII",
        evidence: Evidence::Keeps(network::mii),
    },
    ContractCheck {
        id: "CHK-NIC-MII-NEG",
        obligation: "OB-NIC-MII",
        evidence: Evidence::Refuses(network::mii, Wrong::MiiNeverWrites),
    },
    ContractCheck {
        id: "CHK-NIC-FLOW-POS",
        obligation: "OB-NIC-FLOW",
        evidence: Evidence::Keeps(network::flow),
    },
    ContractCheck {
        id: "CHK-NIC-FLOW-NEG",
        obligation: "OB-NIC-FLOW",
        evidence: Evidence::Refuses(network::flow, Wrong::IgnoresAPause),
    },
    ContractCheck {
        id: "CHK-NIC-VLAN-POS",
        obligation: "OB-NIC-VLAN",
        evidence: Evidence::Keeps(network::vlan),
    },
    ContractCheck {
        id: "CHK-NIC-VLAN-NEG",
        obligation: "OB-NIC-VLAN",
        evidence: Evidence::Refuses(network::vlan, Wrong::TagsMeanNothing),
    },
    ContractCheck {
        id: "CHK-NIC-WAKE-POS",
        obligation: "OB-NIC-WAKE",
        evidence: Evidence::Keeps(network::wake),
    },
    ContractCheck {
        id: "CHK-NIC-WAKE-NEG",
        obligation: "OB-NIC-WAKE",
        evidence: Evidence::Refuses(network::wake, Wrong::LoadsItsFilterOnce),
    },
    ContractCheck {
        id: "CHK-NIC-PHY-MAP-POS",
        obligation: "OB-NIC-PHY-MAP",
        evidence: Evidence::Keeps(network::phy_map),
    },
    ContractCheck {
        id: "CHK-NIC-PHY-MAP-NEG",
        obligation: "OB-NIC-PHY-MAP",
        evidence: Evidence::Refuses(network::phy_map, Wrong::PhySwapped),
    },
    ContractCheck {
        id: "CHK-NIC-PHY-ID-POS",
        obligation: "OB-NIC-PHY-ID",
        evidence: Evidence::Keeps(network::phy_id),
    },
    ContractCheck {
        id: "CHK-NIC-PHY-ID-NEG",
        obligation: "OB-NIC-PHY-ID",
        evidence: Evidence::Refuses(network::phy_id, Wrong::AnotherMaker),
    },
    ContractCheck {
        id: "CHK-NIC-PHY-BASIC-POS",
        obligation: "OB-NIC-PHY-BASIC",
        evidence: Evidence::Keeps(network::phy_basic),
    },
    ContractCheck {
        id: "CHK-NIC-PHY-BASIC-NEG",
        obligation: "OB-NIC-PHY-BASIC",
        evidence: Evidence::Refuses(network::phy_basic, Wrong::LinkOutlivesPower),
    },
    ContractCheck {
        id: "CHK-NIC-PHY-EXT-POS",
        obligation: "OB-NIC-PHY-EXT",
        evidence: Evidence::Keeps(network::phy_ext),
    },
    ContractCheck {
        id: "CHK-NIC-PHY-EXT-NEG",
        obligation: "OB-NIC-PHY-EXT",
        evidence: Evidence::Refuses(network::phy_ext, Wrong::ForgetsItsMode),
    },
    ContractCheck {
        id: "CHK-NIC-TX-CMD-POS",
        obligation: "OB-NIC-TX-CMD",
        evidence: Evidence::Keeps(network::tx_cmd),
    },
    ContractCheck {
        id: "CHK-NIC-TX-CMD-NEG",
        obligation: "OB-NIC-TX-CMD",
        evidence: Evidence::Refuses(network::tx_cmd, Wrong::NoCompletion),
    },
    ContractCheck {
        id: "CHK-NIC-TX-STATUS-POS",
        obligation: "OB-NIC-TX-STATUS",
        evidence: Evidence::Keeps(network::tx_status),
    },
    ContractCheck {
        id: "CHK-NIC-TX-STATUS-NEG",
        obligation: "OB-NIC-TX-STATUS",
        evidence: Evidence::Refuses(network::tx_status, Wrong::LosesTheTag),
    },
    ContractCheck {
        id: "CHK-NIC-TX-FIFO-USAGE-POS",
        obligation: "OB-NIC-TX-FIFO-USAGE",
        evidence: Evidence::Keeps(network::tx_fifo_usage),
    },
    ContractCheck {
        id: "CHK-NIC-TX-FIFO-USAGE-NEG",
        obligation: "OB-NIC-TX-FIFO-USAGE",
        evidence: Evidence::Refuses(network::tx_fifo_usage, Wrong::StoresEveryCommand),
    },
    ContractCheck {
        id: "CHK-NIC-TX-ERRORS-POS",
        obligation: "OB-NIC-TX-ERRORS",
        evidence: Evidence::Keeps(network::tx_errors),
    },
    ContractCheck {
        id: "CHK-NIC-TX-ERRORS-NEG",
        obligation: "OB-NIC-TX-ERRORS",
        evidence: Evidence::Refuses(network::tx_errors, Wrong::HidesTxErrors),
    },
    ContractCheck {
        id: "CHK-NIC-RX-STATUS-POS",
        obligation: "OB-NIC-RX-STATUS",
        evidence: Evidence::Keeps(network::rx_status),
    },
    ContractCheck {
        id: "CHK-NIC-RX-STATUS-NEG",
        obligation: "OB-NIC-RX-STATUS",
        evidence: Evidence::Refuses(network::rx_status, Wrong::LengthWithoutCheck),
    },
    ContractCheck {
        id: "CHK-NIC-RX-ERRORS-POS",
        obligation: "OB-NIC-RX-ERRORS",
        evidence: Evidence::Keeps(network::rx_errors),
    },
    ContractCheck {
        id: "CHK-NIC-RX-ERRORS-NEG",
        obligation: "OB-NIC-RX-ERRORS",
        evidence: Evidence::Refuses(network::rx_errors, Wrong::HidesRxErrors),
    },
    ContractCheck {
        id: "CHK-NIC-RESETS-POS",
        obligation: "OB-NIC-RESETS",
        evidence: Evidence::Keeps(network::resets),
    },
    ContractCheck {
        id: "CHK-NIC-RESETS-NEG",
        obligation: "OB-NIC-RESETS",
        evidence: Evidence::Refuses(network::resets, Wrong::ForgetsTheKeptBits),
    },
    ContractCheck {
        id: "CHK-NIC-RESERVED-POS",
        obligation: "OB-NIC-RESERVED",
        evidence: Evidence::Keeps(network::reserved),
    },
    ContractCheck {
        id: "CHK-NIC-RESERVED-NEG",
        obligation: "OB-NIC-RESERVED",
        evidence: Evidence::Refuses(network::reserved, Wrong::KeepsReservedBits),
    },
    ContractCheck {
        id: "CHK-NIC-WIDTH-POS",
        obligation: "OB-NIC-WIDTH",
        evidence: Evidence::Keeps(network::width),
    },
    ContractCheck {
        id: "CHK-NIC-WIDTH-NEG",
        obligation: "OB-NIC-WIDTH",
        evidence: Evidence::Refuses(network::width, Wrong::AnswersAnyWidth),
    },
    ContractCheck {
        id: "CHK-NIC-LEVELS-POS",
        obligation: "OB-NIC-LEVELS",
        evidence: Evidence::Keeps(network::levels),
    },
    ContractCheck {
        id: "CHK-NIC-LEVELS-NEG",
        obligation: "OB-NIC-LEVELS",
        evidence: Evidence::Refuses(network::levels, Wrong::LevelIsAnEdge),
    },
    ContractCheck {
        id: "CHK-NIC-BAD-PACKET-POS",
        obligation: "OB-NIC-BAD-PACKET",
        evidence: Evidence::Keeps(network::bad_packet),
    },
    ContractCheck {
        id: "CHK-NIC-BAD-PACKET-NEG",
        obligation: "OB-NIC-BAD-PACKET",
        evidence: Evidence::Refuses(network::bad_packet, Wrong::SendsItAnyway),
    },
    ContractCheck {
        id: "CHK-NIC-EMPTY-READS-POS",
        obligation: "OB-NIC-EMPTY-READS",
        evidence: Evidence::Keeps(network::empty_reads),
    },
    ContractCheck {
        id: "CHK-NIC-EMPTY-READS-NEG",
        obligation: "OB-NIC-EMPTY-READS",
        evidence: Evidence::Refuses(network::empty_reads, Wrong::OnesWhenEmpty),
    },
    ContractCheck {
        id: "CHK-NIC-STRAP-RESETS-POS",
        obligation: "OB-NIC-STRAP-RESETS",
        evidence: Evidence::Keeps(network::strap_resets),
    },
    ContractCheck {
        id: "CHK-NIC-STRAP-RESETS-NEG",
        obligation: "OB-NIC-STRAP-RESETS",
        evidence: Evidence::Refuses(network::strap_resets, Wrong::StrappedTo16Bits),
    },
    ContractCheck {
        id: "CHK-NIC-TIME-SOURCES-POS",
        obligation: "OB-NIC-TIME-SOURCES",
        evidence: Evidence::Keeps(network::time_sources),
    },
    ContractCheck {
        id: "CHK-NIC-TIME-SOURCES-NEG",
        obligation: "OB-NIC-TIME-SOURCES",
        evidence: Evidence::Refuses(network::time_sources, Wrong::TimerCountsReads),
    },
    ContractCheck {
        id: "CHK-NIC-PHY-LINK-POS",
        obligation: "OB-NIC-PHY-LINK",
        evidence: Evidence::Keeps(network::phy_link),
    },
    ContractCheck {
        id: "CHK-NIC-PHY-LINK-NEG",
        obligation: "OB-NIC-PHY-LINK",
        evidence: Evidence::Refuses(network::phy_link, Wrong::LinkFlickers),
    },
    ContractCheck {
        id: "CHK-NIC-GPIO-PINS-POS",
        obligation: "OB-NIC-GPIO-PINS",
        evidence: Evidence::Keeps(network::gpio_pins),
    },
    ContractCheck {
        id: "CHK-NIC-GPIO-PINS-NEG",
        obligation: "OB-NIC-GPIO-PINS",
        evidence: Evidence::Refuses(network::gpio_pins, Wrong::PinsReadWhatWasWritten),
    },
];

#[test]
fn every_check_holds() {
    run(CHECKS);
}

/// The registry is the contract's list, in its order: every declared check of an obligation whose
/// requirement the dossier calls implemented, and no other.
#[test]
fn the_registry_is_what_the_contract_declares() {
    let contract = include_str!("../../../../profiles/lan9118-lab-v0/contract-obligations.sexp");
    let requirements = include_str!("../../../../profiles/lan9118-lab-v0/requirements.sexp");
    let partial: Vec<String> = requirements
        .split("(requirement (id \"REQ-D-")
        .skip(1)
        .filter(|record| record.contains("(implementation_status partial)"))
        .map(|record| format!("OB-{}", record.split('"').next().unwrap()))
        .collect();
    assert!(partial.is_empty(), "the model lacks {partial:?}");
    let mut wanted = declared(contract);
    assert_eq!(wanted.len(), 110);
    wanted.retain(|(obligation, _)| !partial.iter().any(|p| p == obligation));
    assert_eq!(wanted, realized(CHECKS));
}

//! Device models for Semulith's boards.
//!
//! A device here is what a guest sees through loads and stores, and nothing below that: no
//! wire timing, no pins. Each one is written from its unit's dossier under `profiles/`, and
//! judged by expected values that were derived from the datasheet before the model existed.
//!
//! What a datasheet leaves open is the board's decision, recorded in its `board.sexp`. A model
//! never settles such a point silently: the rule is named where it is applied.
//!
//! [`uart`] is the serial console of `netboard-lab-v0` and [`lan9118`] its network chip.
//! [`netboard`] is that board: its memory, its address map and its devices, as the processor
//! sees them. [`probe`] runs the board's firmware probes and says whose fault a failure is.
//! [`virtboard`] is the second board, `virtboard-lab-v0`: it has a clock. [`tl16c550c`] is its serial port,
//! [`clint`] its timer, and [`finisher`] the device by which a program ends its run. [`plic`] is an interrupt
//! controller, [`virtio_blk`] a disk and [`virtio_net`] a network card. [`computer`] is the third board,
//! `computer-lab-v0`: the second with those three. [`prci`] is the clock generator, [`gpio`] the pins, [`aon`] the always-on domain, [`pwm`] a modulator, [`spi`] a serial interface and [`otp`] the memory that is programmed once, all of the FE310-G002, and [`flash`] is a memory that hangs on such an interface. [`fe310`] is that chip, composed, and [`hifive1`] the board that carries both, `hifive1b-lab-v0`. [`carry`] takes the whole state of the last two out of them, and puts it back.
//! [`beside`] is a block that stands beside a board, and whose inside can be in another simulator.
//! [`hardware`] has what each board says of itself. [`rp2040_bus`] is what the devices of the RP2040 share, and
//! the modules `rp2040_…` are those devices. The RP2350 shares the bus, and its devices are `rp2350_…`.
#![forbid(unsafe_code)]

#[macro_use]
pub mod carry;
pub mod aon;
pub mod assembled;
pub mod atmega328p;
pub mod atmega328p_bus;
pub mod atmega328p_clock;
pub mod atmega328p_comparator;
pub mod atmega328p_converter;
pub mod atmega328p_eeprom;
pub mod atmega328p_exint;
pub mod atmega328p_flash;
pub mod atmega328p_port;
pub mod atmega328p_prescaler;
pub mod atmega328p_reset;
pub mod atmega328p_spi;
pub mod atmega328p_timer;
pub mod atmega328p_timer0;
pub mod atmega328p_timer1;
pub mod atmega328p_timer2;
pub mod atmega328p_twi;
pub mod atmega328p_usart;
pub mod beside;
mod bus;
pub mod clint;
pub mod clockboard;
pub mod computer;
#[cfg(test)]
mod contract;
#[cfg(test)]
mod expectations;
pub mod fe310;
pub mod finisher;
pub mod flash;
pub mod goldfish;
pub mod gpio;
pub mod hardware;
pub mod hifive1;
pub mod interface_chip;
#[cfg(test)]
mod laboratory;
pub mod lan9118;
pub mod light;
pub mod lsm303agr;
pub mod microbit;
pub mod netboard;
pub mod nrf52833;
pub mod nrf52833_acl;
pub mod nrf52833_clock;
pub mod nrf52833_egu;
pub mod nrf52833_ficr;
pub mod nrf52833_gpio;
pub mod nrf52833_gpiote;
pub mod nrf52833_mwu;
pub mod nrf52833_nvmc;
pub mod nrf52833_power;
pub mod nrf52833_ppi;
pub mod nrf52833_pwm;
pub mod nrf52833_radio;
pub mod nrf52833_rng;
pub mod nrf52833_rtc;
pub mod nrf52833_saadc;
pub mod nrf52833_spim;
pub mod nrf52833_temp;
pub mod nrf52833_timer;
pub mod nrf52833_twim;
pub mod nrf52833_uart;
pub mod nrf52833_uarte;
pub mod nrf52833_wdt;
pub mod nrf52_bus;
pub mod nrf52_dma;
pub mod nrf52_line;
pub mod oddboard;
pub mod otp;
pub mod pico;
pub mod pico2;
pub mod plic;
pub mod prci;
pub mod probe;
pub mod pwm;
mod ram;
pub mod registers;
pub mod rp2040;
pub mod rp2040_bus;
pub mod rp2040_busctrl;
pub mod rp2040_clocks;
pub mod rp2040_io;
pub mod rp2040_pads;
pub mod rp2040_pll;
pub mod rp2040_psm;
pub mod rp2040_resets;
pub mod rp2040_rosc;
pub mod rp2040_sio;
pub mod rp2040_ssi;
pub mod rp2040_sys;
pub mod rp2040_timer;
pub mod rp2040_uart;
pub mod rp2040_usb;
pub mod rp2040_vreg;
pub mod rp2040_watchdog;
pub mod rp2040_xip;
pub mod rp2040_xosc;
pub mod rp2350;
pub mod rp2350_bootram;
pub mod rp2350_clocks;
pub mod rp2350_io;
pub mod rp2350_pads;
pub mod rp2350_pll;
pub mod rp2350_psm;
pub mod rp2350_qmi;
pub mod rp2350_resets;
pub mod rp2350_rosc;
pub mod rp2350_sio;
pub mod rp2350_sys;
pub mod rp2350_ticks;
pub mod rp2350_timer;
pub mod rp2350_watchdog;
pub mod rp2350_xip;
pub mod rp2350_xosc;
pub mod serial_line;
pub mod spi;
pub mod tl16c550c;
pub mod two_wire;
pub mod uart;
pub mod uno;
pub mod usb_host;
pub mod virtboard;
pub mod virtio;
pub mod virtio_blk;
pub mod virtio_net;

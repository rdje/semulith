# One definition, one book

Each unit owns an mdBook under `docs/models/<unit-id>/`
(`decision_one-definition-one-book`): pinned materials, missing inputs,
modelling choices, reference limits and evidence verdicts. Registration makes
this work reviewable; it does not accept the model.

Registered units:

- **`rv64i-lab-v0`** (kind: processor) — `docs/models/rv64i-lab-v0/`. The scalar
  processor laboratory and its materials-to-model method.
- **`rv64gc-lab-v0`** (kind: processor) — `docs/models/rv64gc-lab-v0/`. The
  Linux-oriented profile, registered with its pinned materials and prospective
  evidence policy. Version 2 was accepted on 2026-12-23 at `ea249325`: it runs the arch-test
  suites that version 1's campaign had missed, and version 3 is open (version 1 accepted 2026-11-15 at `88a438c7`, after version 0 on
  2026-11-10). Registration itself establishes neither. Linux boots on the second and
  the third board, which have this processor, and no such run is recorded as evidence yet.
  Read its introduction, policy and generated gate separately.
- **`dsp56300-lab-v0`** (kind: processor) — `docs/models/dsp56300-lab-v0/`. The
  bounded EXPERIMENTAL DSP subset, compared against its pinned reference; the unit
  that extended the abstraction beyond scalar CPUs (`P3-BREADTH`).
- **`e31-lab-v0`** (kind: processor) — `docs/models/e31-lab-v0/`. SiFive's E31, the 32-bit processor of the
  FE310-G002 microcontroller, on the same engine as the 64-bit one (`MCU-FE310.1`).
- **`hazard3-lab-v0`** (kind: processor) — `docs/models/hazard3-lab-v0/`. The Hazard3, the RISC-V processor of the
  RP2350 on the Raspberry Pi Pico 2, on that engine too, with bit manipulation, lists of registers and an
  interrupt controller of its own (`MCU-RP2350.1`).
- **`cortex-m0plus-lab-v0`** (kind: processor) — `docs/models/cortex-m0plus-lab-v0/`. Arm's Cortex-M0+
  as it stands in the RP2040 microcontroller: Armv6-M, with an engine of its own (`MCU-RP2040.1`).
- **`cortex-m4-lab-v0`** (kind: processor) — `docs/models/cortex-m4-lab-v0/`. Arm's Cortex-M4
  with its floating-point unit, as it stands in the nRF52833 microcontroller: Armv7-M, with an engine of its own (`ARM-ALL.2`).
- **`avre-plus-lab-v0`** (kind: processor) — `docs/models/avre-plus-lab-v0/`. Microchip's AVR of 8 bits
  as it stands in the ATmega328P, the chip of the Arduino UNO: the core AVRe+, with an engine of its own (`MCU-AVR.1`).
- **`netboard-lab-v0`** (kind: board) — `docs/models/netboard-lab-v0/`.
  `rv64gc-lab-v0` composed with the first two devices below, pinning versions; timer
  devices and interrupt controllers are absent (`P5-BOARD`).
- **`sifive-uart-lab-v0`** (kind: device) — `docs/models/sifive-uart-lab-v0/`.
  The board's serial console and first device dossier.
- **`lan9118-lab-v0`** (kind: device) — `docs/models/lan9118-lab-v0/`. The wired
  NIC dossier, its three indexing levels and guest-readable time sources.
- **`virtboard-lab-v0`** (kind: board) — `docs/models/virtboard-lab-v0/`. The second
  board: `rv64gc-lab-v0` with the three devices below, a clock of its own, and a way for a
  program to say that it has finished (`P5-BOARD.15`).
- **`tl16c550c-lab-v0`** (kind: device) — `docs/models/tl16c550c-lab-v0/`. Its serial
  port, the 16550 that most drivers expect.
- **`sifive-clint-lab-v0`** (kind: device) — `docs/models/sifive-clint-lab-v0/`. Its
  clock, with the timer interrupt and the software interrupt.
- **`sifive-test-lab-v0`** (kind: device) — `docs/models/sifive-test-lab-v0/`. The device
  by which a program ends its run, described from QEMU's source.
- **`riscv-plic-lab-v0`** (kind: device) — `docs/models/riscv-plic-lab-v0/`. RISC-V's interrupt
  controller, which brings the interrupts of the devices to the harts. `computer-lab-v0` composes it.
- **`goldfish-rtc-lab-v0`** (kind: device) — `docs/models/goldfish-rtc-lab-v0/`. The goldfish
  real-time clock of QEMU's RISC-V machine: the date in nanoseconds, and an alarm. No board composes it yet.
- **`virtio-blk-lab-v0`** (kind: device) — `docs/models/virtio-blk-lab-v0/`. A disk: the block device of
  VIRTIO 1.2, for which Linux has a driver. `computer-lab-v0` composes it.
- **`sifive-prci-lab-v0`** (kind: device) — `docs/models/sifive-prci-lab-v0/`. The clock
  generator of the FE310-G002: two oscillators, a PLL and the choice between them. No board composes it yet.
- **`sifive-gpio-lab-v0`** (kind: device) — `docs/models/sifive-gpio-lab-v0/`. The 32
  pins of the FE310-G002, their interrupts and their second functions. No board composes it yet.
- **`sifive-aon-lab-v0`** (kind: device) — `docs/models/sifive-aon-lab-v0/`. The
  always-on domain of the FE310-G002: a slow clock, a watchdog, a real-time counter, backup registers and the unit for sleep. No board
  composes it yet.
- **`sifive-pwm-lab-v0`** (kind: device) — `docs/models/sifive-pwm-lab-v0/`. A
  pulse-width modulator of the FE310-G002: a counter, four comparators and four outputs. No board composes it yet.
- **`sifive-spi-lab-v0`** (kind: device) — `docs/models/sifive-spi-lab-v0/`. A
  serial interface of the FE310-G002: frames of up to 8 bits, and a window on a flash memory. No board composes it yet.
- **`sifive-otp-lab-v0`** (kind: device) — `docs/models/sifive-otp-lab-v0/`. The
  memory of the FE310-G002 that is programmed once, with its controller. No board composes it yet.
- **`spi-nor-lab-v0`** (kind: device) — `docs/models/spi-nor-lab-v0/`. A serial
  flash memory as it stands beside a microcontroller, after the data sheet of the W25Q128JV. The HiFive1 Rev B has one of this kind.
- **`rp2040-resets-lab-v0`** (kind: device) — `docs/models/rp2040-resets-lab-v0/`. The reset
  controller of the RP2040: 25 parts of the chip that a program lets go. No board composes it yet.
- **`rp2040-xosc-lab-v0`** (kind: device) — `docs/models/rp2040-xosc-lab-v0/`. The crystal
  oscillator of the RP2040, with its delay after a start. No board composes it yet.
- **`rp2040-rosc-lab-v0`** (kind: device) — `docs/models/rp2040-rosc-lab-v0/`. The ring
  oscillator of the RP2040, its first clock after a power-up. No board composes it yet.
- **`rp2040-pll-lab-v0`** (kind: device) — `docs/models/rp2040-pll-lab-v0/`. The PLL of
  the RP2040, of which the chip has two: 12 MHz become 125 or 48. No board composes it yet.
- **`rp2040-clocks-lab-v0`** (kind: device) — `docs/models/rp2040-clocks-lab-v0/`. The clock
  generators of the RP2040: ten clocks, the revival of the system clock, and a counter that measures. No board composes them yet.
- **`rp2040-sio-lab-v0`** (kind: device) — `docs/models/rp2040-sio-lab-v0/`. The block
  that both processors of the RP2040 reach in one cycle: the pins, 32 locks, two mailboxes, two dividers and four interpolators. No board composes it yet.
- **`rp2040-io-lab-v0`** (kind: device) — `docs/models/rp2040-io-lab-v0/`. The functions
  of the RP2040's pins: which device has a pin, what is changed on the way, and when a pin interrupts. No board composes them yet.
- **`rp2040-pads-lab-v0`** (kind: device) — `docs/models/rp2040-pads-lab-v0/`. The pads
  of the RP2040: outputs, inputs, pulls, and a mode that keeps a level. No board composes them yet.
- **`rp2040-timer-lab-v0`** (kind: device) — `docs/models/rp2040-timer-lab-v0/`. The timer
  of the RP2040: microseconds in 64 bits, two ways to read them, and four alarms. No board composes it yet.
- **`rp2040-watchdog-lab-v0`** (kind: device) — `docs/models/rp2040-watchdog-lab-v0/`. The watchdog
  of the RP2040: a reset unless a program comes back in time, and the tick that is the chip's microsecond. No board composes it yet.
- **`rp2040-uart-lab-v0`** (kind: device) — `docs/models/rp2040-uart-lab-v0/`. The serial port
  of the RP2040, Arm's PL011: characters on two wires, bit by bit, with a queue in each direction. No board composes it yet.
- **`rp2040-ssi-lab-v0`** (kind: device) — `docs/models/rp2040-ssi-lab-v0/`. The interface
  of the RP2040 to its flash memory: frames over one, two or four lines, by a program or by a read of the window. No board composes it yet.
- **`rp2040-xip-lab-v0`** (kind: device) — `docs/models/rp2040-xip-lab-v0/`. The cache of the
  RP2040's flash memory: four windows with and without it, its use as a memory, two counters, and a stream in the background. No board composes it yet.
- **`rp2350-resets-lab-v0`** (kind: device) — `docs/models/rp2350-resets-lab-v0/`. The reset
  controller of the RP2350: 29 parts of the chip that a program lets go. No board composes it yet.
- **`rp2350-ticks-lab-v0`** (kind: device) — `docs/models/rp2350-ticks-lab-v0/`. The tick
  generators of the RP2350: from the reference clock they make the time base of its timers. No board composes them yet.
- **`rp2350-xosc-lab-v0`** (kind: device) — `docs/models/rp2350-xosc-lab-v0/`. The crystal
  oscillator of the RP2350, with four ranges and a delay after a start. No board composes it yet.
- **`rp2350-pll-lab-v0`** (kind: device) — `docs/models/rp2350-pll-lab-v0/`. The PLL of
  the RP2350, of which the chip has two: 12 MHz become 150 or 48, and a lost lock interrupts. No board composes it yet.
- **`rp2350-clocks-lab-v0`** (kind: device) — `docs/models/rp2350-clocks-lab-v0/`. The clock
  generators of the RP2350: ten clocks, the revival of the system clock, and a counter that measures. No board composes them yet.
- **`rp2350-pads-lab-v0`** (kind: device) — `docs/models/rp2350-pads-lab-v0/`. The pads
  of the RP2350: outputs, inputs, pulls, a mode that keeps a level, and a latch in front of each pad. No board composes them yet.
- **`rp2350-io-lab-v0`** (kind: device) — `docs/models/rp2350-io-lab-v0/`. The functions
  of the RP2350's pins: which device has a pin, what is changed on the way, and when a pin interrupts. No board composes them yet.
- **`rp2350-sio-lab-v0`** (kind: device) — `docs/models/rp2350-sio-lab-v0/`. The block
  that both processors of the RP2350 reach in one cycle: the pins, locks, mailboxes, bells, the RISC-V timer and four interpolators, for a secure side and another. No board composes it yet.
- **`rp2350-timer-lab-v0`** (kind: device) — `docs/models/rp2350-timer-lab-v0/`. A timer
  of the RP2350, of which the chip has two: 64 bits that count microseconds or cycles, four alarms, and a lock. No board composes it yet.
- **`rp2350-watchdog-lab-v0`** (kind: device) — `docs/models/rp2350-watchdog-lab-v0/`. The watchdog
  of the RP2350: a reset of the chip, or of parts of it, unless a program comes back in time. No board composes it yet.
- **`rp2350-bootram-lab-v0`** (kind: device) — `docs/models/rp2350-bootram-lab-v0/`. The boot RAM
  of the RP2350: 1024 bytes for the program in the ROM, and the locks with which programs share what it uses. No board composes it yet.
- **`rp2350-psm-lab-v0`** (kind: device) — `docs/models/rp2350-psm-lab-v0/`. The power-on state machine
  of the RP2350: the order in which 25 parts of the chip come out of reset, and which of them the watchdog restarts. No board composes it yet.
- **`rp2350-rosc-lab-v0`** (kind: device) — `docs/models/rp2350-rosc-lab-v0/`. The ring
  oscillator of the RP2350, its first clock after a power-up. No board composes it yet.
- **`rp2350-qmi-lab-v0`** (kind: device) — `docs/models/rp2350-qmi-lab-v0/`. The flash interface
  of the RP2350: a read or a write of a window becomes a transfer over one, two or four lines, and a program can send commands of its own. No board composes it yet.
- **`rp2350-xip-lab-v0`** (kind: device) — `docs/models/rp2350-xip-lab-v0/`. The cache of the
  RP2350's external memories: windows with and without it, lines that hold what was written, pinned lines as a memory, and a stream in the background. No board composes it yet.
- **`rp2350-sys-lab-v0`** (kind: device) — `docs/models/rp2350-sys-lab-v0/`. The identity and the settings
  of the RP2350: which chip and which package this is, and switches for pins, the debug port, memories and the power manager. No board composes it yet.
- **`rp2040-psm-lab-v0`** (kind: device) — `docs/models/rp2040-psm-lab-v0/`. The power-on state machine
  of the RP2040: the order in which 17 parts of the chip come out of reset, and which of them the watchdog restarts. No board composes it yet.
- **`rp2040-vreg-lab-v0`** (kind: device) — `docs/models/rp2040-vreg-lab-v0/`. The supply of the core and the
  reset of the RP2040: a regulator, a detection of brown-outs, and the three causes of a reset. No board composes it yet.
- **`rp2040-sys-lab-v0`** (kind: device) — `docs/models/rp2040-sys-lab-v0/`. The identity and the settings
  of the RP2040: which chip this is, which interrupts cannot be masked, and switches for pins, debug ports and memories. No board composes it yet.
- **`rp2040-busctrl-lab-v0`** (kind: device) — `docs/models/rp2040-busctrl-lab-v0/`. The arbiters of the RP2040's bus:
  priorities and turns of four masters at ten ports, and four counters that measure it. No board composes them yet.
- **`rp2040-usb-lab-v0`** (kind: device) — `docs/models/rp2040-usb-lab-v0/`. The USB controller
  of the RP2040, as a device: what it answers to each packet of a host, with a memory that it shares with the program. No board composes it yet.
- **`atmega328p-flash-lab-v0`** (kind: device) — `docs/models/atmega328p-flash-lab-v0/`. The program memory of the ATmega328P: 32 kibibytes
  that a boot loader can erase and write page by page, with fuses and lock bits. No board composes it yet.
- **`atmega328p-converter-lab-v0`** (kind: device) — `docs/models/atmega328p-converter-lab-v0/`. The analog-to-digital converter of the ATmega328P: a
  voltage at one of eight pins becomes a number of ten bits, on demand or at the pace of a timer. No board composes it yet.
- **`atmega328p-comparator-lab-v0`** (kind: device) — `docs/models/atmega328p-comparator-lab-v0/`. The analog comparator of the ATmega328P: which of two
  voltages is the higher one, with an interrupt when that changes. No board composes it yet.
- **`atmega328p-twi-lab-v0`** (kind: device) — `docs/models/atmega328p-twi-lab-v0/`. The two-wire serial interface (I2C) of the ATmega328P:
  a bus with many chips and several masters, wire by wire. No board composes it yet.
- **`atmega328p-spi-lab-v0`** (kind: device) — `docs/models/atmega328p-spi-lab-v0/`. The SPI port of the ATmega328P, the fast link to
  memory cards, displays and sensors, as a master and as a slave. No board composes it yet.
- **`atmega328p-eeprom-lab-v0`** (kind: device) — `docs/models/atmega328p-eeprom-lab-v0/`. The EEPROM of the ATmega328P: 1024 bytes that stay
  without a supply, with the sequence that writes one, and three registers for general use. No board composes it yet.
- **`atmega328p-reset-lab-v0`** (kind: device) — `docs/models/atmega328p-reset-lab-v0/`. What resets the ATmega328P: the supply, the pin and
  the watchdog, each with its flag, and the watchdog with its interrupt. No board composes it yet.
- **`atmega328p-clock-lab-v0`** (kind: device) — `docs/models/atmega328p-clock-lab-v0/`. The clock of the ATmega328P with its sources and
  its division, the six ways to sleep and to wake up, and the modules that a program shuts. No board composes it yet.
- **`atmega328p-usart-lab-v0`** (kind: device) — `docs/models/atmega328p-usart-lab-v0/`. The serial port of the ATmega328P: characters of 5 to 9 bits with parity
  and errors, a receiver that votes over its samples, a common clock, and a master for an SPI bus. No board composes it yet.
- **`atmega328p-timer2-lab-v0`** (kind: device) — `docs/models/atmega328p-timer2-lab-v0/`. Timer 2 of the ATmega328P: the counter of timer 0
  with a prescaler of its own, which can run on a watch crystal and wake the chip from its sleep. No board composes it yet.
- **`atmega328p-timer1-lab-v0`** (kind: device) — `docs/models/atmega328p-timer1-lab-v0/`. Timer 1 of the ATmega328P: a counter of sixteen
  bits with fifteen modes, two outputs for pulses, an input that captures the count, and four interrupts. No board composes it yet.
- **`atmega328p-timer0-lab-v0`** (kind: device) — `docs/models/atmega328p-timer0-lab-v0/`. Timer 0 of the ATmega328P: a counter of eight
  bits with six modes, two outputs for pulses and three interrupts. No board composes it yet.
- **`atmega328p-prescaler-lab-v0`** (kind: device) — `docs/models/atmega328p-prescaler-lab-v0/`. The prescaler of timers 0 and 1 of the
  ATmega328P, and the pins that can clock them from outside. No board composes it yet.
- **`atmega328p-exint-lab-v0`** (kind: device) — `docs/models/atmega328p-exint-lab-v0/`. The external interrupts of the ATmega328P: two
  lines with an edge or a level, and 23 pins that interrupt when they change. No board composes it yet.
- **`atmega328p-port-lab-v0`** (kind: device) — `docs/models/atmega328p-port-lab-v0/`. A port of the ATmega328P: up to eight
  pins that a program drives and reads, and that the devices of the chip share. No board composes it yet.
- **`nrf52833-egu-lab-v0`** (kind: device) — `docs/models/nrf52833-egu-lab-v0/`. An event generator
  of the nRF52833, the chip of the micro:bit: sixteen tasks that make an event each. No board composes it yet.
- **`nrf52833-timer-lab-v0`** (kind: device) — `docs/models/nrf52833-timer-lab-v0/`. A timer
  of the nRF52833, the chip of the micro:bit: a counter with up to six registers that take its value or wait for it. No board composes it yet.
- **`nrf52833-ppi-lab-v0`** (kind: device) — `docs/models/nrf52833-ppi-lab-v0/`. The interconnect
  of the nRF52833, the chip of the micro:bit: 32 channels that start a task when an event happens. No board composes it yet.
- **`nrf52833-gpio-lab-v0`** (kind: device) — `docs/models/nrf52833-gpio-lab-v0/`. The pins
  of the nRF52833, the chip of the micro:bit: ports of 32 and of 10 pins that a program drives, reads and waits for. No board composes it yet.
- **`nrf52833-gpiote-lab-v0`** (kind: device) — `docs/models/nrf52833-gpiote-lab-v0/`. The tasks and events of pins
  of the nRF52833, the chip of the micro:bit: eight channels that make an event of an edge, or change a pin by a task. No board composes it yet.
- **`nrf52833-rtc-lab-v0`** (kind: device) — `docs/models/nrf52833-rtc-lab-v0/`. A real-time counter
  of the nRF52833, the chip of the micro:bit: 24 bits that go on with the slow clock, also while the processor sleeps. No board composes it yet.
- **`nrf52833-wdt-lab-v0`** (kind: device) — `docs/models/nrf52833-wdt-lab-v0/`. The watchdog
  of the nRF52833, the chip of the micro:bit: it resets the chip unless a program asks for more time. No board composes it yet.
- **`nrf52833-rng-lab-v0`** (kind: device) — `docs/models/nrf52833-rng-lab-v0/`. The random number
  generator of the nRF52833, the chip of the micro:bit. Its numbers come from a seed, so a run can be repeated. No board composes it yet.
- **`nrf52833-temp-lab-v0`** (kind: device) — `docs/models/nrf52833-temp-lab-v0/`. The temperature
  sensor of the nRF52833, the chip of the micro:bit: one measurement for each start. No board composes it yet.
- **`nrf52833-power-lab-v0`** (kind: device) — `docs/models/nrf52833-power-lab-v0/`. The power control of
  the nRF52833, the chip of the micro:bit: its supply, its memory in sections, and why it was reset. No board composes it yet.
- **`nrf52833-clock-lab-v0`** (kind: device) — `docs/models/nrf52833-clock-lab-v0/`. The clock control of
  the nRF52833, the chip of the micro:bit: its crystals, its slow clock, and the calibration. No board composes it yet.
- **`nrf52833-nvmc-lab-v0`** (kind: device) — `docs/models/nrf52833-nvmc-lab-v0/`. The flash of
  the nRF52833, the chip of the micro:bit, and what writes and erases it. No board composes it yet.
- **`nrf52833-uarte-lab-v0`** (kind: device) — `docs/models/nrf52833-uarte-lab-v0/`. A serial port
  of the nRF52833, the chip of the micro:bit, that works on the memory by itself. No board composes it yet.
- **`nrf52833-acl-lab-v0`** (kind: device) — `docs/models/nrf52833-acl-lab-v0/`. The access control
  lists of the nRF52833, the chip of the micro:bit: eight regions of its flash that can be protected until the next reset. No board composes them yet.
- **`nrf52833-ficr-lab-v0`** (kind: device) — `docs/models/nrf52833-ficr-lab-v0/`. The factory
  registers of the nRF52833, the chip of the micro:bit: its name, its number, its sizes and its address for the radio. No board composes them yet.
- **`nrf52833-uart-lab-v0`** (kind: device) — `docs/models/nrf52833-uart-lab-v0/`. The older serial port
  of the nRF52833, the chip of the micro:bit, whose bytes go through a register one at a time. No board composes it yet.
- **`nrf52833-twim-lab-v0`** (kind: device) — `docs/models/nrf52833-twim-lab-v0/`. The two-wire master
  of the nRF52833, the chip of the micro:bit, which talks to sensors on an I2C bus. No board composes it yet.
- **`nrf52833-mwu-lab-v0`** (kind: device) — `docs/models/nrf52833-mwu-lab-v0/`. The memory watch
  unit of the nRF52833, the chip of the micro:bit: events when the processor touches a watched address. The chip has it.
- **`nrf52833-saadc-lab-v0`** (kind: device) — `docs/models/nrf52833-saadc-lab-v0/`. The analog-to-digital
  converter of the nRF52833, the chip of the micro:bit: voltages at eight pins become numbers in the memory. The chip has it.
- **`nrf52833-pwm-lab-v0`** (kind: device) — `docs/models/nrf52833-pwm-lab-v0/`. A pulse unit of the
  nRF52833, the chip of the micro:bit: four pins that are high for a part of each period, from values in the memory. The chip has four.
- **`nrf52833-spim-lab-v0`** (kind: device) — `docs/models/nrf52833-spim-lab-v0/`. An SPI master of the
  nRF52833, the chip of the micro:bit: bytes to another device and from it at once, from the memory and into it. The chip has four.
- **`nrf52833-radio-lab-v0`** (kind: device) — `docs/models/nrf52833-radio-lab-v0/`. The radio of the
  nRF52833, the chip of the micro:bit: packets on 2.4 GHz, in the ways of Nordic and of Bluetooth Low Energy, with their addresses, whitening and CRC.
- **`lsm303agr-lab-v0`** (kind: device) — `docs/models/lsm303agr-lab-v0/`. A sensor for
  acceleration and for the magnetic field, which the micro:bit V2 has on two wires. No board composes it yet.
- **`virtio-net-lab-v0`** (kind: device) — `docs/models/virtio-net-lab-v0/`. A network card: the network
  device of VIRTIO 1.2, for which Linux has a driver. `computer-lab-v0` composes it.
- **`computer-lab-v0`** (kind: board) — `docs/models/computer-lab-v0/`. The third board: the second one with
  that interrupt controller, that disk and that network card, so a program can sleep until a device calls
  it, keep its files when the power goes (`P7-COMPUTER.2`), and talk to another machine (`P7-COMPUTER.4`).
- **`oddboard-lab-v0`** (kind: board) — `docs/models/oddboard-lab-v0/`. A board without a model of its own, put
  together from its description, and unlike QEMU's `virt` machine on purpose: a test for software that has
  only run there (`BOARD-COMPOSE.3`).
- **`clockboard-lab-v0`** (kind: board) — `docs/models/clockboard-lab-v0/`. Another board that is only a description, with the
  addresses of QEMU's `virt` machine and its real-time clock: for software that reads the date or sets an
  alarm (`BOARD-COMPOSE.7`).

The device/board books adapt the arc: devices have no instruction encodings or
pinned CPU reference models. Their materials fragments state those limits.

## Build and browse the collection

From the repository root, build one book with
`mdbook build docs/models/rv64gc-lab-v0`, or the complete collection with:

```sh
make book
python3 -m http.server --bind 127.0.0.1 --directory docs 8000
```

Open `http://127.0.0.1:8000/book/book/`; a model starts at, for example,
`http://127.0.0.1:8000/models/rv64gc-lab-v0/book/`. Stop the server with Ctrl-C.
Cross-unit links require the shared `docs` root and built destinations.
Each `book.toml` names its path under that root in `site-url`, so on a static host that answers an unknown path with a book's `404.html`, the page finds its assets. Serving the collection under a further prefix means changing those lines: `python3 -B scripts/serve_book_404.py docs` checks every one, and UNIT-BOOKS holds each to its own path.
Sibling rewrites preserve queries, fragments and sources.

```sh
python3 scripts/qualify_book_navigation.py --working-code --require-clean --output target/nav-verified
python3 scripts/qualify_book_toc.py --require-clean --output target/toc-verified
```

Use fresh paths. D77 depth 1200 refuses 2; immutable navigation replay retains 16/1.
Chapter TOCs match SUMMARY hierarchy/labels; page headings/search/resources remain open.

## What the gate establishes

`UNIT-BOOKS` (`scripts/check_unit_books.sh`) reads `materials/units.sexp` through
the shared mapper, checks catalogue IDs/kinds and missing/orphan books, then
builds every book in a fresh `target/` bundle. It checks rendered local hyperlink
paths and HTML fragments, including print. Old output cannot pass; the bundle is
removed. Registered source paths must be relative, on the project volume,
outside symlinks and nested Git repositories.

For example, removing the RV64GC catalogue entry reports
`MODEL-CATALOGUE missing rv64gc-lab-v0`; a link to an absent local page reports
`BOOK-LINK missing-path`. Missing fragments fail separately. Remote availability,
unsupported link syntax and the semantic truth of prose are not established by
this offline check. mdBook can render a missing SUMMARY chapter as a draft: a
successful build alone does not prove chapter completeness or CPU acceptance.

The pre-registration overview and completed partition receipts are preserved in
ordinary history part 14; the task-history chapter gives its reading command.

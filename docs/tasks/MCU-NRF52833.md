# MCU-NRF52833: the microcontroller nRF52833, and the micro:bit V2

## Metadata

- Tree ID: `MCU-NRF52833`
- Status: `active`
- Roadmap lane: `ROADMAP.md`'s north star: model widely, microcontrollers among it
- Gate: none of its own yet
- Depends on: the Cortex-M4 (`ARM-ALL.2`), the rules for boards (`BOARD-COMPOSE`), the shape of a chip as `MCU-FE310.3` built it
- Unlocks: a chip whose devices start each other without the processor; the other chips of the same maker, which share most of its devices
- Created: `2026-12-30`
- Owner: repo-local workflow

## Goal

The user's word of `2026-12-25`: as many processors, microcontrollers and boards as possible
([`decision_models-and-boards-before-the-console.md`](../decisions/decision_models-and-boards-before-the-console.md)).

The micro:bit V2 is the board with which many children begin. It has 25 lights, two buttons, a loudspeaker, a microphone, sensors for movement and
direction, and a radio. Its microcontroller, Nordic's nRF52833, has a Cortex-M4 with a floating-point unit, 512 KiB of flash memory and 128 KiB of
RAM. The product specification has 620 pages and is public, and so is the maker's description of all registers for tools.

All devices of this chip follow one scheme. A program starts a task by a register, and the device says with an event that something has happened. An
event can start a task of another device by itself, through an interconnect.

## Non-Goals

- What a radio signal does on its way. Packets go from one simulated board to another.
- The side of the board's second microcontroller that speaks USB. A terminal, the command's file and `--save-data` stand in its place.
- Analogue behaviour, power consumption, and the debug port.

## Acceptance Criteria

- Each device of the chip has a dossier, a book and a model, with every rule checked in both directions.
- The place, the reset value and the access of every register agree with the product specification and with the maker's description for tools.
- A program that was built for the micro:bit, not for this project, runs on the modelled board.

## Task Tree

- ID: `MCU-NRF52833.1` — **the processor of this chip**
  Status: `pending`
  Goal: the Cortex-M4 as this chip has it: priorities of three bits, 48 interrupts, the floating-point unit, no addresses for single bits.
  Acceptance: the engine and the unit of `ARM-ALL.2` with these settings, and a comparison with a second model that uses them too.

- ID: `MCU-NRF52833.2` — **the devices**
  Status: `active` (`2026-12-30`)
  Goal: every device of the chip, one slice each, from the product specification.
  Acceptance: a dossier, a book and a model for each, every rule checked in both directions, each table of registers compared with both sources.
  Slices: a, what all devices share, and the event generator; b the timer; c the interconnect; then the pins and their events, clock and power, the
  real-time counter, the watchdog, random numbers, temperature, the flash memory with its two pages of settings, the serial ports, the two-wire and
  the SPI interfaces, the converter, the generators for pulses, the comparators, the decoder for a wheel, sound in and out, the three devices for
  secret messages, the near-field tag, USB, and the radio.
  Slice a (`2026-12-30`, `SEMULITH-NR-0001`; evidence target/nrf/devices/egu): **`nrf52833-egu-lab-v0`**, the event generator, dossier, book and model
  (`crates/semulith-board/src/nrf52833_egu.rs`). 17 rules, of which the product specification leaves 7 open for a board, and 6 expected steps that were derived by hand from it.
  Choices worth naming. The rules of tasks, events, shortcuts and interrupts are written once, in `nrf52_bus`, with their examinations and fifteen wrong devices. Each device of the chip runs all
  of them with its own signals ([decision](../decisions/decision_nrf52-devices-share-one-scheme.md)).
  The names, places, reset values and shortcuts of every register are compared with the maker's description for tools and with the overview in the product specification, by a program.
  A change of a line gets a copy of its function, and one test program holds the copies of some hundred changes. This makes a run over a device a matter of minutes. The new way
  gave the same result as one compilation for each change for all of 186 changes.
  Slice b (`2026-12-30`, `SEMULITH-NR-0002`; evidence target/nrf/devices/timer): **`nrf52833-timer-lab-v0`**, the timer, dossier, book and model
  (`crates/semulith-board/src/nrf52833_timer.rs`). 37 rules, of which the product specification leaves 13 open for a board, and 10 expected steps that were derived by hand from it.
  Choices worth naming. The chip has five timers of two kinds: three with four registers for compares and two with six. The maker's description for tools gives six to all of them, and the product
  specification four to the first three. The model follows the specification, and one test holds both kinds.
  Tasks that come in the same period of the clock are taken together, and a stop wins over a start, as the specification says of the shortcuts.
  Slice c (`2026-12-30`, `SEMULITH-NR-0003`; evidence target/nrf/devices/ppi): **`nrf52833-ppi-lab-v0`**, the interconnect, dossier, book and model
  (`crates/semulith-board/src/nrf52833_ppi.rs`). 21 rules, of which the product specification leaves 6 open for a board, and 7 expected steps that were derived by hand from it.
  Choices worth naming. The interconnect does not know the devices. It is told the address of an event, and answers one period of the clock later which channels start and which addresses of tasks
  they have; the chip will find the devices behind them.
  Twelve channels have an event and a task for good. Their addresses were typed from Table 65 and compared with the addresses of the devices in the maker's description for tools.
  Slice d (`2026-12-30`, `SEMULITH-NR-0004`; evidence target/nrf/devices/gpio): **`nrf52833-gpio-lab-v0`**, the pins, dossier, book and model
  (`crates/semulith-board/src/nrf52833_gpio.rs`). 25 rules, of which the product specification leaves 7 open for a board, and 8 expected steps that were derived by hand from it.
  Choices worth naming. A port says what each pin does to its wire: it drives it low or high, pulls it, or leaves it alone. Four of the eight strengths leave the wire alone for one of the two
  levels, which is how several devices share a line. The other differences of strength show on no wire of a simulated board.
  A device that takes a pin says which of direction, level and input buffer it decides, and the port gives the rest from its registers.
  Slice e (`2026-12-30`, `SEMULITH-NR-0005`; evidence target/nrf/devices/gpiote): **`nrf52833-gpiote-lab-v0`**, the events of pins, dossier, book and model
  (`crates/semulith-board/src/nrf52833_gpiote.rs`). 34 rules, of which the product specification leaves 15 open for a board, and 12 expected steps that were derived by hand from it.
  Choices worth naming. If several tasks of one channel come in the same period, the order OUT, CLR, SET decides, as Table 44 has it. The model waits for the end of the period, so the order in which
  a program or the interconnect starts them does not matter.
  Two channels on the same pin are forbidden, and the lowest one counts in the model. What the pin does then is open for a board.
  Slice f (`2026-12-30`, `SEMULITH-NR-0006`; evidence target/nrf/devices/rtc): **`nrf52833-rtc-lab-v0`**, the real-time counter, dossier, book and model
  (`crates/semulith-board/src/nrf52833_rtc.rs`). 38 rules, of which the product specification leaves 12 open for a board, and 10 expected steps that were derived by hand from it.
  Choices worth naming. The product specification draws a task that waits for a falling and then a rising edge of the slow clock. The model is told of both edges and does the same, so the delay of half
  a period to one and a half comes out by itself.
  A value for a compare that is only one step ahead may be missed on the chip. In the model it always is, so a program that relies on it fails at once and not once in a week.
  The text and Figure 124 do not agree about the first step after a start. The point is open for a board, and the model follows the text.
  Slice g (`2026-12-30`, `SEMULITH-NR-0007`; evidence target/nrf/devices/wdt): **`nrf52833-wdt-lab-v0`**, the watchdog, dossier, book and model
  (`crates/semulith-board/src/nrf52833_wdt.rs`). 39 rules, of which the product specification leaves 14 open for a board, and 8 expected steps that were derived by hand from it.
  Choices worth naming. Without an enabled register for requests the model never reloads the counter. The other reading, that every request is then enough, would let a wrong setting pass without a sign.
  The two steps between the event and the reset go on during a pause, because the product specification says that nothing prevents the reset any more.
  A request before the start is forgotten.
  Slice h (`2026-12-30`, `SEMULITH-NR-0008`; evidence target/nrf/devices/rng): **`nrf52833-rng-lab-v0`**, the random number generator, dossier, book and model
  (`crates/semulith-board/src/nrf52833_rng.rs`). 29 rules, of which the product specification leaves 13 open for a board, and 9 expected steps that were derived by hand from it.
  Choices worth naming. The chip makes its numbers from thermal noise. The model makes them from a seed that the board gives, so a run can be repeated. The book says in its first paragraph that a key made
  from them is no secret. A reset does not begin the sequence again, because the chip does not repeat its numbers after a reset either.
  Every number takes the typical time. On the chip the time varies.
  Slice i (`2026-12-30`, `SEMULITH-NR-0009`; evidence target/nrf/devices/temp): **`nrf52833-temp-lab-v0`**, the temperature sensor, dossier, book and model
  (`crates/semulith-board/src/nrf52833_temp.rs`). 29 rules, of which the product specification leaves 14 open for a board, and 5 expected steps that were derived by hand from it.
  Choices worth naming. Seventeen registers describe a curve of six straight parts, but the product specification does not say how a result is computed with them. The model keeps what is written there and
  leaves its results alone; the point is open for a board.
  The board says how warm the chip is. The model has no error of its own, although a real chip may be wrong by 5 °C.
  Slice j (`2026-12-30`, `SEMULITH-NR-0010`; evidence target/nrf/devices/power): **`nrf52833-power-lab-v0`**, the power control, dossier, book and model
  (`crates/semulith-board/src/nrf52833_power.rs`). 54 rules, of which the product specification leaves 19 open for a board, and 19 expected steps that were derived by hand from it.
  The table of what each reset reaches (§5.3.6.8) is data of this model, because the pins, the watchdog and the parts for a debugger have to ask it.
  Two statements of the product specification contradict each other: RAMSTATUS has 0 as its value after a reset, and by its description it shows sections that are on then. The model follows the description.
  A third one differs from the register description for tools: POWERSET and POWERCLR can be read, says the text. A USB supply that is there after a reset makes no event, so a program that relies on one shows its mistake here.
  Slice k (`2026-12-30`, `SEMULITH-NR-0011`; evidence target/nrf/devices/clock): **`nrf52833-clock-lab-v0`**, the clock control, dossier, book and model
  (`crates/semulith-board/src/nrf52833_clock.rs`). 61 rules, of which the product specification leaves 30 open for a board, and 18 expected steps that were derived by hand from it.
  A period of the slow clock is 488.28125 cycles of the devices' clock. The model counts sixty-fourths of a cycle, so that nothing is ever rounded.
  Thirty points are open, more than for any other device of the chip so far: the product specification forbids much and seldom says what happens then.
  The watchdog's clock is one of them: a program's reset spares the watchdog, and nothing is said about the oscillator that it needs. In the model it goes on.
  Slice l (`2026-12-30`, `SEMULITH-NR-0012`; evidence target/nrf/devices/nvmc): **`nrf52833-nvmc-lab-v0`**, the flash controller, dossier, book and model
  (`crates/semulith-board/src/nrf52833_nvmc.rs`). 49 rules, of which the product specification leaves 24 open for a board, and 14 expected steps that were derived by hand from it.
  The block owns the memory as well as its controller: 128 pages of 4 KiB, and the settings of the user behind them. A store to the flash is a command that takes 42.5 microseconds.
  The model always takes the greatest time that the product specification names. A program that polls READY works with every time, and one that does not is found out.
  The size and the shape of the cache are not in the product specification. The model's choice is 128 lines of 16 bytes, and only the two counters show it.
  Slice m (`2026-12-30`, `SEMULITH-NR-0013`; evidence target/nrf/devices/uarte): **`nrf52833-uarte-lab-v0`**, the serial port, dossier, book and model
  (`crates/semulith-board/src/nrf52833_uarte.rs`). 72 rules, of which the product specification leaves 35 open for a board, and 20 expected steps that were derived by hand from it.
  This is the chip's first block that reads and writes the memory by itself. What such blocks share, a buffer with its address, its size and the number of bytes moved, stands in `nrf52_dma.rs`, and the next ones use it. How a byte stands on a line stands in `nrf52_line.rs`: the older port at the same address does it in the same way.
  The product specification does not say when a byte of a buffer is read. The model reads the first one when the start begins, and every other one when its first bit goes on the line, so a program that changes the buffer too early is found out.
  The first one had to be read that early. The runtime of MicroPython for the micro:bit sends single characters from its stack and goes on at once. On the chip as a whole, tried before this step landed, such a character stayed in its place for 11 cycles, and a start takes 16. The board shows these characters, so its chip reads them in time.
  The older port without a buffer has the same address and is a unit of its own.
  With this unit, the 74th, `profiles/` crosses its bound. The new one is for 128 units ([decision](../decisions/decision_profiles-family-bounded-for-128-units.md)).
  Slice n (`2026-12-30`, `SEMULITH-NR-0014`; evidence target/nrf/devices/acl): **`nrf52833-acl-lab-v0`**, the access lists, dossier, book and model
  (`crates/semulith-board/src/nrf52833_acl.rs`). 29 rules, of which the product specification leaves 11 open for a board, and 8 expected steps that were derived by hand from it.
  The lists stand in the same 4 KiB as the controller of the flash, so the chip has to join the two at one place. The model is asked before each access to the flash, and says what comes in its place if it is not allowed.
  A region without a written address protects nothing, although its register reads 0 like the address of the first page. The state of the unit therefore has one bit more than its registers show.
  Slice o (`2026-12-30`, `SEMULITH-NR-0015`; evidence target/nrf/devices/ficr): **`nrf52833-ficr-lab-v0`**, the factory registers, dossier, book and model
  (`crates/semulith-board/src/nrf52833_ficr.rs`). 21 rules, of which the product specification leaves 6 open for a board, and 3 expected steps that were derived by hand from it.
  What belongs to one chip alone, its number above all, comes from the one who builds the chip. The sizes and the name of the part come from the product specification.
  The product specification prints the names of some registers one line too low in its overview. The offsets in the sections of the registers and the maker's description for tools agree with each other, and the dossier follows them.
  Slice p (`2026-12-30`, `SEMULITH-NR-0016`; evidence target/nrf/devices/uart): **`nrf52833-uart-lab-v0`**, the older serial port, dossier, book and model
  (`crates/semulith-board/src/nrf52833_uart.rs`). 73 rules, of which the product specification leaves 41 open for a board, and 21 expected steps that were derived by hand from it.
  Nordic calls this port deprecated, and still the first programs from outside that ran on the model of the micro:bit print through it: the system Zephyr uses it for its console. They showed that the newer port alone is not enough.
  How a byte stands on the line, and how a receiver finds it there, is the same in both ports and stands in `nrf52_line.rs` once.
  The next byte comes to its register with the read of the one before it, and so does its event. A program that clears the event after the read, and not before it as the document says, misses a byte in the model.
  Slice q (`2026-12-30`, `SEMULITH-NR-0017`; evidence target/nrf/devices/twim): **`nrf52833-twim-lab-v0`**, the two-wire master, dossier, book and model
  (`crates/semulith-board/src/nrf52833_twim.rs`). 76 rules, of which the product specification leaves 47 open for a board, and 31 expected steps that were derived by hand from it.
  The master stands on two wires that others share: it makes a line 0 or lets it go, and it looks at what the line does. So a device that holds SCL back delays it, and one that gives no answer ends the transfer with an error.
  The tests put a second device on the wires that writes a diary of what it saw: the START, each byte with its answer, the STOP. The checks of the contract compare such diaries.
  `nrf52_dma.rs` has the lists of buffers now: with LIST on, the next buffer begins where the last one ended.
  Slice r (`2026-12-31`, `SEMULITH-NR-0021`; evidence target/nrf/devices/mwu): **`nrf52833-mwu-lab-v0`**, the memory watch unit, dossier, book and model
  (`crates/semulith-board/src/nrf52833_mwu.rs`). 38 rules, of which the product specification leaves 11 open for a board, and 10 expected steps that were derived by hand from it.
  The chip has the unit at once. Its processor gets a second line, the interrupt that no program can mask. The chip tells the unit of each access before it is made, whatever becomes of it.
  A program that jumps to where it is counts as at rest, unless the instruction itself is watched: then each time makes an event.
  Why now: the original MicroPython of the micro:bit V2 has Nordic's library for the radio, which watches its own memory with this unit, and stopped here. It stops at the converter now.
  Slice s (`2026-12-31`, `SEMULITH-NR-0022`; evidence target/nrf/devices/saadc): **`nrf52833-saadc-lab-v0`**, the analog-to-digital converter, dossier, book and model
  (`crates/semulith-board/src/nrf52833_saadc.rs`). 72 rules, of which the product specification leaves 35 open for a board, and 16 expected steps that were derived by hand from it.
  The chip has the converter at once. A pin that somebody drives or pulls has the voltage of the supply, or none. A board can say another voltage for each pin (`Around::microvolts`), and it is asked only in the cycle in which the converter looks.
  Why now: the original MicroPython of the micro:bit V2 stopped here. It runs now. It greets, answers what is typed, lights the display, and reads the temperature, the sensor for movement and the voltages of the pins. It keeps files in the flash memory.
  Sounds, analog output and strips of lights need the pulse unit, `spi` needs that interface, and `radio` the radio: a program that uses one of them gets a fault.
  Two things it does are not in the product specification. It turns the converter off and on by a register at 0xFFC and restores three words from 0x640 on, as the maker's list of errors of the chip asks. The model has no such registers, and counts these accesses.
  Left for the board: the logo and the rings feel a finger by the time in which their line rises. Here a line rises at once, and `pin_logo.is_touched()` answers `True`. The microphone gives no voltage yet.
  Slice t (`2026-12-31`, `SEMULITH-NR-0023`; evidence target/nrf/devices/pwm): **`nrf52833-pwm-lab-v0`**, the pulse unit, dossier, book and model
  (`crates/semulith-board/src/nrf52833_pwm.rs`). 64 rules, of which the product specification leaves 23 open for a board, and 30 expected steps that were derived by hand from it.
  The chip has all four units at once, with their interrupts 28, 33, 34 and 45. While one makes pulses its pins are its own, and afterwards they go back to their registers.
  With them MicroPython on the micro:bit V2 plays notes, speaks, drives a strip of lights and dims a pin. It plays from two buffers in turn, with a value for each of 44,199 periods in a second. The pin of the loudspeaker was
  looked at: `music.pitch(440, 200)` has a wave of 2,266 microseconds, which is 441 Hz, and the notes C4 and E4 have 262 and 330 Hz. The program believes in 44,100 values a second, so every note is a little high, as on a real board.
  Left for the board: nobody listens to the loudspeaker yet.
  Left open and worth a measurement on a board: how long a start takes, and what a unit that is turned off does with its period.
  Slice u (`2026-12-31`, `SEMULITH-NR-0024`; evidence target/nrf/devices/spim): **`nrf52833-spim-lab-v0`**, the SPI master, dossier, book and model
  (`crates/semulith-board/src/nrf52833_spim.rs`). 79 rules, of which the product specification leaves 41 open for a board, and 27 expected steps that were derived by hand from it.
  The chip has all four masters at once, with their interrupts 3, 4, 35 and 47. The first two share their places with the two-wire masters. A register that both have is read from the one that was on last, and the events are those of both.
  The older master and the slave for SPI, and those for two wires, share these places too and have no model. A program that turns one on gets a fault, and it is counted. Until now it would have waited for ever.
  MicroPython on the micro:bit V2 has `spi` with it: it uses the third master at 1 Mbps, and sees the end of three bytes 27 microseconds after their start.
  The pins of the chip change once in a cycle of 16 MHz here, so the two rates above 8 Mbps, which only the fourth master has, take as long as 8 Mbps.
  Left open and worth a measurement on a board: MOSI between two transactions, and the exact times around CSN.
  Slice v (`2026-12-31`, `SEMULITH-NR-0025`; evidence target/nrf/devices/radio): **`nrf52833-radio-lab-v0`**, the radio, dossier, book and model
  (`crates/semulith-board/src/nrf52833_radio.rs`). 107 rules, of which the product specification leaves 40 open for a board, and 29 expected steps that were derived by hand from it.
  The radio gives bits to the air and takes them from it, each with its frequency, its strength and its kind. `Around::air` is where the chip meets what is outside, once in each cycle in which the radio sends or listens.
  It has interrupt 1. Nordic's own two speeds and the two of Bluetooth are there. The two of Bluetooth for long distances and that of IEEE 802.15.4 have no model: a start in one of them does nothing, and the chip counts it.
  The second account of the rules makes the bits of a packet from its registers in another way. It is held to values that others have published: Bluetooth's whitening for channel 37, and the known remainder of a CRC.
  MicroPython on the micro:bit V2 has `radio` with it. Its settings are those of the chip's tests. Nobody answers yet, because there is one board.
  The product specification contradicts itself about an idle transmitter: the text (§6.18.6) says that it sends ones "by default", and the table of its register (§6.18.15.73) begins with the frequency in the middle. The model follows the table.
  Left open and worth a measurement on a board: what a packet does whose signal goes away, and when exactly each byte is fetched and stored.

- ID: `MCU-NRF52833.3` — **the chip, composed**
  Status: `active` (`2026-12-31`)
  Goal: the processor, the memories, the devices, the interconnect and the interrupts at their addresses, from one description.
  Acceptance: each pair of devices that the interconnect joins works together at the exact period of the clock that the product specification gives.

  Slice a (`2026-12-31`, `SEMULITH-NR-0019`; evidence target/nrf/chip): **the nRF52833 as a machine** (`crates/semulith-board/src/nrf52833.rs`). A Cortex-M4 with its floating-point unit and
  seventeen kinds of devices stand on the address map of the product specification, with their interrupts, the interconnect, the clocks, the resets, and the 42 pins.

  Programs of the tests wait for the crystal, blink a pin from a timer through the interconnect while the processor sleeps, send and receive at both kinds of serial port, talk to a device on two wires, write the flash, switch
  sections of the memory off, sleep until a pin or a counter wakes them, and let the watchdog begin them anew.

  Six devices and the processor answer a few more questions, such as whether something goes on that ends with an event. The chip needs them to know when it rests, and none of them changes anything.

  What the specification leaves open for the whole is in [`decision_what-the-nrf52833-leaves-open.md`](../decisions/decision_what-the-nrf52833-leaves-open.md).

  Slices: a the chip; b more of its devices as they get their models; c what it is made of as data, with the rules that judge it.

- ID: `MCU-NRF52833.4` — **the board**
  Status: `active` (`2026-12-30`)
  Goal: the micro:bit V2: the chip, its lights, buttons, loudspeaker, microphone and sensors.
  Acceptance: the board's circuit diagram gives every connection, and its definition keeps the rules.

  Slice a (`2026-12-30`, `SEMULITH-NR-0018`; evidence target/nrf/sensor): **`lsm303agr-lab-v0`**, the motion sensor, dossier, book and model (`crates/semulith-board/src/lsm303agr.rs`).
  85 rules, of which the data sheet leaves 30 open for a board, and 26 expected steps that were derived by hand from it.
  The micro:bit V2's circuit diagram has places for two sensors of different makers and says that only this one is fitted.
  The sensor is two devices with two addresses on the same wires: one for acceleration and temperature, one for the magnetic field. What a device on two wires does with START, its address, bytes and
  STOP stands in `two_wire.rs`, and the next such device uses it.
  Choices worth naming. A value is the measured quantity in steps of the chosen range, and one formula gives all twelve scales of the data sheet's table. A field in steps of 1.5 thousandths of a gauss has 16 bits.
  Three things are not modelled, and each reads as if nothing happened: clicks, the filter's frequencies, and the noise of a real sensor.
  Every examination talks to the sensor over the wires, bit by bit, as a program does.

  Slices: a the motion sensor; b the board as a machine and its command; c its description, judged by rules, with a dossier and a book.

  Slice b (`2026-12-31`, `SEMULITH-NR-0020`; evidence target/nrf/board): **a program for the micro:bit V2 runs from the command**: `semulith board run program.hex --board microbit-v2-lab-v0`.
  The board's circuit diagram gives what is around the chip: 25 lights in five rows and five columns, two buttons, the logo and three rings that feel a finger, a light beside the microphone, the motion sensor
  on its two wires, and a second microcontroller that carries a serial line to USB. A terminal stands in the place of that one.

  A program comes as an ELF file or as lines of hexadecimal digits. What it has for the user's settings goes there. At the end the command shows the 25 lights as a picture of the last 50 to 100 milliseconds, because a program
  lights one row after the other, and it says what a person would not see at the real board: accesses to devices without a model, writes that did nothing, lock-ups.

  Three programs that others wrote and built, all with Zephyr, run without a fault: one that greets, one with six threads, and one with a command line that answers what is typed.

  How the board lies, which facts about its chip are invented, and when a program has ended is in [`decision_the-laboratorys-microbit.md`](../decisions/decision_the-laboratorys-microbit.md).
  Not in it: options for fingers and for how the board is held, the loudspeaker, the microphone, the radio, and `.hex` files with a part for each version of the board.

  Slices: a the motion sensor; b the board as a machine and its command; c its description, judged by rules, with a dossier and a book.

  Slice d (`2026-12-31`, `SEMULITH-NR-0026`; evidence target/nrf/pair): **two boards talk by radio**: `semulith board run ONE --by-radio OTHER --board microbit-v2-lab-v0`.
  The second board has its own chip, its own program and its own numbers from the maker. The one whose time is behind makes the next step. A signal is on its way for four microseconds, because a step can take as long,
  and it loses 40 dB, as over a metre. The steps, the terminal and the exit code are those of the first board, and the report has a part for the second one.

  The original MicroPython on both of them, each with somebody who types: one sends "hello", the other has it with a strength of -40 dBm and answers, and the first one prints the answer.

  Not in it: more than two boards, somebody who types at the second one from the command, a distance to choose, and noise.

  Slice e (`2026-12-31`, `SEMULITH-NR-0027`; evidence target/nrf/both): **a `.hex` file for both versions of the micro:bit runs**, as the editors on the web save it.
  Such a file has a section for each version ("Universal Hex Format Specification", version 0.4.0, of the maker). The command takes the one for the micro:bit V2, and refuses a file that has none.

  Two files of the maker, in the two forms that there are, give the same 93,136 bytes as the file for the V2 alone from which they were made, and the program runs. Two programs in Python, each kept by MicroPython in the flash memory and
  put into such a file by a script of this project, talk to each other by radio.

  Not tried: a file that an editor on the web has saved, and programs of MakeCode.

  Found with it: MicroPython waits for ever when a program opens `main.py` for writing. It wants to delete the board's log then, and asks the board's second microcontroller for it over the two wires, where no model answers yet.

  Slice f (`2026-12-31`, `SEMULITH-NR-0028`; evidence target/nrf/usbchip): **the board's second microcontroller answers on the two wires inside the board**, as the maker's "micro:bit I2C Protocol Specification", version 2.03, says, and where that is
  silent, as the published program of that chip does. At 0x70 a program asks what the board is and how it gets its power. At 0x72 it finds 127 KiB of memory, which a computer sees as a file.

  With it MicroPython can open `main.py` for writing, and its module `log` works. `semulith board run FILE --save-data FILE` saves the file that a computer would see. The page that MicroPython wrote into it, opened in Chrome without a
  network, shows the 5 rows that the program measured.

  Not in it: the button at the back, an event that this chip begins by itself, and what it does when there is no computer: here there always is one.

  Slice g (`2026-12-31`, `SEMULITH-NR-0029`; evidence target/nrf/hands): **a finger and a movement in the script**: `press PLACE`, `release PLACE`, `tilt X Y Z` and `pause MILLISECONDS` stand between the lines of `--serial-script` for the
  keyboard, and each waits for the one before it. The places are the two buttons, the logo and the three rings. X, Y and Z are what a program of the maker reads, so Y has the other sign at the sensor.

  The original MicroPython with a program of ten lines: it says "Button A." when the button is pressed, and "To the left." when the board is tilted, and the lights show the arrow.

  Found with it: MicroPython said that somebody touches the logo all the time. It holds the pin low and measures how long the resistor of 10 MOhm needs to make it high again, and in the model a pin was high at once. It needs 120 microseconds
  now, and `pin_logo.is_touched()` says `True` while the finger of the script is there, and `False` before and after.

  Not in it: a hand at the second board of `--by-radio`, the light and the noise around the board, and a voltage at a ring.

- ID: `MCU-NRF52833.5` — **software on it**
  Status: `pending`
  Goal: programs that were made for the board.
  Acceptance: what they show with the lights and print at the serial port is what their sources say.

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `MCU-NRF52833.2` | `active` | slice w: the next device; done: the event generator, the timer, the interconnect, the pins, the events of pins, the real-time counter, the watchdog, the random number generator, the temperature sensor, the power control, the clock control, the flash controller, the serial port, the access lists, the factory registers, the older serial port, the two-wire master, the memory watch unit, the analog-to-digital converter, the pulse unit, the SPI master, the radio |
| 2 | `MCU-NRF52833.1` | `pending` | after the engine's unit, `ARM-ALL.2` d |
| 3 | `MCU-NRF52833.3` | `active` | slice b: more devices; done: the chip |
| 4 | `MCU-NRF52833.4` | `active` | slice c: its description, judged by rules; done: the motion sensor, the board as a machine and its command, two boards that talk by radio, files for both versions of the board, the second microcontroller on the two wires, a hand in the script |

## Decisions

- `2026-12-30`: [what the devices of the nRF52833 share is written once](../decisions/decision_nrf52-devices-share-one-scheme.md).

## Open Questions

- A program image for the micro:bit that may be copied is not in the document collection yet. Its licence has to be read before it is used.
- The circuit diagram names the pin P0.30 with the number of another analogue input. The product specification's table is followed.

## Blockers

- None.

## Verification Log

| Date | Leaf | What ran | Result |
| --- | --- | --- | --- |
| `2026-12-30` | `MCU-NRF52833.2` a | the tests and checks of the event generator; every line of the model changed in turn | 950 tests pass; 74 of 74 changes noticed |
| `2026-12-30` | `MCU-NRF52833.2` b | the tests and checks of the timer; every line of the model changed in turn | 955 tests pass; 120 of 120 changes noticed |
| `2026-12-30` | `MCU-NRF52833.2` c | the tests and checks of the interconnect; every line of the model changed in turn | 959 tests pass; 65 of 65 changes noticed |
| `2026-12-30` | `MCU-NRF52833.2` d | the tests and checks of the pins; every line of the model changed in turn | 963 tests pass; 124 of 124 changes noticed |
| `2026-12-30` | `MCU-NRF52833.2` e | the tests and checks of the events of pins; every line of the model changed in turn | 968 tests pass; 93 of 93 changes noticed |
| `2026-12-30` | `MCU-NRF52833.2` f | the tests and checks of the real-time counter; every line of the model changed in turn | 974 tests pass; 105 of 105 changes noticed |
| `2026-12-30` | `MCU-NRF52833.2` g | the tests and checks of the watchdog; every line of the model changed in turn | 980 tests pass; 67 of 67 changes noticed |
| `2026-12-30` | `MCU-NRF52833.2` h | the tests and checks of the random number generator; every line of the model changed in turn | 985 tests pass; 41 of 41 changes noticed |
| `2026-12-30` | `MCU-NRF52833.2` i | the tests and checks of the temperature sensor; every line of the model changed in turn | 989 tests pass; 47 of 47 changes noticed |
| `2026-12-30` | `MCU-NRF52833.2` j | the tests and checks of the power control; every line of the model changed in turn | 995 tests pass; 202 of 202 changes noticed |
| `2026-12-30` | `MCU-NRF52833.2` k | the tests and checks of the clock control; every line of the model changed in turn | 1001 tests pass; 160 of 160 changes noticed |
| `2026-12-30` | `MCU-NRF52833.2` l | the tests and checks of the flash controller; every line of the model changed in turn | 1007 tests pass; 142 of 142 changes noticed |
| `2026-12-30` | `MCU-NRF52833.2` m | the tests and checks of the serial port; every line of the model changed in turn | 1013 tests pass; 373 of 373 changes noticed |
| `2026-12-30` | `MCU-NRF52833.2` n | the tests and checks of the access lists; every line of the model changed in turn | 1018 tests pass; 52 of 52 changes noticed |
| `2026-12-30` | `MCU-NRF52833.2` o | the tests and checks of the factory registers; every line of the model changed in turn | 1022 tests pass; 50 of 50 changes noticed |
| `2026-12-30` | `MCU-NRF52833.2` p | the tests and checks of the older serial port; every line of the model changed in turn | 1028 tests pass; 177 of 177 changes noticed |
| `2026-12-30` | `MCU-NRF52833.2` q | the tests and checks of the two-wire master; every line of the model changed in turn | 1034 tests pass; 251 of 251 changes noticed |
| `2026-12-30` | `MCU-NRF52833.4` a | the tests and checks of the motion sensor; every line of the model changed in turn | 1043 tests pass; 675 of 675 changes noticed |
| `2026-12-31` | `MCU-NRF52833.3` a | programs on the chip, written with the assembler; every line of the chip changed in turn | 1114 tests pass, 71 of them the chip's own; 537 of 537 changes noticed |
| `2026-12-31` | `MCU-NRF52833.4` b | the board's and the command's tests; the book's example and a program of Zephyr; changed lines and planted faults | 1127 and 125 tests pass; the C program of the book greets, draws, answers and ends; 182 of 182 changed lines and 50 of 50 faults caught |
| `2026-12-31` | `MCU-NRF52833.2` r | the tests and checks of the memory watch unit; every line of the model changed in turn | 1142 tests pass; 113 of 113 changes noticed |
| `2026-12-31` | `MCU-NRF52833.2` s | the tests and checks of the analog-to-digital converter; every line of the model changed in turn | 1163 tests pass; 277 of 277 changes noticed |
| `2026-12-31` | `MCU-NRF52833.2` t | the tests and checks of the pulse unit; every line of the model changed in turn | 1176 tests pass; 227 of 227 changes noticed |
| `2026-12-31` | `MCU-NRF52833.2` u | the tests and checks of the SPI master; every line of the model changed in turn | 1194 tests pass; 358 of 358 changes noticed |
| `2026-12-31` | `MCU-NRF52833.2` v | the tests and checks of the radio; every line of the model changed in turn | 1221 tests pass; 748 of 748 changes noticed |
| `2026-12-31` | `MCU-NRF52833.4` d | the board's and the command's tests; MicroPython on both boards; changed lines and planted faults | 1227 and 129 tests pass; a packet of one MicroPython arrives in the other; 35 of 35 changed lines and 15 of 15 faults caught |
| `2026-12-31` | `MCU-NRF52833.4` e | the reader's and the command's tests; two files of the maker; two programs in Python | 7 and 130 tests pass; the maker's files give the bytes that they should; the two programs talk; 23 of 23 changed lines caught |
| `2026-12-31` | `MCU-NRF52833.4` f | the board's and the command's tests; a program in Python that keeps a log; the saved page in a browser | 1239 and 132 tests pass; the page shows the 5 rows of the program; 272 of 272 changed lines caught |
| `2026-12-31` | `MCU-NRF52833.4` g | the board's and the command's tests; a program in Python with a hand at the board | 1241 tests of the board's crate, 33 and 134 of the command pass; the program notices the button and the tilt; 47 of 47 changed lines and 7 of 7 planted faults caught |

## Commit Log

| Leaf | Commit | What it carries |
| --- | --- | --- |
| `MCU-NRF52833.2` a | `SEMULITH-NR-0001` | the event generator |
| `MCU-NRF52833.2` b | `SEMULITH-NR-0002` | the timer |
| `MCU-NRF52833.2` c | `SEMULITH-NR-0003` | the interconnect |
| `MCU-NRF52833.2` d | `SEMULITH-NR-0004` | the pins |
| `MCU-NRF52833.2` e | `SEMULITH-NR-0005` | the events of pins |
| `MCU-NRF52833.2` f | `SEMULITH-NR-0006` | the real-time counter |
| `MCU-NRF52833.2` g | `SEMULITH-NR-0007` | the watchdog |
| `MCU-NRF52833.2` h | `SEMULITH-NR-0008` | the random number generator |
| `MCU-NRF52833.2` i | `SEMULITH-NR-0009` | the temperature sensor |
| `MCU-NRF52833.2` j | `SEMULITH-NR-0010` | the power control |
| `MCU-NRF52833.2` k | `SEMULITH-NR-0011` | the clock control |
| `MCU-NRF52833.2` l | `SEMULITH-NR-0012` | the flash controller |
| `MCU-NRF52833.2` m | `SEMULITH-NR-0013` | the serial port |
| `MCU-NRF52833.2` n | `SEMULITH-NR-0014` | the access lists |
| `MCU-NRF52833.2` o | `SEMULITH-NR-0015` | the factory registers |
| `MCU-NRF52833.2` p | `SEMULITH-NR-0016` | the older serial port |
| `MCU-NRF52833.2` q | `SEMULITH-NR-0017` | the two-wire master |
| `MCU-NRF52833.4` a | `SEMULITH-NR-0018` | the motion sensor |
| `MCU-NRF52833.3` a | `SEMULITH-NR-0019` | `nrf52833.rs`: the chip |
| `MCU-NRF52833.4` b | `SEMULITH-NR-0020` | `microbit-v2-lab-v0`: `microbit.rs`, and `semulith board run --board microbit-v2-lab-v0` |
| `MCU-NRF52833.2` r | `SEMULITH-NR-0021` | the memory watch unit |
| `MCU-NRF52833.2` s | `SEMULITH-NR-0022` | the analog-to-digital converter |
| `MCU-NRF52833.2` t | `SEMULITH-NR-0023` | the pulse unit |
| `MCU-NRF52833.2` u | `SEMULITH-NR-0024` | the SPI master |
| `MCU-NRF52833.2` v | `SEMULITH-NR-0025` | the radio |
| `MCU-NRF52833.4` d | `SEMULITH-NR-0026` | `microbit/air.rs`: two boards in reach of each other's radio, and `--by-radio` |
| `MCU-NRF52833.4` e | `SEMULITH-NR-0027` | `hex.rs`: files with a section for each version of the micro:bit |
| `MCU-NRF52833.4` f | `SEMULITH-NR-0028` | `interface_chip.rs`: the board's second microcontroller on the two wires, and `--save-data` |
| `MCU-NRF52833.4` g | `SEMULITH-NR-0029` | `board/microbit/hands.rs`: fingers and movement in the script |

## Acceptance Checklist (filled per leaf at execution time)

`MCU-NRF52833.2` slice a (`2026-12-30`, `SEMULITH-NR-0001`):

- [x] **ROOT CAUSE (the issue)** — the event generator of the nRF52833 had no model: `git ls-files crates/semulith-board/src/nrf52833_egu.rs` named no file.
- [x] **FIX** — `profiles/nrf52833-egu-lab-v0/`, `docs/models/nrf52833-egu-lab-v0/`, `crates/semulith-board/src/nrf52833_egu.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`, `nrf52_bus.rs` with what all devices of the chip share.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 950 passed; 0 failed`, with the 6 expected steps and 34 checks; `python3 -B target/avr/allmut.py 4 nrf52833_egu.rs` → 74 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 950 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-NRF52833.2` slice b (`2026-12-30`, `SEMULITH-NR-0002`):

- [x] **ROOT CAUSE (the issue)** — the timer of the nRF52833 had no model: `git ls-files crates/semulith-board/src/nrf52833_timer.rs` named no file.
- [x] **FIX** — `profiles/nrf52833-timer-lab-v0/`, `docs/models/nrf52833-timer-lab-v0/`, `crates/semulith-board/src/nrf52833_timer.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 955 passed; 0 failed`, with the 10 expected steps and 74 checks; `python3 -B target/avr/allmut.py 4 nrf52833_timer.rs` → 120 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 955 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-NRF52833.2` slice c (`2026-12-30`, `SEMULITH-NR-0003`):

- [x] **ROOT CAUSE (the issue)** — the interconnect of the nRF52833 had no model: `git ls-files crates/semulith-board/src/nrf52833_ppi.rs` named no file.
- [x] **FIX** — `profiles/nrf52833-ppi-lab-v0/`, `docs/models/nrf52833-ppi-lab-v0/`, `crates/semulith-board/src/nrf52833_ppi.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 959 passed; 0 failed`, with the 7 expected steps and 42 checks; `python3 -B target/avr/allmut.py 4 nrf52833_ppi.rs` → 65 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 959 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-NRF52833.2` slice d (`2026-12-30`, `SEMULITH-NR-0004`):

- [x] **ROOT CAUSE (the issue)** — the pins of the nRF52833 had no model: `git ls-files crates/semulith-board/src/nrf52833_gpio.rs` named no file.
- [x] **FIX** — `profiles/nrf52833-gpio-lab-v0/`, `docs/models/nrf52833-gpio-lab-v0/`, `crates/semulith-board/src/nrf52833_gpio.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 963 passed; 0 failed`, with the 8 expected steps and 50 checks; `python3 -B target/avr/allmut.py 4 nrf52833_gpio.rs` → 124 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 963 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-NRF52833.2` slice e (`2026-12-30`, `SEMULITH-NR-0005`):

- [x] **ROOT CAUSE (the issue)** — the events of pins of the nRF52833 had no model: `git ls-files crates/semulith-board/src/nrf52833_gpiote.rs` named no file.
- [x] **FIX** — `profiles/nrf52833-gpiote-lab-v0/`, `docs/models/nrf52833-gpiote-lab-v0/`, `crates/semulith-board/src/nrf52833_gpiote.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 968 passed; 0 failed`, with the 12 expected steps and 68 checks; `python3 -B target/avr/allmut.py 4 nrf52833_gpiote.rs` → 93 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 968 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-NRF52833.2` slice f (`2026-12-30`, `SEMULITH-NR-0006`):

- [x] **ROOT CAUSE (the issue)** — the real-time counter of the nRF52833 had no model: `git ls-files crates/semulith-board/src/nrf52833_rtc.rs` named no file.
- [x] **FIX** — `profiles/nrf52833-rtc-lab-v0/`, `docs/models/nrf52833-rtc-lab-v0/`, `crates/semulith-board/src/nrf52833_rtc.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 974 passed; 0 failed`, with the 10 expected steps and 76 checks; `python3 -B target/avr/allmut.py 4 nrf52833_rtc.rs` → 105 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 974 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-NRF52833.2` slice g (`2026-12-30`, `SEMULITH-NR-0007`):

- [x] **ROOT CAUSE (the issue)** — the watchdog of the nRF52833 had no model: `git ls-files crates/semulith-board/src/nrf52833_wdt.rs` named no file.
- [x] **FIX** — `profiles/nrf52833-wdt-lab-v0/`, `docs/models/nrf52833-wdt-lab-v0/`, `crates/semulith-board/src/nrf52833_wdt.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 980 passed; 0 failed`, with the 8 expected steps and 78 checks; `python3 -B target/avr/allmut.py 4 nrf52833_wdt.rs` → 67 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 980 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-NRF52833.2` slice h (`2026-12-30`, `SEMULITH-NR-0008`):

- [x] **ROOT CAUSE (the issue)** — the random number generator of the nRF52833 had no model: `git ls-files crates/semulith-board/src/nrf52833_rng.rs` named no file.
- [x] **FIX** — `profiles/nrf52833-rng-lab-v0/`, `docs/models/nrf52833-rng-lab-v0/`, `crates/semulith-board/src/nrf52833_rng.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 985 passed; 0 failed`, with the 9 expected steps and 58 checks; `python3 -B target/avr/allmut.py 4 nrf52833_rng.rs` → 41 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 985 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-NRF52833.2` slice i (`2026-12-30`, `SEMULITH-NR-0009`):

- [x] **ROOT CAUSE (the issue)** — the temperature sensor of the nRF52833 had no model: `git ls-files crates/semulith-board/src/nrf52833_temp.rs` named no file.
- [x] **FIX** — `profiles/nrf52833-temp-lab-v0/`, `docs/models/nrf52833-temp-lab-v0/`, `crates/semulith-board/src/nrf52833_temp.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 989 passed; 0 failed`, with the 5 expected steps and 58 checks; `python3 -B target/avr/allmut.py 4 nrf52833_temp.rs` → 47 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 989 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-NRF52833.2` slice j (`2026-12-30`, `SEMULITH-NR-0010`):

- [x] **ROOT CAUSE (the issue)** — the power control of the nRF52833 had no model: `git ls-files crates/semulith-board/src/nrf52833_power.rs` named no file.
- [x] **FIX** — `profiles/nrf52833-power-lab-v0/`, `docs/models/nrf52833-power-lab-v0/`, `crates/semulith-board/src/nrf52833_power.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 995 passed; 0 failed`, with the 19 expected steps and 108 checks; `python3 -B target/avr/allmut.py 4 nrf52833_power.rs` → 202 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 995 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-NRF52833.2` slice k (`2026-12-30`, `SEMULITH-NR-0011`):

- [x] **ROOT CAUSE (the issue)** — the clock control of the nRF52833 had no model: `git ls-files crates/semulith-board/src/nrf52833_clock.rs` named no file.
- [x] **FIX** — `profiles/nrf52833-clock-lab-v0/`, `docs/models/nrf52833-clock-lab-v0/`, `crates/semulith-board/src/nrf52833_clock.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 1001 passed; 0 failed`, with the 18 expected steps and 122 checks; `python3 -B target/avr/allmut.py 4 nrf52833_clock.rs` → 160 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 1001 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-NRF52833.2` slice l (`2026-12-30`, `SEMULITH-NR-0012`):

- [x] **ROOT CAUSE (the issue)** — the flash controller of the nRF52833 had no model: `git ls-files crates/semulith-board/src/nrf52833_nvmc.rs` named no file.
- [x] **FIX** — `profiles/nrf52833-nvmc-lab-v0/`, `docs/models/nrf52833-nvmc-lab-v0/`, `crates/semulith-board/src/nrf52833_nvmc.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 1007 passed; 0 failed`, with the 14 expected steps and 98 checks; `python3 -B target/avr/allmut.py 4 nrf52833_nvmc.rs` → 142 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 1007 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-NRF52833.2` slice m (`2026-12-30`, `SEMULITH-NR-0013`):

- [x] **ROOT CAUSE (the issue)** — the serial port of the nRF52833 had no model: `git ls-files crates/semulith-board/src/nrf52833_uarte.rs` named no file.
- [x] **FIX** — `profiles/nrf52833-uarte-lab-v0/`, `docs/models/nrf52833-uarte-lab-v0/`, `crates/semulith-board/src/nrf52833_uarte.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 1013 passed; 0 failed`, with the 20 expected steps and 144 checks; `python3 -B target/avr/allmut.py 4 nrf52833_uarte.rs` → 373 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 1013 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-NRF52833.2` slice n (`2026-12-30`, `SEMULITH-NR-0014`):

- [x] **ROOT CAUSE (the issue)** — the access lists of the nRF52833 had no model: `git ls-files crates/semulith-board/src/nrf52833_acl.rs` named no file.
- [x] **FIX** — `profiles/nrf52833-acl-lab-v0/`, `docs/models/nrf52833-acl-lab-v0/`, `crates/semulith-board/src/nrf52833_acl.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 1018 passed; 0 failed`, with the 8 expected steps and 58 checks; `python3 -B target/avr/allmut.py 4 nrf52833_acl.rs` → 52 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 1018 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-NRF52833.2` slice o (`2026-12-30`, `SEMULITH-NR-0015`):

- [x] **ROOT CAUSE (the issue)** — the factory registers of the nRF52833 had no model: `git ls-files crates/semulith-board/src/nrf52833_ficr.rs` named no file.
- [x] **FIX** — `profiles/nrf52833-ficr-lab-v0/`, `docs/models/nrf52833-ficr-lab-v0/`, `crates/semulith-board/src/nrf52833_ficr.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 1022 passed; 0 failed`, with the 3 expected steps and 42 checks; `python3 -B target/avr/allmut.py 4 nrf52833_ficr.rs` → 50 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 1022 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-NRF52833.2` slice p (`2026-12-30`, `SEMULITH-NR-0016`):

- [x] **ROOT CAUSE (the issue)** — the older serial port of the nRF52833 had no model: `git ls-files crates/semulith-board/src/nrf52833_uart.rs` named no file.
- [x] **FIX** — `profiles/nrf52833-uart-lab-v0/`, `docs/models/nrf52833-uart-lab-v0/`, `crates/semulith-board/src/nrf52833_uart.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 1028 passed; 0 failed`, with the 21 expected steps and 146 checks; `python3 -B target/avr/allmut.py 4 nrf52833_uart.rs` → 177 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 1028 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-NRF52833.2` slice q (`2026-12-30`, `SEMULITH-NR-0017`):

- [x] **ROOT CAUSE (the issue)** — the two-wire master of the nRF52833 had no model: `git ls-files crates/semulith-board/src/nrf52833_twim.rs` named no file.
- [x] **FIX** — `profiles/nrf52833-twim-lab-v0/`, `docs/models/nrf52833-twim-lab-v0/`, `crates/semulith-board/src/nrf52833_twim.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`, and the lists of buffers in `nrf52_dma.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 1034 passed; 0 failed`, with the 31 expected steps and 152 checks; `python3 -B target/avr/allmut.py 4 nrf52833_twim.rs` → 251 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 1034 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-NRF52833.4` slice a (`2026-12-30`, `SEMULITH-NR-0018`):

- [x] **ROOT CAUSE (the issue)** — the board's sensor had no model: `git ls-files crates/semulith-board/src/lsm303agr.rs` named no file.
- [x] **FIX** — `profiles/lsm303agr-lab-v0/`, `docs/models/lsm303agr-lab-v0/`, `crates/semulith-board/src/lsm303agr.rs` with its parts, `tests.rs`, `checks.rs` and `checks/wrong.rs`; `two_wire.rs`; the data sheet in `materials/catalog.sexp`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 1043 passed; 0 failed`, with the 26 expected steps and 170 checks; `python3 -B target/avr/allmut.py 3 lsm303agr.rs` and its parts → 675 changes caught, 0 survived.
- [x] **NO REGRESSION** — the board crate's other tests are among these 1043 (`cargo test -p semulith-board`); the reader of register tables takes registers of eight bits now, and every table with 32 is read as before.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-NRF52833.3` slice a (`2026-12-31`, `SEMULITH-NR-0019`):

- [x] **ROOT CAUSE (the issue)** — a processor and seventeen kinds of devices had models, and nothing put them together: `git ls-files crates/semulith-board/src/nrf52833.rs` named no file.
- [x] **FIX** — `crates/semulith-board/src/nrf52833.rs` with `bus.rs`, `pins.rs` and its tests; questions without an effect in six devices, in `nrf52_line.rs` and in the engine's `exceptions.rs`; the crate depends on `semulith-armv7m`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board --lib` → `test result: ok. 1114 passed; 0 failed`; `python3 -B target/avr/allmut.py 3 nrf52833.rs nrf52833/bus.rs nrf52833/pins.rs` → 537 changes caught, 0 survived.
- [x] **NO REGRESSION** — the tests of the devices, of the other chips and of the boards are among these (`cargo test -p semulith-board`), and `cargo test -p semulith-armv7m` passes as before.
- [x] **LOCKSTEP** — a decision record on what the specification leaves open, the architecture's table, the plan's chapter, the live documents. The chip has no dossier yet: that is slice c.

`MCU-NRF52833.4` slice b (`2026-12-31`, `SEMULITH-NR-0020`):

- [x] **ROOT CAUSE (the issue)** — no board had the nRF52833: `git ls-files crates/semulith-board/src/microbit.rs` named no file, and the command refused the name, `rc=2`.
- [x] **FIX** — `crates/semulith-board/src/microbit.rs` with its tests; `crates/semulith-cli/src/board/microbit.rs`; `examples/microbit/`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-cli --test board` → `test result: ok. 125 passed; 0 failed`; `cargo test -p semulith-board --lib` → `1127 passed; 0 failed`, 13 of them the board's own; 182 changed lines and 50 planted faults, all caught.
- [x] **NO REGRESSION** — the command's tests of the other boards are among these (`cargo test -p semulith-cli --test board`), and those of the chip and its devices too.
- [x] **LOCKSTEP** — the book's page "Boards with a microcontroller" with an example that was built and run, `README.md`, the plan's chapter, the toolbox, a decision record, the live documents. The board has no dossier yet: that is slice c.

`MCU-NRF52833.2` slice r (`2026-12-31`, `SEMULITH-NR-0021`):

- [x] **ROOT CAUSE (the issue)** — the memory watch unit of the nRF52833 had no model: `git ls-files crates/semulith-board/src/nrf52833_mwu.rs` named no file.
- [x] **FIX** — `profiles/nrf52833-mwu-lab-v0/`, `docs/models/nrf52833-mwu-lab-v0/`, `crates/semulith-board/src/nrf52833_mwu.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`, and its place in the chip: `nrf52833.rs`, `nrf52833/bus.rs`, `nrf52833/tests/watch.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 1142 passed; 0 failed`, with the 10 expected steps and 76 checks; `python3 -B target/avr/allmut.py 4 nrf52833_mwu.rs` → 113 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 1142 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-NRF52833.2` slice s (`2026-12-31`, `SEMULITH-NR-0022`):

- [x] **ROOT CAUSE (the issue)** — the analog-to-digital converter of the nRF52833 had no model: `git ls-files crates/semulith-board/src/nrf52833_saadc.rs` named no file.
- [x] **FIX** — `profiles/nrf52833-saadc-lab-v0/`, `docs/models/nrf52833-saadc-lab-v0/`, `crates/semulith-board/src/nrf52833_saadc.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`, and its place in the chip: `nrf52833.rs`, `nrf52833/pins.rs`, `nrf52833/tests/converter.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 1163 passed; 0 failed`, with the 16 expected steps and 144 checks; `python3 -B target/avr/allmut.py 4 nrf52833_saadc.rs` → 277 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 1163 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-NRF52833.2` slice t (`2026-12-31`, `SEMULITH-NR-0023`):

- [x] **ROOT CAUSE (the issue)** — the pulse unit of the nRF52833 had no model: `git ls-files crates/semulith-board/src/nrf52833_pwm.rs` named no file.
- [x] **FIX** — `profiles/nrf52833-pwm-lab-v0/`, `docs/models/nrf52833-pwm-lab-v0/`, `crates/semulith-board/src/nrf52833_pwm.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`, and the places of the four in the chip: `nrf52833.rs`, `nrf52833/pins.rs`, `nrf52833/tests/pulses.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 1176 passed; 0 failed`, with the 30 expected steps and 128 checks; `python3 -B target/avr/allmut.py 4 nrf52833_pwm.rs` → 227 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 1176 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-NRF52833.2` slice u (`2026-12-31`, `SEMULITH-NR-0024`):

- [x] **ROOT CAUSE (the issue)** — the SPI master of the nRF52833 had no model: `git ls-files crates/semulith-board/src/nrf52833_spim.rs` named no file.
- [x] **FIX** — `profiles/nrf52833-spim-lab-v0/`, `docs/models/nrf52833-spim-lab-v0/`, `crates/semulith-board/src/nrf52833_spim.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`, and the places of the four in the chip: `nrf52833.rs`, `nrf52833/bus.rs`, `nrf52833/tests/spi.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 1194 passed; 0 failed`, with the 27 expected steps and 158 checks; `python3 -B target/avr/allmut.py 4 nrf52833_spim.rs` → 358 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 1194 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-NRF52833.2` slice v (`2026-12-31`, `SEMULITH-NR-0025`):

- [x] **ROOT CAUSE (the issue)** — the radio of the nRF52833 had no model: `git ls-files crates/semulith-board/src/nrf52833_radio.rs` named no file.
- [x] **FIX** — `profiles/nrf52833-radio-lab-v0/`, `docs/models/nrf52833-radio-lab-v0/`, `crates/semulith-board/src/nrf52833_radio.rs` with `tests.rs`, `checks.rs` and `checks/wrong.rs`, and its place in the chip: `nrf52833.rs`, `nrf52833/tests/air.rs`; the shared `nrf52_bus.rs` can forget what a device without power had.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board` → `test result: ok. 1221 passed; 0 failed`, with the 29 expected steps and 214 checks; `python3 -B target/avr/allmut.py 4 nrf52833_radio.rs` → 748 changes of single lines, all noticed, rc=0.
- [x] **NO REGRESSION** — the board crate's other tests are among these 1221 (`cargo test -p semulith-board`); no file of a board changed.
- [x] **LOCKSTEP** — the unit's dossier and book, the project book's list of units, the plan's chapter, the live documents.

`MCU-NRF52833.4` slice d (`2026-12-31`, `SEMULITH-NR-0026`):

- [x] **ROOT CAUSE (the issue)** — the chip's radio had nobody to talk to: `Around::air` had no other answer than `None` outside the tests, `git grep -c 'fn air' HEAD -- crates/semulith-board/src/microbit.rs` = 0.
- [x] **FIX** — `crates/semulith-board/src/microbit/air.rs` with its tests; `--by-radio` in `crates/semulith-cli/src/board.rs` and `board/microbit.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-cli --test board` → `test result: ok. 129 passed; 0 failed`; `cargo test -p semulith-board --lib` → `1227 passed; 0 failed`; 35 changed lines and 15 planted faults, all caught.
- [x] **NO REGRESSION** — the tests of one board alone are among these, and those of the chip and of the other boards: `test result: ok. 1227 passed; 0 failed`.
- [x] **LOCKSTEP** — the book's pages "Boards with a microcontroller" and "Commands", the plan's chapter, the decision record, the live documents.

`MCU-NRF52833.4` slice e (`2026-12-31`, `SEMULITH-NR-0027`):

- [x] **ROOT CAUSE (the issue)** — the reader knew the types 0 to 5 of a line: `semulith board run` with the maker's combined file → `line 2: a line of this type and length is not known`, `rc=2`.
- [x] **FIX** — `parse_for` in `crates/semulith-verify/src/hex.rs`; `crates/semulith-cli/src/board/microbit.rs` asks for the sections of board 0x9903.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-verify --lib hex` → `test result: ok. 7 passed; 0 failed`; `cargo test -p semulith-cli --test board` → `130 passed; 0 failed`; 23 changed lines, all caught.
- [x] **NO REGRESSION** — the tests of files without sections are among these, and those of the UNO, whose files are read by the same code: `parse` refuses sections as before, `test result: ok. 130 passed; 0 failed`.
- [x] **LOCKSTEP** — the book's page "Boards with a microcontroller" with two programs that were run, the plan's chapter, the live documents.

`MCU-NRF52833.4` slice f (`2026-12-31`, `SEMULITH-NR-0028`):

- [x] **ROOT CAUSE (the issue)** — nobody answered at 0x70 and 0x72: `open('main.py', 'w')` in the original MicroPython did not return within 40,000,000 steps, and `git grep -c '0x72' HEAD -- crates/semulith-board/src/microbit.rs` = 0.
- [x] **FIX** — `crates/semulith-board/src/interface_chip.rs` with its tests, at the wires in `microbit.rs`; `two_wire.rs` says when a transfer has ended; `--save-data` in `crates/semulith-cli/src/board.rs` and `board/microbit.rs`.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board --lib` → `test result: ok. 1239 passed; 0 failed`; `cargo test -p semulith-cli --test board` → `132 passed; 0 failed`; 272 changed lines and 7 planted faults, all caught.
- [x] **NO REGRESSION** — the tests of the motion sensor, which is on the same wires and calls at the same pin, are among these, and those of the other boards: `test result: ok. 1239 passed; 0 failed`.
- [x] **LOCKSTEP** — the book's pages "Boards with a microcontroller" and "Commands", the plan's chapter, the decision record, the live documents.

`MCU-NRF52833.4` slice g (`2026-12-31`, `SEMULITH-NR-0029`):

- [x] **ROOT CAUSE (the issue)** — the board could be touched and moved by the project's own tests alone: `git grep -c 'fn touch' HEAD -- crates/semulith-board/src/microbit.rs` = 1, `git grep -c 'touch(' HEAD -- crates/semulith-cli/src/board/microbit.rs` = 0.
- [x] **FIX** — `crates/semulith-cli/src/board/microbit/hands.rs` with its tests, asked every 1,024 steps in `board/microbit.rs`; `RISES` in `crates/semulith-board/src/microbit.rs`. The script of the other boards is as it was.
- [x] **ADDRESSED (verified)** — `cargo test -p semulith-board --lib` → `test result: ok. 1241 passed; 0 failed`; `cargo test -p semulith-cli` → `test result: ok. 33 passed; 0 failed` for the program itself, `134 passed; 0 failed` for its runs of boards; 47 changed lines and 7 planted faults, all caught.
- [x] **NO REGRESSION** — the tests of scripts with a keyboard alone, for this board and for the others, are among these: `test result: ok. 134 passed; 0 failed`.
- [x] **LOCKSTEP** — the book's pages "Boards with a microcontroller" and "Commands", the plan's chapter, the decision record, the live documents.

## Changelog

- `2026-12-31`: `.4` slice g (`SEMULITH-NR-0029`): a finger and a movement in the script.
- `2026-12-31`: `.4` slice f (`SEMULITH-NR-0028`): the board's second microcontroller answers on the two wires.
- `2026-12-31`: `.4` slice e (`SEMULITH-NR-0027`): a file for both versions of the micro:bit runs.
- `2026-12-31`: `.4` slice d (`SEMULITH-NR-0026`): two boards talk by radio.
- `2026-12-31`: `.2` slice v done (`SEMULITH-NR-0025`): the radio.
- `2026-12-31`: `.2` slice u done (`SEMULITH-NR-0024`): the SPI master.
- `2026-12-31`: `.2` slice t done (`SEMULITH-NR-0023`): the pulse unit.
- `2026-12-31`: `.2` slice s done (`SEMULITH-NR-0022`): the analog-to-digital converter.
- `2026-12-31`: `.2` slice r done (`SEMULITH-NR-0021`): the memory watch unit.
- `2026-12-31`: `.4` slice b (`SEMULITH-NR-0020`): the micro:bit V2 runs programs from the command.
- `2026-12-31`: `.3` slice a (`SEMULITH-NR-0019`): the nRF52833 as a machine.
- `2026-12-30`: `.4` slice a (`SEMULITH-NR-0018`): the motion sensor.
- `2026-12-30`: `.2` slice q done (`SEMULITH-NR-0017`): the two-wire master.
- `2026-12-30`: `.2` slice p done (`SEMULITH-NR-0016`): the older serial port.
- `2026-12-30`: `.2` slice o done (`SEMULITH-NR-0015`): the factory registers.
- `2026-12-30`: `.2` slice n done (`SEMULITH-NR-0014`): the access lists.
- `2026-12-30`: `.2` slice m done (`SEMULITH-NR-0013`): the serial port.
- `2026-12-30`: `.2` slice l done (`SEMULITH-NR-0012`): the flash controller.
- `2026-12-30`: `.2` slice k done (`SEMULITH-NR-0011`): the clock control.
- `2026-12-30`: `.2` slice j done (`SEMULITH-NR-0010`): the power control.
- `2026-12-30`: `.2` slice i done (`SEMULITH-NR-0009`): the temperature sensor.
- `2026-12-30`: `.2` slice h done (`SEMULITH-NR-0008`): the random number generator.
- `2026-12-30`: `.2` slice g done (`SEMULITH-NR-0007`): the watchdog.
- `2026-12-30`: `.2` slice f done (`SEMULITH-NR-0006`): the real-time counter.
- `2026-12-30`: `.2` slice e done (`SEMULITH-NR-0005`): the events of pins.
- `2026-12-30`: `.2` slice d done (`SEMULITH-NR-0004`): the pins.
- `2026-12-30`: `.2` slice c done (`SEMULITH-NR-0003`): the interconnect.
- `2026-12-30`: `.2` slice b done (`SEMULITH-NR-0002`): the timer.
- `2026-12-30`: `.2` slice a done (`SEMULITH-NR-0001`): the event generator.
- `2026-12-30`: opened, from the user's word of `2026-12-25`.

# Boards with a microcontroller

On these boards a program does not begin in RAM. It is written into the flash memory, the power comes on, and the chip finds its own way to the program, as on a table in front of you. So you run the very file that you would
write onto the real board. If the two do not do the same, that is a mistake of the model.

## The HiFive1 Rev B

`hifive1b-lab-v0` is SiFive's board with the chip FE310-G002: a RISC-V processor of 32 bits, 16 KiB of RAM, 4 MiB of flash memory, a light in three colours, and a serial port to your terminal at 115,200 bits
a second.

### A first program

`examples/hifive1/` has a C program that greets, repeats what you type, and rests after Enter:

```c
{{#include ../../../../examples/hifive1/hello.c}}
```

`start.s` beside it is what runs before `main`, and `link.ld` says what goes where: the program to `0x2001_0000` in the flash memory, the variables into RAM. Any compiler for RISC-V builds it. With `clang` and
`ld.lld`:

```sh
cd examples/hifive1
FOR="--target=riscv32-unknown-elf -march=rv32imac_zicsr -mabi=ilp32"
clang $FOR -c start.s -o start.o
clang $FOR -mcmodel=medany -O2 -ffreestanding -c hello.c -o hello.o
ld.lld -T link.ld start.o hello.o -o hello.elf
```

`typed.script` is a file with two lines. It waits for the program's question and types an answer:

```text
wait >
type hi
```

```sh
semulith board run hello.elf --board hifive1b-lab-v0 --serial-script typed.script
```

```text
Hello from the HiFive1 Rev B
> hi
bye
board run: ended after 79440 steps; pc = 0x20010054, x10 = 0x0
the board was on for 0.012 s; 79182 cycles of the core's clock, now at 16000000 Hz
the green light went on 1 times, and is off
```

The program chose the clock of 16 MHz itself. It was on for 12 milliseconds of the board's own time, and the green light went on once. To type yourself, use `--serial-live FILE` in place of the script.

### What the command tells you

At a real board some mistakes are hard to find, because nothing is to be seen. The command says when characters came at a rate that the terminal does not read, when the program used a block of the chip that has
no model, and when the flash memory ignored a command because it was busy or not enabled.

### What to know

- **The file has 32 bits and begins at `0x2001_0000`,** behind the boot program that the board is sold with, or at `0x2000_0000` in its place. Another one is refused, with the reason.
- **Nothing is in RAM when the power comes on.** A program copies its variables there itself, as `start.s` does. A file that wants to load something there is refused.
- **A program ends** when it stays where it is and nothing can come any more: no interrupt, no watchdog, no waking, no character. The exit status is 0 then. With a trap and no handler it has crashed, and the status is 1.
- **The board starts again by itself** when the watchdog bites or the program asks for it, so there is no `--restarts`.
- **Not there yet:** the radio module, the I²C block, `--save`, snapshots, `semulith board hardware` and `semulith board probe`.

## The Raspberry Pi Pico

`pico-lab-v0` is the board with the chip RP2040: two Arm processors of the kind Cortex-M0+, 264 KiB of RAM, 2 MiB of flash memory, a light at pin 25, the button BOOTSEL, and a serial port at the pins 0 and 1,
where a terminal listens at 115,200 bits a second.

### Run a program that was built for the board

Take the ELF file that your tools write. A program of Zephyr greets like this:

```sh
semulith board run hello_world.elf --board pico-lab-v0 --steps 3000000
```

```text
*** Booting Zephyr OS build 475e36234317 ***
Hello World! rpi_pico/rp2040
board run: still running after 3000000 steps; the last exception: PendSV of processor 0 at 0x100025ae; pc = 0x1000347c, r0 = 0x20000270
the board was on for 0.033 s; the clock of the processors runs at 125000000 Hz now
```

Zephyr goes on for ever after its greeting, so the run ends when its steps are spent, with exit status 3. That is no mistake. A step is what one of the two processors does next.

With `--serial-script FILE` or `--serial-live FILE` you can talk to a program. Zephyr's shell answers `kernel version` and the like.

### A program that prints over USB

Most programs for the Pico print over USB, so that one cable is enough. `--console usb` puts a computer at that cable:

```sh
semulith board run program.uf2 --board pico-lab-v0 --console usb
```

It does what a real computer does: it resets the device, gives it an address, reads what it says about itself, and opens its serial port. What the program prints there is what you see, and what you type goes to it. If something is
wrong with the USB part of a program, the port does not open, and the command says why. Without `--console usb` the cable gives power only.

A program may be a UF2 file, the form in which it is dropped onto the board, as well as an ELF file. The board takes the blocks of its own chip and leaves those of others.

### What to know

- **The file is written into the flash memory,** from `0x1000_0000`. Its first 256 bytes have to be the second stage with its checksum, as the tools for the board put it there. Without it the boot program finds
  nothing to start, and the command says so.
- **The terminal reads levels, not characters.** It looks at the line in the middle of each bit. A program that sets another rate gives rubbish here too, and the command says at which rate the shortest level would
  have been a bit.
- **The boot program is the project's own.** The one in the real chip may not be passed on as a whole. If you have it from a chip of yours, 16,384 bytes, `--boot-rom FILE` takes it.
- **A program ends** when both processors stay where they are and nothing can come any more. It has crashed when a processor is locked up or stays in its handler for faults: exit status 1.
- **What the command tells you:** how often the light went on, how often the chip started, and what a real board would not show: accesses to a block that is still in its reset, to an address where nothing
  is, or to a block of the chip that has no model yet.
- **Blocks of the chip that have no model yet:** The DMA controller, PWM and SPI; the real-time clock, the analog converter and I²C; the programmable blocks (PIO). A program that needs one of them stops at its first access.
- **Not there yet:** `--save`, snapshots, `semulith board hardware` and `semulith board probe`. The board starts again by itself, so there is no `--restarts`.

## The Raspberry Pi Pico 2

`pico-2-lab-v0` is the board with the chip RP2350. This chip has two pairs of processors, and a program is made for one of them: two Arm ones, or two of the kind Hazard3 for RISC-V. The model has the two for RISC-V. With them
come 520 KiB of RAM, 4 MiB of flash memory, a light at pin 25, the button BOOTSEL, and a serial port at the pins 0 and 1, where a terminal listens at 115,200 bits a second.

### A first program

`examples/pico2/` has a C program that greets, switches the light on, repeats what you type, and ends after Enter:

```c
{{#include ../../../../examples/pico2/hello.c}}
```

`start.s` beside it is what runs before `main`. It begins with five words that every program for this chip needs: by them the boot program knows that this is a program, and for which processors.
`link.ld` says what goes where. With `clang` and `ld.lld`:

```sh
cd examples/pico2
FOR="--target=riscv32-unknown-elf -march=rv32imac_zicsr -mabi=ilp32"
clang $FOR -c start.s -o start.o
clang $FOR -mcmodel=medany -O2 -ffreestanding -c hello.c -o hello.o
ld.lld -T link.ld start.o hello.o -o hello.elf
```

`typed.script` is the one of the HiFive1 above: it waits for the question and types `hi`.

```sh
semulith board run hello.elf --board pico-2-lab-v0 --serial-script typed.script
```

```text
Hello from the Raspberry Pi Pico 2
> hi
bye
board run: ended after 73736 steps; pc = 0x1000006c, a0 = 0x0
the board was on for 0.011 s; the clock of the processors runs at 12000000 Hz now
the light went on 1 times, and is off
```

### What to know

- **Build for RISC-V.** The maker's tools do that with `PICO_PLATFORM=rp2350-riscv`. A file for the Arm processors is refused, and the message says this.
- **With the maker's library (pico-sdk),** add `PICO_RUNTIME_SKIP_INIT_USB_POWER_DOWN=1` to the compile definitions of your program. The library's start looks at the USB block in every program, and USB has no model
  yet: without this setting the run ends with a load access fault. A program built in this way ran with version 2.1.1: `printf` over the serial port, both processors, alarms and a timer, at 150 MHz.
- **Coming from the first Pico?** Three things are different. After a reset every pin is cut off until the program clears bit 8 in the pin's register of `PADS_BANK0`. The addresses of most devices have moved. And the
  processors begin with the ring oscillator, at about 11 MHz, until the program chooses the crystal.
- **A program ends** when both processors stay where they are and nothing can come any more. It has crashed when a processor stays in its handler for exceptions, or when the same exception comes there again: exit status 1.
  A program of the maker's library stops at a breakpoint when it is over, so the report says "breakpoint" for it.
- **What the command tells you:** the same as for the first Pico, and besides that when the boot program has found nothing to start.
- **Blocks of the chip that have no model yet:** the Arm processors, USB, the DMA controller, PWM, SPI, I²C, the analog converter, the programmable blocks (PIO), the fast serial transmitter (HSTX), SHA-256, the random
  numbers, the memory that is written once, and the power manager. An access to one of them is refused, and the report counts it.
- **The flash memory** has the commands of its family. Its own data sheet is not here yet.
- **Not there yet:** `--save`, snapshots, `--boot-rom`, `semulith board hardware` and `semulith board probe`. The board starts again by itself, so there is no `--restarts`.

## The Arduino UNO

`uno-r3-lab-v0` is the Arduino UNO R3 with the chip ATmega328P: a processor of eight bits at 16 MHz, 2 KiB of RAM, 32 KiB of program memory, 1 KiB that keeps its contents (EEPROM), a light at pin 13, a reset button, and
a serial port at the pins 0 and 1, where a terminal listens at 9,600 bits a second.

### Run a program that was built for the board

Take the file that your tools write: the ELF file of `avr-gcc`, or the `.hex` file that the Arduino program makes when you choose *Export compiled Binary*. `examples/uno/` has a C program that greets, repeats what
you type, and ends after Enter:

```c
{{#include ../../../../examples/uno/hello.c}}
```

With `avr-gcc`, which brings its own start and link file:

```sh
avr-gcc -mmcu=atmega328p -Os examples/uno/hello.c -o hello.elf
```

`clang` and `ld.lld` do it too, with the two small files beside the program:

```sh
cd examples/uno
clang --target=avr -mmcu=atmega328p -c start.s -o start.o
clang --target=avr -mmcu=atmega328p -Os -ffreestanding -c hello.c -o hello.o
ld.lld -T link.ld start.o hello.o -o hello.elf
```

`typed.script` is the one of the HiFive1 above: it waits for the question and types `hi`.

```sh
semulith board run hello.elf --board uno-r3-lab-v0 --serial-script typed.script
```

```text
Hello from the Arduino UNO
> hi
bye
board run: ended after 1478833 steps; pc = 0x38, r24 = 0x0
the board was on for 0.107 s
the light went on 1 times, and is off
```

The chip waits 65 milliseconds after the power comes on, as its fuses say, and these are more than a million of the steps. If you build the program with other tools, the numbers of steps and of the last address are a little
different. A `.hex` file of the same program gives the same run:

```sh
llvm-objcopy -O ihex hello.elf hello.hex
semulith board run hello.hex --board uno-r3-lab-v0 --serial-script typed.script
```

### What to know

- **The rate.** The terminal reads 9,600 bits a second, as most examples for the board do. A program that says `Serial.begin(115200)` needs `--serial-rate 115200`. With the wrong rate you get rubbish, as in the serial monitor of a real
  board, and the command says at which rate the shortest level would have been a bit.
- **Most programs for this board never end.** An Arduino program calls its `loop` for ever, so the run ends when its steps are spent, with exit status 3. That is no mistake; `--steps N` sets how many there are. One step is an instruction, and most of
  them take one or two of the 16 million cycles in a second.
- **A program that ends** switches the interrupts off and stays where it is, as every C program does after `main`. The exit status is 0 then. It has crashed, with status 1, when the processor comes to a place where nothing was written, or to a word that is no instruction.
- **The boot loader of the maker is not there.** The program begins at once, and nobody can send a new one over the serial port. If your file has a boot loader in its last 512 bytes, the chip begins with it.
- **What the command tells you:** how often the light went on, how often the chip started, and what a real board would not show: accesses to an address where nothing is, or to a device that the program had shut off to save power.
- **The fuses are those of the board,** also if your file has some: a crystal of 16 MHz, and a reset below 2.7 volts.
- **Not there yet:** options for the button and for voltages at A0 to A5, which a program reads as the level of the pin; keeping the EEPROM after a run; `--save`, snapshots, `semulith board hardware` and `semulith board probe`. The board starts again by itself, so there is no `--restarts`.

## The micro:bit V2

`microbit-v2-lab-v0` is the micro:bit V2 with the chip nRF52833: an Arm processor of the kind Cortex-M4 at 64 MHz with a unit for fractions, 128 KiB of RAM, 512 KiB of flash memory, 25 lights, two buttons, a logo that feels a
finger, a sensor for movement and direction, and a serial line to the USB socket, where a terminal listens at 115,200 bits a second.

### A first program

`examples/microbit/` has a C program that greets, shows a heart, repeats what you type, and ends after Enter:

```c
{{#include ../../../../examples/microbit/hello.c}}
```

`start.s` beside it is what runs before `main`, and `link.ld` says what goes where. With `clang` and `ld.lld`:

```sh
cd examples/microbit
FOR="--target=thumbv7em-none-eabi -mcpu=cortex-m4"
clang $FOR -c start.s -o start.o
clang $FOR -Os -ffreestanding -c hello.c -o hello.o
ld.lld -T link.ld start.o hello.o -o hello.elf
```

`typed.script` is the one of the HiFive1 above: it waits for the question and types `hi`.

```sh
semulith board run hello.elf --board microbit-v2-lab-v0 --serial-script typed.script
```

```text
Hello from the micro:bit
> hi
bye
board run: ended after 80669 steps; pc = 0x12a, r0 = 0x0
the board was on for 0.004 s
what the lights showed last:
 . # . # .
 # # # # #
 # # # # #
 . # # # .
 . . # . .
```

The program lights one row after the other, two thousand times a second. The picture in the report has every light that was on in the last 50 to 100 milliseconds of the board's time, so you see what a person would see. A `.hex` file
of the same program gives the same run:

```sh
llvm-objcopy -O ihex hello.elf hello.hex
semulith board run hello.hex --board microbit-v2-lab-v0 --serial-script typed.script
```

### Run a program that was built for the board

Take the ELF file that your tools write. A program of Zephyr greets like this:

```sh
semulith board run hello_world.elf --board microbit-v2-lab-v0 --steps 1000000
```

```text
*** Booting Zephyr OS build 475e36234317 ***
Hello World! bbc_microbit_v2/nrf52833
board run: still running after 1000000 steps; the last exception: PendSV at 0x3b7e; pc = 0x5316, r0 = 0x20000580
the board was on for 2.639 s
```

Zephyr goes on for ever after its greeting, so the run ends when its steps are spent, with exit status 3. That is no mistake. A step is what the processor does next, or a while in which it sleeps: four microseconds at most.
With `--serial-script FILE` or `--serial-live FILE` you can talk to a program. Zephyr's shell answers `kernel version` and the like.

### Talk to MicroPython

The original MicroPython of the micro:bit V2 runs. Take the file `micropython-microbit-v2.1.2.hex` from [its releases](https://github.com/microbit-foundation/micropython-microbit-v2/releases) and type yourself:

```sh
semulith board run micropython-microbit-v2.1.2.hex --board microbit-v2-lab-v0 \
  --steps 100000000000 --serial-live my.script
```

It asks for a line with `>>>`. `Ctrl-]` ends the run, and then the report shows the lights. A script can type too. With this file, `python.script`,

```text
wait >>> 
type from microbit import *
wait >>> 
type display.show(Image.HEART)
wait >>> 
type print(temperature(), accelerometer.get_values())
wait >>> 
type print([n * n for n in range(8)])
wait >>> 
```

the run gives:

```sh
semulith board run micropython-microbit-v2.1.2.hex --board microbit-v2-lab-v0 \
  --steps 40000000 --serial-script python.script
```

```text
MicroPython v1.18 on 2023-10-30; micro:bit v2.1.2 with nRF52833
Type "help()" for more information.
>>> from microbit import *
>>> display.show(Image.HEART)
>>> print(temperature(), accelerometer.get_values())
25 (0, 0, -1024)
>>> print([n * n for n in range(8)])
[0, 1, 4, 9, 16, 25, 36, 49]
>>> 
board run: still running after 40000000 steps; the last exception: interrupt 9 at 0x4d938; pc = 0x200021ba, r0 = 0xa6
the board was on for 6.148 s
the chip started 3 times
what the lights showed last:
 . # . # .
 # # # # #
 # # # # #
 . # # # .
 . . # . .
accesses to a device of the chip where it has no such register: 1
```

The buttons, `temperature`, `accelerometer`, `pin0.read_analog`, `i2c` and files work. So do `music`, `speech`, `audio`, `neopixel`, `write_analog`, `spi` and `radio`, but nothing shows you yet what the loudspeaker plays or what a pin does, and no
device answers at the pins of `spi`: it reads zeros.
With one board in the run nobody hears what `radio.send` sends, and `radio.receive` answers `None`.
`compass.heading` first wants you to tilt the board until all lights are on, and you cannot do that yet. The logo says that it is touched.

### Let two boards talk

Two programs in Python, for two boards. The first one asks:

```python
from microbit import *
import radio

radio.on()
sleep(500)
radio.send("Are you there?")
while True:
    answer = radio.receive()
    if answer:
        print(answer)
        display.show(Image.HAPPY)
        break
```

The second one answers:

```python
from microbit import *
import radio

radio.on()
while True:
    question = radio.receive()
    if question:
        print("I was asked:", question)
        radio.send("Yes, I am here.")
        display.show(Image.HEART)
        break
```

Write each of them in the [Python editor](https://python.microbit.org) and save it as a `.hex` file. Then put both boards within reach of each other:

```sh
semulith board run ask.hex --by-radio answer.hex --board microbit-v2-lab-v0 --steps 9000000
```

```text
Yes, I am here.
MicroPython v1.18 on 2023-10-30; micro:bit v2.1.2 with nRF52833
Type "help()" for more information.
>>> 
board run: still running after 9000000 steps; the last exception: interrupt 26 at 0x4d938; pc = 0x295e4, r0 = 0x20002dbc
the board was on for 1.360 s
the chip started 3 times
what the lights showed last:
 . . . . .
 . # . # .
 . . . . .
 # . . . #
 . # # # .
accesses to a device of the chip where it has no such register: 1
the other board, with answer.hex: pc = 0x4d938
  the board was on for 1.360 s
  the chip started 3 times
  what the lights showed last:
   . # . # .
   # # # # #
   # # # # #
   . # # # .
   . . # . .
  accesses to a device of the chip where it has no such register: 1
  what it printed:
  | I was asked: Are you there?
  | MicroPython v1.18 on 2023-10-30; micro:bit v2.1.2 with nRF52833
  | Type "help()" for more information.
  | >>> 
```

Behind a program MicroPython waits for somebody who types, so the run ends when its steps are spent. The files of this example were made from the same MicroPython by a script, in the form in which the editor saves them.

### Press a button and tilt the board

A program for this board mostly waits for a finger or a movement. This one waits for button A and for a tilt to the left:

```python
from microbit import *

print('Ready.')
while True:
    if button_a.was_pressed():
        display.show(Image.HAPPY)
        print('Button A.')
    if accelerometer.was_gesture('left'):
        display.show(Image.ARROW_W)
        print('To the left.')
    sleep(20)
```

The file for `--serial-script` can move your hand too. Save this as `hands.script`:

```text
wait Ready.
press a
pause 100
release a
wait Button A.
tilt -1000 0 0
```

```sh
semulith board run feels.hex --serial-script hands.script --board microbit-v2-lab-v0 --steps 16000000
```

```text
Ready.
Button A.
To the left.
board run: still running after 16000000 steps; the last exception: interrupt 9 at 0x4d938; pc = 0x25c76, r0 = 0x2b57d4
the board was on for 2.853 s
the chip started 3 times
what the lights showed last:
 . . # . .
 . # . . .
 # # # # #
 . # . . .
 . . # . .
accesses to a device of the chip where it has no such register: 1
```

Every line waits for the one before it:

| Line | What it does |
| --- | --- |
| `wait TEXT` | waits until the program has printed this text |
| `type TEXT`, `keys HEX` | types a line, or single bytes: `03` is Ctrl-C |
| `press PLACE`, `release PLACE` | puts a finger on `a`, `b`, `logo`, `ring0`, `ring1` or `ring2`, or takes it away |
| `tilt X Y Z` | holds the board in another way. The numbers are what `accelerometer.get_values()` tells, in thousandths of g: `0 0 -1000` lies on a table, `-1000 0 0` on its left side |
| `pause MILLISECONDS` | waits for so long in the time of the board |
| `at STEP` | waits until the program has made so many steps |

MicroPython feels the logo with `pin_logo.is_touched()`. A program that looks at the level of the pin sees 0 while a finger is there.

### Keep what the board measured

MicroPython can keep measurements in the board. On a real one you find them afterwards as `MY_DATA.HTM` on its drive. This program measures five times:

```python
from microbit import *
import log

log.set_labels('heat', 'light')
for _ in range(5):
    log.add(heat=temperature(), light=display.read_light_level())
    sleep(100)
print('Kept.')
```

`--save-data` saves that file after the run:

```sh
semulith board run keep.hex --save-data MY_DATA.HTM --board microbit-v2-lab-v0 --steps 30000000
```

```text
Kept.
MicroPython v1.18 on 2023-10-30; micro:bit v2.1.2 with nRF52833
Type "help()" for more information.
>>> 
board run: still running after 30000000 steps; the last exception: interrupt 26 at 0x4d938; pc = 0x53944, r0 = 0x0
the board was on for 2.959 s
the chip started 3 times
a computer sees the file MY_DATA.HTM with 126976 bytes on the board
accesses to a device of the chip where it has no such register: 1
it is in MY_DATA.HTM
```

Open `MY_DATA.HTM` in a browser. It shows the table:

```text
Time (seconds),heat,light
1.51,25,0
1.61,25,0
1.72,25,0
1.82,25,0
1.93,25,0
```

The board lies in the dark, so its light is always 0. The time begins when the power comes on, and MicroPython needs a second and a half before the program starts. A new run begins with an empty memory. A program that does not use `log` shows a
computer no file, and the command says that it saved none.

### What to know

- **The file is written into the flash memory,** from address 0, where the chip begins, and into the settings beside it that a user can make. A file with nothing for address 0 is refused: it was built to stand behind another
  program, which the file would have to bring along.
- **A program ends** when the processor stays where it is and nothing can come any more but a finger: no timer, no character, no other device at work. The exit status is 0 then. It has crashed, with status 1, when it stays in its
  handler for faults.
- **The chip starts again by itself** when the watchdog bites, when the program asks for it, and when a fault comes in the handler for faults. The report says how often, and where the last such fault was. So there is no `--restarts`.
- **What the command tells you:** the lights, how often the chip started, and what a real board would not show: characters at a rate that the terminal does not read, accesses to an address where nothing is, to a memory that was
  switched off, or to a block of the chip that has no model yet, and a pin that the chip and the board drove to different levels.
- **Two boards that talk by radio:** `--by-radio OTHER.hex` puts a second board with that program a metre away. You see the terminal of the first board while it runs. At the end the command tells about the second one too: where its
  program is, what its lights showed, and what it printed. You can type only at the first board, so what the second one does has to be in its program. The steps that you allow are those of the first board.
- **The board lies still on a table,** its lights up, at 25 degrees, in the magnetic field of the middle of Europe. That is what the sensor measures.
- **Blocks of the chip that have no model yet:** what encrypts for the radio; sound from a microphone or to another chip (PDM and I²S), and USB. A program that needs one of them gets a fault at its first access.
- **A file for both versions of the board,** as the editors on the web save it, runs: the command takes the part for the V2. A file with a part for the V1 only is refused. Programs of MakeCode have not been tried here yet.
- **Not there yet:** options for the buttons, the logo, and how the board is held; the loudspeaker and the microphone; `--save`, snapshots, `semulith board hardware` and `semulith board probe`.

## Trying single instructions

You need no board for that. The book of the AVR processor, in `docs/models/avre-plus-lab-v0/`, has a page "Running a program on it" with a short program that you can change:

```sh
cargo run -p semulith-avr --example avr_first_steps
```

It writes a few instructions as text, runs them one by one, and prints the registers and the flags after each.

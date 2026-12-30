# DOSSIER — `rp2040-usb-lab-v0` (EXPERIMENTAL)

The **USB controller** of Raspberry Pi's RP2040, as a device of the full speed, 12 million bits in a second. Opened by `MCU-RP2040.2` (`2026-12-30`,
[`docs/tasks/MCU-RP2040.md`](../../docs/tasks/MCU-RP2040.md)): the
Pico's cable to a computer ends here. Most programs of the maker speak through it, and the newer ones write to it at their start even if they do not.

## The block

Offsets from the block's base, which the chip puts at `0x5011_0000`, and its memory at `0x5010_0000`. Each register is there three times more, at `+ 0x1000`, `+ 0x2000` and
`+ 0x3000`, where a write toggles, sets and clears single bits.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x000` | `addr_endp` | the address of the device |
| `0x004` | `addr_endp1` | an endpoint that a host asks again and again |
| `0x008` | `addr_endp2` | an endpoint that a host asks again and again |
| `0x00c` | `addr_endp3` | an endpoint that a host asks again and again |
| `0x010` | `addr_endp4` | an endpoint that a host asks again and again |
| `0x014` | `addr_endp5` | an endpoint that a host asks again and again |
| `0x018` | `addr_endp6` | an endpoint that a host asks again and again |
| `0x01c` | `addr_endp7` | an endpoint that a host asks again and again |
| `0x020` | `addr_endp8` | an endpoint that a host asks again and again |
| `0x024` | `addr_endp9` | an endpoint that a host asks again and again |
| `0x028` | `addr_endp10` | an endpoint that a host asks again and again |
| `0x02c` | `addr_endp11` | an endpoint that a host asks again and again |
| `0x030` | `addr_endp12` | an endpoint that a host asks again and again |
| `0x034` | `addr_endp13` | an endpoint that a host asks again and again |
| `0x038` | `addr_endp14` | an endpoint that a host asks again and again |
| `0x03c` | `addr_endp15` | an endpoint that a host asks again and again |
| `0x040` | `main_ctrl` | turns the controller on |
| `0x044` | `sof_wr` | the number of a frame, for a host |
| `0x048` | `sof_rd` | that of the last frame |
| `0x04c` | `sie_ctrl` | the controls of the wires and of endpoint 0 |
| `0x050` | `sie_status` | the state of the wires, and what has happened |
| `0x054` | `int_ep_ctrl` | which endpoints a host asks |
| `0x058` | `buff_status` | which endpoints have a buffer that is done |
| `0x05c` | `buff_cpu_should_handle` | whether that is the second one |
| `0x060` | `ep_abort` | which endpoints shall stop |
| `0x064` | `ep_abort_done` | which have |
| `0x068` | `ep_stall_arm` | lets endpoint 0 refuse |
| `0x06c` | `nak_poll` | a pause of a host |
| `0x070` | `ep_status_stall_nak` | which endpoints have refused, or put the host off |
| `0x074` | `usb_muxing` | what the controller is connected to |
| `0x078` | `usb_pwr` | takes the place of the signals for the supply |
| `0x07c` | `usbphy_direct` | the wires by hand |
| `0x080` | `usbphy_direct_override` | which of them are |
| `0x084` | `usbphy_trim` | the strength of two resistors |
| `0x08c` | `intr` | which causes there are |
| `0x090` | `inte` | which of them interrupt |
| `0x094` | `intf` | which are made to |
| `0x098` | `ints` | which do |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/rp2040_usb.rs`, and the rules that
all devices of the chip share are in `crates/semulith-board/src/rp2040_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `ALIAS-READ` | a read at one of the three other places | an ordinary read |
| `ACCESS-OTHER` | a misaligned access, or one of more than 32 bits | refused |
| `RESERVED` | an offset that the map does not name | reads 0, ignores the write, and counts it |
| `RESERVED-BITS` | the reserved bits | read 0 and ignore writes |
| `MEMORY-START` | the memory after power-on and after a reset | ones, and unchanged |
| `PULL-ASLEEP` | the resistor while `TRANSCEIVER_PD` is set | stays on |
| `POWER-NEEDED` | the controller without `VBUS_DETECTED` | hears nothing |
| `SOFTCON` | `SOFTCON` | the bit holds what is written, and does nothing |
| `RESET-TIME` | how long a bus reset has to last | 2.5 µs |
| `RESET-KEEPS` | what a bus reset changes | no register that a program has written, and no buffer |
| `CONNECT` | when `CONNECTED` is set | from the end of a bus reset to the next one, or until the controller is turned off, loses its power or lets go of the wire |
| `STATE-CLEAR` | `CONNECTED` and `SUSPENDED` after a write of 1 | show the state as before |
| `SUSPEND-TIME` | how long a bus rests before it is suspended | 3 ms |
| `WAKE-TIME` | how long a device wakes its host | 1 ms |
| `WAKE-AWAKE` | waking a bus that is awake | does nothing |
| `LINE-CODES` | the values of `LINE_STATE` | 0 while both wires are low, 1 at rest, 2 while the bus is woken |
| `TURN` | the bits before an answer | 4 |
| `STUFFING` | the bits that are put in after six ones | take no time |
| `SETUP-WRONG` | a setup packet with the wrong kind of data, or another length | has no answer |
| `SETUP-OTHER` | one for another endpoint than 0 | has no answer |
| `SETUP-BUFFERS` | the buffers of endpoint 0 at a setup packet | stay as they are |
| `NO-ACK` | another packet in the place of an acknowledgement | is as good as none |
| `ODD-FULL` | data of the wrong kind without a buffer | is put off, and is no error |
| `STALL-FULL` | an endpoint that refuses and has no buffer | refuses |
| `DISABLED` | an endpoint that is not enabled | does not answer |
| `WHICH-IDLE` | `BUFF_CPU_SHOULD_HANDLE` without a buffer that is done | reads 0 |
| `BOTH-INTERRUPTS` | an endpoint that is told both, every buffer and every two | interrupts for each |
| `DONE-TWICE` | the same buffer done twice before the bit is cleared | is one that is done |
| `ABORT-SILENT` | an isochronous endpoint that is told to stop | does not answer |
| `ABORT-IDLE` | `EP_ABORT_DONE` when nothing is under way | is set at once |
| `TOO-LONG` | data that is longer than its buffer | is stored whole |
| `BEYOND` | a buffer over the end of the memory | goes on at its beginning |
| `OVERFLOW` | `RX_OVERFLOW` | is never set |
| `HANDOVER` | a buffer that is handed over in one write with its length | is taken with that length, and counted |
| `SLOW-CLOCK` | events while `clk_sys` is not faster than `clk_usb` | are all told, however slow it is |
| `DIRECT` | the wires driven by hand | the bits hold what is written, and do nothing |
| `SIMULATION` | `SIM_TIMING` | the bit holds what is written, and does nothing |
| `HOST` | the controller as a host | does nothing, and it is counted that a program wanted one |

## State and scope

The model holds the controls, the memory of 4096 bytes, and how far the device is with its host ([`state.sexp`](state.sexp)). It is given the cycles
of `clk_usb`, and a host that says what it does with the wires. Packets are whole there: their bits have a length in time, and no levels.

There are two sources. What a device has to answer, and how long it waits, stands in the standard of the bus.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 94 rules: 56 the data sheet states, 38 that a board has to answer |
| `contract-obligations.sexp` | the same 94 as promises, each with a positive and a negative check in `crates/semulith-board/src/rp2040_usb/checks.rs` |
| `expectations/` | 23 steps in 3 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |

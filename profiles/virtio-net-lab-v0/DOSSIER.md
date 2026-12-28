# DOSSIER — `virtio-net-lab-v0` (EXPERIMENTAL)

A **network card**: the network device of VIRTIO 1.2 behind registers in memory. Opened by `P7-COMPUTER.4` (`2026-12-24`,
[`docs/tasks/P7-COMPUTER.md`](../../docs/tasks/P7-COMPUTER.md)), so that the laboratory's computer can talk to another one.

> **Claim scope.** EXPERIMENTAL. This dossier is the device's contract, and its model is `crates/semulith-board/src/virtio_net.rs`.
> [`computer-lab-v0`](../computer-lab-v0/DOSSIER.md) composes it. The expected values were derived from the specification and not from the model.

## The source

One ([`sources.sexp`](sources.sexp)): VIRTIO 1.2, Committee Specification 01 of July 2022. The parts that every device needs had been read for the
disk ([`virtio-blk-lab-v0`](../virtio-blk-lab-v0/DOSSIER.md)); section 5.1, the network device, was read whole for this one, except for the legacy interface.

## How a packet goes

The card has two queues in the machine's memory. For a packet that goes out, the driver puts a header of 12 bytes and the packet into memory, enters
them in queue 1, and writes to one register. The device reads the packet, puts it on the wire, gives the entry back and raises its interrupt line.
For what arrives, the driver keeps empty buffers in queue 0. The device writes a header and the packet into the next one, gives it back with
the length of both, and raises its line.

A packet is an Ethernet frame from its destination address to the end of its data: 14 to 1514 bytes. Neither the preamble nor the check sequence of the wire is in it.

| Offset | Registers |
| --- | --- |
| `0x000` to `0x00c` | what this is: a magic number, a version, the kind of device, the vendor |
| `0x010` to `0x024` | the features that the device offers and the driver accepts, 32 at a time |
| `0x030` to `0x050` | the queues: which one, how large it can be and is, whether it is ready, and the notification |
| `0x060`, `0x064` | why the interrupt line is on, and the acknowledgement |
| `0x070` | the flags of the start-up; a store of 0 is a reset |
| `0x080` to `0x0a4` | where the table and the two rings of a queue are, 64 bits each |
| `0x0ac` to `0x0bc` | shared memory, which a network card does not have |
| `0x0fc`, `0x100` on | the configuration: the card's Ethernet address, and its generation |

The 59 rules are in [`requirements.sexp`](requirements.sexp), and [`contract-obligations.sexp`](contract-obligations.sexp) makes each a promise
to a board (contract `virtio-net-v0`, version 0).

## What the source leaves open

Twenty-five records carry the mark `composition_disposition "required"`: the board that composes the device has to answer each with exactly one
decision. `computer-lab-v0` has. The model alone makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `VENDOR` | the vendor's number | `SEML` |
| `ADDRESS-VALUE` | which address the card has | the one that the board gives it |
| `FEATURES-CHOICE` | which optional features there are | one, the address |
| `FEATURES-VERSION` | a driver of the old kind | it does not get past the features |
| `FEATURES-LATE`, `QUEUE-LOCKED`, `EARLY-NOTIFY` | a store that comes too late or too early | nothing, and it is counted |
| `STATUS-CLEAR` | a store that leaves out a flag which is set | that flag stays, those that the store names are set, and it is counted |
| `QUEUE-SIZE` | how large a queue can be | 128 descriptors |
| `QUEUE-RESTART`, `RESET-REST` | where a queue begins again, and what a reset leaves | at 0, and nothing |
| `QUEUE-BROKEN`, `SEND-BROKEN`, `RECEIVE-BROKEN` | a queue or a chain that makes no sense | the device stops and asks for a reset; it looks at every part of a chain first, also at those that the request would not touch |
| `TIME` | when a packet goes out, and when one that has arrived is given to the driver | when the board says so |
| `NOTIFY-LESS` | whether the device spares the driver some notifications | it does not |
| `SEND-OFFLOAD` | a packet whose check sum or segments the device was not asked to complete by a feature | it is sent as it is, and counted |
| `SEND-SIZE` | a packet that is no Ethernet frame | under 14 or over 1514 bytes: not sent, and counted; a short frame is sent as it is. What arrives and is no such frame is lost, and counted |
| `RECEIVE-EMPTY`, `RECEIVE-ROOM` | a packet for which there is no buffer, or one that is too small | it is lost, and counted; the buffer waits for the next |
| `RECEIVE-FILTER` | a packet that is meant for somebody else | it is given to the driver |
| `RECEIVE-REST` | the other fields of the header of a packet that arrived | 0 |
| `ACCESS-OTHER` | an access of a width that the text does not give | refused; the configuration space also answers its bytes and half-words |
| `DIRECTION`, `CONFIG-ABSENT` | registers read or written the wrong way, fields that are not there, and `QueueReset`, which belongs to a feature that is not offered | read 0, ignore the store, and count it |

## State and scope

Beside its registers the model holds its place in each queue, and whether it was notified ([`state.sexp`](state.sexp)). It keeps no packet: what it
takes from the driver is on the wire at once, and what arrives is in the driver's buffer or lost. Out of scope are the legacy interface, the packed queue format, and
every other transport and kind of device.

The flag `FAILED`, by which a driver says that it has given up, is only remembered: the device goes on as before.

## Status

EXPERIMENTAL: 17 steps derived from the specification, 118 checks, a random comparison with a plain second account, and one planted fault at
a time.

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 59 rules: 34 the source states, 25 that a board has to answer |
| `contract-obligations.sexp` | the same 59 as promises, each with a positive and a negative check in `crates/semulith-board/src/virtio_net/checks.rs` |
| `expectations/` | 17 steps in three files: the start-up, packets that go out, packets that arrive |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
| `registers.sexp` | where each register is, how wide it is and how it is accessed; a test compares it with the model |

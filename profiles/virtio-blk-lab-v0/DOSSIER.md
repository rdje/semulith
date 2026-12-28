# DOSSIER — `virtio-blk-lab-v0` (EXPERIMENTAL)

A **disk**: the block device of VIRTIO 1.2 behind registers in memory. Opened by `P7-COMPUTER.2` (`2026-12-24`,
[`docs/tasks/P7-COMPUTER.md`](../../docs/tasks/P7-COMPUTER.md)): a computer that forgets everything when it is switched off is of little use.

> **Claim scope.** EXPERIMENTAL. This dossier is the device's contract, and its model is `crates/semulith-board/src/virtio_blk.rs`.
> [`computer-lab-v0`](../computer-lab-v0/DOSSIER.md) composes it. The expected values were derived from the specification before the model
> existed.

## The source

One ([`sources.sexp`](sources.sexp)): VIRTIO 1.2, Committee Specification 01 of July 2022. It has 282 pages for many kinds of device; the
parts for this one were read whole (sections 2.1 to 2.7, 2.9, 2.10, 3, 4.2, 5.2 and 6). It describes no chip. It is the agreement between a machine and the programs
on it, and Linux has a driver for it.

## How a request goes

The driver puts three things in the machine's memory: a header (read or write, and from which sector), the data or the room for it, and one byte
for the answer. It describes them in a table, enters them in a ring, and writes to one register. The device then does everything else itself. It
reads the table, moves the data between memory and disk, writes the answer, enters the request in a second ring, and raises its interrupt line.

| Offset | Registers |
| --- | --- |
| `0x000` to `0x00c` | what this is: a magic number, a version, the kind of device, the vendor |
| `0x010` to `0x024` | the features that the device offers and the driver accepts, 32 at a time |
| `0x030` to `0x050` | the queue: which one, how large it can be and is, whether it is ready, and the notification |
| `0x060`, `0x064` | why the interrupt line is on, and the acknowledgement |
| `0x070` | the flags of the start-up; a store of 0 is a reset |
| `0x080` to `0x0a4` | where the table and the two rings are, 64 bits each |
| `0x0ac` to `0x0bc` | shared memory, which a disk does not have |
| `0x0fc`, `0x100` on | the configuration: how many sectors of 512 bytes the disk has, and its generation |

The 58 rules are in [`requirements.sexp`](requirements.sexp), and [`contract-obligations.sexp`](contract-obligations.sexp) makes each a promise
to a board (contract `virtio-blk-v0`, version 0).

## What the source leaves open

Twenty-one records carry the mark `composition_disposition "required"`: the board that composes the device has to answer each with exactly one
decision. `computer-lab-v0` has. The model alone makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `VENDOR`, `ID-STRING` | the vendor's number, and the disk's name | `SEML`, and `semulith-lab-disk` |
| `FEATURES-CHOICE` | which optional features there are | one, the number of data parts in a request (126) |
| `FEATURES-VERSION` | a driver of the old kind | it does not get past the features |
| `FEATURES-LATE`, `QUEUE-LOCKED`, `EARLY-NOTIFY` | a store that comes too late or too early | nothing, and it is counted |
| `STATUS-CLEAR` | a store that leaves out a flag which is set | that flag stays, those that the store names are set, and it is counted |
| `QUEUE-SIZE` | how large the queue can be | 128 descriptors |
| `QUEUE-RESTART`, `RESET-REST` | where a queue begins again, and what a reset leaves | at 0, and nothing but the disk |
| `QUEUE-BROKEN`, `REQUEST-SHORT` | a queue or a request that makes no sense | the device stops and asks for a reset; it looks at every part of a chain first, also at those that the request would not touch |
| `TIME`, `ORDER` | when requests are carried out, and in which order | when the board lets it, one after another as they came |
| `NOTIFY-LESS` | whether the device spares the driver some notifications | it does not |
| `BEYOND` | a request that does not fit the disk | it fails, and nothing of it is carried out |
| `POWER-LOSS` | a write that was not yet stable when the power went | it is lost |
| `ACCESS-OTHER` | an access of a width that the text does not give | refused; the configuration space also answers its bytes and half-words |
| `DIRECTION`, `CONFIG-ABSENT` | registers read or written the wrong way, fields that are not there, and `QueueReset`, which belongs to a feature that is not offered | read 0, ignore the store, and count it |

## What is stable

A disk may keep a write to itself for a while, and a driver that wants to be sure sends a flush. The model takes this at its word: what was written
since the last flush is gone when the power goes. So a program that forgets to flush fails here, as it may on real hardware.

## A disk that can only be read

Whoever builds the machine may make the disk one that can only be read (`VirtioBlk::read_only`). It then offers `VIRTIO_BLK_F_RO`, refuses every
write with status 1, and stays as it is, also for a driver that has not looked at the feature.

## State and scope

Beside its registers the model holds the disk in two parts, stable and not, its place in the queue, and whether it was notified
([`state.sexp`](state.sexp)). Out of scope are the legacy interface, the packed queue format, and every other transport and kind of device.

The flag `FAILED`, by which a driver says that it has given up, is only remembered: the device goes on as before.

## Status

EXPERIMENTAL: 26 steps derived from the specification, 116 checks, a random comparison with a plain second account, and one planted fault at
a time.

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 58 rules: 37 the source states, 21 that a board has to answer |
| `contract-obligations.sexp` | the same 58 as promises, each with a positive and a negative check in `crates/semulith-board/src/virtio_blk/checks.rs` |
| `expectations/` | 26 steps in five files: the start-up, reads, the other requests, a loss of power, a disk that can only be read |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |
| `registers.sexp` | where each register is, how wide it is and how it is accessed; a test compares it with the model |

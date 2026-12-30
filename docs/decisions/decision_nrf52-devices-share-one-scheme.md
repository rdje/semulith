# What the devices of the nRF52833 share is written once

- Date: `2026-12-30`
- Status: accepted
- Leaf: `MCU-NRF52833.2`

## The question

The chip has more than thirty devices. Section 6.1 of its product specification says how all of them are used: tasks, events, shortcuts, one interrupt.
Does each model bring that itself, as the devices of the FE310 and of the RP2040 did?

## What was found

The maker's description of all registers for tools, `nrf52833.svd`, was read by a program, and the overviews in the product specification by another.
Without one exception:

- task `n` has its register at `4 n`, and event `n` at `0x100 + 4 n`;
- bit `n` of `INTENSET`, `INTENCLR` and `INTEN` belongs to event `n`;
- each shortcut joins an event of the device to a task of the same device, by one bit of `SHORTS`;
- the number of a device's interrupt is the number of its block of 4 KiB.

## Decided

One module, `nrf52_bus`, has the registers of tasks, events, shortcuts and interrupts, and the rules of section 6.1. A device says which signals it has,
what each of its tasks does, and what its own registers are.

The rules of section 6.1 still stand in the dossier of every device, because a board needs the whole contract of a device in one place. Their
examinations and the wrong devices that they have to find are written once too, and run for each device with its own signals.

The specification leaves some points of the scheme open. The answers are the same for all devices, and each dossier names them as choices:

| What is open | What the model does |
| --- | --- |
| a write of anything but 1 to a task | nothing starts |
| a write of anything but 0 to an event | nothing changes |
| a read of a task | 0, and it is counted as an access that reaches nothing |
| the time until a cleared interrupt is gone, 'up to four CPU clock cycles' | none |
| an access that is not one of 32 bits, or is misaligned | refused, which the processor sees as a bus fault |

## Rejected

- **A table of signals as data for each device, made from the maker's file.** The file may be copied, but then the model would be right by the same
  source as its test. The signals are written by hand in the dossier, and a program compares them with both sources.
- **A shared module for all chips.** The FE310 and the RP2040 have no scheme of this kind. The other chips of the nRF52 family have it, and the module
  carries their name.
- **A delay of four cycles for a cleared interrupt.** The specification gives a limit, not a time. A program that relies on the end of the request
  within these four cycles is wrong on the chip and right in the model; the dossier says so.

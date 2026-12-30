# DOSSIER — `atmega328p-converter-lab-v0` (EXPERIMENTAL)

**The analog-to-digital converter** of Microchip's ATmega328P, the microcontroller of the Arduino UNO. Opened by `MCU-AVR.2` (`2026-12-30`,
[`docs/tasks/MCU-AVR.md`](../../docs/tasks/MCU-AVR.md)): how a
voltage becomes a number, when that happens, and how long it takes.

## The block

Addresses among the data. No register has an address for IN and OUT.

| Offset | Register | What it is |
| --- | --- | --- |
| `0x078` | `adcl` | the result, lower part |
| `0x079` | `adch` | the result, upper part |
| `0x07a` | `adcsra` | power, start, flag and rate |
| `0x07b` | `adcsrb` | what starts a conversion |
| `0x07c` | `admux` | the voltage and the reference |
| `0x07e` | `didr0` | the pins that are cut off from their port |

The expected reads in `expectations/` were derived from the data sheet by hand, before a program ran. The model is `crates/semulith-board/src/atmega328p_converter.rs`, and the rules that
all devices of the chip share are in `crates/semulith-board/src/atmega328p_bus.rs`.

## What the source leaves open

These records carry the mark `composition_disposition "required"`: a board that composes the block has to answer each with exactly one
decision. Until one does, the model makes the choice on the right.

| Record | What is open | What the model does |
| --- | --- | --- |
| `EXACT` | the converter | makes no error, and leaves out what is less than a step |
| `ABOVE` | a voltage from the reference on | gives 0x3ff |
| `CHANNEL-RESERVED` | the reserved channels | have 0 V |
| `REFERENCE-RESERVED` | the reserved reference | is the pin AREF |
| `CLOCK-PHASE` | the first rising edge | comes half a period after the prescaler has started |
| `FLAG-TOGETHER` | the end of a conversion in the cycle of a one written to ADIF | wins |
| `START-OFF` | a one written to ADSC while ADEN is 0 | does nothing |
| `START-AGAIN` | a one written to ADSC during a conversion | does nothing |
| `TRIGGER-BIT` | ADSC | is 1 from the cycle on in which the flag is seen |
| `CHANGE` | another rate | has its effect at once |

## State and scope

The model holds four registers, a result, the prescaler, and the conversion on its way
([`state.sexp`](state.sexp)). It gets the voltages in each cycle, and has no error of its own.

## Status

| Document | Holds |
| --- | --- |
| `requirements.sexp` | 37 rules: 27 the data sheet states, 10 that a board has to answer |
| `contract-obligations.sexp` | the same 37 as promises, each with a positive and a negative check in `crates/semulith-board/src/atmega328p_converter/checks.rs` |
| `expectations/` | 15 steps in 3 files |
| `registers.sexp` | where each register is and how it is accessed; a test compares it with the model |
| `sources.sexp`, `state.sexp`, `profile.sexp`, `identity.sexp` | the pin, the state, the decisions, the release identity |

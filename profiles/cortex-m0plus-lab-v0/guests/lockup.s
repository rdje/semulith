@ lockup.s: A fault within the handler of a fault (MCU-RP2040.1, 2026-12-29).
@ What each step does is in lockup.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1, 0, hard+1, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0, 0
.org 0xc0
start: udf #1
hard: udf #2

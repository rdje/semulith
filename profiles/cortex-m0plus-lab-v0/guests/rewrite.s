@ rewrite.s: A program writes an instruction, runs it, changes it and runs it again (MCU-RP2040.1, 2026-12-29).
@ What each step does is in rewrite.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1
.org 0xc0
start:
  ldr r3, =0x20000000
  ldr r1, =0x47702001
  str r1, [r3, #0]
  dsb
  isb
  adds r4, r3, #1
  blx r4
one: movs r1, #2
  strb r1, [r3, #0]
  dsb
  isb
  blx r4
two: b two

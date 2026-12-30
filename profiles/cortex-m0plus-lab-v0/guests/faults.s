@ faults.s: What a program must not do, and how its handler goes on (MCU-RP2040.1, 2026-12-29).
@ What each step does is in faults.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1, 0, hard+1, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0, 0
.org 0xc0
start:
  movs r5, #2
  udf #1
a1: bkpt #2
a2: movs r0, #1
  ldr r1, [r0, #0]
a3: ldr r0, =0x60000000
  ldr r1, [r0, #0]
a4: .hword 0xbc00
a5: ldr r0, =0xe000ed00
  ldrb r1, [r0, #0]
a6: movs r5, #4
  udf.w #3
a7: movs r0, #0xc0
  bx r0
@ the handler goes on r5 bytes behind the instruction
hard: ldr r4, [sp, #24]
  adds r4, r4, r5
  str r4, [sp, #24]
  bx lr

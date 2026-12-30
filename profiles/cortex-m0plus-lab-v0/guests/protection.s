@ protection.s: A program without privilege, and three regions that say what it may do (MCU-RP2040.1, 2026-12-29).
@ What each step does is in protection.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1, 0, hard+1, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0, 0
.org 0xc0
start:
  ldr r0, =0xe000ed94
  ldr r1, =0x10
  ldr r2, =0x0600001f
  str r1, [r0, #8]
  str r2, [r0, #12]
  ldr r1, =0x20000011
  ldr r2, =0x1300001f
  str r1, [r0, #8]
  str r2, [r0, #12]
  ldr r1, =0x20000112
  ldr r2, =0x0100000f
  str r1, [r0, #8]
  str r2, [r0, #12]
  ldr r3, =0x20000100
  movs r4, #1
  str r4, [r3, #0]
  str r4, [r0, #0]
  ldr r5, [r3, #0]
  msr control, r4
  isb
  ldr r5, [r3, #0]
b1: movs r6, #4
  ldr r5, [r6, #0]
  str r4, [r6, #0]
b2: ldr r6, =0xe000e010
  ldr r5, [r6, #0]
b3: ldr r6, =0x20000201
  bx r6
hard: ldr r7, [sp, #24]
  adds r7, #2
  str r7, [sp, #24]
  bx lr

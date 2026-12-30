@ groups.s: Priorities in two parts, and a mask with a number (ARM-ALL.2, 2026-12-30).
@ What each step does is in groups.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word first+1, second+1, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
start:
  ldr r0, =0xe000e100
  movs r1, #3
  str r1, [r0]
  ldr r2, =0xe000ed0c
  ldr r3, =0x05fa0500
  str r3, [r2]
  ldr r3, [r2]
  ldr r2, =0xe000e400
  movw r3, #0x4060
  str r3, [r2]
  ldr r4, =0xe000ef00
  movs r5, #1
  movs r6, #0
  movs r7, #0x40
  msr basepri, r7
  str r6, [r4]
  str r5, [r4]
  msr basepri, r6
done: b done
second: bx lr
first: str r5, [r4]
  movs r7, #1
  bx lr

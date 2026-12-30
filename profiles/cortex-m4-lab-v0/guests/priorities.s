@ priorities.s: Three interrupts at once, one after the other and one within another (ARM-ALL.2, 2026-12-30).
@ What each step does is in priorities.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, last+1, 0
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
  ldr r2, =0xe000e400
  movw r3, #0x4080
  str r3, [r2]
  ldr r2, =0xe000ed20
  mov r3, #0xe00000
  str r3, [r2]
  ldr r2, =0xe000ed04
  mov r3, #0x10000000
  ldr r4, =0xe000e200
  movs r5, #2
  cpsid i
  str r1, [r4]
  str r3, [r2]
  cpsie i
done: b done
second: movs r7, #1
  bx lr
first: movs r7, #2
  bx lr
last: str r5, [r4]
  movs r7, #3
  bx lr

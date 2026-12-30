@ tick.s: The timer counts cycles, and its interrupt waits for a mask to go (ARM-ALL.2, 2026-12-30).
@ What each step does is in tick.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, tick+1
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
start:
  ldr r0, =0xe000e010
  movs r1, #40
  str r1, [r0, #4]
  str r1, [r0, #8]
  movs r2, #7
  mov r4, #0xffffffff
  movs r5, #1
  cpsid i
  str r2, [r0]
  ldr r3, [r0, #8]
  udiv r6, r4, r5
  udiv r6, r4, r5
  udiv r6, r4, r5
  nop
  ldr r3, [r0]
  ldr r3, [r0]
  cpsie i
done: b done
tick: ldr r3, [r0, #8]
  movs r2, #0
  str r2, [r0]
  ldr r3, [r0, #8]
  bx lr

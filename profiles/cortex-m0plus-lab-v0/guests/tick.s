@ tick.s: The timer counts cycles, and its interrupt waits for a mask to go (MCU-RP2040.1, 2026-12-29).
@ What each step does is in tick.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, tick+1, 0, 0
.org 0xc0
start:
  ldr r0, =0xe000e010
  movs r1, #24
  str r1, [r0, #4]
  str r1, [r0, #8]
  movs r2, #7
  cpsid i
  str r2, [r0, #0]
  ldr r3, [r0, #8]
  dsb
  dsb
  dsb
  dsb
  dsb
  dsb
  dsb
  nop
  cpsie i
done: b done
tick: ldr r3, [r0, #0]
  ldr r3, [r0, #0]
  movs r2, #0
  str r2, [r0, #0]
  ldr r3, [r0, #8]
  bx lr

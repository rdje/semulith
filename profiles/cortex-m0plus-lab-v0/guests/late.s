@ late.s: An interrupt that comes within an instruction, and one that comes while another begins (MCU-RP2040.1, 2026-12-29).
@ What each step does is in late.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, tick+1, low+1, 0
.org 0xc0
start:
  ldr r0, =0xe000e010
  movs r1, #6
  str r1, [r0, #4]
  movs r1, #200
  movs r7, #7
  str r7, [r0, #0]
  str r1, [r0, #4]
  push {r0, r1, r7}
  ldr r2, =0xe000e400
  movs r3, #0xc0
  str r3, [r2, #0]
  ldr r2, =0xe000e100
  movs r3, #1
  str r3, [r2, #0]
  adds r2, #255
  adds r2, #1
  movs r1, #10
  str r1, [r0, #4]
  str r1, [r0, #8]
  movs r1, #200
  str r7, [r0, #0]
  str r1, [r0, #4]
  str r3, [r2, #0]
done: b done
tick: ldr r0, =0xe000e010
  movs r1, #0
  str r1, [r0, #0]
  bx lr
low: movs r5, #1
  bx lr

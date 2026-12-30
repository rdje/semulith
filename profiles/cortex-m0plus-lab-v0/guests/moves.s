@ moves.s: Registers get values, from numbers and from each other (MCU-RP2040.1, 2026-12-29).
@ What each step does is in moves.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1
.org 0xc0
start:
  movs r0, #0x80
  movs r1, #0
  mov r8, r0
  mov r2, r8
  movs r3, r1
  mvns r4, r1
  mvns r5, r4
  ldr r6, =0x8081f2f3
  sxtb r7, r6
  sxth r7, r6
  uxtb r7, r6
  uxth r7, r6
  rev r7, r6
  rev16 r7, r6
  revsh r7, r6
  sxtb r7, r0
  sxth r7, r0
done: b done

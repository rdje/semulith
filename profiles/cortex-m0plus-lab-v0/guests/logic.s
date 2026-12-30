@ logic.s: Bits combined and shifted, and the bit that falls out (MCU-RP2040.1, 2026-12-29).
@ What each step does is in logic.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1
.org 0xc0
start:
  ldr r0, =0xf0f0a5a5
  ldr r1, =0x0ff0ffff
  movs r3, r0
  ands r3, r1
  movs r3, r0
  orrs r3, r1
  movs r3, r0
  eors r3, r1
  bics r3, r0
  tst r3, r1
  movs r2, #0
  tst r3, r2
  lsls r4, r0, #4
  lsrs r4, r0, #4
  asrs r4, r0, #4
  lsrs r4, r0, #32
  asrs r4, r0, #32
  movs r5, #1
  lsls r4, r5
  movs r5, #32
  lsrs r4, r5
  movs r4, r0
  movs r5, #33
  lsls r4, r5
  movs r4, r0
  movs r5, #40
  asrs r4, r5
  movs r4, r0
  movs r5, #8
  rors r4, r5
  movs r5, #32
  rors r4, r5
  movs r5, #0
  lsls r4, r5
  lsrs r4, r5
done: b done

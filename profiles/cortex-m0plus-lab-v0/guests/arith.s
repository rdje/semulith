@ arith.s: Sums and differences, and what the four flags say of them (MCU-RP2040.1, 2026-12-29).
@ What each step does is in arith.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1
.org 0xc0
start:
  ldr r0, =0x7fffffff
  movs r1, #1
  adds r2, r0, r1
  adds r2, r2, r2
  movs r3, #5
  adcs r3, r1
  adds r3, r3, #7
  adds r3, #242
  subs r4, r3, r1
  subs r4, r4, #7
  subs r4, #249
  sbcs r4, r1
  rsbs r5, r4, #0
  muls r5, r3, r5
  cmp r5, #0
  cmp r1, r3
  mov r9, r3
  cmp r9, r3
  cmn r4, r5
  add r9, r5
  add r5, r9
  adr r6, there
  sub sp, sp, #16
  add r7, sp, #8
  add sp, sp, #8
  add r1, sp, r1
  movs r0, #8
  add sp, r0
done: b done
.balign 4
there: .word 0

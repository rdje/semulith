@ parallel.s: Two halves or four bytes at once, and the GE flags (ARM-ALL.2, 2026-12-30).
@ What each step does is in parallel.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1
.org 0x100
start:
  ldr r0, =0x7fff8001
  ldr r1, =0x0001ffff
  ldr r2, =0x7f80ff01
  ldr r3, =0x01ff0180
  sadd16 r4, r0, r1
  ssub16 r4, r0, r1
  sasx r4, r0, r1
  ssax r4, r0, r1
  uadd16 r4, r0, r1
  usub16 r4, r0, r1
  uasx r4, r0, r1
  usax r4, r0, r1
  qadd16 r4, r0, r1
  qsub16 r4, r0, r1
  qasx r4, r0, r1
  qsax r4, r0, r1
  shadd16 r4, r0, r1
  shsub16 r4, r0, r1
  shasx r4, r0, r1
  shsax r4, r0, r1
  uhadd16 r4, r0, r1
  uhsub16 r4, r0, r1
  uhasx r4, r0, r1
  uhsax r4, r0, r1
  uqadd16 r4, r0, r1
  uqsub16 r4, r0, r1
  uqasx r4, r0, r1
  uqsax r4, r0, r1
  sadd8 r4, r2, r3
  ssub8 r4, r2, r3
  uadd8 r4, r2, r3
  qadd8 r4, r2, r3
  qsub8 r4, r2, r3
  shadd8 r4, r2, r3
  shsub8 r4, r2, r3
  uhadd8 r4, r2, r3
  uhsub8 r4, r2, r3
  uqadd8 r4, r2, r3
  uqsub8 r4, r2, r3
  usub8 r4, r2, r3
  sel r4, r2, r3
  usad8 r4, r2, r3
  usada8 r5, r2, r3, r4
  pkhbt r4, r0, r1, lsl #8
  pkhtb r4, r0, r1, asr #4
  sxtab r4, r0, r3
  sxtah r4, r0, r1
  uxtab r4, r0, r3
  uxtah r4, r0, r1
  sxtab16 r4, r0, r3
  uxtab16 r4, r0, r3, ror #8
done: b done

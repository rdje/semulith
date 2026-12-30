@ logic.s: Bits combined and shifted, and the bit that falls out (ARM-ALL.2, 2026-12-30).
@ What each step does is in logic.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1
.org 0x100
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
  movs r5, #40
  asrs r4, r5
  movs r4, r0
  movs r5, #8
  rors r4, r5
  movs r5, #0
  lsls r4, r5
  and r2, r0, r1
  ands r2, r0, r1, lsl #8
  and r2, r0, #0xff
  ands r2, r0, #0xff0000
  orr r2, r0, r1
  orrs r2, r5, r1, lsr #1
  orr r2, r5, #0x80000000
  orrs r2, r5, #0x80000000
  orn r2, r5, r1
  orns r2, r5, r1
  orn r2, r5, #0xff
  orns r2, r5, #0xffffffff
  eor r2, r0, r1
  eors r2, r0, r0, ror #16
  eor r2, r0, #0xff00ff00
  eors r2, r1, #0x0ff00000
  bic r2, r0, r1
  bics r2, r0, r1, lsl #4
  bic r2, r0, #0xf0000000
  bics r2, r1, #0xff
  tst r0, #0x80000000
  tst r0, r1, lsl #1
  teq r0, #0xf0
  teq r0, r0
  lsl r2, r0, #8
  lsls r8, r0, #1
  lsr r2, r0, #16
  lsrs r8, r0, #1
  asr r2, r0, #28
  asrs r8, r0, #4
  ror r2, r0, #4
  rors r8, r0, #1
  rrx r2, r1
  rrxs r2, r1
  movs r5, #4
  lsl r2, r0, r5
  lsls r2, r0, r5
  lsr r2, r0, r5
  lsrs r2, r0, r5
  asr r2, r0, r5
  asrs r2, r0, r5
  ror r2, r0, r5
  rors r2, r0, r5
done: b done

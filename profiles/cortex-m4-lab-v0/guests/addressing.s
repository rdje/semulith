@ addressing.s: Every way to name a place in memory (ARM-ALL.2, 2026-12-30).
@ What each step does is in addressing.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1
.org 0x100
start:
  ldr r8, =0x20000100
  ldr r1, =0x8899aabb
  movs r2, #3
  str r1, [r8]
  str r1, [r8, #-4]
  str r1, [r8, #4]!
  str r1, [r8], #-4
  strh r1, [r8, #8]
  strh r1, [r8, #-2]
  strh r1, [r8, #10]!
  strh r1, [r8], #-10
  strb r1, [r8, #12]
  strb r1, [r8, #-1]
  strb r1, [r8, #13]!
  strb r1, [r8], #-13
  str r1, [r8, r2, lsl #2]
  strh r1, [r8, r2, lsl #1]
  strb r1, [r8, r2]
  ldr r3, [r8]
  ldr r3, [r8, #-4]
  ldr r3, [r8, #4]!
  ldr r3, [r8], #-4
  ldr r3, [r8, r2, lsl #2]
  ldrh r3, [r8, #2]
  ldrh r3, [r8, #-2]
  ldrh r3, [r8, #6]!
  ldrh r3, [r8], #-6
  ldrh r3, [r8, r2, lsl #1]
  ldrb r3, [r8, #2]
  ldrb r3, [r8, #-4]
  ldrb r3, [r8, #1]!
  ldrb r3, [r8], #-1
  ldrb r3, [r8, r2]
  ldrsb r3, [r8, #2]
  ldrsb r3, [r8, #-3]
  ldrsb r3, [r8, #12]!
  ldrsb r3, [r8], #-12
  ldrsb r3, [r8, r2, lsl #1]
  ldrsh r3, [r8, #2]
  ldrsh r3, [r8, #-4]
  ldrsh r3, [r8, #14]!
  ldrsh r3, [r8], #-14
  ldrsh r3, [r8, r2, lsl #1]
  ldr r9, konst
  ldrb r3, konst
  ldrh r3, konst
  ldrsb r3, konst
  ldrsh r3, konst
  ldrd r3, r4, konst
  strt r4, [r8, #16]
  strht r4, [r8, #20]
  strbt r4, [r8, #22]
  ldrt r3, [r8, #16]
  ldrht r3, [r8, #20]
  ldrbt r3, [r8, #22]
  ldrsht r3, [r8]
  ldrsbt r3, [r8]
  ldr r3, [r8, #1]
  str r4, [r8, #17]
  ldrh r3, [r8, #19]
  pld [r8, #4]
  pld [r8, #-4]
  pld [r8, r2, lsl #2]
  pld konst
  pli [r8, #4]
  pli [r8, #-4]
  pli [r8, r2, lsl #2]
  pli konst
.hword 0xf8b8, 0xf004
.hword 0xf838, 0xfc04
.hword 0xf838, 0xf002
.hword 0xf8bf, 0xf004
done: b done
.balign 4
konst: .word 0x8091a2b3, 0x11223344

@ lists.s: Lists of registers, pairs, and accesses that belong together (ARM-ALL.2, 2026-12-30).
@ What each step does is in lists.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1
.org 0x100
start:
  ldr r0, =0x20000200
  movs r1, #1
  movs r2, #2
  movs r3, #3
  mov r9, #9
  stm r0, {r1, r2, r9}
  stm r0!, {r1, r3, r9}
  stmdb r0, {r2, r3}
  stmdb r0!, {r1, r9}
  ldm r0, {r4, r5}
  ldm r0!, {r4, r10}
  ldmdb r0, {r4, r5}
  ldmdb r0!, {r5, r11}
  strd r2, r3, [r0, #12]
  strd r1, r9, [r0, #-4]
  strd r2, r3, [r0, #4]!
  strd r3, r2, [r0], #-8
  ldrd r4, r5, [r0]
  ldrd r4, r5, [r0, #8]!
  ldrd r5, r4, [r0], #-8
  ldrd r4, r5, [r0, #16]
  push {r1, r9}
  push {r9}
  pop {r12}
  pop {r4, r12}
  ldrex r4, [r0, #4]
  strex r5, r2, [r0, #4]
  strex r5, r3, [r0, #4]
  ldrexb r4, [r0]
  strexb r5, r3, [r0]
  ldrexh r4, [r0]
  strexh r5, r2, [r0]
  ldrex r4, [r0]
  clrex
  strex r5, r3, [r0]
done: b done

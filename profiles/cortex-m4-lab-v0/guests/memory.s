@ memory.s: Loads and stores of each size, and lists of registers, in their short forms (ARM-ALL.2, 2026-12-30).
@ What each step does is in memory.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1
.org 0x100
start:
  ldr r0, =0x20000000
  ldr r1, =0x8899aabb
  movs r2, #8
  str r1, [r0]
  str r1, [r0, r2]
  ldr r3, [r0, #8]
  ldr r3, [r0, r2]
  strh r1, [r0, #4]
  movs r4, #6
  strh r1, [r0, r4]
  strb r1, [r0, #3]
  movs r5, #1
  strb r1, [r0, r5]
  ldrh r3, [r0, #2]
  ldrh r3, [r0, r2]
  ldrb r3, [r0, #2]
  ldrb r3, [r0, r5]
  ldrsb r3, [r0, r5]
  ldrsh r3, [r0, r2]
  sub sp, #8
  str r3, [sp, #4]
  ldr r6, [sp, #4]
  movs r7, #77
  mov lr, r7
  push {r1, r2, lr}
  pop {r6, r7}
  stm r0!, {r1, r2, r5}
  subs r0, #12
  ldm r0!, {r3, r4}
  ldm r0, {r0, r6}
  ldr r1, =0x20000010
  stm r1!, {r0, r1}
done: b done

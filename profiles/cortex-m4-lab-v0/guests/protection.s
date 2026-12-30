@ protection.s: A program without privilege, and three regions that say what it may do (ARM-ALL.2, 2026-12-30).
@ What each step does is in protection.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1, 0, 0, mem+1, mem+1, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
start:
  ldr r8, =0xe000ed28
  mov r5, #0x70000
  str r5, [r8, #-4]
  movs r5, #2
  ldr r0, =0xe000ed94
  ldr r1, =0x10
  ldr r2, =0x600001f
  strd r1, r2, [r0, #8]
  ldr r1, =0x20000011
  ldr r2, =0x1300001f
  strd r1, r2, [r0, #8]
  ldr r1, =0x20000112
  ldr r2, =0x100020f
  strd r1, r2, [r0, #8]
  ldr r3, =0x20000100
  movs r6, #1
  strd r6, r5, [r3, #28]
  str r6, [r0]
  ldr r1, [r3, #28]
  msr control, r6
  isb
  ldr r1, [r3, #32]
  ldr r1, [r3, #28]
b1:
  movs r2, #4
  ldr r1, [r2]
  str r6, [r2]
b2:
  ldr r2, =0xe000e010
  ldr r1, [r2]
b3:
  movs r5, #4
  ldrt r1, [r3, #28]
b4:
  ldr r2, =0x20000201
  bx r2
done: b done
mem: ldr r4, [r8]
  str r4, [r8]
  ldr r7, [sp, #24]
  add r7, r5
  str r7, [sp, #24]
  bx lr

@ itself.s: What the processor says of itself: the choices that its maker had (ARM-ALL.2, 2026-12-30).
@ What each step does is in itself.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1
.org 0x100
start:
  ldr r0, =0xe000ed00
  ldr r1, [r0]
  mov r2, #0xffffffff
  str r2, [r0, #8]
  ldr r1, [r0, #8]
  movs r3, #0
  str r3, [r0, #8]
  ldr r1, [r0, #20]
  ldr r1, [r0, #64]
  ldr r1, [r0, #100]
  ldr r0, =0xe000ed90
  ldr r1, [r0]
  ldr r0, =0xe000e100
  str r2, [r0]
  str r2, [r0, #4]
  ldr r1, [r0, #4]
  ldr r0, =0xe000e400
  str r2, [r0]
  ldr r1, [r0]
  strb r3, [r0, #1]
  ldr r1, [r0]
  ldr r0, =0xe000e010
  str r2, [r0, #4]
  ldr r1, [r0, #4]
  ldr r0, =0xe0001000
  str r2, [r0]
  ldr r1, [r0]
done: b done

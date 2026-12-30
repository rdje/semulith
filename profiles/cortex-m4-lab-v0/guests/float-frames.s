@ float-frames.s: Exceptions while a program uses the floating-point unit (ARM-ALL.2, 2026-12-30).
@ What each step does is in float-frames.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1, 0, open+1, 0, 0, 0, 0
.word 0, 0, 0, uses+1, 0, 0, quiet+1, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
start:
first:
  vmov.f32 s0, #1.0
again:
@ here the program goes on: the instruction runs once more
  vmov.f32 s16, #2.0
  vcmp.f32 s0, s16
  svc #1
  svc #2
  ldr r4, =0xe000ed04
  mov r5, #0x10000000
  str r5, [r4]
  vadd.f32 s0, s0, s16
done: b done
open: ldr r0, =0xe000ed28
  ldr r1, [r0]
  mov r1, #0xf00000
  str r1, [r0, #96]
  dsb
  isb
  bx lr
uses: ldr r2, =0xe000ef34
  ldr r3, [r2]
  ldr r3, [r2, #4]
  vmov.f32 s0, #3.0
  ldr r3, [r2]
  bx lr
quiet: movs r6, #1
  bx lr

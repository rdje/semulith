@ calls.s: A program calls the system, from both stacks, from one that is not aligned, and from within a block (ARM-ALL.2, 2026-12-30).
@ What each step does is in calls.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, serve+1, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
start:
  movs r0, #1
  movs r1, #2
  movs r2, #3
  movs r3, #4
  svc #7
one:
  sub sp, #4
  svc #8
two:
  ldr r5, =0x20001000
  msr psp, r5
  movs r5, #2
  msr control, r5
  svc #9
three:
  itt eq
  svceq #1
  moveq r6, #1
  itt ne
  svcne #6
four:
  movne r6, #1
done: b done
@ the number of the call goes to the caller's r0
serve: tst lr, #4
  ite eq
  mrseq r4, msp
  mrsne r4, psp
  ldr r5, [r4, #24]
  ldrb r5, [r5, #-2]
  str r5, [r4]
  bx lr

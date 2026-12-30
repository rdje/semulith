@ calls.s: A program calls the system, from both stacks and from one that is not aligned (MCU-RP2040.1, 2026-12-29).
@ What each step does is in calls.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, serve+1, 0, 0, 0, 0, 0, 0
.org 0xc0
start:
  movs r0, #1
  movs r1, #2
  movs r2, #3
  movs r3, #4
  svc #7
one: sub sp, sp, #4
  svc #8
two: ldr r5, =0x20001000
  msr psp, r5
  movs r5, #2
  msr control, r5
  svc #9
three: b three
@ the number of the call goes to the caller's r0
serve: mov r5, lr
  movs r6, #4
  tst r5, r6
  beq main
  mrs r4, psp
  b both
main: mrs r4, msp
both: ldr r6, [r4, #24]
  subs r6, #2
  ldrb r6, [r6, #0]
  str r6, [r4, #0]
  bx lr

@ system.s: The special registers, the hints, and what a program without privilege cannot do (MCU-RP2040.1, 2026-12-29).
@ What each step does is in system.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1
.org 0xc0
start:
  mrs r1, msp
  ldr r0, =0x20001007
  msr psp, r0
  mrs r1, psp
  movs r0, #1
  msr primask, r0
  mrs r1, primask
  cpsie i
  cpsid i
  ldr r2, =0xe000e100
  str r0, [r2, #0]
  ldr r3, =0xe000e200
  str r0, [r3, #0]
  wfi
  ldr r3, =0xe000e280
  str r0, [r3, #0]
  sev
  wfe
  nop
  yield
  hint #5
  dmb
  dsb
  isb
  ldr r0, =0xf0000000
  msr apsr, r0
  mrs r1, apsr
  mrs r1, ipsr
  mrs r1, epsr
  mrs r1, xpsr
  movs r0, #2
  msr control, r0
  isb
  mov r4, sp
  push {r0}
  movs r0, #3
  msr control, r0
  isb
  movs r0, #0
  msr primask, r0
  cpsie i
  msr control, r0
  mrs r1, msp
  mrs r1, control
done: b done

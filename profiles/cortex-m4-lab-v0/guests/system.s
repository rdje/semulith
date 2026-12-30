@ system.s: The special registers, the hints, and what a program without privilege cannot do (ARM-ALL.2, 2026-12-30).
@ What each step does is in system.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1
.org 0x100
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
  msr faultmask, r0
  mrs r1, faultmask
  cpsie f
  cpsid f
  cpsie if
  movs r2, #0x5f
  msr basepri, r2
  mrs r1, basepri
  movs r2, #0x80
  msr basepri_max, r2
  movs r2, #0x20
  msr basepri_max, r2
  mrs r1, basepri_max
  movs r2, #0
  msr basepri_max, r2
  msr basepri, r2
  cpsid i
  ldr r2, =0xe000e100
  str r0, [r2]
  ldr r3, =0xe000e200
  str r0, [r3]
  wfi
  wfi.w
  ldr r3, =0xe000e280
  str r0, [r3]
  cpsie i
  sev
  wfe
  sev.w
  wfe.w
  nop
  nop.w
  yield
  yield.w
  hint #5
  hint.w #5
  dbg #1
  csdb
  ssbb
  pssbb
  dmb
  dsb
  isb
  ldr r0, =0xf80f0000
  msr apsr_nzcvqg, r0
  mrs r1, apsr
  movs r2, #0
  msr apsr_g, r2
  mrs r1, apsr
  mrs r1, ipsr
  mrs r1, epsr
  mrs r1, iepsr
  mrs r1, xpsr
  movs r0, #2
  msr control, r0
  isb
  mov r4, sp
  push {r0}
  movs r0, #3
  msr control, r0
  isb
  movs r0, #1
  msr primask, r0
  msr basepri, r0
  cpsid i
  msr control, r2
  mrs r1, msp
  mrs r1, control
done: b done

@ branches.s: Every condition with flags for and against it, and every way to call and to return (MCU-RP2040.1, 2026-12-29).
@ What each step does is in branches.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1
.org 0xc0
start:
  ldr r0, =0
  msr apsr, r0
  beq wrong
  bne t2
  b wrong
t2:
  bcs wrong
  bcc t4
  b wrong
t4:
  bmi wrong
  bpl t6
  b wrong
t6:
  bvs wrong
  bvc t8
  b wrong
t8:
  bhi wrong
  bls t10
  b wrong
t10:
  bge t11
  b wrong
t11:
  blt wrong
  bgt t13
  b wrong
t13:
  ble wrong
  ldr r0, =0xa0000000
  msr apsr, r0
  beq wrong
  bne t16
  b wrong
t16:
  bcs t17
  b wrong
t17:
  bcc wrong
  bmi t19
  b wrong
t19:
  bpl wrong
  bvs wrong
  bvc t22
  b wrong
t22:
  bhi t23
  b wrong
t23:
  bls wrong
  bge wrong
  blt t26
  b wrong
t26:
  bgt wrong
  ble t28
  b wrong
t28:
  ldr r0, =0x50000000
  msr apsr, r0
  beq t29
  b wrong
t29:
  bne wrong
  bcs wrong
  bcc t32
  b wrong
t32:
  bmi wrong
  bpl t34
  b wrong
t34:
  bvs t35
  b wrong
t35:
  bvc wrong
  bhi wrong
  bls t38
  b wrong
t38:
  bge wrong
  blt t40
  b wrong
t40:
  bgt wrong
  ble t42
  b wrong
t42:
  ldr r0, =0x90000000
  msr apsr, r0
  beq wrong
  bne t44
  b wrong
t44:
  bcs wrong
  bcc t46
  b wrong
t46:
  bmi t47
  b wrong
t47:
  bpl wrong
  bvs t49
  b wrong
t49:
  bvc wrong
  bhi wrong
  bls t52
  b wrong
t52:
  bge t53
  b wrong
t53:
  blt wrong
  bgt t55
  b wrong
t55:
  ble wrong
  b over
wrong: b wrong
over:
  bl leaf
one:
  ldr r1, =second+1
  blx r1
two:
  ldr r2, =there
  mov pc, r2
  b wrong
there:
  movs r3, #2
  add pc, r3
  b wrong
  b wrong
end:
done: b done
leaf: bx lr
second: push {lr}
  pop {pc}

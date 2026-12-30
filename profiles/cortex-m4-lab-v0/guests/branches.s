@ branches.s: Every condition with flags for and against it, and every way to go elsewhere and to return (ARM-ALL.2, 2026-12-30).
@ What each step does is in branches.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1
.org 0x100
start:
  ldr r0, =0
  msr apsr_nzcvq, r0
  beq.n wrong
  bne t2
  b.n wrong
t2:
  bcs.n wrong
  bcc t4
  b.n wrong
t4:
  bmi.n wrong
  bpl t6
  b.n wrong
t6:
  bvs.n wrong
  bvc t8
  b.n wrong
t8:
  bhi.n wrong
  bls t10
  b.n wrong
t10:
  bge t11
  b.n wrong
t11:
  blt.n wrong
  bgt t13
  b.n wrong
t13:
  ble.n wrong
  ldr r0, =0xa0000000
  msr apsr_nzcvq, r0
  beq.n wrong
  bne t16
  b.n wrong
t16:
  bcs t17
  b.n wrong
t17:
  bcc.n wrong
  bmi t19
  b.n wrong
t19:
  bpl.n wrong
  bvs.n wrong
  bvc t22
  b.n wrong
t22:
  bhi t23
  b.n wrong
t23:
  bls.n wrong
  bge.n wrong
  blt t26
  b.n wrong
t26:
  bgt.n wrong
  ble t28
  b.n wrong
t28:
  ldr r0, =0x50000000
  msr apsr_nzcvq, r0
  beq t29
  b.n wrong
t29:
  bne.n wrong
  bcs.n wrong
  bcc t32
  b.n wrong
t32:
  bmi.n wrong
  bpl t34
  b.n wrong
t34:
  bvs t35
  b.n wrong
t35:
  bvc.n wrong
  bhi.n wrong
  bls t38
  b.n wrong
t38:
  bge.n wrong
  blt t40
  b.n wrong
t40:
  bgt.n wrong
  ble t42
  b.n wrong
t42:
  ldr r0, =0x90000000
  msr apsr_nzcvq, r0
  beq.n wrong
  bne t44
  b.n wrong
t44:
  bcs.n wrong
  bcc t46
  b.n wrong
t46:
  bmi t47
  b.n wrong
t47:
  bpl.n wrong
  bvs t49
  b.n wrong
t49:
  bvc.n wrong
  bhi.n wrong
  bls t52
  b.n wrong
t52:
  bge t53
  b.n wrong
t53:
  blt.n wrong
  bgt t55
  b.n wrong
t55:
  ble.n wrong
  b.n over
wrong:
  b wrong
over:
  bne.w w1
  b wrong
w1:
  beq.w wrong
  b.w w2
  b wrong
w2:
  movs r3, #1
  cbz r3, w3
  cbnz r3, w3
  b wrong
w3:
  movs r4, #0
  cbnz r4, w4
  cbz r4, w4
  b wrong
w4:
  tbb [pc, r3]
.hword 0x0201
  b wrong
w5:
  tbh [pc, r3, lsl #1]
.hword 2, 3
  b wrong
w6:
  bl leaf
one:
  ldr r1, =second+1
  blx r1
two:
  mov r9, #9
  bl third
three:
  ldr pc, =four+1
  b wrong
four:
  ldr r2, =there
  mov pc, r2
  b wrong
there:
  movs r5, #2
  add pc, r5
  b wrong
  b wrong
end:
done: b done
leaf: bx lr
second: push {lr}
  pop {pc}
third: push {r9, lr}
  pop {r9, pc}

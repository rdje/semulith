@ saturate.s: Results that do not fit become the nearest number that does, and Q says so (ARM-ALL.2, 2026-12-30).
@ What each step does is in saturate.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1
.org 0x100
start:
  ldr r0, =0x7fffffff
  movs r1, #1
  mov r3, #0x80000000
  qadd r4, r1, r1
  qdsub r4, r1, r1
  qadd r4, r0, r1
  qsub r4, r1, r1
  movs r5, #0
  msr apsr_nzcvq, r5
  qsub r4, r3, r1
  msr apsr_nzcvq, r5
  mov r2, #0x40000000
  qdadd r4, r5, r2
  msr apsr_nzcvq, r5
  mov r6, #300
  ssat r4, #16, r6, lsl #2
  ssat r4, #8, r6
  msr apsr_nzcvq, r5
  usat r4, #8, r6, asr #1
  usat r4, #8, r6
  mvn r7, #4
  usat r4, #4, r7
  msr apsr_nzcvq, r5
  ldr r7, =0x012cfed4
  ssat16 r4, #8, r7
  usat16 r4, #8, r7
done: b done

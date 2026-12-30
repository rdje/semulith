@ arith.s: Sums and differences, and what the four flags say of them (ARM-ALL.2, 2026-12-30).
@ What each step does is in arith.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1
.org 0x100
start:
  ldr r0, =0x7fffffff
  movs r1, #1
  adds r2, r0, r1
  adds r2, r2, r2
  movs r3, #5
  adcs r3, r1
  adds r3, r3, #7
  adds r3, #242
  subs r4, r3, r1
  subs r4, r4, #7
  subs r4, #249
  sbcs r4, r1
  rsbs r5, r4, #0
  cmp r5, #0
  cmp r1, r3
  mov r9, r3
  cmp r9, r3
  cmn r4, r3
  add r9, r3
  ldr r5, =0x700
  add r2, r3, r5, lsl #4
  adds r2, r3, r4, asr #1
  add r2, r3, #0x1000
  adds r8, r3, #1
  addw r2, r3, #4095
  adc r2, r3, r5
  adc r2, r3, #0xff00
  adcs r8, r4, #3
  adcs r2, r3, r5
  sub r2, r3, r5
  subs r2, r3, r5, lsr #3
  sub r2, r3, #0xff
  subs r8, r3, #0x100
  subw r2, r3, #4095
  sbc r2, r3, #1
  sbcs r2, r3, #0x200
  sbc r2, r3, r5
  sbcs r2, r5, r3
  rsb r2, r3, #0
  rsbs r2, r3, #0x1000
  rsb r2, r3, r5
  rsbs r2, r5, r3, lsl #3
  cmp r3, #0x100
  cmp r3, r5, lsl #1
  cmn r3, #0x100
  cmn r4, r3, lsl #1
  adr r6, there
  sub sp, sp, #16
  add r7, sp, #8
  add sp, sp, #8
  add r1, sp, r1
  movs r0, #8
  add sp, r0
  add r2, sp, #0x1000
  addw r2, sp, #4095
  adds r2, sp, r3
  sub r2, sp, #0x200
  subw r2, sp, #4095
  sub r2, sp, r3
done: b done
.balign 4
there: .word 0

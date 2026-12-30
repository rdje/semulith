@ moves.s: Registers get values, from numbers and from each other (ARM-ALL.2, 2026-12-30).
@ What each step does is in moves.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1
.org 0x100
start:
  movs r0, #0x80
  movs r1, #0
  mov r8, #0x00ab00ab
  movs r9, #0xab00ab00
  mov r10, #0xcdcdcdcd
  movs r11, #0xff000000
  movw r2, #0xabcd
  movt r2, #0x1234
  mov r3, r8
  movs r4, r1
  movs r12, r2
  mov.w r3, r2
  mvn r5, r2
  mvns r5, r1
  mvns r6, r5, lsl #1
  mvn r6, #0xff
  mvns r6, #0xffffffff
  adr r7, there
  adr.w r7, there
  adr r7, start
  ldr r0, =0x8081f2f3
  sxtb r1, r0
  sxth r1, r0
  uxtb r1, r0
  uxth r1, r0
  sxtb r1, r0, ror #8
  sxth r1, r0, ror #16
  uxtb r1, r0, ror #24
  uxth r1, r0, ror #8
  sxtb16 r1, r0
  uxtb16 r1, r0, ror #16
  rev r1, r0
  rev16 r1, r0
  revsh r1, r0
  rev r9, r0
  rev16 r9, r0
  revsh r9, r0
  rbit r1, r0
  ubfx r2, r0, #12, #8
  sbfx r3, r0, #8, #8
  clz r4, r2
  bfi r2, r0, #8, #4
  bfc r2, #0, #5
done: b done
.balign 4
there: .word 0

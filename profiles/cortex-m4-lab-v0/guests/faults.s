@ faults.s: What a program must not do, what the processor says of it, and how its handler goes on (ARM-ALL.2, 2026-12-30).
@ What each step does is in faults.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1, 0, 0, 0, bus+1, fault+1, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
start:
  ldr r6, =0xe000ed28
  mov r0, #0x70000
  str r0, [r6, #-4]
  movs r5, #2
  udf #1
a1:
.hword 0xbc00
a2:
  ldr r0, =0x60000000
  ldr r1, [r0]
a3:
  ldr r0, =0x22000000
  ldr r1, [r0]
a3a:
  movs r5, #4
  ldr r0, =0x20000102
  ldr r1, [r0]
  ldm r0, {r1, r2}
a4:
  udf.w #3
a5:
.hword 0xee11, 0x1f10
a6:
.hword 0xfe11, 0x1f10
a6b:
.hword 0xefc1, 0x1f10
a6e:
.hword 0xffc1, 0x1f10
a6f:
.hword 0xec01, 0x1f10
a6g:
.hword 0xfc01, 0x1f10
a6h:
.hword 0xf84f, 0x1000
a6c:
.hword 0xf3c0, 0x8000
a6d:
  movs r3, #0
  udiv r1, r5, r3
  mov r0, #0x218
  str r0, [r6, #-20]
  udiv r1, r5, r3
a7:
  movs r5, #2
  ldr r0, =0x20000102
  ldr r1, [r0]
a8:
  mov r0, #0x100
  bx r0
done: b done
fault: ldr r4, [r6]
  str r4, [r6]
  ldr r4, [sp, #24]
  add r4, r5
  str r4, [sp, #24]
  bx lr
bus: ldr r7, [r6, #16]
  b fault

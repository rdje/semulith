@ returns.s: A handler returns with a value that means nothing (ARM-ALL.2, 2026-12-30).
@ What each step does is in returns.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1, 0, hard+1, 0, 0, 0, 0
.word 0, 0, 0, serve+1, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
start:
  movs r0, #5
  svc #1
  mov r3, r0
done: b done
serve: ldr r1, =0xfffffff5
  bx r1
hard: mov r2, lr
  ldr r1, =0xfffffff9
  bx r1

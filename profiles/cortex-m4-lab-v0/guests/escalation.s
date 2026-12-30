@ escalation.s: A fault without a handler of its own, and a breakpoint without a debugger (ARM-ALL.2, 2026-12-30).
@ What each step does is in escalation.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1, 0, hard+1, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
.word 0, 0, 0, 0, 0, 0, 0, 0
start:
  ldr r6, =0xe000ed28
  udf #1
one:
  bkpt #2
two:
done: b done
hard: ldr r4, [r6]
  ldr r5, [r6, #4]
  str r4, [r6]
  str r5, [r6, #4]
  ldr r4, [sp, #24]
  adds r4, #2
  str r4, [sp, #24]
  bx lr

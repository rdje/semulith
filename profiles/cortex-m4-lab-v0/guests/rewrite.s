@ rewrite.s: A program writes an instruction, runs it, changes it and runs it again (ARM-ALL.2, 2026-12-30).
@ What each step does is in rewrite.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1
.org 0x100
start:
  ldr r3, =0x20000000
  ldr r1, =0x47702001
  str r1, [r3]
  dsb
  isb
  adds r4, r3, #1
  blx r4
one:
  movs r1, #2
  strb r1, [r3]
  dsb
  isb
  blx r4
two:
done: b done

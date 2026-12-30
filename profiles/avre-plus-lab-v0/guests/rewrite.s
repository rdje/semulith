; rewrite.s: A program that writes an instruction and runs it (MCU-AVR.1, 2026-12-29).
; What each step does is in rewrite.expected.sexp. The program begins at address 0.
  ldi r16, 0x43
  mov r0, r16
  ldi r16, 0x95
  mov r1, r16
  ldi r30, lo8(there)
  ldi r31, hi8(there)
  spm
  nop
there: nop
done: rjmp done

; nothing.s: A word that is no instruction (MCU-AVR.1, 2026-12-29).
; What each step does is in nothing.expected.sexp. The program begins at address 0.
  inc r16
.word 0x0001
done: rjmp done

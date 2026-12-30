; wrap.s: The end of the program memory is beside its beginning (MCU-AVR.1, 2026-12-29).
; What each step does is in wrap.expected.sexp. The program begins at address 0.
  rjmp 0x1fffe
.org 0x7ffe
  inc r16

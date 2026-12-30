; own.s: A pointer that is loaded or stored through itself (MCU-AVR.1, 2026-12-29).
; What each step does is in own.expected.sexp. The program begins at address 0.
  ldi r16, 0x5a
  sts 0x0100, r16
  ldi r27, 1
  ld r26, X+
  st X+, r26
  st -X, r26
  ld r27, -X
done: rjmp done

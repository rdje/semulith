; logic.s: Operations on bits leave C and H, and clear V (MCU-AVR.1, 2026-12-29).
; What each step does is in logic.expected.sexp. The program begins at address 0.
  ldi r16, 0xf0
  ldi r17, 0x3c
  sec
  sev
  seh
  and r16, r17
  or r16, r17
  eor r16, r17
  ori r16, 0x81
  andi r16, 0x7e
  sbr r17, 0x80
  cbr r17, 0x0c
  tst r17
  clr r17
done: rjmp done

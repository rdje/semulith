; bits.s: SBI and CBI change one bit, and no other notices (MCU-AVR.1, 2026-12-29).
; What each step does is in bits.expected.sexp. The program begins at address 0.
  in r16, 0x12
  sbi 0x12, 0
  cbi 0x12, 7
  ldi r17, 0x80
  out 0x12, r17
  in r18, 0x12
done: rjmp done

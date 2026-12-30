; sums.s: Sums, and what the flags say of them (MCU-AVR.1, 2026-12-29).
; What each step does is in sums.expected.sexp. The program begins at address 0.
  ldi r16, 0x7f
  ldi r17, 1
  add r16, r17
  add r16, r16
  ldi r18, 0xfe
  adc r18, r17
  adc r18, r17
  ldi r24, 0xff
  ldi r25, 0x7f
  adiw r24, 1
  adiw r24, 63
done: rjmp done

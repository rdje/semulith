; shifts.s: Shifts by one place, with the bit that falls out in C (MCU-AVR.1, 2026-12-29).
; What each step does is in shifts.expected.sexp. The program begins at address 0.
  ldi r16, 0x81
  lsl r16
  rol r16
  sec
  ror r16
  asr r16
  asr r16
  lsr r16
  ldi r17, 1
  lsr r17
  ldi r18, 0x0c
  lsl r18
done: rjmp done

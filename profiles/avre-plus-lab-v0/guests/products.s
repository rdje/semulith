; products.s: Products of 16 bits in r1:r0, of numbers with and without a sign (MCU-AVR.1, 2026-12-29).
; What each step does is in products.expected.sexp. The program begins at address 0.
  ldi r16, 0xff
  ldi r17, 2
  mul r16, r17
  muls r16, r17
  mulsu r17, r16
  mulsu r16, r17
  ldi r18, 0xc0
  ldi r19, 0x80
  fmul r18, r19
  fmuls r18, r19
  fmuls r19, r19
  fmulsu r19, r18
  clr r20
  mul r20, r16
done: rjmp done

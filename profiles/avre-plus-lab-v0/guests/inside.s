; inside.s: The registers, the stack pointer and the status register have addresses among the data (MCU-AVR.1, 2026-12-29).
; What each step does is in inside.expected.sexp. The program begins at address 0.
  ldi r16, 0x5a
  sts 5, r16
  lds r6, 16
  ldi r26, 0x5f
  ldi r17, 0x83
  st X, r17
  ld r18, X
  in r19, 0x3f
  cli
  in r20, 0x3d
  in r21, 0x3e
  ldi r22, 0x80
  out 0x3d, r22
  lds r23, 0x5d
done: rjmp done

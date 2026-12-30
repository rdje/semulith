; interrupts.s: Two interrupts at once, one within another, and what comes between them (MCU-AVR.1, 2026-12-29).
; What each step does is in interrupts.expected.sexp. The program begins at address 0.
  jmp start
.org 4
  jmp one
  jmp two
.org 0x20c
one: inc r18
  sec
  reti
two: ldi r19, 2
  sei
  out 0x10, r19
  inc r20
  reti
start: ldi r16, 0x06
  out 0x10, r16
  inc r17
  sei
  inc r17
  inc r17
  cli
  out 0x10, r19
  ldi r21, 0x80
  out 0x3f, r21
done: rjmp done

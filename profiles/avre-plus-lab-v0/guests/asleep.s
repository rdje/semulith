; asleep.s: The sleep, and an interrupt that ends it (MCU-AVR.1, 2026-12-29).
; What each step does is in asleep.expected.sexp. The program begins at address 0.
  jmp start
  reti
start: ldi r16, 4
  out 0x11, r16
  sei
  sleep
  wdr
  break
  cli
  ldi r17, 2
  out 0x10, r17
  sleep
done: rjmp done

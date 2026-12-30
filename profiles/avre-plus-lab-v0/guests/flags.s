; flags.s: Each of the eight flags alone, by its name and by its number (MCU-AVR.1, 2026-12-29).
; What each step does is in flags.expected.sexp. The program begins at address 0.
  sec
  sez
  sen
  sev
  ses
  seh
  set
  sei
  in r16, 0x3f
  clc
  clz
  cln
  clv
  cls
  clh
  clt
  cli
  bset 6
  bclr 6
done: rjmp done

; jumps.s: Jumps forwards and backwards, and to an address in Z (MCU-AVR.1, 2026-12-29).
; What each step does is in jumps.expected.sexp. The program begins at address 0.
  rjmp on
  inc r16
back: rjmp end
on: ldi r30, pm_lo8(there)
  ldi r31, pm_hi8(there)
  ijmp
  inc r16
.org 0x200
  inc r16
there: jmp back
end: rjmp end

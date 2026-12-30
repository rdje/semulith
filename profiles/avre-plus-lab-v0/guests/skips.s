; skips.s: Instructions that leave out the next one, of one word or of two (MCU-AVR.1, 2026-12-29).
; What each step does is in skips.expected.sexp. The program begins at address 0.
  ldi r16, 8
  cpse r16, r17
  sbrc r16, 3
  sbrs r16, 3
  jmp 0
  cpse r16, r16
  inc r16
  sbrc r16, 0
  call 0
  sbi 0x1e, 2
  sbis 0x1e, 2
  inc r16
  sbic 0x1e, 2
  sbis 0x1e, 0
  sbic 0x1e, 0
  lds r16, 0x100
  cbi 0x1e, 2
done: rjmp done

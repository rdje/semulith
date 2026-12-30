; differences.s: Differences and comparisons, and the flags after them (MCU-AVR.1, 2026-12-29).
; What each step does is in differences.expected.sexp. The program begins at address 0.
  ldi r16, 5
  ldi r17, 6
  sub r16, r17
  sbci r17, 5
  cp r17, r17
  cpc r17, r17
  subi r16, 0x7f
  subi r16, 1
  sbc r17, r16
  cpi r17, 0x81
  ldi r27, 0x80
  sbiw r26, 1
  sbiw r26, 63
  neg r17
  ldi r18, 0x80
  neg r18
  com r18
  inc r18
  dec r18
done: rjmp done

; tables.s: Bytes from the program memory (MCU-AVR.1, 2026-12-29).
; What each step does is in tables.expected.sexp. The program begins at address 0.
  ldi r30, lo8(table)
  ldi r31, hi8(table)
  lpm
  lpm r16, Z+
  lpm r17, Z
  lpm r30, Z+
done: rjmp done
.org 0x1fe
table: .word 0x1234

; stack.s: Calls and returns, and what they leave on the stack (MCU-AVR.1, 2026-12-29).
; What each step does is in stack.expected.sexp. The program begins at address 0.
  jmp start
.org 0x302
leaf: ret
start: ldi r16, 0x34
  push r16
  ldi r17, 0x12
  push r17
  pop r18
  rcall leaf
  call leaf
  ldi r30, pm_lo8(leaf)
  ldi r31, pm_hi8(leaf)
  icall
  pop r19
done: rjmp done

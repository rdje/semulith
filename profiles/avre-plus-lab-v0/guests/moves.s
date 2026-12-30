; moves.s: Registers get values, from numbers, from each other and bit by bit (MCU-AVR.1, 2026-12-29).
; What each step does is in moves.expected.sexp. The program begins at address 0.
  mov r20, r21
  ldi r16, 0x80
  mov r1, r16
  ldi r17, 0x12
  movw r2, r16
  swap r17
  ser r18
  bst r16, 7
  bld r17, 3
  bst r17, 1
  bld r17, 5
  nop
done: rjmp done

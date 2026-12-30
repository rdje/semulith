; branches.s: Every branch, with its flag alone and with all the others (MCU-AVR.1, 2026-12-29).
; What each step does is in branches.expected.sexp. The program begins at address 0.
  ldi r16, 0x01
  out 0x3f, r16
  brcs t1
  nop
t1: nop
  brlo t2
  nop
t2: nop
  brcc t3
t3: nop
  brsh t4
t4: nop
  ldi r16, 0xfe
  out 0x3f, r16
  brcs t5
t5: nop
  brlo t6
t6: nop
  brcc t7
  nop
t7: nop
  brsh t8
  nop
t8: nop
  ldi r16, 0x02
  out 0x3f, r16
  breq t9
  nop
t9: nop
  brbs 1, t10
  nop
t10: nop
  brne t11
t11: nop
  brbc 1, t12
t12: nop
  ldi r16, 0xfd
  out 0x3f, r16
  breq t13
t13: nop
  brbs 1, t14
t14: nop
  brne t15
  nop
t15: nop
  brbc 1, t16
  nop
t16: nop
  ldi r16, 0x04
  out 0x3f, r16
  brmi t17
  nop
t17: nop
  brpl t18
t18: nop
  ldi r16, 0xfb
  out 0x3f, r16
  brmi t19
t19: nop
  brpl t20
  nop
t20: nop
  ldi r16, 0x08
  out 0x3f, r16
  brvs t21
  nop
t21: nop
  brvc t22
t22: nop
  ldi r16, 0xf7
  out 0x3f, r16
  brvs t23
t23: nop
  brvc t24
  nop
t24: nop
  ldi r16, 0x10
  out 0x3f, r16
  brlt t25
  nop
t25: nop
  brge t26
t26: nop
  ldi r16, 0xef
  out 0x3f, r16
  brlt t27
t27: nop
  brge t28
  nop
t28: nop
  ldi r16, 0x20
  out 0x3f, r16
  brhs t29
  nop
t29: nop
  brhc t30
t30: nop
  ldi r16, 0xdf
  out 0x3f, r16
  brhs t31
t31: nop
  brhc t32
  nop
t32: nop
  ldi r16, 0x40
  out 0x3f, r16
  brts t33
  nop
t33: nop
  brtc t34
t34: nop
  ldi r16, 0xbf
  out 0x3f, r16
  brts t35
t35: nop
  brtc t36
  nop
t36: nop
  ldi r16, 0x80
  out 0x3f, r16
  brie t37
  nop
t37: nop
  brid t38
t38: nop
  ldi r16, 0x7f
  out 0x3f, r16
  brie t39
t39: nop
  brid t40
  nop
t40: nop
done: rjmp done

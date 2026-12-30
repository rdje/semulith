@ float.s: Numbers of single precision: sums, products, quotients, roots, comparisons and conversions (ARM-ALL.2, 2026-12-30).
@ What each step does is in float.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1
.org 0x100
start:
  ldr r0, =0xe000ed88
  mov r1, #0xf00000
  str r1, [r0]
  dsb
  isb
  vmov.f32 s0, #1.5
  vmov.f32 s1, #-0.25
  ldr r2, =0x40490fdb
  vmov s2, r2
  vmov r3, s2
  vmov.f32 s3, s0
  vadd.f32 s4, s0, s1
  vsub.f32 s4, s0, s1
  vmul.f32 s4, s0, s1
  vnmul.f32 s4, s0, s1
  vdiv.f32 s4, s0, s1
  vmov.f32 s6, #2.25
  vsqrt.f32 s5, s6
  vabs.f32 s4, s1
  vneg.f32 s4, s0
  vmla.f32 s4, s0, s1
  vmls.f32 s4, s0, s1
  vnmla.f32 s4, s0, s1
  vnmls.f32 s4, s0, s1
  vfma.f32 s4, s0, s1
  vfms.f32 s4, s0, s1
  vfnma.f32 s4, s0, s1
  vfnms.f32 s4, s0, s1
  ldr r2, =0x3f800800
  vmov s7, r2
  ldr r2, =0x3f801000
  vmov s8, r2
  vmov.f32 s9, s8
  vmls.f32 s9, s7, s7
  vfms.f32 s8, s7, s7
  vcmp.f32 s0, s1
  vmrs apsr_nzcv, fpscr
  vcmp.f32 s1, s0
  vcmp.f32 s0, s3
  vcmp.f32 s1, #0.0
  vcmpe.f32 s0, #0.0
  ldr r2, =0x7fc00000
  vmov s10, r2
  vcmp.f32 s0, s10
  vcmpe.f32 s0, s10
  vmrs r4, fpscr
  movs r5, #0
  vmsr fpscr, r5
  vmov.f32 s12, #2.75
  vcvt.s32.f32 s11, s12
  vcvtr.s32.f32 s11, s12
  vcvt.u32.f32 s11, s12
  vcvtr.u32.f32 s11, s12
  vcvt.u32.f32 s11, s4
  mvn r5, #6
  vmov s14, r5
  vcvt.f32.s32 s13, s14
  vcvt.f32.u32 s13, s14
  mov r5, #384
  vmov s15, r5
  vcvt.f32.s16 s15, s15, #8
  vcvt.s16.f32 s15, s15, #4
  vcvt.f32.u16 s15, s15, #3
  vcvt.u16.f32 s15, s15, #4
  vcvt.f32.s32 s15, s15, #5
  vcvt.s32.f32 s15, s15, #8
  vcvt.f32.u32 s15, s15, #8
  vcvt.u32.f32 s15, s15, #1
  vcvtb.f16.f32 s16, s0
  vcvtt.f16.f32 s16, s1
  vcvtb.f32.f16 s17, s16
  vcvtt.f32.f16 s17, s16
  vmov r6, r7, s0, s1
  vmov s18, s19, r6, r7
  vmov d10, r6, r7
  vmov r7, r6, d10
  vmov.32 d11[1], r6
  vmov.32 r5, d11[1]
  vmov.f32 s24, #1.0
  vmov.f32 s25, #3.0
  vdiv.f32 s26, s24, s25
  mov r5, #0x800000
  vmsr fpscr, r5
  vdiv.f32 s26, s24, s25
  movs r5, #0
  vmsr fpscr, r5
  vmov s27, r5
  vdiv.f32 s26, s24, s27
  vsqrt.f32 s26, s1
done: b done

@ floats-in-memory.s: Loads, stores and lists of the floating-point registers (ARM-ALL.2, 2026-12-30).
@ What each step does is in floats-in-memory.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1
.org 0x100
start:
  ldr r0, =0xe000ed88
  mov r1, #0xf00000
  str r1, [r0]
  dsb
  isb
  vmov.f32 s0, #1.0
  vmov.f32 s1, #2.0
  vmov.f32 s2, #3.0
  vmov.f32 s3, #4.0
  ldr r0, =0x20000300
  vstr s0, [r0]
  vstr s1, [r0, #-4]
  vstr d1, [r0, #8]
  vldr s4, [r0, #-4]
  vldr s5, konst
  vldr d3, [r0, #8]
  vstmia r0, {s0-s2}
  vstmia r0!, {s1, s2}
  vstmdb r0!, {s3}
  vldmia r0!, {s8, s9}
  vldmdb r0!, {s10}
  vstmia r0!, {d0, d1}
  vldmdb r0!, {d6}
  vstmdb r0!, {d1}
  vldmia r0!, {d7, d8}
  vpush {s0-s3}
  vpop {s18, s19}
  vpop {d10}
  vpush {d0}
done: b done
.balign 4
konst: .word 0x40490fdb

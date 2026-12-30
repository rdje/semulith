@ products.s: Products, sums of products and quotients (ARM-ALL.2, 2026-12-30).
@ What each step does is in products.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1
.org 0x100
start:
  movs r0, #7
  mvn r1, #2
  mov r2, #0x10000
  muls r2, r0, r2
  mov r2, #0x10000
  mul r4, r0, r1
  mla r4, r0, r1, r0
  mls r4, r0, r1, r0
  umull r4, r5, r1, r2
  smull r4, r5, r1, r2
  umlal r4, r5, r0, r2
  smlal r4, r5, r0, r1
  umaal r4, r5, r1, r1
  ldr r6, =0xffffff9c
  sdiv r4, r6, r0
  udiv r4, r6, r0
  mov r3, #0x80000000
  mov r8, #0xffffffff
  sdiv r4, r3, r8
  udiv r4, r6, r5
  movs r5, #0
  udiv r4, r6, r5
  sdiv r4, r6, r5
  ldr r0, =0xfffd0005
  ldr r1, =0x0007fffe
  movs r2, #100
  ldr r3, =0x12345678
  smulbb r4, r0, r1
  smulbt r4, r0, r1
  smultb r4, r0, r1
  smultt r4, r0, r1
  smlabb r4, r0, r1, r2
  smlabt r4, r0, r1, r2
  smlatb r4, r0, r1, r2
  smlatt r4, r0, r1, r2
  smulwb r4, r3, r1
  smulwt r4, r3, r1
  smlawb r4, r3, r1, r2
  smlawt r4, r3, r1, r2
  smuad r4, r0, r1
  smuadx r4, r0, r1
  smusd r4, r0, r1
  smusdx r4, r0, r1
  smlad r4, r0, r1, r2
  smladx r4, r0, r1, r2
  smlsd r4, r0, r1, r2
  smlsdx r4, r0, r1, r2
  movs r4, #0
  smlalbb r4, r5, r0, r1
  smlalbt r4, r5, r0, r1
  smlaltb r4, r5, r0, r1
  smlaltt r4, r5, r0, r1
  smlald r4, r5, r0, r1
  smlaldx r4, r5, r0, r1
  smlsld r4, r5, r0, r1
  smlsldx r4, r5, r0, r1
  smmul r6, r3, r3
  smmulr r6, r3, r3
  smmla r6, r3, r3, r2
  smmlar r6, r3, r3, r2
  smmls r6, r3, r3, r2
  smmlsr r6, r3, r3, r2
  ldr r7, =0x7fffffff
  smladx r6, r0, r1, r7
done: b done

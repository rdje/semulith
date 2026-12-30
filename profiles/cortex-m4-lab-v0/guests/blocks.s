@ blocks.s: All fifteen forms of IT (ARM-ALL.2, 2026-12-30).
@ What each step does is in blocks.expected.sexp. The program begins at `start`; a table with the stack and the handlers is at 0.
.word 0x20004000, start+1
.org 0x100
start:
  ldr r0, =0x90000000
  msr apsr_nzcvq, r0
  it ne
  movne r2, #1
  itt vs
  movvs r3, #2
  movvs r4, #3
  ite lt
  movlt r5, #4
  movge r6, #5
  ittt cs
  movcs r7, #6
  movcs r1, #7
  movcs r2, #8
  itte vc
  movvc r3, #9
  movvc r4, #10
  movvs r5, #11
  itet gt
  movgt r6, #12
  movle r7, #13
  movgt r1, #14
  itee cc
  movcc r2, #15
  movcs r3, #16
  movcs r4, #17
  itttt hi
  movhi r5, #18
  movhi r6, #19
  movhi r7, #20
  movhi r1, #21
  ittte le
  movle r2, #22
  movle r3, #23
  movle r4, #24
  movgt r5, #25
  ittet mi
  movmi r6, #26
  movmi r7, #27
  movpl r1, #28
  movmi r2, #29
  ittee ls
  movls r3, #30
  movls r4, #31
  movhi r5, #32
  movhi r6, #33
  itett eq
  moveq r7, #34
  movne r1, #35
  moveq r2, #36
  moveq r3, #37
  itete pl
  movpl r4, #38
  movmi r5, #39
  movpl r6, #40
  movmi r7, #41
  iteet ge
  movge r1, #42
  movlt r2, #43
  movlt r3, #44
  movge r4, #45
  iteee ne
  movne r5, #46
  moveq r6, #47
  moveq r7, #48
  moveq r1, #49
  it al
  moval r1, #200
  itt ne
  cmpne r1, #200
  movne r1, #1
  ite eq
  addseq r2, r1, r1
  bne out
  b out
out:
done: b done

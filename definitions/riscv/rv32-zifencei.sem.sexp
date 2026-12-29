;; rv32-zifencei.sem.sexp — FENCE.I over the RV32I base.

(semantics
  (fragment "riscv/rv32-zifencei")
  (xlen 32)

  (sem (insn fence.i) (source "RVI-ZIFENCEI §4.1 — a fetch after it sees every store before it; the model reads memory at every fetch, so there is nothing to flush and the instruction has no effect of its own; imm12, rs1 and rd are ignored as the chapter asks of a base implementation")
       (effect (nop))))

;; rv32a.sem.sexp — what each RV32A instruction DOES: LR.W, SC.W and the nine AMO*.W. By hand from the pinned chapter.
;;
;; Which memory supports them is the machine's to say, not the instruction's: the engine asks for a reserved read and for an
;; atomic access as boundary kinds of their own (crates/semulith-core/src/env.rs), and a region that does not support one
;; answers with an access fault.

(semantics
  (fragment "riscv/rv32a")
  (xlen 32)

  (sem (insn lr.w) (source "RVI-A §12.1.2 — LR.W loads a word from rs1's address into rd and registers a reservation on the addressed bytes; a full XLEN load needs no extension")
       (effect (set (reg rd) (load-reserved (lit 32) (lit 0) (reg rs1)))))
  (sem (insn sc.w) (source "RVI-A §12.1.2 — SC.W conditionally stores rs2 to rs1's address and writes the code to rd (0 success / 1 failure); success or failure, the reservation is cleared")
       (effect (set (reg rd) (store-conditional (lit 32) (reg rs1) (reg rs2)))))

  (sem (insn amoadd.w) (source "RVI-A §12.1.4 — AMOADD.W atomically adds rs2 to the memory word at rs1's address and writes the OLD word to rd (op 0x00, the encoding's own funct5)")
       (effect (set (reg rd) (amo (lit 0) (lit 32) (reg rs1) (reg rs2)))))
  (sem (insn amoswap.w) (source "RVI-A §12.1.4 — AMOSWAP.W atomically writes rs2 to the memory word at rs1's address and writes the OLD word to rd (op 0x01, the encoding's own funct5)")
       (effect (set (reg rd) (amo (lit 1) (lit 32) (reg rs1) (reg rs2)))))
  (sem (insn amoxor.w) (source "RVI-A §12.1.4 — AMOXOR.W atomically XORs rs2 into the memory word at rs1's address and writes the OLD word to rd (op 0x04, the encoding's own funct5)")
       (effect (set (reg rd) (amo (lit 4) (lit 32) (reg rs1) (reg rs2)))))
  (sem (insn amoand.w) (source "RVI-A §12.1.4 — AMOAND.W atomically ANDs rs2 into the memory word at rs1's address and writes the OLD word to rd (op 0x0c, the encoding's own funct5)")
       (effect (set (reg rd) (amo (lit 12) (lit 32) (reg rs1) (reg rs2)))))
  (sem (insn amoor.w) (source "RVI-A §12.1.4 — AMOOR.W atomically ORs rs2 into the memory word at rs1's address and writes the OLD word to rd (op 0x08, the encoding's own funct5)")
       (effect (set (reg rd) (amo (lit 8) (lit 32) (reg rs1) (reg rs2)))))
  (sem (insn amomin.w) (source "RVI-A §12.1.4 — AMOMIN.W atomically takes the signed minimum of rs2 and the memory word at rs1's address and writes the OLD word to rd (op 0x10, the encoding's own funct5)")
       (effect (set (reg rd) (amo (lit 16) (lit 32) (reg rs1) (reg rs2)))))
  (sem (insn amomax.w) (source "RVI-A §12.1.4 — AMOMAX.W atomically takes the signed maximum of rs2 and the memory word at rs1's address and writes the OLD word to rd (op 0x14, the encoding's own funct5)")
       (effect (set (reg rd) (amo (lit 20) (lit 32) (reg rs1) (reg rs2)))))
  (sem (insn amominu.w) (source "RVI-A §12.1.4 — AMOMINU.W atomically takes the unsigned minimum of rs2 and the memory word at rs1's address and writes the OLD word to rd (op 0x18, the encoding's own funct5)")
       (effect (set (reg rd) (amo (lit 24) (lit 32) (reg rs1) (reg rs2)))))
  (sem (insn amomaxu.w) (source "RVI-A §12.1.4 — AMOMAXU.W atomically takes the unsigned maximum of rs2 and the memory word at rs1's address and writes the OLD word to rd (op 0x1c, the encoding's own funct5)")
       (effect (set (reg rd) (amo (lit 28) (lit 32) (reg rs1) (reg rs2))))))

;; rv32-zba.sem.sexp — what each instruction of Zba DOES at 32 bits. By hand from the pinned chapter.

(semantics (fragment "riscv/rv32-zba") (xlen 32)

  (sem (insn sh1add)
       (source "RVI-B §29.1.9.39 — 'This instruction shifts rs1 to the left by 1 bit and adds it to rs2'")
       (effect (set (reg rd) (add (reg rs2) (shl (reg rs1) (lit 1))))))
  (sem (insn sh2add)
       (source "RVI-B §29.1.9.41 — 'This instruction shifts rs1 to the left by 2 places and adds it to rs2'")
       (effect (set (reg rd) (add (reg rs2) (shl (reg rs1) (lit 2))))))
  (sem (insn sh3add)
       (source "RVI-B §29.1.9.43 — 'This instruction shifts rs1 to the left by 3 places and adds it to rs2'")
       (effect (set (reg rd) (add (reg rs2) (shl (reg rs1) (lit 3)))))))

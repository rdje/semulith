;; xh3bextm.sem.sexp — what the two instructions of Xh3bextm do.

(semantics
  (fragment "hazard3/xh3bextm")
  (xlen 32)

  (sem (insn h3.bextm) (source "RP2350-DS §3.8.6.4.1 — 'Perform a right-shift followed by a mask of 1-8 LSBs'; rd = (rs1 >> rs2[4:0]) & ~(-1 << nbits)")
       (effect (set (reg rd) (and (shr (reg rs1) (and (reg rs2) (lit 31)))
                                  (sub (shl (lit 1) (add (field h3_size) (lit 1))) (lit 1))))))
  (sem (insn h3.bextmi) (source "RP2350-DS §3.8.6.4.2 — 'Immediate variant of h3.bextm'; rd = (rs1 >> shamt) & ~(-1 << nbits)")
       (effect (set (reg rd) (and (shr (reg rs1) (imm shamt))
                                  (sub (shl (lit 1) (add (field h3_size) (lit 1))) (lit 1)))))))

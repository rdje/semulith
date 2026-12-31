;; rv32-system-user-wait.sem.sexp — MRET and WFI of a hart that has machine and user mode, and whose user mode can wait.
;;
;; riscv/rv32-system is the same pair for a hart whose user mode has no wfi. sret and sfence.vma belong to supervisor mode: their
;; words decode to nothing and raise the illegal-instruction exception.

(semantics
  (fragment "riscv/rv32-system-user-wait")
  (xlen 32)

  (sem (insn mret) (source "RVP-MACHINE §2.1.3.2 — an xRET executes in mode x or higher; in a less-privileged mode it raises illegal-instruction")
       (effect (if (eq (mode) (lit 3))
                   (xret (lit 3))
                   (trap-deliver (lit 2) (inst)))))
  (sem (insn wfi) (source "RVP-MACHINE §2.1.3.3 — WFI 'is available in all privileged modes, and optionally available to U-mode'; here it is available there while mstatus.TW, bit 21, is 0. With TW at 1 it raises illegal-instruction in user mode at once, which §2.1.1.6.6 lets an implementation do always")
       (effect (if (or (eq (mode) (lit 3)) (eq (bits 21 21 (csr-state (lit 768))) (lit 0)))
                   (nop)
                   (trap-deliver (lit 2) (inst))))))

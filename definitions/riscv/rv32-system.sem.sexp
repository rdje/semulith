;; rv32-system.sem.sexp — MRET and WFI of a hart that has machine and user mode and no supervisor mode.
;;
;; sret and sfence.vma are not composed: they belong to supervisor mode, so their words decode to nothing and raise the
;; illegal-instruction exception like any other word the hart does not implement.

(semantics
  (fragment "riscv/rv32-system")
  (xlen 32)

  (sem (insn mret) (source "RVP-MACHINE §2.1.3.2 — an xRET executes in mode x or higher; in a less-privileged mode it raises illegal-instruction")
       (effect (if (eq (mode) (lit 3))
                   (xret (lit 3))
                   (trap-deliver (lit 2) (inst)))))
  (sem (insn wfi) (source "RVP-MACHINE §2.1.3.3 — WFI 'is available in all privileged modes, and optionally available to U-mode'; here it is not available there and raises illegal-instruction, which §2.1.1.6.6 allows of an implementation in any less-privileged mode; in M it enters the wait state")
       (effect (if (eq (mode) (lit 3))
                   (nop)
                   (trap-deliver (lit 2) (inst))))))

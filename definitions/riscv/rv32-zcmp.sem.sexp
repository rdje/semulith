;; rv32-zcmp.sem.sexp — what each instruction of Zcmp DOES at 32 bits. By hand from the pinned chapter.
;;
;; The list is a number from 4 to 15: ra alone, then ra with s0, then with s0 and s1 and so on up to s9, and 15 is ra with s0 to s11. The registers' set is written here as a
;; number with a bit for each. The frame is 16 bytes for each group of four registers, as many more as the instruction asks for, and one more group for the list 15.
;;
;; The stack pointer moves once everything is stored or loaded, so an access that faults leaves it alone and the instruction can be done again. A return goes to the
;; address that the same instruction has just loaded: (written ra), not (reg ra), which is the register as it was before.

(semantics (fragment "riscv/rv32-zcmp") (xlen 32)

  (expand (insn cm.push)
          (operand (name sp) (value (lit 2))) (operand (name list) (value (field c_rlist))) (operand (name more) (value (field c_spimm)))
          (reserved (eq (bits 3 2 (field c_rlist)) (lit 0)))
          (effect (seq (store-registers 32 (or (lit 2) (or (shl (geu (field list) (lit 5)) (lit 8)) (or (shl (geu (field list) (lit 6)) (lit 9)) (or (shl (geu (field list) (lit 7)) (lit 18)) (or (shl (geu (field list) (lit 8)) (lit 19)) (or (shl (geu (field list) (lit 9)) (lit 20)) (or (shl (geu (field list) (lit 10)) (lit 21)) (or (shl (geu (field list) (lit 11)) (lit 22)) (or (shl (geu (field list) (lit 12)) (lit 23)) (or (shl (geu (field list) (lit 13)) (lit 24)) (or (shl (geu (field list) (lit 14)) (lit 25)) (or (shl (geu (field list) (lit 15)) (lit 26)) (shl (geu (field list) (lit 15)) (lit 27)))))))))))))) (reg sp))
                       (set (reg sp) (sub (reg sp) (shl (add (add (shr (field list) (lit 2)) (eq (field list) (lit 15))) (field more)) (lit 4))))))
          (source "RVI-ZC §28.1.13.7 — 'pushes (stores) the registers in reg_list to the memory below the stack pointer, and then creates the stack frame by decrementing the stack pointer by stack_adj'; 'rlist values 0 to 3 are reserved'"))
  (expand (insn cm.pop)
          (operand (name sp) (value (lit 2))) (operand (name list) (value (field c_rlist))) (operand (name more) (value (field c_spimm)))
          (reserved (eq (bits 3 2 (field c_rlist)) (lit 0)))
          (effect (seq (load-registers 32 (or (lit 2) (or (shl (geu (field list) (lit 5)) (lit 8)) (or (shl (geu (field list) (lit 6)) (lit 9)) (or (shl (geu (field list) (lit 7)) (lit 18)) (or (shl (geu (field list) (lit 8)) (lit 19)) (or (shl (geu (field list) (lit 9)) (lit 20)) (or (shl (geu (field list) (lit 10)) (lit 21)) (or (shl (geu (field list) (lit 11)) (lit 22)) (or (shl (geu (field list) (lit 12)) (lit 23)) (or (shl (geu (field list) (lit 13)) (lit 24)) (or (shl (geu (field list) (lit 14)) (lit 25)) (or (shl (geu (field list) (lit 15)) (lit 26)) (shl (geu (field list) (lit 15)) (lit 27)))))))))))))) (add (reg sp) (shl (add (add (shr (field list) (lit 2)) (eq (field list) (lit 15))) (field more)) (lit 4))))
                       (set (reg sp) (add (reg sp) (shl (add (add (shr (field list) (lit 2)) (eq (field list) (lit 15))) (field more)) (lit 4))))))
          (source "RVI-ZC §28.1.13.8 — 'pops (loads) the registers in reg_list from stack memory, and then adjusts the stack pointer by stack_adj'; 'rlist values 0 to 3 are reserved'"))
  (expand (insn cm.popretz)
          (operand (name sp) (value (lit 2))) (operand (name list) (value (field c_rlist))) (operand (name more) (value (field c_spimm))) (operand (name a0) (value (lit 10))) (operand (name ra) (value (lit 1)))
          (reserved (eq (bits 3 2 (field c_rlist)) (lit 0)))
          (effect (seq (load-registers 32 (or (lit 2) (or (shl (geu (field list) (lit 5)) (lit 8)) (or (shl (geu (field list) (lit 6)) (lit 9)) (or (shl (geu (field list) (lit 7)) (lit 18)) (or (shl (geu (field list) (lit 8)) (lit 19)) (or (shl (geu (field list) (lit 9)) (lit 20)) (or (shl (geu (field list) (lit 10)) (lit 21)) (or (shl (geu (field list) (lit 11)) (lit 22)) (or (shl (geu (field list) (lit 12)) (lit 23)) (or (shl (geu (field list) (lit 13)) (lit 24)) (or (shl (geu (field list) (lit 14)) (lit 25)) (or (shl (geu (field list) (lit 15)) (lit 26)) (shl (geu (field list) (lit 15)) (lit 27)))))))))))))) (add (reg sp) (shl (add (add (shr (field list) (lit 2)) (eq (field list) (lit 15))) (field more)) (lit 4))))
                       (set (reg a0) (lit 0))
                       (set (reg sp) (add (reg sp) (shl (add (add (shr (field list) (lit 2)) (eq (field list) (lit 15))) (field more)) (lit 4))))
                       (set-pc (and (written ra) (lit -2)))))
          (source "RVI-ZC §28.1.13.9 — 'pops (loads) the registers in reg_list from stack memory, adjusts the stack pointer by stack_adj, moves zero into a0 and then returns to ra'; 'rlist values 0 to 3 are reserved'"))
  (expand (insn cm.popret)
          (operand (name sp) (value (lit 2))) (operand (name list) (value (field c_rlist))) (operand (name more) (value (field c_spimm))) (operand (name ra) (value (lit 1)))
          (reserved (eq (bits 3 2 (field c_rlist)) (lit 0)))
          (effect (seq (load-registers 32 (or (lit 2) (or (shl (geu (field list) (lit 5)) (lit 8)) (or (shl (geu (field list) (lit 6)) (lit 9)) (or (shl (geu (field list) (lit 7)) (lit 18)) (or (shl (geu (field list) (lit 8)) (lit 19)) (or (shl (geu (field list) (lit 9)) (lit 20)) (or (shl (geu (field list) (lit 10)) (lit 21)) (or (shl (geu (field list) (lit 11)) (lit 22)) (or (shl (geu (field list) (lit 12)) (lit 23)) (or (shl (geu (field list) (lit 13)) (lit 24)) (or (shl (geu (field list) (lit 14)) (lit 25)) (or (shl (geu (field list) (lit 15)) (lit 26)) (shl (geu (field list) (lit 15)) (lit 27)))))))))))))) (add (reg sp) (shl (add (add (shr (field list) (lit 2)) (eq (field list) (lit 15))) (field more)) (lit 4))))
                       (set (reg sp) (add (reg sp) (shl (add (add (shr (field list) (lit 2)) (eq (field list) (lit 15))) (field more)) (lit 4))))
                       (set-pc (and (written ra) (lit -2)))))
          (source "RVI-ZC §28.1.13.10 — 'pops (loads) the registers in reg_list from stack memory, adjusts the stack pointer by stack_adj and then returns to ra'; 'rlist values 0 to 3 are reserved'"))
  (expand (insn cm.mvsa01)
          (operand (name a0) (value (lit 10))) (operand (name a1) (value (lit 11))) (operand (name first) (value (add (field c_sreg1) (add (lit 8) (shl (or (bits 1 1 (field c_sreg1)) (bits 2 2 (field c_sreg1))) (lit 3)))))) (operand (name second) (value (add (field c_sreg2) (add (lit 8) (shl (or (bits 1 1 (field c_sreg2)) (bits 2 2 (field c_sreg2))) (lit 3))))))
          (reserved (eq (field c_sreg1) (field c_sreg2)))
          (effect (seq (set (reg first) (reg a0)) (set (reg second) (reg a1))))
          (source "RVI-ZC §28.1.13.11 — 'moves a0 into r1s' and a1 into r2s''; 'r1s' and r2s' must be different'"))
  (expand (insn cm.mva01s)
          (operand (name a0) (value (lit 10))) (operand (name a1) (value (lit 11))) (operand (name first) (value (add (field c_sreg1) (add (lit 8) (shl (or (bits 1 1 (field c_sreg1)) (bits 2 2 (field c_sreg1))) (lit 3)))))) (operand (name second) (value (add (field c_sreg2) (add (lit 8) (shl (or (bits 1 1 (field c_sreg2)) (bits 2 2 (field c_sreg2))) (lit 3))))))
          (effect (seq (set (reg a0) (reg first)) (set (reg a1) (reg second))))
          (source "RVI-ZC §28.1.13.12 — 'moves r1s' into a0 and r2s' into a1'")))

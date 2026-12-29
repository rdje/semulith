;; encoding.sexp — what `e31-lab-v0` composes. The unit carries no copy of an instruction: the fragments under
;; definitions/riscv are shared, and scripts/check_encoding_disjoint.py decides whether the composition is legal.

(encoding (profile "e31-lab-v0") (ilen 32)
  (comment "RV32IMAC with Zicsr and Zifencei and the privileged instructions of a hart without supervisor mode, as the FE310-G002's manual names them (§1.2, §3.6): 95 instructions, 27 of them compressed. An instruction may begin at any even address.")
  (compose (base "riscv/rv32i")
    (extensions "riscv/rv32-zicsr")
    (extensions "riscv/rv32-system")
    (extensions "riscv/rv32a")
    (extensions "riscv/rv32-zifencei")
    (extensions "riscv/rv32m")
    (extensions "riscv/rv32c")
    (status complete))
  (fragment-root "definitions"))

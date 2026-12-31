;; rv32-zbkb.sem.sexp — what each instruction DOES that Zbkb has and Zbb does not, at 32 bits. By hand from the pinned chapter.

(semantics (fragment "riscv/rv32-zbkb") (xlen 32)

  (sem (insn pack)
       (source "RVI-B §29.1.9.26 — 'packs the XLEN/2-bit lower halves of rs1 and rs2 into rd, with rs1 in the lower half and rs2 in the upper half'")
       (effect (set (reg rd) (or (and (reg rs1) (lit 0xffff)) (shl (reg rs2) (lit 16))))))
  (sem (insn packh)
       (source "RVI-B §29.1.9.27 — 'packs the least-significant bytes of rs1 and rs2 into the 16 least-significant bits of rd, zero extending the rest of rd'")
       (effect (set (reg rd) (or (and (reg rs1) (lit 0xff)) (shl (and (reg rs2) (lit 0xff)) (lit 8))))))
  (sem (insn brev8)
       (source "RVI-B §29.1.9.30 — 'reverses the order of the bits in every byte of a register'")
       (effect (set (reg rd) (or (shl (and (reg rs1) (lit 0x1010101)) (lit 7)) (or (shl (and (reg rs1) (lit 0x2020202)) (lit 5)) (or (shl (and (reg rs1) (lit 0x4040404)) (lit 3)) (or (shl (and (reg rs1) (lit 0x8080808)) (lit 1)) (or (and (shr (reg rs1) (lit 1)) (lit 0x8080808)) (or (and (shr (reg rs1) (lit 3)) (lit 0x4040404)) (or (and (shr (reg rs1) (lit 5)) (lit 0x2020202)) (and (shr (reg rs1) (lit 7)) (lit 0x1010101))))))))))))
  (sem (insn zip)
       (source "RVI-B §29.1.9.51 — 'gathers bits from the high and low halves of the source word into odd/even bit positions in the destination word'")
       (effect (set (reg rd) (interleave (reg rs1)))))
  (sem (insn unzip)
       (source "RVI-B §29.1.9.46 — 'scatters all of the odd and even bits of a source word into the high and low halves of a destination word'")
       (effect (set (reg rd) (deinterleave (reg rs1))))))

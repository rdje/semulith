;; xh3bextm.sexp — the encodings of Xh3bextm, an extension of the Hazard3's own: a field of 1 to 8 bits out of a register.
;;
;; WRITTEN BY HAND from the two tables of the chip's data sheet (RP2350-DS §3.8.6.4), because the project's source of RISC-V
;; encodings, riscv-opcodes, does not have this extension. The opcode is custom-0, which the architecture leaves to such
;; extensions. A word with a 1 in bits 31 to 29 or in bit 25 is reserved and decodes to nothing.

(fragment
  (id "hazard3/xh3bextm")
  (kind isa-extension)
  (requires "riscv/rv32i")
  (source
    (file (name "RP2350-DS") (sha256 "2877d0f270fb6d6a57943bee58aaad536aa027bea1e5b1c4ce2541a3230d4be8"))
    (origin "https://datasheets.raspberrypi.com/rp2350/rp2350-datasheet.pdf")
    (license "unrecorded"))

  (comment "size: the number of bits that are kept, less one.")
  (field (name h3_size) (hi 28) (lo 26))

  (insn (name h3.bextm) (fixed (31 29 0x0) (25 25 0x0) (14 12 0x0) (6 2 0x2) (1 0 0x3)) (operands rd rs1 rs2 h3_size) (from "RP2350-DS"))
  (insn (name h3.bextmi) (fixed (31 29 0x0) (25 25 0x0) (14 12 0x4) (6 2 0x2) (1 0 0x3)) (operands rd rs1 shamtw h3_size) (from "RP2350-DS"))
)

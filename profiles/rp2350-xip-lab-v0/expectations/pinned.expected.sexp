;; expectations/pinned.expected.sexp — reads of `rp2350-xip-lab-v0`, derived from the data sheet by hand (MCU-RP2350.2,
;; 2026-12-31). A step's insn is the stimulus and its writes are the reads that follow. The file begins with an empty cache.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-xip-lab-v0/expectations/pinned.expected.sexp schema/expectations.sexp

(expectations
  (program "a line as a memory of the chip")
  (step (n 1) (insn "a write at 0x1bffc007, and 0x12345678 at 0x13ffc000")
    (writes (write (reg "memory") (value "0")) (write (reg "ctr_hit") (value "0x00000001")))
    (derivation "The address is behind both memories. The line is pinned to it, and the write finds it.")
    (source "§4.4.1.3"))
  (step (n 2) (insn "a read at 0x13ffc000")
    (writes (write (reg "word") (value "0x12345678")) (write (reg "memory") (value "0")))
    (derivation "It holds what was written.")
    (source "§4.4.1.3"))
  (step (n 3) (insn "a reset, and a read at 0x13ffc000")
    (writes (write (reg "word") (value "0x12345678")) (write (reg "ctr_acc") (value "0x00000001")))
    (derivation "A reset leaves it, and clears the counters.")
    (source "§4.4.1.3")))

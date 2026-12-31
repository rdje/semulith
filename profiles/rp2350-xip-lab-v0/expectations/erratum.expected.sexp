;; expectations/erratum.expected.sexp — reads of `rp2350-xip-lab-v0`, derived from the data sheet by hand (MCU-RP2350.2,
;; 2026-12-31). A step's insn is the stimulus and its writes are the reads that follow. The first memory is as before, and the second one holds 0 at its beginning. Both may be written.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-xip-lab-v0/expectations/erratum.expected.sexp schema/expectations.sexp

(expectations
  (program "a line that gets a wrong address")
  (step (n 1) (insn "0xc83 is written to CTRL, and 0x77 at 0x11000100")
    (writes (write (reg "ctrl") (value "0x00000c83")) (write (reg "memory") (value "1")))
    (derivation "The line comes in, and is changed.")
    (source "§4.4.1.2"))
  (step (n 2) (insn "a write at 0x18000101")
    (writes (write (reg "memory") (value "1")))
    (derivation "All lines of the cache are cleaned one after another; this is the one in the first way of the set 32. It goes to the second memory.")
    (source "§4.4.1.1"))
  (step (n 3) (insn "a read at 0x10000100")
    (writes (write (reg "word") (value "0x00000077")) (write (reg "memory") (value "0")))
    (derivation "The word of the second memory is found at an address of the first: the line has the address of the maintenance.")
    (source "erratum RP2350-E11"))
  (step (n 4) (insn "a write at 0x18000100, and a read at 0x10000100")
    (writes (write (reg "word") (value "0x44332211")) (write (reg "memory") (value "1")))
    (derivation "Without the line the memory is asked.")
    (source "§4.4.1.1")))

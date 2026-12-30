;; expectations/windows.expected.sexp — reads of `rp2040-xip-lab-v0`, derived from the data sheet by hand (MCU-RP2040.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. The file begins with an empty cache. `memory` is as in the other file.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-xip-lab-v0/expectations/windows.expected.sexp schema/expectations.sexp

(expectations
  (program "one address in four windows")
  (step (n 1) (insn "a read at 0x11000100")
    (writes (write (reg "ctr_hit") (value "0x00000000")) (write (reg "ctr_acc") (value "0x00000001")) (write (reg "memory") (value "1")))
    (derivation "It is not there, and is not kept. One word is enough.")
    (source "§2.6.3.1"))
  (step (n 2) (insn "a read at 0x12000100")
    (writes (write (reg "ctr_hit") (value "0x00000000")) (write (reg "ctr_acc") (value "0x00000002")) (write (reg "memory") (value "2")))
    (derivation "It is kept, with its whole line.")
    (source "§2.6.3.1"))
  (step (n 3) (insn "a read at 0x11000104")
    (writes (write (reg "ctr_hit") (value "0x00000001")) (write (reg "ctr_acc") (value "0x00000003")) (write (reg "memory") (value "0")))
    (derivation "The other word of the line is there.")
    (source "§2.6.3.1"))
  (step (n 4) (insn "a read at 0x13000100")
    (writes (write (reg "ctr_hit") (value "0x00000001")) (write (reg "ctr_acc") (value "0x00000004")) (write (reg "memory") (value "1")))
    (derivation "The cache is not asked.")
    (source "§2.6.3.1"))
  (step (n 5) (insn "0 is written to CTRL, and a read at 0x10000100")
    (writes (write (reg "ctrl") (value "0x00000000")) (write (reg "ctr_hit") (value "0x00000001")) (write (reg "ctr_acc") (value "0x00000005")) (write (reg "memory") (value "1")))
    (derivation "It is not asked here either.")
    (source "§2.6.3.1; Table 155"))
  (step (n 6) (insn "0xb is written to CTRL")
    (writes (write (reg "ctrl") (value "0x0000000a")))
    (derivation "POWER_DOWN forces EN to 0.")
    (source "Table 155")))

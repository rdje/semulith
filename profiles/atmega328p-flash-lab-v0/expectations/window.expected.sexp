;; expectations/window.expected.sexp — reads of `atmega328p-flash-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. The same boot loader. `asks` is whether the memory asks for its interrupt.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-flash-lab-v0/expectations/window.expected.sexp schema/expectations.sexp

(expectations
  (program "four cycles")
  (step (n 1) (insn "0x81 is written to SPMCSR")
    (writes (write (reg "spmcsr") (value "0x81")) (write (reg "asks") (value "0x0")))
    (derivation "SPMIE and SPMEN.")
    (source "§27.8.4"))
  (step (n 2) (insn "three cycles pass")
    (writes (write (reg "spmcsr") (value "0x81")))
    (derivation "SPM can still follow.")
    (source "§27.9.1"))
  (step (n 3) (insn "one more")
    (writes (write (reg "spmcsr") (value "0x80")) (write (reg "asks") (value "0x1")))
    (derivation "It is too late.")
    (source "§27.9.1; §27.8.4"))
  (step (n 4) (insn "0x87 is written to SPMCSR")
    (writes (write (reg "spmcsr") (value "0x80")) (write (reg "asks") (value "0x1")))
    (derivation "This is no command.")
    (source "§27.9.1")))

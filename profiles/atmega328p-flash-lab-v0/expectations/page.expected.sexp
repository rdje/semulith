;; expectations/page.expected.sexp — reads of `atmega328p-flash-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. BOOTSZ is 3, and the boot loader runs at word 0x3f00. Z is 0x0100, which is page 2, and holds an old program. `word` is what the processor fetches at word 0x80, the first one of this page.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-flash-lab-v0/expectations/page.expected.sexp schema/expectations.sexp

(expectations
  (program "a boot loader writes a page")
  (step (n 1) (insn "0x03 is written to SPMCSR, and SPM is executed")
    (writes (write (reg "spmcsr") (value "0x43")))
    (derivation "The page is being erased. RWWSB blocks the first section.")
    (source "§27.8.1; §27.9.1"))
  (step (n 2) (insn "4.5 milliseconds pass")
    (writes (write (reg "spmcsr") (value "0x40")))
    (derivation "SPMEN is 0, and RWWSB stays.")
    (source "§27.9.1"))
  (step (n 3) (insn "0x11 is written to SPMCSR, and SPM is executed")
    (writes (write (reg "spmcsr") (value "0x00")) (write (reg "word") (value "0xffff")))
    (derivation "The section can be read again. The page is empty.")
    (source "§27.8.1; §27.9.1"))
  (step (n 4) (insn "0x01 is written to SPMCSR, and SPM is executed with 0x1234 in R1 and R0")
    (writes (write (reg "spmcsr") (value "0x00")) (write (reg "word") (value "0xffff")))
    (derivation "The word is in the buffer.")
    (source "§27.8.2"))
  (step (n 5) (insn "0x05 is written to SPMCSR, and SPM is executed")
    (writes (write (reg "spmcsr") (value "0x45")))
    (derivation "The buffer is being written.")
    (source "§27.8.3"))
  (step (n 6) (insn "4.5 milliseconds pass, 0x11 is written to SPMCSR, and SPM is executed")
    (writes (write (reg "spmcsr") (value "0x00")) (write (reg "word") (value "0x1234")))
    (derivation "The new program is there.")
    (source "§27.8.3")))

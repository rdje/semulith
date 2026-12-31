;; expectations/panes.expected.sexp — reads of `rp2350-qmi-lab-v0`, derived from the data sheet by hand (MCU-RP2350.2,
;; 2026-12-31). A step's insn is the stimulus and its writes are the reads that follow. `refused` is 1 if the bus gets an error. The memory is that of the last file.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-qmi-lab-v0/expectations/panes.expected.sexp schema/expectations.sexp

(expectations
  (program "where a program finds the memory")
  (step (n 1) (insn "0x4000fff is written to ATRANS0, and four bytes are read at 0x1100")
    (writes (write (reg "word") (value "0x44332211")) (write (reg "atrans0") (value "0x04000fff")))
    (derivation "The pane begins with the last 4 KiB of the 16 MiB, and goes on at the beginning.")
    (source "Tables 1302 to 1305"))
  (step (n 2) (insn "0x10000 is written to ATRANS1, and four bytes are read at 0x400100")
    (writes (write (reg "word") (value "0x44332211")) (write (reg "refused") (value "0")))
    (derivation "The second pane begins at 0, and has 4 KiB.")
    (source "§12.14.4"))
  (step (n 3) (insn "four bytes are read at 0x401000")
    (writes (write (reg "refused") (value "1")))
    (derivation "There it is over.")
    (source "§12.14.4"))
  (step (n 4) (insn "four bytes are read at 0x100 without translation")
    (writes (write (reg "word") (value "0x44332211")))
    (derivation "Past the panes.")
    (source "§4.4"))
  (step (n 5) (insn "1 is written to DIRECT_CSR, and four bytes are read at 0x400100")
    (writes (write (reg "refused") (value "1")))
    (derivation "The direct mode is on.")
    (source "§12.14.5")))

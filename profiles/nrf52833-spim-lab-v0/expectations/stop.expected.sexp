;; expectations/stop.expected.sexp — reads of `nrf52833-spim-lab-v0`, derived from the product specification by hand (MCU-NRF52833.2,
;; 2026-12-31). A step's insn is the stimulus and its writes are the reads that follow. Four bytes would go out and come in, with bits of 8 cycles: a byte has 64.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-spim-lab-v0/expectations/stop.expected.sexp schema/expectations.sexp

(expectations
  (program "a transaction is suspended, resumed and stopped")
  (step (n 1) (insn "0x80000000 is written to FREQUENCY, 0x20000004 to TXD.PTR, 4 to TXD.MAXCNT, 0x20000014 to RXD.PTR, 4 to RXD.MAXCNT, 1 to PSEL.SCK, 7 to ENABLE, 1 to TASKS_START; 70 cycles, and 1 is written to TASKS_SUSPEND; 58 cycles")
    (writes (write (reg "endtx") (value "0x00000000")) (write (reg "stopped") (value "0x00000000")) (write (reg "sck") (value "0")))
    (derivation "The first byte is over.")
    (source "§6.23.1"))
  (step (n 2) (insn "1,000 cycles")
    (writes (write (reg "sck") (value "0")))
    (derivation "Nothing goes on.")
    (source "§6.23.1"))
  (step (n 3) (insn "1 is written to TASKS_RESUME; 5 cycles")
    (writes (write (reg "sck") (value "1")))
    (derivation "The second byte: its first edge.")
    (source "§6.23.1"))
  (step (n 4) (insn "1 is written to TASKS_STOP; 59 cycles")
    (writes (write (reg "stopped") (value "0x00000000")) (write (reg "endrx") (value "0x00000000")) (write (reg "txdamount") (value "0x00000000")))
    (derivation "It is not over yet.")
    (source "§6.23.1"))
  (step (n 5) (insn "a cycle")
    (writes (write (reg "endtx") (value "0x00000001")) (write (reg "endrx") (value "0x00000001")) (write (reg "end") (value "0x00000001")) (write (reg "stopped") (value "0x00000001")) (write (reg "txdamount") (value "0x00000002")) (write (reg "rxdamount") (value "0x00000002")))
    (derivation "Two bytes of four.")
    (source "§6.23.1; §6.23.6.22")))

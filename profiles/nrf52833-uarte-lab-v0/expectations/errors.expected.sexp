;; expectations/errors.expected.sexp — reads of `nrf52833-uarte-lab-v0`, derived from the product specification by hand (MCU-NRF52833.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. `word` is the word at 0x20000010, which is 0 at first. With an even parity a byte has 11 bits, 704 cycles.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-uarte-lab-v0/expectations/errors.expected.sexp schema/expectations.sexp

(expectations
  (program "wrong bits")
  (step (n 1) (insn "0x20000010 is written to RXD.PTR, 4 to RXD.MAXCNT, 0xe to CONFIG, 0 to PSEL.RXD, 8 to ENABLE and 1 to TASKS_STARTRX; 16 cycles")
    (writes (write (reg "config") (value "0x0000000e")) (write (reg "error") (value "0x00000000")))
    (derivation "Nothing has arrived.")
    (source "§6.32.9.34"))
  (step (n 2) (insn "the byte 0x07 arrives with a further bit of 0")
    (writes (write (reg "error") (value "0x00000001")) (write (reg "errorsrc") (value "0x00000002")) (write (reg "word") (value "0x00000007")))
    (derivation "0x07 has three ones, so the bit should be 1. The byte is stored.")
    (source "§6.32.4"))
  (step (n 3) (insn "0 is written to EVENTS_ERROR and 2 to ERRORSRC; the byte 0x09 arrives with a stop bit of 0")
    (writes (write (reg "error") (value "0x00000001")) (write (reg "errorsrc") (value "0x00000004")) (write (reg "word") (value "0x00000007")))
    (derivation "This byte is not stored.")
    (source "§6.32.4"))
  (step (n 4) (insn "0 is written to EVENTS_ERROR and 4 to ERRORSRC; RXD is 1 for a bit and then 0 for 704 cycles")
    (writes (write (reg "error") (value "0x00000001")) (write (reg "errorsrc") (value "0x00000004")))
    (derivation "The stop bit is a 0 again.")
    (source "§6.32.4"))
  (step (n 5) (insn "0 is written to EVENTS_ERROR; a cycle")
    (writes (write (reg "error") (value "0x00000001")) (write (reg "errorsrc") (value "0x0000000c")) (write (reg "word") (value "0x00000007")))
    (derivation "Now RXD has been 0 for longer than a byte.")
    (source "§6.32.4")))

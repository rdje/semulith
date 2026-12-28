;; expectations/four-lines.expected.sexp — reads of `sifive-spi-lab-v0`, derived from the manual by hand (MCU-FE310.2,
;; 2026-12-28). A step's insn is the stimulus and its writes are the reads that follow. A block with one pin and a flash. `periods` counts the periods of the serial clock.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-spi-lab-v0/expectations/four-lines.expected.sexp schema/expectations.sexp

(expectations
  (program "a read command that uses four lines")
  (step (n 1) (insn "0x00eb2867 is written to ffmt; a read of 32 bits at 0x100")
    (writes (write (reg "value") (value "0x03020100")) (write (reg "periods") (value "28")))
    (derivation "The command 0xEB on one line takes 8 periods, 24 bits of address on four lines 6, the idle periods are 6, and 32 bits of data on four lines take 8.")
    (source "§19.12, Table 79; §19.19, Table 89"))
  (step (n 2) (insn "a read of 32 bits at 0x104")
    (writes (write (reg "value") (value "0x07060504")) (write (reg "periods") (value "36")))
    (derivation "Data only.")
    (source "§19.1")))

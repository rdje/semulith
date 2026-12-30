;; expectations/window.expected.sexp — reads of `rp2040-ssi-lab-v0`, derived from the data sheet by hand (MCU-RP2040.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. `word` is what the fetch gives, and `clocks` how many clocks of the line pass for its command, address, pause and data.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-ssi-lab-v0/expectations/window.expected.sexp schema/expectations.sexp

(expectations
  (program "the same bytes, read through the window of the flash memory")
  (step (n 1) (insn "0x1f0300 is written to CTRLR0, 2 to BAUDR, 0x03000218 to SPI_CTRLR0, 1 to SER and 1 to SSIENR, and 0x10000100 is read")
    (writes (write (reg "word") (value "0x44332211")) (write (reg "clocks") (value "64")))
    (derivation "The configuration that the data sheet gives for the command 03h: 8 bits of command, 24 of address, and 32 of data, over one line. The first byte is the lowest one.")
    (source "§4.10.3"))
  (step (n 2) (insn "0 is written to SSIENR, 0x5f0300 to CTRLR0, 0xeb003219 to SPI_CTRLR0 and 1 to SSIENR, and 0x10000100 is read")
    (writes (write (reg "word") (value "0x44332211")) (write (reg "clocks") (value "28")))
    (derivation "The command EBh: 8 clocks for it on one line, 6 for the address on four, 6 of a pause in which the memory waits, and 8 for the data.")
    (source "§4.10.10.4.2; Table 609")))

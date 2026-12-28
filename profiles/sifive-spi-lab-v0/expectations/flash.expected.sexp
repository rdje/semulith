;; expectations/flash.expected.sexp — reads of `sifive-spi-lab-v0`, derived from the manual by hand (MCU-FE310.2,
;; 2026-12-28). A step's insn is the stimulus and its writes are the reads that follow. A block with one pin and a flash. The flash has at each address the lowest 8 bits of this address. `commands` counts the read commands that it has received.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-spi-lab-v0/expectations/flash.expected.sexp schema/expectations.sexp

(expectations
  (program "reads of a flash memory in the window")
  (step (n 1) (insn "a reset")
    (writes (write (reg "fctrl") (value "0x00000001")) (write (reg "ffmt") (value "0x00030007")) (write (reg "fmt") (value "0x00080008")) (write (reg "txmark") (value "0x00000001")) (write (reg "ip") (value "0x00000001")))
    (derivation "The transmit queue has fewer frames than one.")
    (source "§19.12; §19.15; §19.18; §19.19"))
  (step (n 2) (insn "a read of 32 bits at 0x12344")
    (writes (write (reg "value") (value "0x47464544")) (write (reg "commands") (value "1")) (write (reg "levels") (value "0")))
    (derivation "The command 0x03, three bytes of address, and four of data.")
    (source "§19.19, Table 89"))
  (step (n 3) (insn "a read of 16 bits at 0x12348")
    (writes (write (reg "value") (value "0x4948")) (write (reg "commands") (value "1")))
    (derivation "The flash goes on sending.")
    (source "§19.1"))
  (step (n 4) (insn "a read of 8 bits at 0x12340")
    (writes (write (reg "value") (value "0x40")) (write (reg "commands") (value "2")))
    (derivation "Another place needs a new command.")
    (source "§19.1"))
  (step (n 5) (insn "0 is written to fctrl; 1 cycle; a read of 32 bits at 0x12344")
    (writes (write (reg "value") (value "0x00000000")) (write (reg "commands") (value "2")) (write (reg "levels") (value "1")))
    (derivation "The window is closed.")
    (source "§19.1")))

;; expectations/identity.expected.sexp — reads of `atmega328p-flash-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. The low fuses are 0x62, the high ones 0xd9, and no lock bit is programmed. `byte` is what LPM reads.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-flash-lab-v0/expectations/identity.expected.sexp schema/expectations.sexp

(expectations
  (program "which chip is this")
  (step (n 1) (insn "0x21 is written to SPMCSR, and LPM reads with Z at 0")
    (writes (write (reg "byte") (value "0x1e")) (write (reg "spmcsr") (value "0x00")))
    (derivation "Microchip, once Atmel.")
    (source "Table 27-5; Table 28-10"))
  (step (n 2) (insn "the same with Z at 2")
    (writes (write (reg "byte") (value "0x95")))
    (derivation "32 kibibytes.")
    (source "Table 28-10"))
  (step (n 3) (insn "the same with Z at 4")
    (writes (write (reg "byte") (value "0xf")))
    (derivation "The ATmega328P.")
    (source "Table 28-10"))
  (step (n 4) (insn "0x09 is written to SPMCSR, and LPM reads with Z at 0")
    (writes (write (reg "byte") (value "0x62")))
    (derivation "The low fuses.")
    (source "§27.8.9"))
  (step (n 5) (insn "the same with Z at 3")
    (writes (write (reg "byte") (value "0xd9")))
    (derivation "The high fuses.")
    (source "§27.8.9"))
  (step (n 6) (insn "the same with Z at 1")
    (writes (write (reg "byte") (value "0xff")))
    (derivation "No lock bit is programmed.")
    (source "§27.8.9")))

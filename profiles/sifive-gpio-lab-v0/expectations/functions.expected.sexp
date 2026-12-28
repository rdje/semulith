;; expectations/functions.expected.sexp — reads of `sifive-gpio-lab-v0`, derived from the manual by hand (MCU-FE310.2,
;; 2026-12-28). A step's insn is the stimulus and its writes are the reads that follow. IOF1 of the pins 19, 21 and 22 drives them as outputs, to 1, 0 and 1. IOF0 of pin 17 is an output at 1.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-gpio-lab-v0/expectations/functions.expected.sexp schema/expectations.sexp

(expectations
  (program "the lights of a board, given to a pulse-width modulator")
  (step (n 1) (insn "a reset; 0x00000000 is written to iof_sel and 0x00020000 to iof_en")
    (writes (write (reg "driven") (value "0x00020000")) (write (reg "pins") (value "0x00020000")))
    (derivation "Pin 17 belongs to IOF0, the serial port's output.")
    (source "§17.8, Table 53"))
  (step (n 2) (insn "0x00680000 is written to iof_sel and 0x006a0000 to iof_en")
    (writes (write (reg "driven") (value "0x006a0000")) (write (reg "pins") (value "0x004a0000")))
    (derivation "Pins 19, 21 and 22 belong to IOF1.")
    (source "§17.8, Table 53"))
  (step (n 3) (insn "0x00680000 is written to out_xor")
    (writes (write (reg "driven") (value "0x006a0000")) (write (reg "pins") (value "0x00220000")))
    (derivation "The levels of the function are inverted too.")
    (source "§17.7"))
  (step (n 4) (insn "0x00020000 is written to iof_sel")
    (writes (write (reg "driven") (value "0x00000000")) (write (reg "pins") (value "0x00000000")))
    (derivation "Pin 17 has no IOF1 and the pins 19, 21 and 22 have no IOF0: the registers have them, and none is an output.")
    (source "§17.8, Table 53")))

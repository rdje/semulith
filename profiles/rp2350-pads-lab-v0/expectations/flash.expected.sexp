;; expectations/flash.expected.sexp — reads of `rp2350-pads-lab-v0`, derived from the data sheet by hand (MCU-RP2350.2,
;; 2026-12-31). A step's insn is the stimulus and its writes are the reads that follow. `ss_level` and `sclk_level` are the levels of two pads, 0 or 1.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-pads-lab-v0/expectations/flash.expected.sexp schema/expectations.sexp

(expectations
  (program "the pads of the flash memory after a power-up")
  (step (n 1) (insn "a power-up")
    (writes (write (reg "qspi_gpio_qspi_sclk") (value "0x00000156")) (write (reg "qspi_gpio_qspi_sd0") (value "0x00000156")) (write (reg "qspi_gpio_qspi_sd2") (value "0x0000015a")) (write (reg "qspi_gpio_qspi_ss") (value "0x0000015a")) (write (reg "sclk_level") (value "0")) (write (reg "ss_level") (value "1")))
    (derivation "The select of the memory is pulled up, so that the memory is not chosen.")
    (source "§9.3; Tables 905 to 910"))
  (step (n 2) (insn "1 is written to VOLTAGE_SELECT")
    (writes (write (reg "qspi_voltage_select") (value "0x00000001")))
    (derivation "The inputs are set for 1.8 V.")
    (source "Table 904")))

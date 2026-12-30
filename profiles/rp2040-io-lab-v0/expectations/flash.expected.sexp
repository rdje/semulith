;; expectations/flash.expected.sexp — reads of `rp2040-io-lab-v0`, derived from the data sheet by hand (MCU-RP2040.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. Every pad of the bank is low at the beginning.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-io-lab-v0/expectations/flash.expected.sexp schema/expectations.sexp

(expectations
  (program "the pin that selects the flash memory")
  (step (n 1) (insn "0 is written to GPIO_QSPI_SS_CTRL, and the interface for the flash memory drives the pin low")
    (writes (write (reg "gpio_qspi_ss_ctrl") (value "0x00000000")) (write (reg "gpio_qspi_ss_status") (value "0x00003000")) (write (reg "gpio_qspi_sclk_status") (value "0x00000000")) (write (reg "intr") (value "0x00111111")))
    (derivation "The second pin of the bank has a function, and the first has none.")
    (source "§2.19.2, Table 281; Tables 326 to 329"))
  (step (n 2) (insn "0x300 is written to GPIO_QSPI_SS_CTRL, and the pad becomes high")
    (writes (write (reg "gpio_qspi_ss_status") (value "0x050a3200")) (write (reg "intr") (value "0x001111a1")))
    (derivation "OUTOVER 3 takes the memory's select away from the interface.")
    (source "Tables 327 to 329"))
  (step (n 3) (insn "0x80 is written to DORMANT_WAKE_INTE")
    (writes (write (reg "dormant_wake_ints") (value "0x00000080")) (write (reg "proc0_ints") (value "0x00000000")) (write (reg "proc1_ints") (value "0x00000000")))
    (derivation "The edge wakes the chip.")
    (source "§2.19.3; Tables 336 and 338")))

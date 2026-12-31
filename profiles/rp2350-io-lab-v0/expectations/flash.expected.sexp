;; expectations/flash.expected.sexp — reads of `rp2350-io-lab-v0`, derived from the data sheet by hand (MCU-RP2350.2,
;; 2026-12-31). A step's insn is the stimulus and its writes are the reads that follow. Every pad of the bank is low at the beginning.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-io-lab-v0/expectations/flash.expected.sexp schema/expectations.sexp

(expectations
  (program "the pin that selects the flash memory")
  (step (n 1) (insn "0 is written to GPIO_QSPI_SS_CTRL, and the interface for the flash memory drives the pin low")
    (writes (write (reg "gpio_qspi_ss_ctrl") (value "0x00000000")) (write (reg "gpio_qspi_ss_status") (value "0x00002000")) (write (reg "gpio_qspi_sclk_status") (value "0x00000000")) (write (reg "intr") (value "0x11111111")))
    (derivation "The fourth pin of the bank has a function, and the third has none.")
    (source "§9.4, Table 647; Tables 823 to 826 and 841"))
  (step (n 2) (insn "0x3000 is written to GPIO_QSPI_SS_CTRL, and the pad becomes high")
    (writes (write (reg "gpio_qspi_ss_status") (value "0x04022200")) (write (reg "intr") (value "0x1111a111")))
    (derivation "OUTOVER 3 takes the memory's select away from the interface.")
    (source "Tables 825, 826 and 841"))
  (step (n 3) (insn "0x8000 is written to DORMANT_WAKE_INTE")
    (writes (write (reg "dormant_wake_ints") (value "0x00008000")) (write (reg "irqsummary_coma_wake_secure") (value "0x00000008")) (write (reg "proc0_ints") (value "0x00000000")) (write (reg "proc1_ints") (value "0x00000000")))
    (derivation "The edge wakes the chip.")
    (source "§9.5; Tables 839, 848 and 850")))

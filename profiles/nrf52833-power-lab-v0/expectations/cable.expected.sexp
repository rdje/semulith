;; expectations/cable.expected.sexp — reads of `nrf52833-power-lab-v0`, derived from the product specification by hand (MCU-NRF52833.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. `wakes` is 1 if the supply of the USB socket wakes the chip up.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-power-lab-v0/expectations/cable.expected.sexp schema/expectations.sexp

(expectations
  (program "a USB cable")
  (step (n 1) (insn "INTENSET 0x380; the USB supply comes")
    (writes (write (reg "usbdetected") (value "0x00000001")) (write (reg "usbregstatus") (value "0x00000001")) (write (reg "line") (value "1")) (write (reg "wakes") (value "0")))
    (derivation "Bit 7 of INTENSET is that of USBDETECTED.")
    (source "§5.3.2; §5.3.7.9"))
  (step (n 2) (insn "the USB device is enabled; 999 microseconds")
    (writes (write (reg "usbpwrrdy") (value "0x00000000")) (write (reg "usbregstatus") (value "0x00000001")))
    (derivation "The regulator needs 1 ms.")
    (source "§5.3.8.6"))
  (step (n 3) (insn "a microsecond")
    (writes (write (reg "usbpwrrdy") (value "0x00000001")) (write (reg "usbregstatus") (value "0x00000003")))
    (derivation "It has settled.")
    (source "§5.3.2; §5.3.7.13"))
  (step (n 4) (insn "the USB supply goes")
    (writes (write (reg "usbremoved") (value "0x00000001")) (write (reg "usbregstatus") (value "0x00000000")))
    (derivation "Nothing is there any more.")
    (source "§5.3.2"))
  (step (n 5) (insn "1 is written to SYSTEMOFF; the USB supply comes, and the chip is reset by it")
    (writes (write (reg "wakes") (value "1")) (write (reg "resetreas") (value "0x00100000")) (write (reg "usbregstatus") (value "0x00000001")))
    (derivation "Bit 20.")
    (source "§5.3.2; §5.3.7.11")))

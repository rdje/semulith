;; expectations/two-buffers.expected.sexp — reads of `rp2040-usb-lab-v0`, derived from the data sheet by hand (MCU-RP2040.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. Endpoint 2 takes data from the host. Its buffers are at 0x180 and 0x1c0, and each of them interrupts.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-usb-lab-v0/expectations/two-buffers.expected.sexp schema/expectations.sexp

(expectations
  (program "an endpoint that takes data in two buffers")
  (step (n 1) (insn "9 is written to USB_MUXING, 0xc to USB_PWR, 1 to MAIN_CTRL, 0x20010000 to SIE_CTRL and 0x11010 to INTE, 0xe8000180 is put at 0x14 and 0x24401440 at 0x94, and the host resets the device")
    (writes (write (reg "buff_status") (value "0x00000000")) (write (reg "memory_94") (value "0x24401440")))
    (derivation "Two buffers of 64 bytes wait: one for the first kind of data, and one for the second. The first one comes first.")
    (source "Tables 394 to 396"))
  (step (n 2) (insn "0x80000 is written to SIE_STATUS, and the host sends 11 22 33 44")
    (writes (write (reg "answer") (value "ack")) (write (reg "memory_180") (value "0x44332211")) (write (reg "memory_94") (value "0x24408004")) (write (reg "buff_status") (value "0x00000020")) (write (reg "buff_cpu_should_handle") (value "0x00000000")))
    (derivation "The first one is full, with four bytes. The other half of the word is as before.")
    (source "§4.1.2.8.3"))
  (step (n 3) (insn "the host sends 55 66, of the second kind")
    (writes (write (reg "answer") (value "ack")) (write (reg "memory_94") (value "0xa0028004")) (write (reg "buff_status") (value "0x00000020")) (write (reg "buff_cpu_should_handle") (value "0x00000000")))
    (derivation "The second one is full too. The program has not dealt with the first one yet.")
    (source "§4.1.2.8.2"))
  (step (n 4) (insn "the host sends 77")
    (writes (write (reg "answer") (value "nak")) (write (reg "memory_94") (value "0xa0028004")))
    (derivation "There is no room.")
    (source "USB 2.0 §8.4.6.3"))
  (step (n 5) (insn "0x20 is written to BUFF_STATUS")
    (writes (write (reg "buff_status") (value "0x00000020")) (write (reg "buff_cpu_should_handle") (value "0x00000020")) (write (reg "interrupt") (value "1")))
    (derivation "The bit is set again, for the second buffer.")
    (source "§4.1.2.8.2"))
  (step (n 6) (insn "0x20 is written to BUFF_STATUS")
    (writes (write (reg "buff_status") (value "0x00000000")) (write (reg "interrupt") (value "0")))
    (derivation "Both are dealt with.")
    (source "Table 406")))

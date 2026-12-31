;; expectations/spacing.expected.sexp — reads of `nrf52833-radio-lab-v0`, derived from the product specification by hand (MCU-NRF52833.2,
;; 2026-12-31). A step's insn is the stimulus and its writes are the reads that follow. A packet of an address and one byte of a CRC arrives, and the radio answers with one like it. `level` is what the radio sends: 1, 0, or 2 for nothing.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-radio-lab-v0/expectations/spacing.expected.sexp schema/expectations.sexp

(expectations
  (program "an answer after 150 microseconds")
  (step (n 1) (insn "0x20000 is written to PCNF1, 0xc1a50000 to BASE0, 0x37 to PREFIX0, 1 to RXADDRESSES, 0x101 to CRCCNF, 7 to CRCPOLY, 7 to SHORTS, 150 to TIFS and 1 to TASKS_RXEN; 2,240 cycles")
    (writes (write (reg "state") (value "0x00000003")) (write (reg "ready") (value "0x00000001")))
    (derivation "The search for a packet has begun.")
    (source "§6.18.7"))
  (step (n 2) (insn "32 bits of a packet")
    (writes (write (reg "address") (value "0x00000001")) (write (reg "payload") (value "0x00000001")) (write (reg "end") (value "0x00000000")))
    (derivation "There is no payload, and it is over at once.")
    (source "§6.18.5, Figure 91"))
  (step (n 3) (insn "7 bits")
    (writes (write (reg "end") (value "0x00000000")))
    (derivation "The CRC.")
    (source "§6.18.4"))
  (step (n 4) (insn "0 is written to EVENTS_READY; a bit")
    (writes (write (reg "end") (value "0x00000001")) (write (reg "crcok") (value "0x00000001")) (write (reg "disabled") (value "0x00000001")) (write (reg "state") (value "0x00000009")) (write (reg "ready") (value "0x00000000")))
    (derivation "The packet is over. The two shortcuts turn the receiver off, and the transmitter on.")
    (source "§6.18.9, Figure 98"))
  (step (n 5) (insn "2,399 cycles")
    (writes (write (reg "state") (value "0x00000009")) (write (reg "ready") (value "0x00000000")) (write (reg "level") (value "2")))
    (derivation "150 microseconds are 2,400 cycles, and the ramp-up alone would have had 2,240.")
    (source "§6.18.9"))
  (step (n 6) (insn "a cycle")
    (writes (write (reg "state") (value "0x0000000b")) (write (reg "ready") (value "0x00000001")) (write (reg "level") (value "1")))
    (derivation "The first bit of the answer.")
    (source "§6.18.9, Figure 98")))

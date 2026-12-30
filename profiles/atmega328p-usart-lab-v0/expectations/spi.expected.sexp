;; expectations/spi.expected.sexp — reads of `atmega328p-usart-lab-v0`, derived from the data sheet by hand (MCU-AVR.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. After a reset 0xc0 is written to UCSR0C, 0x18 to UCSR0B and 0x01 to UBRR0L: mode 0, the highest bit first, and an edge every two cycles. The slave has 0x35, and puts its first bit out at once and each other one with a falling edge.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-usart-lab-v0/expectations/spi.expected.sexp schema/expectations.sexp

(expectations
  (program "a byte in each direction on an SPI bus")
  (step (n 1) (insn "nothing happens")
    (writes (write (reg "xck") (value "0x0")) (write (reg "txd") (value "0x1")) (write (reg "ucsr0a") (value "0x20")))
    (derivation "XCK rests at the level that UCPOL0 says.")
    (source "Table 21-2"))
  (step (n 2) (insn "0x5e is written to UDR0, and TXD goes low")
    (writes (write (reg "xck") (value "0x0")) (write (reg "txd") (value "0x0")))
    (derivation "Bit 7 is there before the first edge.")
    (source "Table 21-2"))
  (step (n 3) (insn "two cycles")
    (writes (write (reg "xck") (value "0x1")) (write (reg "txd") (value "0x0")))
    (derivation "The first edge. Both sides sample.")
    (source "Table 21-2"))
  (step (n 4) (insn "two cycles")
    (writes (write (reg "xck") (value "0x0")) (write (reg "txd") (value "0x1")))
    (derivation "The second edge brings bit 6.")
    (source "Table 21-2"))
  (step (n 5) (insn "26 cycles")
    (writes (write (reg "xck") (value "0x1")) (write (reg "txd") (value "0x0")) (write (reg "ucsr0a") (value "0xa0")))
    (derivation "The eighth rising edge, with bit 0. All bits of the slave are there.")
    (source "§21.5; §21.6"))
  (step (n 6) (insn "two cycles")
    (writes (write (reg "xck") (value "0x0")) (write (reg "txd") (value "0x1")) (write (reg "ucsr0a") (value "0xe0")) (write (reg "udr0") (value "0x35")))
    (derivation "The frame is over, and the line rests high.")
    (source "§21.5; §21.6.1")))

;; sources.sexp — the two pinned sources of `rp2040-uart-lab-v0` (MCU-RP2040.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-uart-lab-v0/sources.sexp schema/sources.sexp

(comment "Two sources: section 4.2 (UART) of Raspberry Pi's data sheet of the RP2040, read whole, with §2.1, which says how every register of the"
         "chip is reached. Section 4.2 is an excerpt of Arm's manual of the block, which is the second source."
         "Both came through the materials corpus (chipdoc), not over HTTP, so their `http_status` is 0. The digests were checked"
         "against the files on 2026-12-30. The table of registers was compared with the maker's register description, RP2040.svd."
         ""
         "Terms: the data sheet is under CC BY-ND 4.0. Arm has all rights in its manual. Nothing of either is redistributed: the dossier states facts in its own words, by locator, with short attributed"
         "quotations where a wording matters.")

(sources (publication "Raspberry Pi RP2040 Datasheet, build 3184e62, section 4.2 (UART), with Arm DDI0183G, PrimeCell UART (PL011) Technical Reference Manual")
  (not_this_publication "the data sheet of the RP2350, and that of the board Raspberry Pi Pico")
  (revision "build-version 3184e62-clean, 2025-02-20; issue G, 18 December 2007")
  (base_url "chipdoc corpus: raspberry-pi/mcu/rp2040/current/RP-008371-DS-1_2025-02-20_RP2040_Datasheet.pdf; peripherals/uart-pl011/current/DDI0183G_uart_pl011_r1p5_trm.pdf")
  (retrieved "2026-12-30")
  (work_dir ".materials")
  (comment "repo-volume, untracked; scripts/materials.py owns the cache")
  (source (id "RP2040-DS") (file "raspberry-pi/rp2040-ds.pdf")
    (title "RP2040 Datasheet") (chapter_version "3184e62")
    (sha256 "be56fbb75ba0ae9e26558a73c93ac3e75c2ad4e6878d3b6703de2a76d886ea8c")
    (bytes 5301205) (http_status 0)
    (supplies "§4.2, the serial ports: the baud rate, the format of a character, its errors, the queues, the flow control, the requests to the DMA controller, the interrupts and 22 registers. §2.1.2 and §2.1.4: how a register of the chip is written bit by bit, and what a narrow access does. It does NOT supply: with which cycles the pulses come, what a write without room does, and the notes of Arm's manual about changes while the port works."))
  (source (id "ARM-PL011-DDI0183G") (file "arm/pl011-trm.pdf")
    (title "PrimeCell UART (PL011) Technical Reference Manual, r1p5") (chapter_version "DDI0183G")
    (sha256 "9cfe1a296ebe7accd905fb569e4c545ed9ca01d8341603568017319abe7e51e7")
    (bytes 594069) (http_status 0)
    (supplies "§3.3: what the excerpt in the data sheet leaves out. When a new divisor counts, how the transmit queue is emptied, that any write clears the errors, and that the time-out needs its mask. It does NOT supply: what the RP2040 connects.")))

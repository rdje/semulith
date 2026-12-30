;; sources.sexp — the two pinned sources of `rp2040-usb-lab-v0` (MCU-RP2040.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-usb-lab-v0/sources.sexp schema/sources.sexp

(comment "Two sources: section 4.1 (USB) of Raspberry Pi's data sheet of the RP2040, read whole, with §2.1, which says how every register of the"
         "chip is reached. What a device answers, and in what time, the data sheet leaves to the standard of the bus, which is the second source."
         "Both came through the materials corpus (chipdoc), not over HTTP, so their `http_status` is 0. The digests were checked"
         "against the files on 2026-12-30. The table of registers was compared with the maker's register description, RP2040.svd."
         ""
         "Terms: the data sheet is under CC BY-ND 4.0. The authors of the standard have all rights in it. Nothing of either is redistributed: the dossier states facts in its own words, by locator, with short attributed"
         "quotations where a wording matters.")

(sources (publication "Raspberry Pi RP2040 Datasheet, build 3184e62, section 4.1 (USB), with revision 2.0, Universal Serial Bus Specification")
  (not_this_publication "the data sheet of the RP2350, and that of the board Raspberry Pi Pico")
  (revision "build-version 3184e62-clean, 2025-02-20; revision 2.0, 27 April 2000")
  (base_url "chipdoc corpus: raspberry-pi/mcu/rp2040/current/RP-008371-DS-1_2025-02-20_RP2040_Datasheet.pdf; peripherals/usb-2.0/current/USB_2.0_Specification_20240927.pdf")
  (retrieved "2026-12-30")
  (work_dir ".materials")
  (comment "repo-volume, untracked; scripts/materials.py owns the cache")
  (source (id "RP2040-DS") (file "raspberry-pi/rp2040-ds.pdf")
    (title "RP2040 Datasheet") (chapter_version "3184e62")
    (sha256 "be56fbb75ba0ae9e26558a73c93ac3e75c2ad4e6878d3b6703de2a76d886ea8c")
    (bytes 5301205) (http_status 0)
    (supplies "§4.1, the USB controller: the memory that it shares with a program, what it does with each packet as a device, the signals of the supply, the interrupts and 38 registers. §2.1.2 and §2.1.4: how a register of the chip is written bit by bit, and what a narrow access does. It does NOT supply: what a device has to answer by the standard of the bus, any time beside that of a bit, what the values of LINE_STATE stand for, and what a bus reset changes."))
  (source (id "USB-2.0") (file "usb/usb-2.0.pdf")
    (title "Universal Serial Bus Specification") (chapter_version "2.0")
    (sha256 "d39698a33486c399124af92bd02e4f978fd9a836b5cf4e52e6e4633eb1d89f61")
    (bytes 5983789) (http_status 0)
    (supplies "§7.1.7: the signals for a reset, for a bus that sleeps, and for one that is woken, with their times. §7.1.18 and §7.1.19: how long each side waits. §8.2 to §8.5: the packets, and what a device answers to each, in the order in which its reasons count. It does NOT supply: anything about the RP2040.")))

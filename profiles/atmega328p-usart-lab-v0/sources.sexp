;; sources.sexp — the pinned source of `atmega328p-usart-lab-v0` (MCU-AVR.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-usart-lab-v0/sources.sexp schema/sources.sexp

(comment "One source: chapters 20 (USART0) and 21 (USART in SPI Mode) of Microchip's data sheet of the ATmega328P, read whole, with §8.5, which says how the registers of"
         "all devices are reached. It came through the materials corpus (chipdoc), not over HTTP, so its `http_status` is 0. The digest was"
         "checked against the file on 2026-12-30."
         ""
         "Terms: Microchip reserves all rights. Nothing of it is redistributed: the dossier states facts in its own words, by locator, with"
         "short attributed quotations where a wording matters.")

(sources (publication "Microchip ATmega48A/PA/88A/PA/168A/PA/328/P megaAVR Data Sheet, DS40002061A, chapters 20 (USART0) and 21 (USART in SPI Mode)")
  (not_this_publication "the data sheets of the ATmega328PB and of the ATmega2560, and the board's own documents")
  (revision "DS40002061A, 2018")
  (base_url "chipdoc corpus: microchip/mcu/avr/atmega328p/current/DS40002061A_ATmega48A_PA_88A_PA_168A_PA_328_P_Data_Sheet.pdf")
  (retrieved "2026-12-30")
  (work_dir ".materials")
  (comment "repo-volume, untracked; scripts/materials.py owns the cache")
  (source (id "MICROCHIP-ATMEGA328P-DS40002061A") (file "microchip/atmega328p-ds.pdf")
    (title "ATmega48A/PA/88A/PA/168A/PA/328/P megaAVR Data Sheet") (chapter_version "DS40002061A")
    (sha256 "bf1c2e470f8ec7d4db340984f57556342557fed3eb9c457dd174b08db5993af6")
    (bytes 34343538) (http_status 0)
    (supplies "chapters 20 and 21, the serial port: what a frame is, how the rate comes about, how a receiver finds the bits in a noisy line, what is lost when nobody reads, and what is otherwise with a common clock and on an SPI bus. §14.3.3: what the port decides for its three pins. §8.5: how the registers of all devices are reached. It does NOT supply: when a frame begins after a character was written, with which character the flag for a loss comes, and what a change in the middle of a frame does.")))

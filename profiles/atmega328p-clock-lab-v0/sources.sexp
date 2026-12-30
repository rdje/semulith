;; sources.sexp — the pinned source of `atmega328p-clock-lab-v0` (MCU-AVR.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-clock-lab-v0/sources.sexp schema/sources.sexp

(comment "One source: chapters 9 and 10 (System Clock and Clock Options, Power Management and Sleep Modes) of Microchip's data sheet of the ATmega328P, read whole, with §8.5, which says how the registers of"
         "all devices are reached. It came through the materials corpus (chipdoc), not over HTTP, so its `http_status` is 0. The digest was"
         "checked against the file on 2026-12-30."
         ""
         "Terms: Microchip reserves all rights. Nothing of it is redistributed: the dossier states facts in its own words, by locator, with"
         "short attributed quotations where a wording matters.")

(sources (publication "Microchip ATmega48A/PA/88A/PA/168A/PA/328/P megaAVR Data Sheet, DS40002061A, chapters 9 and 10 (System Clock and Clock Options, Power Management and Sleep Modes)")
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
    (supplies "chapters 9 and 10: where the clock comes from, how it is divided, how long it needs to start, the six ways to sleep with what still runs and what ends them, and the register that shuts modules. §12.5 and §14.4.1: the other bits of MCUCR. Chapter 28: the fuses. §8.5: how the registers of all devices are reached. It does NOT supply: how fast the calibrated oscillator is with a value other than that of the factory, and what the chip does with the reserved choices.")))

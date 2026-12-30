;; sources.sexp — the pinned sources of `avre-plus-lab-v0` (MCU-AVR.1, 2026-12-29).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/avre-plus-lab-v0/sources.sexp schema/sources.sexp

(comment "Two documents: the instructions of all AVR processors, and the chip whose processor this is. They came through the materials"
         "corpus (chipdoc), not over HTTP, so their http_status is 0. The digests were checked against the files on 2026-12-29."
         ""
         "Terms: Microchip reserves all rights in both. Nothing of them is redistributed: the dossier states facts in its own words,"
         "by locator, with short attributed quotations where a wording matters.")

(sources (publication "Microchip DS40002198B (AVR Instruction Set Manual) and DS40002061A (data sheet of the ATmega328P and its smaller sisters)")
  (not_this_publication "the older instruction set manual Atmel-0856; the data sheets of the ATmega328PB and of the ATmega2560; the manuals of the newer cores AVRxm and AVRxt")
  (revision "DS40002198B of 2021")
  (base_url "chipdoc corpus: microchip/mcu/avr")
  (retrieved "2026-12-29")
  (work_dir ".materials")
  (comment "repo-volume, untracked; scripts/materials.py owns the cache")
  (source (id "MICROCHIP-AVR-ISA-DS40002198B") (file "microchip/avr-isa.pdf")
    (title "AVR Instruction Set Manual, DS40002198B")
    (sha256 "3b5e1d0ed09f80001e2ebbefdcc8aa97a4e4aa7ecc9df0c66fa0478360a9e05a")
    (bytes 1232586) (http_status 0)
    (supplies "the instructions: for each one its encoding, its operation, a formula for each flag, and its cycles in each version of the core"))
  (source (id "MICROCHIP-ATMEGA328P-DS40002061A") (file "microchip/atmega328p-ds.pdf")
    (title "ATmega48A/PA/88A/PA/168A/PA/328/P Data Sheet, DS40002061A")
    (sha256 "bf1c2e470f8ec7d4db340984f57556342557fed3eb9c457dd174b08db5993af6")
    (bytes 34343538) (http_status 0)
    (supplies "the processor in its chip: the status register, the 32 registers and the stack pointer among the data, the sizes of the two memories, how an interrupt begins and ends, and the sleep")))

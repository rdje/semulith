;; sources.sexp — the pinned source of `rp2350-io-lab-v0` (MCU-RP2350.2, 2026-12-31).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-io-lab-v0/sources.sexp schema/sources.sexp

(comment "One source: sections 9.1, 9.4, 9.5, 9.11.1 and 9.11.2 of Raspberry Pi's data sheet of the RP2350, read whole, with §2.1, which says how every register of the"
         "chip is reached. It came through the materials corpus (chipdoc), not over HTTP, so its `http_status` is 0. The digest was checked"
         "against the file on 2026-12-31. The table of registers was compared with the maker's register description, RP2350.svd."
         ""
         "Terms: CC BY-ND 4.0. Nothing of it is redistributed: the dossier states facts in its own words, by locator, with short attributed"
         "quotations where a wording matters.")

(sources (publication "Raspberry Pi RP2350 Datasheet, build d126e9e, sections 9.1, 9.4, 9.5, 9.11.1 and 9.11.2")
  (not_this_publication "the data sheet of the RP2040, and that of the board Raspberry Pi Pico 2")
  (revision "build-version d126e9e-clean, 2025-07-29")
  (base_url "chipdoc corpus: raspberry-pi/mcu/rp2350/current/RP2350_2025-07-29_RP2350_Datasheet.pdf")
  (retrieved "2026-12-31")
  (work_dir ".materials")
  (comment "repo-volume, untracked; scripts/materials.py owns the cache")
  (source (id "RP2350-DS") (file "raspberry-pi/rp2350-ds.pdf")
    (title "RP2350 Datasheet") (chapter_version "d126e9e")
    (sha256 "2877d0f270fb6d6a57943bee58aaad536aa027bea1e5b1c4ce2541a3230d4be8")
    (bytes 7968417) (http_status 0)
    (supplies "§9.1, §9.4 and §9.5, the pins: Table 645 with the functions of 48 pins and Table 647 with those of eight more, the changes of a signal, and the interrupts of a pin; §9.11.1 and §9.11.2 with 200 registers. Appendix A: what the types of the registers mean. §2.1.3 and §2.1.5: how a register of the chip is written bit by bit, and what a narrow access does. It does NOT supply: what a number does that names no function, how short a pulse may be, what a device sees that no pin belongs to, and how the interrupts are split between the secure side and the other.")))

;; sources.sexp — the pinned source of `rp2350-sio-lab-v0` (MCU-RP2350.2, 2026-12-31).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-sio-lab-v0/sources.sexp schema/sources.sexp

(comment "One source: section 3.1 (SIO) of Raspberry Pi's data sheet of the RP2350, read whole, with §2.1, which says how every register of the"
         "chip is reached. It came through the materials corpus (chipdoc), not over HTTP, so its `http_status` is 0. The digest was checked"
         "against the file on 2026-12-31. The table of registers was compared with the maker's register description, RP2350.svd."
         ""
         "Terms: CC BY-ND 4.0. Nothing of it is redistributed: the dossier states facts in its own words, by locator, with short attributed"
         "quotations where a wording matters.")

(sources (publication "Raspberry Pi RP2350 Datasheet, build d126e9e, section 3.1 (SIO)")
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
    (supplies "§3.1, the SIO block: the two sides, the pins, 32 locks, the mailboxes, the bells, the RISC-V timer, the interpolators with nine programs and what they print, and 108 registers. §3.2: the numbers of the interrupts. Appendix A: what the types of the registers mean. Appendix E: the erratum of the locks. §2.1.5: what a narrow access does. It does NOT supply: what the encoder for a video signal gives, how soon a word in a mailbox can be read, and what the interpolators do with settings that make no sense.")))

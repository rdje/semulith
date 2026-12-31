;; sources.sexp — the pinned source of `rp2350-rosc-lab-v0` (MCU-RP2350.2, 2026-12-31).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-rosc-lab-v0/sources.sexp schema/sources.sexp

(comment "One source: section 8.3 (Ring oscillator (ROSC)) of Raspberry Pi's data sheet of the RP2350, read whole, with §2.1, which says how every register of the"
         "chip is reached. It came through the materials corpus (chipdoc), not over HTTP, so its `http_status` is 0. The digest was checked"
         "against the file on 2026-12-31. The table of registers was compared with the maker's register description, RP2350.svd."
         ""
         "Terms: CC BY-ND 4.0. Nothing of it is redistributed: the dossier states facts in its own words, by locator, with short attributed"
         "quotations where a wording matters.")

(sources (publication "Raspberry Pi RP2350 Datasheet, build d126e9e, section 8.3 (Ring oscillator (ROSC))")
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
    (supplies "§8.3, the ring oscillator: its stages and their drive, the random drives, the divider, the second output, the pause, the counter, the random bit, and its ten registers. §2.1.3 and §2.1.5: how a register of the chip is written bit by bit, and what a narrow access does. It does NOT supply: how fast the ring of a chip is, by how much more drive makes it faster, how the random drives follow each other, and by how much the clock is divided after a reset: two places say 8 and one says 32.")))

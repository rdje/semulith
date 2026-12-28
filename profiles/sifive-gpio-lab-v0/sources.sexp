;; sources.sexp — the pinned source of `sifive-gpio-lab-v0` (MCU-FE310.2, 2026-12-28).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-gpio-lab-v0/sources.sexp schema/sources.sexp

(comment "One source: chapter 17 (General Purpose Input/Output Controller) of SiFive's manual of the FE310-G002, read whole. It came through the materials corpus"
         "(chipdoc), not over HTTP, so its `http_status` is 0. The digest was checked against the file on 2026-12-28."
         ""
         "Terms: SiFive reserves all rights. Nothing of it is redistributed: the dossier states facts in its own words, by locator, with"
         "short attributed quotations where a wording matters.")

(sources (publication "SiFive FE310-G002 Manual v1p7 (v19p07), chapter 17 (General Purpose Input/Output Controller)")
  (not_this_publication "the manual of the FE310-G003, the FE310-G002 datasheet, and the manuals of SiFive's FU540 and FU740")
  (revision "v1p7")
  (base_url "chipdoc corpus: sifive/fe310/current/FE310-G002_manual_v1p7.pdf")
  (retrieved "2026-12-28")
  (work_dir ".materials")
  (comment "repo-volume, untracked; scripts/materials.py owns the cache")
  (source (id "SIFIVE-FE310-G002") (file "mcu/fe310-g002-manual.pdf")
    (title "SiFive FE310-G002 Manual") (chapter_version "v1p7")
    (sha256 "8e415163edfee3d14365e360a6ba313bdfb6f30b388ae9b17a6b037e27c7eca9")
    (bytes 1778902) (http_status 0)
    (supplies "§17: the registers of the 32 pins, the circuit of one pin (Figure 9), the four kinds of interrupt, and which device of the chip can have which pin (Table 53). It does NOT supply: which signals of a pin a device controls, how long a pulse has to be, and the level of a pin that floats.")))

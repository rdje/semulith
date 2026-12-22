;; act4-suites.sexp — the schema for the inventory of the pinned arch-test suites (materials/act4-suites.sexp).
;;
;; P4-SYSTEM.22 slice g: every RV64 suite at the ACT4 pin, and what its files' own test-config headers require of a unit, so the
;; gate report can judge offline which suites a unit's external campaign owes. A MEASURED record of an upstream tree the
;; repository does not hold: `scripts/probe_act4_applicability.py --inventory` writes it from the pinned clone and
;; `--check-inventory` compares it. One `header` row per distinct pair of extensions and params in a suite, with the number of files that
;; carry it; the counts are re-added wherever the record is read, and one that does not add up refuses.

(schema (id "act4-suites"))

(construct (name act4-suites)
  (field (name pin) (type string) (pattern "^[0-9a-f]{40}\\Z"))
  (field (name files) (type integer))
  (field (name suite) (type form) (head suite) (repeat yes) (min 1)))

(construct (name suite)
  (field (name path) (type string) (pattern "^tests/(rv64i|priv)/[A-Za-z0-9]+\\Z"))
  (field (name files) (type integer))
  (field (name header) (type form) (head header) (repeat yes) (min 1)))

;; `params` is absent where the header says it constrains none.
(construct (name header)
  (field (name extensions) (type string) (min-length 1))
  (field (name params) (type string) (optional yes) (min-length 1))
  (field (name files) (type integer)))

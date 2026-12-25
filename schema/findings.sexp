;; findings.sexp — the schema for what a system's boot said about the machine below it (systems/<id>/findings.sexp).
;;
;; docs/CPU_ENVIRONMENT.md §5: a failure at the boot has an owner, and is not repaired in the system that showed it. Each finding names its owner, its cause, and a `guard`: the smallest
;; place in this repository that states or tests the fact, by its text. It ends in one of two ways: a file was `amended`, or the line is `right` about this machine and nothing changes.
;; `line`: the kernel's complaint that the finding accounts for. `scripts/linux_system.py` refuses a run whose kernel complains of anything else, and a `line` that no run shows (P6-LINUX.7).

(schema (id "findings"))

(construct (name findings)
  (field (name system) (type string) (min-length 1))
  (field (name finding) (type form) (head finding) (repeat yes)))

(construct (name finding)
  (field (name id) (type string) (pattern "^BF-[A-Z0-9]+(-[A-Z0-9]+)*\\Z"))
  (field (name owner) (type symbol) (values cpu) (values contract) (values device) (values composition))
  (field (name seen) (type string) (min-length 1))
  (field (name cause) (type string) (min-length 1))
  (field (name line) (type string) (repeat yes) (optional yes) (min-length 1))
  (field (name guard) (type form) (head guard))
  (field (name amended) (type form) (head amended) (optional yes))
  (field (name right) (type string) (optional yes) (min-length 1)))

(construct (name guard)
  (field (name file) (type string) (min-length 1))
  (field (name text) (type string) (min-length 1)))

;; `evidence`: what the change made invalid, and where it was measured again.
(construct (name amended)
  (field (name file) (type string) (min-length 1))
  (field (name unit) (type string) (pattern "^SEMULITH-[A-Z0-9]+-[0-9]{4}\\Z"))
  (field (name evidence) (type string) (min-length 1)))

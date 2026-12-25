;; linux-gate.sexp — the schema of what a software system declares to the `LINUX` gate (systems/<id>/linux-gate.sexp, P6-LINUX.8).
;;
;; The gate (ROADMAP.md P6) asks for a reproducible cold boot that reaches `init` and a console shell, runs a guest program, shares the processor by the timer, and ends as documented.
;; `scripts/linux_gate.py` measures that from the system's document and its recorded run. What it cannot see by itself is declared here: which of the document's lines shows which of
;; these steps. A line that the document does not expect is refused, so nothing is claimed that a run is not held to.

(schema (id "linux-gate"))

(construct (name linux-gate)
  (field (name system) (type string) (min-length 1))
  (field (name statement) (type string) (min-length 1)))

(construct (name shown)
  (field (name step) (type symbol) (values init) (values shell) (values guest-program) (values scheduling) (values shutdown) (values reboot))
  (field (name line) (type string) (min-length 1))
  (field (name statement) (type string) (min-length 1)))

;; What the system is NOT evidence for, in the reader's words.
(construct (name limit)
  (field (name statement) (type string) (min-length 1)))

;; Something the gate finds open, with the task-tree leaf that owns it. An axis with an open item never reads green.
(construct (name open)
  (field (name axis) (type symbol) (values L-PINNED) (values L-BOOT) (values L-PROGRAM) (values L-SCHEDULING) (values L-END) (values L-CONTRACTS) (values L-FAILURES) (values L-BOARD))
  (field (name owner) (type string) (pattern "^[A-Z][A-Z0-9-]*\\.[0-9]+\\Z"))
  (field (name statement) (type string) (min-length 1)))

;; gate.sexp — the schema of a unit's GATE EVIDENCE MANIFEST (P4-SYSTEM.10 slice b).
;;
;; The processor gate (docs/EVIDENCE_AND_GATES.md §7) asks ten questions, and five of them are
;; answered by suites and records whose location is the unit's own business: which test runs the
;; directed corpus, where the external campaign's verdicts are recorded, which experiment records
;; the trace rests on. A report generator that hard-codes those locations reports one unit's facts
;; about another (measured: `build_cpulab` read rv64i's replay suites for rv64gc and read green).
;; So the UNIT declares where its evidence is, and the generator (scripts/gate_report.py --gate GS)
;; VERIFIES each declaration against the tree — a test function must exist in a tracked file, a
;; record must be tracked and carry a passing verdict, an experiment must be a record in
;; references.sexp. The KINDS each axis requires are the gate's definition, held by the generator,
;; never by the unit: a kind with no verified evidence reads open, whatever this file says.

(schema (id "gate"))

(construct (name gate)
  (field (name id) (type string) (pattern "^[A-Z][A-Z0-9-]*\\Z"))
  (field (name profile) (type string) (pattern "^[A-Za-z][A-Za-z0-9._:/-]*\\Z"))
  (field (name statement) (type string) (min-length 1)))

;; One piece of evidence for one required kind of one axis. Exactly one of test / record /
;; experiment locates it (the generator refuses none or several).
(construct (name evidence)
  (field (name axis) (type symbol) (values G-TRACE) (values G-REGRESSION) (values G-PORTABILITY)
         (values G-REPLAY) (values G-RELEASE))
  (field (name kind) (type symbol))
  (field (name test) (type form) (head test) (optional yes))
  (field (name record) (type string) (optional yes) (pattern "^[A-Za-z0-9_./-]+\\Z"))
  (field (name experiment) (type string) (optional yes) (min-length 1))
  (field (name covers) (type form) (head covers) (repeat yes))
  (field (name requires) (type string) (repeat yes) (unique yes) (pattern "^[A-Za-z0-9_./-]+\\Z"))
  (field (name excludes) (type form) (head excludes) (repeat yes))
  (field (name statement) (type string) (min-length 1)))

;; What an external campaign row requires (P4-SYSTEM.21 slice b, decision_the-applicable-arch-test-suites.md): each suite of the
;; pinned campaign that applies to the unit, by its path in the campaign's tree, and each one that applies by name and does not
;; run, with the reason. scripts/gate_report.py holds the record to every `requires`: its sparse path listed and a test row of
;; that suite run. A row that names an ACT4 record and requires nothing is not evidence.
(construct (name excludes)
  (field (name path) (type string) (pattern "^[A-Za-z0-9_./-]+\\Z"))
  (field (name why) (type string) (min-length 1)))

;; What a recorded row was measured over, each path's digest as scripts/gate_report.py --covers prints it. A row carrying a recorded
;; verdict states these, and it stops being evidence when one moves (decision_recorded-evidence-states-what-it-covers.md).
(construct (name covers)
  (field (name path) (type string) (pattern "^[A-Za-z0-9_./-]+\\Z"))
  (field (name sha256) (type string) (pattern "^[0-9a-f]{64}\\Z")))

;; A test function in a tracked Rust file — run by `cargo test`, which `make check` runs before
;; every commit.
(construct (name test)
  (field (name file) (type string) (pattern "^crates/[A-Za-z0-9_/-]+\\.rs\\Z"))
  (field (name fn) (type string) (pattern "^[a-z_][a-z0-9_]*\\Z")))

;; A required kind this unit declares does not apply — printed in the report with its reason, so
;; the reader judges it; it is never silent.
(construct (name not-applicable)
  (field (name axis) (type symbol))
  (field (name kind) (type symbol))
  (field (name why) (type string) (min-length 1)))

;; A capability limit the unit declares for its release: what the profile is NOT evidence for, in the reader's words
;; (docs/EVIDENCE_AND_GATES.md §7, G-RELEASE: explicit capability limits). The report lists each, and an `accepted`
;; release decision does not stand without at least one (P4-SYSTEM.18 slice c).
(construct (name limit)
  (field (name statement) (type string) (min-length 1)))

;; Something the gate finds open, with the task-tree leaf that owns closing it (defect ownership:
;; nothing open without an owner). Informational: the MEASURE decides an axis, never this form.
(construct (name open)
  (field (name axis) (type symbol))
  (field (name owner) (type string) (pattern "^[A-Z][A-Z0-9-]*\\.[0-9]+\\Z"))
  (field (name statement) (type string) (min-length 1)))

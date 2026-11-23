;; case-outcome.sexp — the schema for a captured case's concise outcome (evidence/<case>/outcome.sexp).
;;
;; A capture's bytes stay local and ignored; the record keeps what a reader without them can show
;; (decision_captured-evidence-stays-local.md, GEN-UNTRACK.3). scripts/case_outcome.py writes it once from the
;; local bytes and creates it exclusively; its --check re-derives the record wherever those bytes are present and
;; reads an absent file as `unavailable`, never `current` and never `lapsed`. A record marks its case as captured:
;; the capture tools refuse a case that holds one, whether or not its bytes are present.
;;
;; What it holds:
;;   capture           the receipt's own words: its disposition, whether the capture was complete, the comparison's
;;                     disposition, and the qualification it did not grant
;;   run               one per run kind: the process exit and the comparison's verdict
;;   config_effect     present when the case's configuration effect was measured: the verdict re-derived from the
;;                     retained trace and the case's baseline expectation, its first differing step, its detail
;;   walk_comparison   present when the case's page-table reads were compared: whether the comparison held, and why
;;   class             one per class of file present: the command that produced it, and what a replay needs
;;   file              one per produced file and reference capture: its class, repository path, size, digest and replay
;;
;; A file's replay is measured when the record is written: `offline` (its class's command reproduced it byte for byte
;; from tracked sources), `reference-binary` (its class's command needs the pinned reference binary; it was not run),
;; or `unavailable` (its command does not reproduce it, or refuses). The never-rerun guard refuses a capture command
;; while this record exists, so replaying a `reference-binary` class means a new case version.

(schema (id "case-outcome"))

(construct (name outcome)
  (field (name case_id) (type string) (pattern "^[a-z0-9][a-z0-9-]*-v[0-9]+\\Z"))
  (field (name profile_id) (type string) (pattern "^[a-z0-9-]+-v[0-9]+\\Z"))
  (field (name written) (type string) (pattern "^20[0-9]{2}-[0-9]{2}-[0-9]{2}\\Z"))
  (field (name declaration_commit) (type string) (pattern "^[0-9a-f]{40}\\Z"))
  (field (name capture) (type form) (head capture))
  (field (name run) (type form) (head run) (repeat yes) (min 3))
  (field (name config_effect) (type form) (head config_effect) (optional yes))
  (field (name walk_comparison) (type form) (head walk_comparison) (optional yes))
  (field (name class) (type form) (head class) (repeat yes) (min 4))
  (field (name file) (type form) (head file) (repeat yes) (min 21)))

(construct (name capture)
  (field (name disposition) (type string) (pattern "^[a-z0-9][a-z0-9-]*\\Z"))
  (field (name complete) (type symbol) (values yes) (values no))
  (field (name comparison) (type string) (pattern "^[a-z0-9][a-z0-9-]*\\Z"))
  (field (name qualification) (type symbol) (values yes) (values no)))

(construct (name run)
  (field (name kind) (type symbol) (values baseline) (values repeat) (values control))
  (field (name exit) (type integer))
  (field (name verdict) (type string) (pattern "^(AGREE|DIVERGE|REFUSED)\\Z")))

(construct (name config_effect)
  (field (name verdict) (type string) (pattern "^(AGREE|DIVERGE|REFUSED)\\Z"))
  (field (name first_step) (type integer) (optional yes))
  (field (name detail) (type string) (min-length 1)))

(construct (name walk_comparison)
  (field (name held) (type symbol) (values yes) (values no))
  (field (name detail) (type string) (min-length 1)))

(construct (name class)
  (field (name name) (type symbol)
         (values prepared) (values declared) (values observed) (values result) (values effect) (values walk))
  (field (name command) (type string) (min-length 1))
  (field (name needs) (type string) (optional yes) (pattern "^[A-Za-z0-9_./-]+\\Z")))

(construct (name file)
  (field (name class) (type symbol)
         (values prepared) (values declared) (values observed) (values result) (values effect) (values walk))
  (field (name path) (type string) (pattern "^[A-Za-z0-9_./-]+\\Z"))
  (field (name byte_size) (type integer))
  (field (name sha256) (type string) (pattern "^[0-9a-f]{64}\\Z"))
  (field (name replay) (type symbol) (values offline) (values reference-binary) (values unavailable)))

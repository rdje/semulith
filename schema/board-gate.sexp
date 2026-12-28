;; board-gate.sexp — the schema of a board's GATE EVIDENCE MANIFEST (P5-BOARD.7 slice a).
;;
;; The board gate (ROADMAP.md P5, docs/EVIDENCE_AND_GATES.md §8) asks whether the devices and the composition pass, whether
;; small firmware programs pass, and whether any assumption of the processor is left without an answer. Most of that is
;; measured from the board's own records. What the records cannot say is declared here: which tests hold the board, which
;; registry links a device's declared checks to its tests, what the board is not evidence for, and who owns what is open.
;; scripts/board_gate.py verifies each declaration against the tree. The kinds an axis needs are the gate's, held there,
;; never by the board: a kind with no verified evidence reads open, whatever this file says.

(schema (id "board-gate"))

(construct (name board-gate)
  (field (name id) (type string) (pattern "^[A-Z][A-Z0-9-]*\\Z"))
  (field (name board) (type string) (pattern "^[A-Za-z][A-Za-z0-9._:/-]*\\Z"))
  (field (name statement) (type string) (min-length 1)))

;; One piece of evidence for one required kind of one axis: a test, or a tracked record (a release decision).
(construct (name evidence)
  (field (name axis) (type symbol) (values B-COMPOSITION) (values B-FIRMWARE) (values B-RELEASE))
  (field (name kind) (type symbol))
  (field (name test) (type form) (head test) (optional yes))
  (field (name record) (type string) (optional yes) (pattern "^[A-Za-z0-9_./-]+\\Z"))
  (field (name statement) (type string) (min-length 1)))

;; A test function in a tracked Rust file, run by `cargo test` at every commit.
(construct (name test)
  (field (name file) (type string) (pattern "^crates/[A-Za-z0-9_/-]+\\.rs\\Z"))
  (field (name fn) (type string) (pattern "^[a-z_][a-z0-9_]*\\Z")))

;; The file whose ContractCheck entries realize a device's declared checks, each entry run by a test.
(construct (name registry)
  (field (name unit) (type string) (pattern "^[A-Za-z][A-Za-z0-9._:/-]*\\Z"))
  (field (name path) (type string) (pattern "^crates/[A-Za-z0-9_/-]+\\.rs\\Z")))

;; Another board whose firmware probes run on this one too, because this board has the same parts at the same addresses.
;; The gate looks that this board's judge takes them, and counts a device as reached by them only if both boards have the
;; same unit in the same region.
(construct (name probes-of)
  (field (name board) (type string) (pattern "^[A-Za-z][A-Za-z0-9._:/-]*\\Z")))

;; What the board is NOT evidence for, in the reader's words. An `accepted` decision needs at least one.
(construct (name limit)
  (field (name statement) (type string) (min-length 1)))

;; Something the gate finds open, with the task-tree leaf that owns it. The measure decides an axis, never this form; but
;; an axis carrying an open item never reads green.
(construct (name open)
  (field (name axis) (type symbol) (values B-PROCESSOR) (values B-DEVICES) (values B-COMPOSITION) (values B-FIRMWARE) (values B-RELEASE))
  (field (name owner) (type string) (pattern "^[A-Z][A-Z0-9-]*\\.[0-9]+\\Z"))
  (field (name statement) (type string) (min-length 1)))

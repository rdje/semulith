;; run.sexp — the schema for the recorded run of a whole system (systems/<id>/run.sexp, P6-LINUX.4 slice c).
;;
;; `scripts/linux_system.py --record <id>` writes it and nobody edits it: from a tree with nothing uncommitted it fetches, builds, and runs the system as often as `runs` says, side by side,
;; and records only runs that pass the document and agree to the byte. With another machine on the network, one run is with that machine and the others play its recording (`network_sha256`). An `input` is something the run depends on, by its SHA-256. `machine` stands for the Rust code that is the board, the
;; processor and the command, for what that code is generated from, and for the pinned compiler. The outputs themselves are not kept: the same inputs give them again.

(schema (id "run"))

(construct (name run)
  (field (name system) (type string) (min-length 1))
  (field (name date) (type string) (pattern "^20[0-9]{2}-[01][0-9]-[0-3][0-9]\\Z"))
  (field (name commit) (type string) (pattern "^[0-9a-f]{40}\\Z"))
  (field (name host) (type string) (min-length 1))
  (field (name compiler) (type string) (min-length 1))
  (field (name input) (type form) (head input) (repeat yes))
  (field (name outcome) (type form) (head outcome) (repeat yes))
  (field (name judged) (type form) (head judged) (repeat yes)))

(construct (name input)
  (field (name name) (type symbol) (values document) (values first-program) (values device-tree) (values session) (values board) (values image) (values disk) (values work) (values network) (values machine))
  (field (name sha256) (type string) (pattern "^[0-9a-f]{64}\\Z")))

;; A contract of systems/ that another script judges on this system, with the same command: how many statements it has, and how many hold.
(construct (name judged)
  (field (name contract) (type string) (pattern "^systems/[a-z0-9-]+\\.sexp\\Z"))
  (field (name sha256) (type string) (pattern "^[0-9a-f]{64}\\Z"))
  (field (name statements) (type integer))
  (field (name hold) (type integer)))

;; One for each time that the machine was switched on, in their order. `disk_sha256`: the disk that the last one left. `starts`: how often the machine started. `taken` and `shared`: how often the timer took the processor from a program, and how often another program went on then.
(construct (name outcome)
  (field (name runs) (type integer))
  (field (name console_bytes) (type integer))
  (field (name console_sha256) (type string) (pattern "^[0-9a-f]{64}\\Z"))
  (field (name steps) (type integer))
  (field (name starts) (type integer))
  (field (name taken) (type integer))
  (field (name shared) (type integer))
  (field (name disk_sha256) (type string) (optional yes) (pattern "^[0-9a-f]{64}\\Z"))
  (field (name network_sha256) (type string) (optional yes) (pattern "^[0-9a-f]{64}\\Z")))

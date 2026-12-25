;; workload-suite.sexp — the schema of a workload suite (systems/<id>.sexp, P7-COMPUTER.1): what a release claims that its machine can be used for, written down before the devices exist.
;;
;; The suite IS the claim. Each workload says what the guest does, what has to come out, and how that expected result is found without the model. What is not listed is not claimed, and
;; `outside` names what a reader might otherwise assume. `scripts/workload_suite.py --check` holds a suite to its task tree: each workload has one leaf that owns it, and no device is
;; built without a workload that needs it.

(schema (id "workload-suite"))

(construct (name suite)
  (field (name id) (type string) (pattern "^[a-z0-9-]+-v[0-9]+\\Z"))
  (field (name gate) (type symbol) (values SYSTEM))
  (field (name tree) (type string) (pattern "^[A-Z][A-Z0-9-]*\\Z"))
  (field (name statement) (type string) (min-length 1))
  ;; What holds for every workload, so that none has to repeat it.
  (field (name rule) (type string) (min-length 1) (repeat yes) (min 1) (unique yes)))

(construct (name workload)
  (field (name id) (type string) (pattern "^W-[A-Z0-9]+(-[A-Z0-9]+)*\\Z"))
  (field (name owner) (type string) (pattern "^[A-Z][A-Z0-9-]*\\.[0-9]+\\Z"))
  ;; What of the machine it needs beyond the second board as it is.
  (field (name needs) (type symbol) (repeat yes) (min 1) (unique yes) (values block) (values network) (values restart) (values snapshot))
  (field (name does) (type string) (min-length 1))
  (field (name expects) (type string) (min-length 1) (repeat yes) (min 1) (unique yes))
  ;; Who finds the expected result: a program of the host, a document, arithmetic on bytes this project wrote, or a second run that takes another way.
  (field (name found-by) (type symbol) (values host-program) (values document) (values own-bytes) (values other-way))
  (field (name derivation) (type string) (min-length 1)))

;; What the release does not claim, in the reader's words.
(construct (name outside)
  (field (name statement) (type string) (min-length 1)))

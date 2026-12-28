;; hardware.sexp — the schema for a GENERATED hardware description (hardware.sexp).
;;
;; `P5-BOARD.3` (`2026-10-02`): the board's generated map, wiring and hardware-description
;; data — emitted by `scripts/gen_board.py` from the canonical board definition
;; (`profiles/<board-id>/board.sexp`, schema `board.sexp`), never handwritten (OWN-05).
;; The BOARD-GEN doctrine (`scripts/check_board_gen.sh`) re-derives the document and
;; refuses drift, so this schema and that gate are its two governors: the schema decides
;; the SHAPE (every consumer — the composition verdict, the model route, P6's boot
;; contract — reads a validated form), the gate decides the BYTES.
;;
;; The document is a flattened, resolved rendering of the board definition: every region
;; carries its computed `end`; every device its region, access widths, interrupt state and
;; backend wiring; the declared absences (timers, interrupt controller) stay present as
;; data with the obligations they satisfy — an absence that disappears between the
;; definition and its generated rendering is exactly the drift BOARD-GEN exists to catch.
;; Addresses keep the house hex style (0x-prefixed, underscore-grouped nibble-quads), the
;; same pattern `schema/board.sexp` declares, so one reading rule covers both.
;;
;; Records move only behind the schema layer: an undeclared construct, an unknown field,
;; a wrong arity or a wrong value type is refused by name, never ignored.

(schema (id "hardware"))

(construct (name hardware)
  (field (name board) (type string) (min-length 1))
  (field (name version) (type string) (min-length 1))
  (field (name processor) (type form) (head processor))
  (field (name region) (type form) (head region) (repeat yes) (min 1))
  (field (name wiring) (type form) (head wiring) (repeat yes) (min 1))
  (field (name serial-console) (type form) (head serial-console))
  (field (name reset) (type form) (head reset))
  (field (name timers) (type form) (head timers) (optional yes))
  (field (name interrupt-controller) (type form) (head interrupt-controller) (optional yes))
  (field (name absence) (type form) (head absence) (repeat yes) (optional yes))
  (field (name disposition) (type form) (head disposition) (repeat yes) (optional yes)))

;; The processor the board composes: the unit id + version + the environment contract the
;; composition verdict (`.4`) discharges against. The dossier digest stays in board.sexp —
;; one owner per fact.
(construct (name processor)
  (field (name unit) (type string) (min-length 1))
  (field (name version) (type string) (min-length 1))
  (field (name contract) (type string) (min-length 1))
  (field (name contract-version) (type string) (min-length 1)))

;; One region per memory-map entry, resolved: `end` = base + size, computed by the
;; generator (never hand-carried). An mmio region names its device; a ram region does not.
(construct (name region)
  (field (name name) (type string) (min-length 1))
  (field (name base) (type string) (pattern "^0x[0-9a-f]{1,4}(_[0-9a-f]{4})*\\Z"))
  (field (name size) (type string) (pattern "^0x[0-9a-f]{1,4}(_[0-9a-f]{4})*\\Z"))
  (field (name end) (type string) (pattern "^0x[0-9a-f]{1,4}(_[0-9a-f]{4})*\\Z"))
  (field (name kind) (type symbol) (values ram) (values rom) (values mmio))
  (field (name executable) (type symbol) (values true) (values false))
  (field (name device) (type string) (optional yes))
  (field (name after-reset) (type symbol) (values complemented-addresses) (optional yes)))

;; The wiring, one form per device: which region serves it, the datasheet-legal access
;; widths, the declared interrupt state, and where its effects go (the evidence leg is
;; recorded and deterministic; a live host socket is laboratory play and appears nowhere
;; here — it may never enter an evidence claim).
(construct (name wiring)
  (field (name device) (type string) (min-length 1))
  (field (name unit) (type string) (min-length 1))
  (field (name kind) (type symbol) (values sifive-uart) (values lan9118)
         (values tl16c550c) (values sifive-clint) (values sifive-test) (values riscv-plic) (values virtio-blk) (values virtio-net)
         (values goldfish-rtc))
  (field (name region) (type string) (min-length 1))
  (field (name access-widths) (type integer) (repeat yes) (min 1) (unique yes))
  (field (name interrupt) (type symbol) (values unconnected) (values machine-levels) (values external-levels)
         (values controller-source) (values none))
  (field (name interrupt-source) (type integer) (optional yes))
  (field (name register-spacing) (type integer) (optional yes))
  (field (name input-hz) (type integer) (optional yes))
  (field (name steps-between-looks) (type integer) (optional yes))
  (field (name starts-at-ns) (type integer) (optional yes))
  (field (name ethernet-address) (type string) (pattern "^[0-9a-f]{2}(:[0-9a-f]{2}){5}\\Z") (optional yes))
  (field (name backend-rx) (type symbol) (values recorded-input) (values recorded-trace-replay) (values disk-image) (values none))
  (field (name backend-tx) (type symbol) (values host-console) (values recording-sink) (values run-outcome) (values disk-image) (values none)))

(construct (name serial-console)
  (field (name device) (type string) (min-length 1)))

(construct (name reset)
  (field (name kinds) (type symbol) (values cold) (repeat yes) (min 1)))

(construct (name timers)
  (field (name device) (type string) (min-length 1))
  (field (name frequency-hz) (type integer))
  (field (name ticks-per-step) (type integer) (optional yes))
  (field (name steps-per-tick) (type integer) (optional yes))
  (field (name level-delay-steps) (type integer) (optional yes)))

(construct (name interrupt-controller)
  (field (name device) (type string) (min-length 1))
  (field (name sources) (type integer))
  (field (name priority-bits) (type integer))
  (field (name context) (type string) (min-length 1) (repeat yes) (min 1))
  (field (name request-delay-steps) (type integer) (optional yes)))

;; A declared absence, carried from the board definition with the obligation ids it
;; satisfies — the composition verdict's pre-wired edges, preserved through generation.
(construct (name absence)
  (field (name element) (type symbol) (values timers) (values interrupt-controller))
  (field (name satisfies) (type string) (pattern "^OB-[A-Z0-9-]+\\Z") (repeat yes) (min 1)))

;; A composition disposition (`P5-BOARD.4`): a board decision that answers a device
;; obligation the dossier deferred to the composing board (marked
;; composition_disposition "required" — the LAN9118's strap values, frozen time sources,
;; replay link scene and pin tie-offs), mirrored from board.sexp so the model route
;; consumes the verdict's content as data. The BOARD-VERDICT doctrine checks the binding
;; both ways; the BOARD-GEN doctrine keeps the mirror byte-exact.
(construct (name disposition)
  (field (name decision) (type string) (pattern "^D-[A-Z0-9-]+\\Z"))
  (field (name answers) (type string) (pattern "^OB-[A-Z0-9-]+\\Z") (repeat yes) (min 1) (unique yes))
  (field (name statement) (type string) (min-length 1)))

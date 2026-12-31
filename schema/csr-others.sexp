;; csr-others.sexp — the schema of WHAT A HART'S FIELD TABLES DO NOT SAY about its control registers (MCU-FE310.1).
;;
;; A hart's control registers are rows of its state.sexp, one for each register that holds something, and one for each
;; view of another register. A 32-bit hart has two further kinds, which hold nothing:
;;
;;   upper_half  bits 63 to 32 of a 64-bit register, at an address of their own;
;;   zero        a range of registers that exist, read zero and ignore what is written.
;;
;; And two rules have no place in a row of a field table:
;;
;;   cleared     a field that is zero while another field of the register holds a value, and free otherwise;
;;   settled     what a field becomes for each value that is written to it. In state.sexp `(one-of V ...)` alone means that an
;;               illegal value leaves the old one. Version 1.10 of the privileged architecture wants the same legal value each time
;;               the same illegal one is written, whatever the field held before.
;;
;; And two describe the hart as a whole, where it differs from what the architecture says or leaves open:
;;
;;   memory_protection  the size of its smallest region, the order of a region's three rights, and what one fetch is;
;;   interrupt_enable   the modes in which mstatus.MIE holds interrupts back;
;;   interrupt_controller  one that is a part of the hart, with registers that are windows into arrays.
;;
;; They stand in this document beside state.sexp, together with the version of the privileged architecture that the hart
;; follows, where it is not the held release's. A hart without them has no such document: rv64gc-lab-v0 has none.
;;
;; Read by scripts/gen_state.py, which refuses an upper half of a register that state.sexp does not declare, a range with
;; more names than addresses, a name or an address that is declared twice, a cleared or settled
;; field that its register does not have, and a settled one whose values do not fit its row. Validated by DOSSIER-SCHEMA, by name.

(schema (id "csr-others"))

(construct (name csr_others)
  (field (name profile_id) (type string) (pattern "^[a-z0-9-]+-v[0-9]+\\Z"))
  (field (name privileged_architecture) (type form) (head privileged_architecture) (optional yes))
  (field (name upper_half) (type form) (head upper_half) (repeat yes) (optional yes))
  (field (name zero) (type form) (head zero) (repeat yes) (optional yes))
  (field (name cleared) (type form) (head cleared) (repeat yes) (optional yes))
  (field (name settled) (type form) (head settled) (repeat yes) (optional yes))
  (field (name memory_protection) (type form) (head memory_protection) (optional yes))
  (field (name interrupt_enable) (type form) (head interrupt_enable) (optional yes))
  (field (name interrupt_controller) (type form) (head interrupt_controller) (optional yes)))

;; `version` is a release of the RISC-V Privileged Architecture, as its title page names it.
(construct (name privileged_architecture)
  (field (name version) (type string) (pattern "^1\\.[0-9]+\\Z"))
  (field (name source) (type string) (min-length 1)))

;; `of` names a register of state.sexp; what a read or a write of the half does follows from that register's row.
(construct (name upper_half)
  (field (name id) (type string) (min-length 1))
  (field (name address) (type integer))
  (field (name of) (type string) (min-length 1))
  (field (name authority) (type symbol)
         (values architecture) (values execution-environment) (values laboratory))
  (field (name source) (type string) (min-length 1))
  (field (name statement) (type string) (min-length 1)))

;; `grain` is the architecture's G: the smallest region has 2^(G+2) bytes. `rights` names the three bits from the highest to the
;; lowest: xwr as the architecture has them, or rwx. `fetch` is whole when the regions judge an instruction as one access, and
;; parcels when they judge each 16 bits of it. Without this form: 0, xwr, parcels.
(construct (name memory_protection)
  (field (name grain) (type integer))
  (field (name rights) (type symbol) (values xwr) (values rwx))
  (field (name fetch) (type symbol) (values parcels) (values whole))
  (field (name authority) (type symbol)
         (values architecture) (values execution-environment) (values laboratory))
  (field (name source) (type string) (min-length 1))
  (field (name statement) (type string) (min-length 1)))

;; `binds` is machine-mode as the architecture has it ("Interrupts for higher-privilege modes are always globally enabled"), or
;; every-mode for a hart whose user mode obeys mstatus.MIE too. Without this form: machine-mode.
(construct (name interrupt_enable)
  (field (name binds) (type symbol) (values machine-mode) (values every-mode))
  (field (name authority) (type symbol)
         (values architecture) (values execution-environment) (values laboratory))
  (field (name source) (type string) (min-length 1))
  (field (name statement) (type string) (min-length 1)))

;; `kind` names the engine's part that is the controller, and `lines` how many it has. Each `register` is one of its registers: a
;; read depends on the value that the same instruction writes, so none is a row of state.sexp.
(construct (name interrupt_controller)
  (field (name kind) (type symbol) (values xh3irq))
  (field (name lines) (type integer))
  (field (name register) (type form) (head register) (repeat yes) (min 1))
  (field (name authority) (type symbol)
         (values architecture) (values execution-environment) (values laboratory))
  (field (name source) (type string) (min-length 1))
  (field (name statement) (type string) (min-length 1)))

(construct (name register)
  (field (name id) (type string) (min-length 1))
  (field (name address) (type integer)))

;; `ids` is FIRST..LAST, the two ends of one counted name, or a single name; one register for each address from `first` to `last`.
(construct (name zero)
  (field (name ids) (type string) (min-length 1))
  (field (name first) (type integer))
  (field (name last) (type integer))
  (field (name authority) (type symbol)
         (values architecture) (values execution-environment) (values laboratory))
  (field (name source) (type string) (min-length 1))
  (field (name statement) (type string) (min-length 1)))

;; Both fields are rows of `csr` in state.sexp. The rule applies to what a write leaves, after each field has its own rule.
(construct (name cleared)
  (field (name csr) (type string) (min-length 1))
  (field (name field) (type string) (min-length 1))
  (field (name while) (type string) (min-length 1))
  (field (name is) (type integer))
  (field (name authority) (type symbol)
         (values architecture) (values execution-environment) (values laboratory))
  (field (name source) (type string) (min-length 1))
  (field (name statement) (type string) (min-length 1)))

;; Each `field` is a row of `csr` in state.sexp with `(one-of V ...)`. The n-th `to` is what the field holds after n was written:
;; one of those V, and n itself where n is one of them.
(construct (name settled)
  (field (name csr) (type string) (min-length 1))
  (field (name field) (type string) (repeat yes) (min 1) (min-length 1))
  (field (name to) (type integer) (repeat yes) (min 2))
  (field (name authority) (type symbol)
         (values architecture) (values execution-environment) (values laboratory))
  (field (name source) (type string) (min-length 1))
  (field (name statement) (type string) (min-length 1)))

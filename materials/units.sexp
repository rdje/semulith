;; units.sexp — the modelled-unit registry (MODEL-METHOD.2). One (unit …) per unit;
;; validate with `python3 scripts/check_sexp_schema.py units.sexp schema/units.sexp`.
;; Nothing is pre-built for kinds that have never been exercised — `kind` admits exactly
;; what the corpus holds today. The `book` field is the unit's OWN mdBook
;; (`decision_one-definition-one-book`; `docs/models/<unit-id>/` since MODEL-BOOKS.1 —
;; it earlier pointed at a project-book page that was never created).

(unit (id "rv64i-lab-v0") (kind processor) (layer processor) (book "docs/models/rv64i-lab-v0/") (requires "C01") (requires "C02") (requires "C03") (requires "C04") (requires "C05") (requires "C06") (requires "C09") (requires "C10") (requires "C11") (requires "C13") (requires "C14") (requires "C22") (requires "C23") (requires "C24"))
;; dsp56300-lab-v0 registered by P3-BREADTH.6 slice 2 (2026-10-01) — the second unit and the
;; first non-scalar-CPU one. C17 replaces C14 in the requires set against rv64i's: reset is
;; this unit's own decision (D-RESET-STATE), while interrupts are a named subset exclusion
;; (C14 stays a census row with disposition missing, never a required category).
(unit (id "dsp56300-lab-v0") (kind processor) (layer processor) (book "docs/models/dsp56300-lab-v0/") (requires "C01") (requires "C02") (requires "C03") (requires "C04") (requires "C05") (requires "C06") (requires "C09") (requires "C10") (requires "C11") (requires "C13") (requires "C17") (requires "C22") (requires "C23") (requires "C24"))
;; Registration day (P5-BOARD.11, 2026-10-02): the board and its two devices register
;; together — the schema's kind gained board/device and layer gained device for exactly
;; these three units. A device unit's requires set is the categories its dossier
;; demonstrably carries (the register contract, the state census, the measured silences,
;; the provenance) — C21 stays out of the set: the wire is the board's declared backend,
;; not a unit material. The board requires exactly the categories its definition
;; dispositions: the device/map composition (C19), the declared absences (C14, C17) and
;; the backends (C21).
(unit (id "netboard-lab-v0") (kind board) (layer board) (book "docs/models/netboard-lab-v0/") (requires "C14") (requires "C17") (requires "C19") (requires "C21"))
(unit (id "sifive-uart-lab-v0") (kind device) (layer device) (book "docs/models/sifive-uart-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "lan9118-lab-v0") (kind device) (layer device) (book "docs/models/lan9118-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))

;; P5-BOARD.15 registration (2026-12-24): the second board and its three devices. The board requires what its definition
;; answers: the clock (C17) is present here, the interrupt controller (C14) absent. The test device has no interrupt (C14) and
;; no clock; the timer block's subject is both.
(unit (id "virtboard-lab-v0") (kind board) (layer board) (book "docs/models/virtboard-lab-v0/") (requires "C14") (requires "C17") (requires "C19") (requires "C21"))
(unit (id "tl16c550c-lab-v0") (kind device) (layer device) (book "docs/models/tl16c550c-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "sifive-clint-lab-v0") (kind device) (layer device) (book "docs/models/sifive-clint-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "sifive-test-lab-v0") (kind device) (layer device) (book "docs/models/sifive-test-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "riscv-plic-lab-v0") (kind device) (layer device) (book "docs/models/riscv-plic-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "goldfish-rtc-lab-v0") (kind device) (layer device) (book "docs/models/goldfish-rtc-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "virtio-blk-lab-v0") (kind device) (layer device) (book "docs/models/virtio-blk-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "sifive-prci-lab-v0") (kind device) (layer device) (book "docs/models/sifive-prci-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "sifive-gpio-lab-v0") (kind device) (layer device) (book "docs/models/sifive-gpio-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "sifive-aon-lab-v0") (kind device) (layer device) (book "docs/models/sifive-aon-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "sifive-pwm-lab-v0") (kind device) (layer device) (book "docs/models/sifive-pwm-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "sifive-spi-lab-v0") (kind device) (layer device) (book "docs/models/sifive-spi-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "sifive-otp-lab-v0") (kind device) (layer device) (book "docs/models/sifive-otp-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "spi-nor-lab-v0") (kind device) (layer device) (book "docs/models/spi-nor-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "rp2040-resets-lab-v0") (kind device) (layer device) (book "docs/models/rp2040-resets-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "rp2040-xosc-lab-v0") (kind device) (layer device) (book "docs/models/rp2040-xosc-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "rp2040-rosc-lab-v0") (kind device) (layer device) (book "docs/models/rp2040-rosc-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "rp2040-pll-lab-v0") (kind device) (layer device) (book "docs/models/rp2040-pll-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "rp2040-clocks-lab-v0") (kind device) (layer device) (book "docs/models/rp2040-clocks-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "rp2040-sio-lab-v0") (kind device) (layer device) (book "docs/models/rp2040-sio-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "rp2040-io-lab-v0") (kind device) (layer device) (book "docs/models/rp2040-io-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "rp2040-pads-lab-v0") (kind device) (layer device) (book "docs/models/rp2040-pads-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "rp2040-timer-lab-v0") (kind device) (layer device) (book "docs/models/rp2040-timer-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "rp2040-watchdog-lab-v0") (kind device) (layer device) (book "docs/models/rp2040-watchdog-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "rp2040-uart-lab-v0") (kind device) (layer device) (book "docs/models/rp2040-uart-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "rp2040-ssi-lab-v0") (kind device) (layer device) (book "docs/models/rp2040-ssi-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "rp2040-xip-lab-v0") (kind device) (layer device) (book "docs/models/rp2040-xip-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "rp2040-psm-lab-v0") (kind device) (layer device) (book "docs/models/rp2040-psm-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "rp2040-vreg-lab-v0") (kind device) (layer device) (book "docs/models/rp2040-vreg-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "rp2040-sys-lab-v0") (kind device) (layer device) (book "docs/models/rp2040-sys-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "rp2040-busctrl-lab-v0") (kind device) (layer device) (book "docs/models/rp2040-busctrl-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "rp2040-usb-lab-v0") (kind device) (layer device) (book "docs/models/rp2040-usb-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "atmega328p-clock-lab-v0") (kind device) (layer device) (book "docs/models/atmega328p-clock-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "atmega328p-usart-lab-v0") (kind device) (layer device) (book "docs/models/atmega328p-usart-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "atmega328p-timer2-lab-v0") (kind device) (layer device) (book "docs/models/atmega328p-timer2-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "atmega328p-timer1-lab-v0") (kind device) (layer device) (book "docs/models/atmega328p-timer1-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "atmega328p-timer0-lab-v0") (kind device) (layer device) (book "docs/models/atmega328p-timer0-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "atmega328p-prescaler-lab-v0") (kind device) (layer device) (book "docs/models/atmega328p-prescaler-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "atmega328p-exint-lab-v0") (kind device) (layer device) (book "docs/models/atmega328p-exint-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "atmega328p-port-lab-v0") (kind device) (layer device) (book "docs/models/atmega328p-port-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
(unit (id "virtio-net-lab-v0") (kind device) (layer device) (book "docs/models/virtio-net-lab-v0/") (requires "C01") (requires "C02") (requires "C10") (requires "C11") (requires "C14") (requires "C17") (requires "C19") (requires "C22") (requires "C23"))
;; P7-COMPUTER.2 f: the board that composes the two. It requires what the second board does, and here the interrupt controller (C14) is present.
(unit (id "computer-lab-v0") (kind board) (layer board) (book "docs/models/computer-lab-v0/") (requires "C14") (requires "C17") (requires "C19") (requires "C21"))
(unit (id "oddboard-lab-v0") (kind board) (layer board) (book "docs/models/oddboard-lab-v0/") (requires "C14") (requires "C17") (requires "C19") (requires "C21"))
(unit (id "clockboard-lab-v0") (kind board) (layer board) (book "docs/models/clockboard-lab-v0/") (requires "C14") (requires "C17") (requires "C19") (requires "C21"))

;; P4-SYSTEM.14 registration: collection scope, not CPU-SYSTEM acceptance.
(unit (id "rv64gc-lab-v0") (kind processor) (layer processor) (book "docs/models/rv64gc-lab-v0/") (requires "C01") (requires "C02") (requires "C03") (requires "C04") (requires "C05") (requires "C06") (requires "C07") (requires "C09") (requires "C10") (requires "C11") (requires "C12") (requires "C13") (requires "C14") (requires "C15") (requires "C16") (requires "C17") (requires "C22") (requires "C23") (requires "C24"))
(unit (id "e31-lab-v0") (kind processor) (layer processor) (book "docs/models/e31-lab-v0/") (requires "C01") (requires "C02") (requires "C03") (requires "C04") (requires "C05") (requires "C06") (requires "C09") (requires "C10") (requires "C11") (requires "C12") (requires "C13") (requires "C14") (requires "C15") (requires "C16") (requires "C17") (requires "C18") (requires "C22") (requires "C23") (requires "C24"))
(unit (id "cortex-m0plus-lab-v0") (kind processor) (layer processor) (book "docs/models/cortex-m0plus-lab-v0/") (requires "C01") (requires "C02") (requires "C03") (requires "C04") (requires "C05") (requires "C06") (requires "C09") (requires "C10") (requires "C11") (requires "C12") (requires "C13") (requires "C14") (requires "C15") (requires "C16") (requires "C17") (requires "C18") (requires "C22") (requires "C23") (requires "C24"))

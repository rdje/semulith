<!-- GENERATED — do not edit (OWN-03). Regenerate with
     `python3 scripts/gen_model_book.py`; drift between this fragment and the
     pinned dossier is refused by the MATERIALS-BILL doctrine
     (`scripts/check_materials_bill.sh`). -->
<!-- Canonical inputs (sha256):
     `profiles/netboard-lab-v0/board.sexp`  `c6464a52908986f6c31f66f4d01a185f70d9e7629d5b19b768030b8e20cb2019`
     Generator: `scripts/gen_model_book.py` (sha256 `f7998f86bfb9d7102e3ca9407282799edaf18297d69530e3f58e71bfd4d1eafe`) -->

A board has no specification of its own: it **composes** pinned units. The canonical definition pins versions, not names — the processor by unit id + version + the GATE-REPORT-gated dossier content digest, each device by its datasheet's material id + revision + sha256.

| Pin | Identity | Revision / version | sha256 |
| --- | --- | --- | --- |
| processor | `rv64i-lab-v0` v0 (contract `rv64i-lab-env-v0` v0) | the unit's dossier | `b7803c7b9fea6aab3088bc44257c92f63b0f16a7dd0e1ed298e81e26369d9852` |
| device `uart0` (unit `sifive-uart-lab-v0`) | **SIFIVE-FU540-C000** | v1p5 | `5fa68a677ca4bc9fc81456840834eb4fa72874a2bd72a76c33f6709f3ecab79c` |
| device `eth0` (unit `lan9118-lab-v0`) | **MICROCHIP-LAN9118** | DS00002266B 2018-11-30 | `72fe68f241b5bc91a861cff98a877ae907339d396e64394b0f5daa2c391bf6ee` |

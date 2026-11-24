<!-- GENERATED — do not edit (OWN-03). Regenerate with
     `python3 scripts/gen_model_book.py`; drift between this fragment and the
     pinned dossier is refused by the MATERIALS-BILL doctrine
     (`scripts/check_materials_bill.sh`). -->
<!-- Canonical inputs (sha256):
     `profiles/netboard-lab-v0/board.sexp`  `c6464a52908986f6c31f66f4d01a185f70d9e7629d5b19b768030b8e20cb2019`
     `profiles/netboard-lab-v0/DOSSIER.md`  `c756dc44c4045edefce45cfd465a05ed13bd261183bb7512c4df5e3a6dc03019`
     Generator: `scripts/gen_model_book.py` (sha256 `c490e14fbf23768283ad0f6225f34ca1bdadac0aa8922ad4fb634f05ad05f6ed`) -->

| Document | Role | Derived contents |
| --- | --- | --- |
| `board.sexp` | the canonical board definition (schema `board.sexp`): composition pins, memory map, reset, declared absences | processor `rv64i-lab-v0` v0, 2 devices, 3 memory regions, 12 recorded board decisions |
| `DOSSIER.md` | the board's narrative — what the definition means and what it does not claim | 8,554 bytes |

A board dossier carries no profile/requirements/obligations of its own: the CPU contract it must satisfy is its processor's, the device guarantees it relies on are its devices'. The composition verdict that matches them (`COMPOSITION-VERDICT.md`, P5-BOARD.4) is the unit's evidence — decided by the BOARD-VERDICT doctrine and included in the book's verdict chapter.

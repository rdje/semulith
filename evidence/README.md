# Retained finite evidence

This bounded index owns the evidence family: one directory per reviewed finite case of
`profiles/rv64gc-lab-v0`, each declared by its `case.sexp` and holding the same 23 slots. The
[model book](../docs/models/rv64gc-lab-v0/src/prepared-inputs.md) explains the prepared identities;
the [canonical captures](../docs/models/rv64gc-lab-v0/src/canonical-division.md) record the
observations. Nothing here closes the M obligation or the CPU gate.

## Cases

A case is a directory here holding a `case.sexp`; the input probe refuses any other member. [The retained cases](../docs/models/rv64gc-lab-v0/src/retained-cases.md) are generated from those declarations and the credit catalogue, so the membership, each case's requirement and its state are never typed: `python3 -B scripts/gen_model_book.py --unit rv64gc-lab-v0`. A captured case holds 23 files, a declared one 8. Each capture: AGREE, AGREE, the control DIVERGE where its case declares.

## Declared files and lifecycle (per case)

| Population | Names under the case directory | Count | Tracked |
| --- | --- | --- | --- |
| Case declaration | `case.sexp` (`scripts/matched_gpr_case.py` reads it) | 1 | yes |
| Prepared inputs | `guest.elf`, `reference-config.json`, `baseline.expected.sexp`, `control.expected.sexp` | 4 | no |
| Declarations | `planned-experiment.sexp`, `dependencies.sexp`, `authorities.sexp` | 3 | no |
| Observations | `baseline`, `repeat`, `control`, each `.trace`, `.stdout`, `.stderr`, `.receipt.sexp` | 12 | no |
| Results | `measured-experiment.sexp`, `verification.json` | 2 | no |
| Outcome | `outcome.sexp`: verdicts, digests, replay (`scripts/case_outcome.py`, written last) | 1 | yes |

Git tracks each case's `case.sexp` and `outcome.sexp` and this index, 89 files. The other 21 slots are ignored storage on
this volume, held only by the host that captured them (`decision_captured-evidence-stays-local.md`): never `git clean -x`
here. A fresh clone runs `make refs` and `make sources` (the definition fragments the cases' assembler reads),
`python3 -B scripts/regenerate_excerpts.py --acquire` (the specification excerpts the cases read) and then
`python3 -B scripts/case_outcome.py --regenerate`, which rebuilds the prepared inputs and
declarations offline; observations and results need the pinned Sail binary, so every reader names them `unavailable`.
65 superseded directories have left, each listed in `docs/models/rv64gc-lab-v0/src/retired-cases.md`.
Prepared inputs come from `scripts/prepare_div_inputs.py --case <id>`; the declarations from `scripts/capture_div.py
--declare --case <id>`, committed before the capture; observations and results from `scripts/retain_div_capture.py
--case <id> --declaration-commit <id>`, exactly once. An `outcome.sexp` marks a case captured, so every capture tool
refuses it, bytes present or not. `verification.json` is a derived receipt, qualification false; a case without one
credits nothing (`declared`). Never rerun a capture or replace retained bytes: a correction is a new case. S-expression
is the source of truth; the JSON and the ELF are reproducible artifacts; the wrong expectation is a negative control.

## Finite retention envelope

Two bounds (`decision_evidence-family-two-cases.md`). The tracked part is limited to 95 files, 6 MiB and 64 KiB per
member: two 64 KiB slots for each of 47 cases, and this index, 4 KiB / 80 lines; the registry enforces it. The local
store is limited to 1101 files, 660 MiB and 4 MiB per member: per case three 4 MiB traces, nine 64 KiB streams and
receipts and eleven 64 KiB prepared, metadata and outcome slots, so 47 cases. The input probe checks it, with member
names, same-volume regular files and each role limit, before authenticating prepared pins. A forty-eighth case
re-derives both.

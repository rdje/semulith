# Retained finite evidence

This bounded index owns the evidence family: one directory per reviewed finite case of
`profiles/rv64gc-lab-v0`, each declared by its `case.sexp` and holding the same 23 slots. The
[model book](../docs/models/rv64gc-lab-v0/src/prepared-inputs.md) explains the prepared identities;
the [canonical captures](../docs/models/rv64gc-lab-v0/src/canonical-division.md) record the
observations. Nothing here closes the M obligation or the CPU gate.

## Cases

A case is a directory here holding a `case.sexp`; the input probe refuses any other member. [The retained cases](../docs/models/rv64gc-lab-v0/src/retained-cases.md) are generated from those declarations and the credit catalogue, so the membership, each case's requirement and its state are never typed: `python3 -B scripts/gen_model_book.py --unit rv64gc-lab-v0`. A captured case holds 23 files, a declared one 8. Each capture: AGREE, AGREE, the control DIVERGE where its case declares.

## Declared files and lifecycle (per case)

| Population | Names under the case directory | Count |
| --- | --- | --- |
| Case declaration | `case.sexp` (`scripts/matched_gpr_case.py` reads it) | 1 |
| Prepared inputs | `guest.elf`, `reference-config.json`, `baseline.expected.sexp`, `control.expected.sexp` | 4 |
| Declarations | `planned-experiment.sexp`, `dependencies.sexp`, `authorities.sexp` | 3 |
| Observations | `baseline`, `repeat`, `control`, each `.trace`, `.stdout`, `.stderr`, `.receipt.sexp` | 12 |
| Results | `measured-experiment.sexp`, `verification.json` | 2 |
| Outcome | `outcome.sexp`: verdicts, digests, replay (`scripts/case_outcome.py`, written last) | 1 |

With this index: 1101 files at most, 1013 present; 65 superseded directories have left (two at a49-1, 23 at
a49-4, 40 at `P4-SYSTEM.20` f1), each listed with its last commit in `docs/models/rv64gc-lab-v0/src/retired-cases.md`. Prepared inputs come from canonical sources
(`scripts/prepare_div_inputs.py --case <id>`, `--verify` re-derives); the declarations from
`scripts/capture_div.py --declare --case <id>`, committed before the capture; observations and
results from `scripts/retain_div_capture.py --case <id> --declaration-commit <id>`, exactly once.
A tracked `outcome.sexp` marks a case captured, so every capture tool refuses it, bytes present or not.
`verification.json` is a derived receipt, qualification false; a case without one credits nothing
(`declared`). Existing names refuse reuse; failed observations stay history; never rerun a
capture or replace retained bytes — a correction is a new case. S-expression is the source of
truth; the JSON and the ELF are reproducible artifacts; the wrong expectation is a negative control.

## Finite retention envelope

The family is limited to 1101 files, 660 MiB aggregate and 4 MiB per member
(`decision_evidence-family-two-cases.md`, a49-1: fifty cases and this index hold at most
691,408,896 B, `retention_limits()`; health 1098 files / 577.5 MiB). Per case: three
4 MiB traces and nine 64 KiB streams/receipts, eleven 64 KiB prepared, metadata and outcome slots, so the cap holds 47 cases until `GEN-UNTRACK.3` e re-derives it; this index
4 KiB / 80 lines. The registry enforces the family and index bounds; the input probe checks member
names, same-volume regular files and each role limit before authenticating prepared pins, never
descending into an unknown directory. A forty-eighth case is a new re-derivation. The 128 MiB
artifact-read and 16 MiB snapshot ceilings are unchanged; offline checking needs neither the
reference executable nor an acquired source cache.

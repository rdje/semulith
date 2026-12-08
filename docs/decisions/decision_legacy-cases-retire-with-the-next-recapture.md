# The two legacy cases retire with the next re-capture, and no outcome record is rewritten to keep them

- **Type:** `decision`
- **Date:** `2026-11-24`
- **Status:** `active`
- **Owner / source:** `GEN-UNTRACK.3` c4 and c5 (`SEMULITH-GU-0014`, `-0015`), settled in `SEMULITH-GU-0026` under the director's delegation of 2026-11-24 ("make the call yourself … in the best interest of SEMULITH"). It extends [`decision_superseded-cases-retired.md`](decision_superseded-cases-retired.md), whose "two stayed" are these two, and applies [`decision_captured-evidence-stays-local.md`](decision_captured-evidence-stays-local.md).
answers: Should the regeneration step learn to rebuild the two legacy cases' configuration, so their 30 skipped arms run on a fresh clone, and if not, how do those skips end?

## What was measured

- `rv64gc-signed-div-truncation-v2` and `rv64gc-m-forms-v3` stay in the tree only because `scripts/matched_gpr_property.py` names
  them as the tools' defaults (`CASE_ID`, `M_FORMS_CASE_ID`), and 44 case manifests pin that module. No credit names either case.
- Their `reference-config.json` is today's render without the one key `P4-SYSTEM.20` slice d added, byte for byte
  (`prepare_div_inputs.before_slice_d`; 7609 B, sha256 `666d9373…`, `target/gen-untrack/gu0015`). Their outcome records call it
  `unavailable` to replay, which is exact for the regeneration step: `case_outcome.py --regenerate` does not apply that transform.
- On a fresh clone `probe_div_capture_inputs.py` skips the two legacy classes' 30 arms by name, and
  `probe_div_command.py` builds the configuration in its scratch copy, checked against the case's pin (c4, c5). The same
  prepared-input machinery runs in full on a fresh clone through the three regenerable case classes.
- `P4-SYSTEM.23` b changes `state.sexp`, which all 42 credited manifests pin, so all 42 are declared again under new ids,
  captured once each and re-issued.

## The decision

1. **No outcome record is rewritten to keep a legacy case regenerable.** A record is written once from the capture's own
   bytes, and its `replay` says what the regeneration step can rebuild. Teaching the step a transform that only two
   history cases need would force two records to be rewritten, and would set the precedent that evidence moves when tooling
   does. The 30 skips on a fresh clone stay, each naming its absent file and recorded replay.
2. **The legacy cases retire with the next re-capture, `P4-SYSTEM.23` b.** That window re-declares the 42 credited cases
   anyway, so moving `matched_gpr_property.py`'s defaults to current, credited cases costs no credit beyond the 42 it already
   lapses. Then the two directories leave the tree under the superseded-cases rule: listed on the retired-cases page, read
   back from history. The 30 skips, `probe_div_command.py`'s scratch build and the two skipped planned records then
   end at their root, not by a special case; the probe arms that name the two cases (the capture-inputs classes, the
   dossier and status probes' real-tree arms) move to the new defaults in the same window.
3. **Until then nothing about them is hidden.** Every skip names its file and its recorded replay, and an absent input that
   *can* be rebuilt is an error naming the step.

## How to apply

- Do not add a per-case transform to `case_outcome.py --regenerate`, and do not edit an outcome record's `replay` by hand.
- When planning `P4-SYSTEM.23` b, include the defaults' move and the two retirements in its window, and re-derive the
  evidence family cap with the case count it leaves.

## Addendum: carried out at `P4-SYSTEM.23` c (2026-12-08, `SEMULITH-P4-0440`)

Both names now read `rv64gc-m-forms-v9`, the credited M case's successor, declared in that commit, and the two cases left
the tree with 40 predecessors, listed on `retired-cases.md` from `de59798e`. Moving the defaults first cost no credit: the
window had lapsed all 42 already, and every declaration was made after the move. One dependency the plan did not list: the
capture-retention probe's frozen runtime copied the signed-division case's four prepared inputs from its live directory
(`scripts/fixtures/generated-copies.tsv`), so `make generated` would have refused once it left. The probe now builds
them from tracked sources with the live preparer and holds them to the reviewed bytes, which all four equal. The 30
skipped arms and `probe_div_command.py`'s scratch build ended with the cases, as point 2 expected.


# The `profiles/` per-part ceiling rises once, for the complete arch-test campaign

- **Type:** `decision`
- **Date:** `2026-12-22`
- **Status:** `active`
- **Owner / source:** `P4-SYSTEM.22` f4, `SEMULITH-P4-0446`: `bash scripts/check_readme_routes.sh` printed `OVER CEILING profiles/: part profiles/rv64gc-lab-v0/act4.sexp`, `74352 bytes > 65536`. The engineer's call under [`decision_findings-are-the-engineers-to-call.md`](decision_findings-are-the-engineers-to-call.md); precedent: [`decision_profiles-family-corpus-third-rederivation.md`](decision_profiles-family-corpus-third-rederivation.md).
answers: Why did the profiles family's per-part ceiling move from 64 KiB, to what, and when may it move again?

## The measurement

| Record | Bytes | Rows |
| --- | --- | --- |
| `act4.sexp` with the 331 unprivileged files | 61,854 | 331 |
| `act4.sexp` with the 55 privileged files too | 74,352 | 386 |
| `act4.sexp` with the 5 `Zmmul` files too | 75,300 | 391 |
| `state.sexp`, 12 B under the old ceiling | 65,524 | |

The surface's contract expanded: the record now holds every arch-test file that applies to the unit at its pin. It is
bounded: `probe_act4_applicability.py` counts 391 in the suites the clone holds, and a census of all 83 suites at the pin found no other that applies. So only a new pin or a new extension adds a row.

## What was ruled out

- **An exemption as derived.** A recorded run is not re-derived at a commit, so [`decision_derived-members-of-bounded-families.md`](decision_derived-members-of-bounded-families.md) keeps it under the authored ceiling.
- **One line per row.** It saves 6,256 B and ends at 69,044 B, still over.
- **Two records, one per half.** The report counts a kind as evidenced when one of its rows verifies, so a privileged record that lapsed would leave `G-REGRESSION` green.
- **Leaving out verdicts that pass.** A reader could no longer tell a pass from a row nobody judged.

## The decision

`ceiling_part_bytes` for `profiles/` goes from 65,536 to **81,920** B (80 KiB); the record sits at 0.92 of it. The aggregate
bounds, the file count and the two-tier rule stay.

## How to apply

- A part that crosses 81,920 B is not a reason for another raise. Read it first: it is a new pin, a new extension, or accretion.
- If the campaign has to be split, first make the report require every record of a kind.

# `profiles/` has bounds for 128 units

- **Type:** `decision`
- **Date:** `2026-12-30`
- **Status:** `active`
- **Owner / source:** `MCU-NRF52833.2` slice m: `bash scripts/check_readme_routes.sh` printed `OVER CEILING profiles/: 10492257 aggregate bytes > 10485760`. The engineer's call under [`decision_findings-are-the-engineers-to-call.md`](decision_findings-are-the-engineers-to-call.md), after [`decision_models-and-boards-before-the-console.md`](decision_models-and-boards-before-the-console.md).
answers: Why did the bounds of `profiles/` move again, and how were the new ones derived?

## What was measured

[`decision_what-grows-with-each-unit-is-bounded-for-64.md`](decision_what-grows-with-each-unit-is-bounded-for-64.md) gave the folder room for 64 units and asked to read the cause of an
earlier crossing. This one is not early. It came with unit 74.

| Folder | Units | Files | Bytes |
| --- | --- | --- | --- |
| `profiles/`, with this step | 74 | 1,488 | 10,492,257 |
| of these the two 64-bit processors, whose campaigns are there | 2 | 555 | 3,877,653 |
| a unit besides them, on average | 1 | 13 | 91,869 |

The 13 devices of the nRF52833 have 77,295 bytes each, so no unit is out of proportion.

## The decision

The purpose of the folder has grown: the user's word of 2026-12-25 is to model as many processors, chips and boards as possible, and one directory for each is the design.

| Column | Was | Now | How |
| --- | --- | --- | --- |
| `ceiling_lines` (files) | 1,536 | **2,560** | 54 more units with 13 files each give 2,190, and one file more in each of 128 gives 2,318 |
| `ceiling_bytes` | 10,485,760 | **18,874,368** | 54 more units with 91,869 bytes give 15,453,183, and 4,726 more in each of 128 give 16,058,111 |
| `health_lines`, `health_bytes` | 1,344 and 9,175,040 | **2,240** and **16,515,072** | seven eighths, as before |
| `ceiling_part_bytes` | 81,920 | unchanged | |

The one file more is the unit's rows of `materials/category-needs.sexp`. The earlier decision moves them here at the next crossing in `materials/`, which is about nine units away. (Done on `2026-12-31`, `SEMULITH-LC-0059`.)

## Rejected

- **Room for this step alone.** The next four devices of this chip are written, and each would cross it again.
- **Fewer words in the dossiers.** What a device promises, and what its document leaves open, is what they are for.

## How to apply

- `doctrine/readme_routes.tsv` has the bounds in the row `profiles/`.
- A crossing before the 128th unit means a unit far larger than a device: read it before raising anything.

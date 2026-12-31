# What grows with each modelled unit has bounds for 64 units

- **Type:** `decision`
- **Date:** `2026-12-28`
- **Status:** `active`
- **Owner / source:** `MCU-FE310.2` slice a, `SEMULITH-FE-0001`: `cargo xtask check-readme-routes` printed `OVER CEILING materials/: 264704 aggregate bytes > 262144`. The engineer's call under [`decision_findings-are-the-engineers-to-call.md`](decision_findings-are-the-engineers-to-call.md), after [`decision_models-and-boards-before-the-console.md`](decision_models-and-boards-before-the-console.md).
answers: Which bounds follow from the number of modelled units, how were they derived, and what happens at the next crossing?

## What was measured

The bounds were set between October and December for the units of that time. Since the user's word of 2026-12-25 the project models as many as it can, and four folders
grow with each of them by design. With the first device of the FE310 there are 18 units.

| Folder | With this step | With the ten steps after it, in a practice copy | Bound before |
| --- | --- | --- | --- |
| `materials/` | 264,704 B, of which `category-needs.sexp` 97,216 B | 302,365 B, of which 128,461 B | 262,144 B; one file 131,072 B |
| `profiles/` | 733 files, 5,185,114 B | 844 files, 5,814,209 B | 800 files, 6,291,456 B |
| `docs/decisions/` | 160 files before this one | | 160 files |
| `schema/` | 46 files | 47 files | 48 files |

A unit has 24 rows in `category-needs.sexp`, 5,294 B on average and 4,282 B for this device. Its folder has 9 to 13 files for a
device and at most 14 for a board. Without the two 64-bit processors, whose campaigns fill most of `profiles/`, a unit takes about 84,000 B there.

## The decision

Four folders, one derivation: 64 units, with room for the sources that they bring.

| Folder | Bound | How |
| --- | --- | --- |
| `materials/` | 655,360 B, one file 393,216 B | 64 units' rows are 340,725 B; the rest of the folder, 167,488 B now, may grow by half |
| `profiles/` | 1,536 files, 10,485,760 B | 46 more units with 14 files and 85,000 B each give 1,377 files and 9,095,114 B |
| `docs/decisions/` | 208 files | at the mean of 5,041 B a record, 208 records reach the bound in bytes, which stays |
| `schema/` | 64 files | the number of units does not set it, but each new kind of thing does; two more are planned: instructions, and chips |

The lines that warn are at seven eighths of each bound.

## Why, and what was rejected

- **Shorter rows.** What a unit needs and does not have is the content of the catalogue. Trimming it would buy one device.
- **An archive of decisions**, which [`decision_decisions-family-third-rederivation.md`](decision_decisions-family-third-rederivation.md) asks for at the next crossing in
  bytes. 141 of the 151 decisions are active, so it would free almost nothing today. The bound in bytes keeps that rule.
- **Four decisions**, one at each crossing. The cause is one.

## How to apply

- `doctrine/readme_routes.tsv` has the four rows.
- The 24 rows of each unit are in that unit's own folder since `2026-12-31` (`SEMULITH-LC-0059`), just before `materials/` crossed again. With 79 units 202,363 B are left there. The registry and the catalogue grow with the
  units, so for 128 of them the bounds are 327,680 B, and 196,608 B for one file.
- `profiles/` crossed its bound with the 74th unit: [its bounds are for 128 units now](decision_profiles-family-bounded-for-128-units.md).
- A crossing in `profiles/` before the 64th unit means a unit far larger than a device: read it before raising anything.

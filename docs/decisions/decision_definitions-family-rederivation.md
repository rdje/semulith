# The bounds of `definitions/` re-derived, and a definition may be a folder

- **Type:** `decision`
- **Date:** `2026-12-30`
- **Status:** `active`
- **Owner / source:** `ARM-ALL.2` slice a; `bash scripts/check_readme_routes.sh` on the slices a to c printed `OVER CEILING definitions/: 280073 aggregate bytes > 262144` and `OVER CEILING definitions/: part definitions/arm/v7m.sexp`, `128833 bytes > 65536`

answers: Where does a definition go that is too large for one file, and why did the family's bounds move?

## What was measured

The bounds are from the day when the family had two small files of RISC-V. They expected a hundred small extensions. The family now has whole processors of
other makers, and there the encodings and the operations stand in the same rows: Armv6-M has 21,888 bytes, AVR 23,519, and Armv7-M with its two extensions
about 130,000. Eighteen files of RISC-V have 105,833.

## The decision

**A definition is one file, or all files of one folder.** Armv7-M is a folder, `definitions/arm/v7m/`: `narrow.sexp` for the instructions of 16 bits and for how a
row is read, `wide.sexp` and `registers.sexp` for those of 32 bits, `signals.sexp` for the DSP extension, `float.sexp` for the floating-point extension. Each file is
checked against the schema by itself. The generator refuses a folder whose files name more than one definition.

| Row | Column | Was | Now | After slice c |
| --- | --- | --- | --- | --- |
| `definitions/` | `ceiling_lines` (files) | 30 | **48** | 24: 0.50× |
| `definitions/` | `health_lines` (files) | 12 | **42** | below |
| `definitions/` | `ceiling_bytes` | 262,144 | **524,288** | about 282,000: 0.54× |
| `definitions/` | `health_bytes` | 131,072 | **458,752** | below |
| `definitions/` | `ceiling_part_bytes` | 65,536 | unchanged | about 42,800: 0.65× |

The health lines keep the standing ratio of 0.875.

## Why

- The bound on one file did its work: 129 KB are more than a person reads in one sitting, and the split by subject follows the chapters of the manual.
- The total has to grow with each architecture. The project is to have every Arm processor, one definition for each architecture. A total that fires on the designed
  addition says nothing.
- The limit was not raised for one file, and no file was split by size alone.

## How to apply

- `doctrine/readme_routes.tsv` row `definitions/` has the bounds; `check_readme_routes.sh` enforces them at every commit.
- A new architecture starts as one file. It becomes a folder when a subject of it can stand alone, and before it reaches 64 KiB.
- The next crossing is a new measurement and a new record.

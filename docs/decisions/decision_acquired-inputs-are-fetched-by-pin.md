# Outputs of acquired inputs regenerate from a pinned acquisition

- **Type:** `decision`
- **Date:** `2026-12-01`
- **Status:** `active`
- **Owner / source:** `GEN-UNTRACK.7` brief, `SEMULITH-GU-0038` (evidence `target/gen-untrack/gu0038`), under
  [`decision_generated-artifacts-are-never-tracked.md`](decision_generated-artifacts-are-never-tracked.md).

answers: When a generated file is derived from a network-acquired input (the ISA fragments from riscv-opcodes, the
retained excerpts from the specification pages), what keeps a fresh clone able to build once the output is untracked?

## What was measured

- The 10 fragments and the 30 retained excerpts regenerate byte for byte from the acquisitions on this host, under
  Python 3.11, 3.12 and 3.14 (the brief's `measure-fragments.txt` and `measure-retained.txt`).
- `gen_fragments.py` was written so that a fresh clone could build at all: before it, the assembler read the untracked,
  network-acquired opcodes directly. Its answer was to track the output.
- The acquisitions are pinned by digest but are not yet complete, immutable recipes. The opcodes files are fetched from
  the upstream's moving `master` branch. Two licence pages are in no ledger. The retain modules read a page cache that
  no tracked script writes.

## The decision

1. **The outputs leave tracking; the acquisition becomes the recipe.** A fresh clone runs one acquisition step before
   `make sources`, as it runs `make vendor` for the cargo dependencies. The step fetches by an immutable reference (an
   upstream commit, a versioned specification URL) and checks every file against its pinned digest. It writes on the
   repository's volume, where the generators read.
2. **The acquired inputs are not tracked either.** The rule keeps dependency declarations, not dependencies: the cargo
   store and the chipdoc corpus already stay out of Git, and third-party files tracked for convenience would be a
   second, unreviewed copy of an upstream.
3. **An acquisition that fails is a refusal, named.** A digest mismatch or an unreachable upstream stops the step and
   says which file. A clone that cannot acquire states that it cannot build those outputs. The bytes are never
   re-tracked to work around it (the parent decision's non-goal).
4. **The order is fixed by the plan in `GEN-UNTRACK.7`.** First the recipes are made immutable and complete while the
   outputs are still tracked, and proved from nothing. Then the regeneration joins the documented steps, and only then
   do the outputs leave tracking.

## Amendment: the specification pages cannot be re-acquired (2026-12-01, `GEN-UNTRACK.7` a2 brief)

The versioned site no longer serves any of the 21 pages the retain modules pin byte for byte: it re-rendered its theme
(20 differ only in a build hash, one also in a dark-mode class), and the excerpts are bound to the pinned bytes by
design. So point 1 holds for the opcodes and not for the pages: the 30 retained excerpts follow
[`decision_captured-evidence-stays-local.md`](decision_captured-evidence-stays-local.md). Their bytes and the pages'
cache stay on this volume, each excerpt pinned by digest; a clone reads them as unavailable here. No reconstruction
recipe manufactures bytes the upstream no longer serves.

## Amendment: the excerpts regenerate from the pages as served (2026-12-01, `GEN-UNTRACK.7` a2 measurement)

This supersedes the previous amendment's choice. Measured on a scratch clone, the excerpts are inputs as well as
outputs: without them, `case_outcome.py --regenerate` rebuilds none of the 44 cases' declarations, so a clone would check
no case at all. Meanwhile all 30 excerpts regenerate byte for byte from the pages served today, because the re-render
touched no quoted statement. So point 1 holds for the excerpts too, with a different binding. The excerpt's own digest,
which each retain module already pins, binds what is regenerated. The page's digest becomes provenance, checked wherever
the pinned cache is present. A re-render that changes a quoted statement stops the step and names the excerpt (point 3).
The pages themselves stay untracked: the licence covers the manual text, not the website (`materials/RVI_M_RETENTION.md`).
The step is `scripts/regenerate_excerpts.py` (`--acquire` fetches only the pages a missing excerpt needs).

For the fragments the acquisition step is `make refs` (`GEN-UNTRACK.7` b), and `make sources` writes them first. Their
generator checks every table against the ledgers' pins before it reads one.

## Outcome: the fragments and the excerpts are untracked (2026-12-01, `GEN-UNTRACK.7` c)

Both steps landed, so the 10 definition fragments and the 30 retained excerpts left Git's index in `SEMULITH-GU-0045`
and their two ledger rows went with them; the bytes on this host did not move, so every credit that hashes them still
reads current. Untracking showed an ordering the tracked copies had hidden: the matched cases' assembler reads the GC
profile's encoding, which composes the fragments, so a fresh clone runs `make refs`, `make sources`,
`regenerate_excerpts.py --acquire`, `case_outcome.py --regenerate`, then `make generated`. And `make refs` checks only
the fragments present: one absent is pending, since `make sources` writes it from the same checked tables, while one with
other bytes still fails. On a scratch clone with nothing acquired, those steps wrote all 40 equal to this host's bytes,
rebuilt the 44 cases, and Git saw no change.

## Consequence

Where to fetch from is recipe, not data: the opcodes' commit lives in `fetch_references.sh` (`GEN-UNTRACK.7` a1), because
every credit pins `schema/references.sexp` by digest and a ledger field would have lapsed 42 of them; the ledgers' digests
stay the pins.

Building from a fresh clone needs the network for these acquisitions, as it already does for `make vendor`. The upstream
hosts (GitHub's raw content, `docs.riscv.org`) become build-time dependencies; a pin by commit or version keeps their
bytes fixed, and the digest check proves it.

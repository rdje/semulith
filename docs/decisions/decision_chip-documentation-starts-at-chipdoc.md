# Chip documentation starts at the chipdoc corpus's AGENTS.md

- **Type:** `decision`
- **Date:** `2026-11-30`
- **Status:** `active`
- **Owner / source:** `MCU-DOCS.3`, `SEMULITH-MCU-0003`. The director, 2026-11-30: for any new CPU, DSP, MCU, board,
  GPU or NPU documentation (documents of those last two kinds were added to the corpus recently), ISA or SVD, start by
  reading the corpus's `AGENTS.md`, which says how to find whatever is needed. The instruction restates an earlier
  one; this record makes it the repository's, for every agent and harness, not only the one it was given to.

answers: Where does an agent working here look first for a chip, board, ISA or register-map document, and how does it
retrieve, cite or report one missing?

## The decision

The first stop for any processor, DSP, MCU, board, GPU, NPU, ISA or SVD documentation is the chipdoc corpus's own entry
point, `$SEMULITH_CHIPDOC_ROOT/AGENTS.md`. The corpus is another repository and is **read-only** here; its location is
the environment variable's value, never a path written in this repository (Policy 12: the catalogue,
`materials/catalog.sexp`, names only the variable).

Its procedure, in the order it gives:

1. Learn the exact filter values first: `python3 "$SEMULITH_CHIPDOC_ROOT/scripts/find_docs.py" --list category` (and
   `vendor`, `family`, `kind`). A value typed from memory can be wrong. Exit 2 means the filter was wrong, and only
   exit 1 means the corpus does not hold the document.
2. Query, then retrieve: `find_docs.py --text "<topic>" --retrieve` prints each hit's path, page count, sha256 and the
   commands to read, verify and cite it.
3. Prefer a `kind: data` hit (an SVD register map, a schema) to a PDF. It is exact and can be diffed against a model;
   read the PDF for the behaviour the data cannot express. The corpus records that no GPU or NPU SVD exists publicly,
   so their registers come from the PDFs.
4. Read cheaply: the table of contents first, then the chapter's page range. Never extract a whole manual.
5. Cite as `--retrieve` prints it: path, sha256 prefix and page count.
6. When the corpus lacks a document (exit 1), read its own ledger of known-absent documents before anything else. Then
   ask through the request channel (`materials/requests.sexp`, the knowledge card `the-chipdoc-channel.md`). Never
   download the document yourself.

## Why

- **One entry point stays current where a copy would not.** The corpus checks its `AGENTS.md` against itself (counts,
  classes, flags and every example command), so this record cites the entry point instead of repeating figures that
  change with every acquisition.
- **The corpus verifies what it holds.** Each artifact carries its digest and page count, which is what makes a claim
  in a dossier or a materials bill auditable.
- **The scope grew.** GPU and NPU documents now belong to it, beside the CPU, DSP, MCU, board, ISA and SVD material the
  modelling units already draw on (`MCU-DOCS.1` and `.2` acquired the MCU set through the channel).

## What this does not change

The materials catalogue remains the only way a document enters this repository's build: it is adopted through
`materials/catalog.sexp` and fetched by digest into the ignored `.materials/` cache (`scripts/materials.py --fetch`).
Reading the corpus to find and understand a document is free. Depending on one in a build or a claim goes through
the catalogue.

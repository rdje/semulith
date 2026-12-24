# Toolbox — composition

Composition and the board — records, assumptions, composed units, the board, its platform
export. Part of the partitioned toolbox: the doctrine and the bounded index are `TOOLBOX.md`;
every diagnostic is tracked so a number it produced can be re-derived (`LIVE-CONTAINMENT.3`).

| Tool | Answers | How to invoke |
| --- | --- | --- |
| `scripts/merge_records.py` | do these two units' records compose — same id, same content; and does every reference resolve across the union? | `scripts/merge_records.py <unit-dir>…` (a unit directory carries `requirements.sexp` / `contract-obligations.sexp` / `sources.sexp` by name; `--self-test` fires the contradiction arms) |
| `scripts/contract_in_force.py` | which records of a unit with a versioned contract compose, and what do its links name now? | imported by `merge_records.py`, whose `--self-test` holds its controls (`P5-BOARD.13`) |
| `scripts/discharge_assumptions.py` | is every environment-assumption discharged by a named guarantee — or does the composition fail, naming it? | `scripts/discharge_assumptions.py <unit-dir>…` (decides over `merge_units(…)`; `--self-test` fires the chain/zero-dep controls) |
| `scripts/compose_units.py` | what does a composition look like as an ordinary unit — and does the materialized board check with the same code? | `scripts/compose_units.py <manifest.sexp> <out-dir>` (`--self-test`; manifest: `(composition (id …) (part …))`, parts manifest-relative) |
| `scripts/unit_documents.py` | where is a unit's document, authored in `profiles/` or generated in `generated/profiles/`? | imported: `find(repo, name)`, `home(unit_dir)`; a document in both places is refused (`GEN-UNTRACK.14`) |
| `scripts/gen_board.py` + `scripts/check_board_gen.sh` | what does the canonical board definition lower to (manifest, composed catalogues, hardware description, map) — and is it still byte-exact? | `python3 scripts/gen_board.py [--check]`; BOARD-GEN doctrine (`P5-BOARD.3`; controls over a frozen tree; the generator refuses an inconsistent definition by name). For a board with `probes/` it also writes `probes.rs` through `scripts/gen_probes.py`, whose `--self-test` holds one control for each refusal |
| `semulith board run <elf>` / `scripts/run_on_board.py <file.s>` | what does a program do on a board: its console text as it comes, the frames it sent, how it ended or where it crashed? | `cargo run --release -p semulith-cli -- board run <elf> [--board virtboard-lab-v0] [--serial-input TEXT] [--frames FILE] [--steps N]`; the script assembles a source first (`P5-BOARD.16`, `.15`; exit 0 ended or passed, 1 did not, 2 usage) |
| `semulith board probe` | do a board's firmware probes pass, and if not, whose fault is it? | `cargo run --release -p semulith-cli -- board probe [--board virtboard-lab-v0]` (`P5-BOARD.16`, `P5-BOARD.15` i) |
| `scripts/board_verdict.py` + `scripts/check_board_verdict.sh` | is the board's composition verdict still ACCEPTED — every CPU assumption claimed by one part of the board, every link resolved, every board-deferred obligation bound? | `python3 scripts/board_verdict.py <board-dir>`; BOARD-VERDICT doctrine (`P5-BOARD.4`) |
| `scripts/gen_platform.py` + `scripts/check_platform_gen.sh` | what does the board export to a compatibility checker (the OWN-06 platform capability manifest) — and is it still byte-exact, the dossier pin verified live? It reads the environment contracts of `rv64i-lab-v0` and `rv64gc-lab-v0` and refuses any other by name. | `python3 scripts/gen_platform.py [--check]`; PLATFORM-GEN doctrine (`P5-BOARD.6`) |

# CHANGELOG.md

## SEMULITH-GU-0051 (leaf GEN-UNTRACK.8 slice b) — the three ABI objects leave tracking: rebuilt by their pins where the pinned clang is, vouched for by their record where it is not

The three objects beside the ABI selection, `abi-lp64{,d,f}.o`, are the pinned clang's output from a tracked source, each pinned by digest in `SEL-ABI`'s record. They are no longer tracked, and their repair-ledger row is gone (11 generated paths remain, in 5 rows). `scripts/selections.py --regenerate` keeps an object that holds its pinned bytes; otherwise the pinned clang builds all three under `target/tmp`, and they are installed only when each equals its pin. A build that differs is named and nothing is installed; without that clang it writes nothing and exits 3. Where the objects are absent the record vouches for them, as a case's outcome record vouches for its absent captures: the review reads every other fact again, and the credit reads `unavailable` with its sources checked. `scripts/requirement_status.py` now credits that selection as it credits such a case; it had credited a selection only when `current`, which read `REQ-D-ABI` as drift with the objects absent. A present object that differs still lapses the credit. `probe_selections.py` grows from 46 tests to 61 with three new mutations, each failing in both modes, and PROFILE-CONSISTENCY's table moves with them. On a scratch clone of the staged tree with nothing acquired: the step without the toolchain exits 3 and writes nothing; with the objects absent REQUIREMENT-STATUS is ok (3 of 46 credits current, 43 unavailable, 0 drift), the whole gate rc=0 `=== all doctrines green ===` (1117 s), `cargo test --all` 558 passed; then the step writes the three, byte for byte this host's. Its first gate run found `probe_requirement_status.py` predicting one unavailable credit too few; the prediction now counts the selection. Hosted CI has no pinned clang, so its step accepts exit 3 alone. Evidence: `target/gen-untrack/gu0051`.

## SEMULITH-GU-0050 (leaf GEN-UNTRACK.12 slice b) — every line of gate code that reads Git's index is a ledger row, and a test holds each row's claim

`doctrine/index_readers.tsv` lists the 148 lines in 48 files that read Git's index, each keyed by its text rather than its number, with its class (covered, spine, excluded, none, history, ungated, fixture, text), the pathspecs it judges, and what it does about generated files. The xtask test module `index_readers` fails on a line with no row, on a row whose line is gone, on a reader declared to meet no generated file whose pathspecs now meet one, on a covered reader whose file lacks its listing, and on a spine row SPINE-PAGES does not run. `rust.yml` runs `cargo test` with nothing generated, so the test asks `scripts/index_corpus.py --named` for the names the steps would write; on a clone with nothing generated they name 101. On the real tree each control fails by name: a deleted row, an added reader, a `none` row pointed at the pages (33 met), a covered row given a listing its file lacks. The commit gate's skip rule now also reads the data the generation steps write when it derives which documents data names; it names the same 10 documents, and when that data cannot be listed nothing skips. Its probe grows from 37 controls to 41, and the old rule fails exactly the three new RED ones. `cargo test -p xtask` 47 passed. Leaf `.12` is done. Evidence: `target/gen-untrack/gu0050`.

## SEMULITH-GU-0049 (leaf GEN-UNTRACK.12 slice a) — the seven gates that list their files from Git's index judge the generated files too, through one shared listing

Every gate the census found blind now reads one listing, `scripts/index_corpus.py`: Git's index joined to every file the two generation steps name, under the same pathspecs, matched as Git matches them. `make sources` names its files with `regenerate_sources.py --list`; `make generated` now names its 32 pages with `regenerate_pages.py --pages`, a unit's materials by the names its generator gives them, which the generator holds equal to what it writes. A listed file that is absent is refused by name with the step that writes it, never skipped. UNIT-COMPOSITION decides 3 compositions (2 before), SEMANTICS 14 checks (13), PROSE-SPACING 174 documents (143), CITATION-QUOTES' Markdown pass 509 documents (476), TASK-HISTORY-LINKS 657 (624). LIVE-DOC-CURRENCY and TABLE-ARITY belong to the neutral spine, so their scripts stay unmodified; a new project doctrine, SPINE-PAGES, runs both over a scratch index that lists only the 33 generated pages (the 32 and the board's map), written with no object and leaving Git's index alone. Each reader has a control: a file only the step's list reaches is judged, and an absent one is refused by name. With the listing mutated to ignore the steps, every new self-test arm and three of the four new xtask tests fail; with its absent check removed, each absent arm and the same three tests fail. 45 doctrines, 1815 self-test arms. Evidence: `target/gen-untrack/gu0049`.

## SEMULITH-GU-0048 (leaf GEN-UNTRACK.12 census) — 58 sites in 49 files read Git's index; seven miss generated files they should judge, and none of those files fails its gate today

The census extends `.6`'s readers census to every generated destination. It lists every line of tracked gate code that reads the index (`ls-files`, `ls-tree`, `git grep`, `cat-file`, `git show :path`) and, for each pathspec, the generated files Git's own rules say it meets. Four sites already add the files `make sources` lists, eight exclude generated files by design, and the rest meet none, read a revision or a staged entry, run in no gate, fake Git in a probe, or match only in text. Seven miss files they should judge. UNIT-COMPOSITION and SEMANTICS skip the board's encoding, which `.6` declared equal to its processor's, an equivalence nothing re-checks. Five Markdown readers have skipped the 33 generated pages since `.4`, unrecorded: PROSE-SPACING, LIVE-DOC-CURRENCY, CITATION-QUOTES' Markdown pass, TASK-HISTORY-LINKS and TABLE-ARITY. Each of the seven passes when run unmodified with those files added to a scratch copy of the index (no object written): PROSE-SPACING judges 174 documents instead of 143, LIVE-DOC-CURRENCY 657 files instead of 624, UNIT-COMPOSITION 3 compositions instead of 2, SEMANTICS 14 checks instead of 13; the pages hold no table arity defect in 416 rows, no quote and no historical link. The leaf's goal had called DOSSIER-SCHEMA blind to the board's documents; `.6` had declared that loss, so the record now says so. Slice a restores the seven; slice b adds the readers' ledger and an xtask test. Evidence: `target/gen-untrack/gu0048`.

## SEMULITH-GU-0047 (leaf GEN-UNTRACK.8 slice a) — make sources writes the 42 owned expectations, which leave tracking, and two gates that read only Git's index now see them

The 42 rv64gc expectation records that `scripts/derive_rv64gc_expectations.py` owns are no longer tracked. The new `scripts/gen_owned_expectations.py` writes them, importing the pinned author unchanged; each record is the text `--check-owned` already compares, derived from the guest's source alone. `make sources` runs it after the definition fragments and before the guests' modules, which compose the records. The root `.gitignore` declares the 42 by path, and an xtask test holds every file `make sources` writes to an ignore rule. Untracking them showed that two gates list their documents from Git's index alone. CITATION-QUOTES judged 230 quotes instead of 233, missing the three in `fp-fcsr-view`'s record. DOSSIER-SCHEMA had missed the 42 and, since `.6` e2, the board's seven generated documents. Both now read the step's list too and refuse an absent file by name: 233 quotes, 345 documents. An xtask test and two self-test arms hold them to it. The new leaf `GEN-UNTRACK.12` settles that class for every gate before `.8` b. On a scratch clone of the staged tree with nothing acquired, the documented order wrote the 42 equal to this host's bytes and Git saw no change; an altered record was named and restored; `cargo test --all` passed 550, failed 0, and `make book` passed. The gate's one breach there was this slice's own unfilled checklist box, which passes once filled. Evidence: `target/gen-untrack/gu0047`.

## SEMULITH-GU-0046 (leaf GEN-UNTRACK.8 brief) — a run's record is the tracked outcome: the eleven campaign, portability and selection records stay, the objects and the 42 expectations leave

The brief read each of `.8`'s 14 tracked paths. Eleven are records of one run or one measurement: the two ACT4 campaigns, the workload campaign, both units' hosted-matrix and portability records, and the four selection records. Each holds verdicts, digests, host and tool identities and its re-run command, and none copies output; nothing tracked replays them, and a hosted run's logs expire. They are the concise outcomes the never-tracked rule asks the repository to keep, as each case's `outcome.sexp` is, so they stay tracked; `.8` c, last, removes their five ignore patterns and ledger rows. The three ABI objects are compiler output, pinned by `SEL-ABI`'s digests (`.8` b). The 42 owned rv64gc expectations re-derive byte for byte from the guest sources (`--check-owned`) and move into `make sources` (`.8` a). No credit manifest pins any of them, and with the `rv64i-lab-v0` records tracked, the board's dossier pin does not move. New decision: `decision_run-records-are-the-tracked-outcomes.md`. Evidence: `target/gen-untrack/gu0046`.

## SEMULITH-GU-0045 (leaf GEN-UNTRACK.7 slice c) — the definition fragments and the retained excerpts leave tracking, and a fresh clone writes them before the cases

The 10 definition fragments and the 30 retained specification excerpts are no longer tracked; they stay on disk, ignored and byte for byte, and their two repair-ledger rows are gone (14 generated paths remain, all `.8`'s). Every credit still reads current, since credits hash the bytes on disk, and the Rust tests' corpus still holds the fragments (714 files before and after). A scratch clone of the staged tree found two defects the tracked copies had hidden, both fixed here. `make refs` failed on a clone because its fragment check counted an absent fragment as drift: now an absent one is pending and one with other bytes still fails. And the cases' assembler reads the GC profile's encoding, which composes the fragments, so the fresh-clone order is now `make refs`, `make sources`, the excerpts with `--acquire`, `case_outcome.py --regenerate`, `make generated`, in CI, the Makefile, the evidence index and the book. In that order the clone wrote all 40 equal to this host's bytes and rebuilt the 44 cases, and Git saw no change. The closed `.3` and `.4` records move verbatim to archive part 3. Evidence: `target/gen-untrack/gu0045`.

## SEMULITH-AC-0105 (leaf ARTIFACT-CLEANUP.48) — the recurring cleanup: 6 approved outputs removed, no orphan session

Run 25 h 41 min after the last. The orphan act found no orphan directory; the guarded core removed the 6 approved outputs (15,781,930 B), residue 0. 157 unrecorded candidates (716,550,240 B) are kept, 156 of them new since AC0104: the live caches of the 18 commits since, and 15 under three new roots, the builds of the `RUST-001` reproduction under `target/upstream/`. Each sits in a crate directory with a session younger than AC0104, so class C keeps it until a later build supersedes it. The scratch repositories are the same 4 keepers. `.49` is next, due 24 h after this run.

## SEMULITH-GU-0044 (leaf GEN-UNTRACK.7 slice b) — make sources writes the definition fragments first, from opcode tables checked against their pins

`make sources` now writes the ten definition fragments first, because the profiles' encodings compose them. `scripts/gen_fragments.py` first checks that every opcode table it reads is pinned by a profile's ledger and present with its pinned bytes. Without the tables it stops, naming the new `make refs`, which fetches them once from the pinned upstream commit. A table with other bytes, or one no ledger pins, is refused by name. `gate_report._tracked` counts the fragments present on disk, so the 11 gate-record rows that cover `definitions` keep their digest once the fragments are untracked; on a scratch clone they did. The fetch script's fragment check now writes to scratch instead of `definitions/`. A synthetic probe (10 controls, 5 mutations) joins PROFILE-CONSISTENCY's self-test, and every CI job runs `make refs` before `make sources`. Evidence: `target/gen-untrack/gu0044`.

## SEMULITH-GU-0043 (leaf GEN-UNTRACK.7 slice a2) — the retained excerpts regenerate from their pages, each bound by its module's own pin

`scripts/regenerate_excerpts.py` writes the 30 specification excerpts the cases read. It reads each page from this host's pinned cache when the cache holds its pinned bytes, and otherwise from the pages `--acquire` fetches from the versioned site. From a served page the page's digest is provenance only: the module's transformation keeps every other check, and the excerpt must equal the digest its module pins. An excerpt already present with its pinned bytes is current and reads no page, so a clone needs no network while the excerpts are tracked. On a scratch clone with the excerpts removed and no cache, `--acquire` restored all 30 byte for byte, and all 44 cases rebuilt. A synthetic probe (15 controls, 7 mutations) joins PROFILE-CONSISTENCY's self-test, and hosted CI runs the step before `case_outcome.py --regenerate`. `scripts/retain_div_statement.py`, which the untracked case records pin, is unchanged. Evidence: `target/gen-untrack/gu0043`.

## SEMULITH-GU-0042 (leaf GEN-UNTRACK.7, slice a2 measurement) — without the excerpts a clone checks none of the 44 cases, and all 30 regenerate from the pages as served, so they will be regenerated, not left unavailable

The a2 brief planned to leave the 30 retained excerpts unavailable on a clone. A scratch clone without them refutes that: `case_outcome.py --regenerate`, which a fresh clone runs first, cannot rebuild any of the 44 cases, because each case's declared tool reads its excerpt. The credits then read 42 unavailable, and the requirement-status and division-policy checks refuse. The excerpts' transformations, run on the 21 pages docs.riscv.org serves today with only the page-digest comparison skipped, reproduce all 30 byte for byte. So a2 becomes a step that writes each excerpt from the acquired pages and checks it against the digest its module already pins. The page's digest is kept as provenance. The brief's census missed that all 44 untracked dependency manifests pin `scripts/retain_div_statement.py`. It is corrected, and that file stays unchanged. The decision record is amended. Evidence: `target/gen-untrack/gu0042`.

## SEMULITH-GU-0041 (leaf GEN-UNTRACK.7, slice a2 brief) — the specification pages cannot be re-acquired, so the retained excerpts stay local, pinned and unavailable on a clone

The versioned specification site re-rendered its theme, and none of the 21 pinned pages is served byte for byte anymore. Twenty differ only in a build hash, one also in a CSS class, and the excerpts are bound to the pinned bytes by design. The only copy of those bytes is this host's cache. So the 30 excerpts follow the captured-evidence decision: untracked, kept on this volume, pinned by digest, and reported unavailable on a clone; the decision record is amended.

## SEMULITH-GU-0040 (leaf GEN-UNTRACK.7 slice a1) — the opcodes are fetched from a pinned upstream commit, and the acquisition is proved from nothing

`fetch_references.sh` now fetches all 23 encoding files from upstream commit `f5befa29`, never from `master`, where 9 of them no longer held their pinned bytes. `--encoding-only` acquires the tables with no reference model and no C++ toolchain. Run from an empty `target/refs`, both profiles acquire and the fragments agree; fetching from `master` fails by name. The brief's plan put the commit in the ledgers, but that lapsed 42 of 46 credits, since every credit pins `schema/references.sexp`. So it lives in the fetch script, and the ledgers' digests stay the pins. The fragments' check now waits for every table instead of crashing on a partial acquisition. The CHANGELOG was sharded first (shard-0429).

## SEMULITH-GU-0039 (leaf GEN-UNTRACK.7, slice a brief) — the opcodes fetch from master fails 8 of its 23 pins; f5befa29 becomes the pin

Upstream changed eight pinned files on 2026-11-24 and 2026-11-25, so a fresh acquisition can no longer reproduce them. Six upstream commits hold all 23 byte for byte; `f5befa29`, the tip on the retrieval date, is the pin slice a1 fetches from.

## SEMULITH-GU-0038 (leaf GEN-UNTRACK.7, brief) — the ISA fragments and retained excerpts regenerate byte for byte, but their acquisitions must become immutable recipes first

The 10 fragments and 30 retained excerpts regenerate byte-identically under Python 3.11, 3.12 and 3.14 in under 2 s. Neither acquisition is yet something a fresh clone can rely on: the opcodes come from a moving `master` branch, two licence pages are in no ledger, and the excerpts read a page cache no tracked script writes. A new decision record says outputs of acquired inputs regenerate from a pinned, digest-checked acquisition that a fresh clone runs before `make sources`, as `make vendor` already does. Slice a makes the recipes immutable and complete while the outputs are still tracked.

## SEMULITH-GU-0037 (leaf GEN-UNTRACK.6 slice e2) — the board's eight generated files leave tracking, and a fresh clone builds, tests and passes the gate

`git rm --cached` takes the board's manifest, composed catalogues, hardware description, map and platform export out of the index; their bytes stay on disk, ignored, and the ledger loses eight rows (54 generated paths remain, in 8 rows). The xtask corpus tests now read the index plus the files `make sources` regenerates, so their corpus keeps all 714 files and the only documents of three schemas. Without those files, the tests fail by name, naming the step. The six doctrines that count from Git's index each drop by exactly the predicted files. A fresh clone of the staged tree fails the tests before the step; after it, the whole gate, 548 tests and the books pass.

## SEMULITH-GU-0036 (leaf GEN-UNTRACK.6 slice e1) — `make sources` writes each board's outputs, the platform export last, and the composer refuses a catalogue its schema refuses

`scripts/regenerate_sources.py` now runs in two stages. The first writes the crates' files and each board's seven artifacts, whole or not at all. The second writes each platform export, which reads the composed obligations the first installed. On the real tree a run writes nothing and keeps every modification time. In a scratch clone, missing and stale outputs come back byte-identical; a stale processor pin installs the first stage and names the missing export; a broken board definition installs nothing. `compose_units.compose_resolved` now holds each composed catalogue to its same-named schema. A broken part used to be generated silently; it is now refused by name, and BOARD-GEN's controls hold that refusal at every commit. The eight files are still tracked; e2 untracks them.

## SEMULITH-GU-0035 (leaf GEN-UNTRACK.6, brief) — the board and platform outputs stay where they are, ignored, and `make sources` regenerates them, platform last

The eight files come from two generators and regenerate byte-identically under Python 3.11, 3.12 and 3.14 in about 0.2 s. The platform export reads the board's composed obligations, so it runs after the board's seven are installed. A census of every index-scoped reader in the tools (58 lines, all classified) found nine that stop judging some of the eight once they leave tracking. Two losses are real: two composed catalogues lose their only schema check, and the xtask parity tests lose the only tracked document of three schemas. The plan closes both: the composer validates what it writes, and the tests count the regenerated outputs. The brief also owns a cosmetic defect in DOSSIER-SCHEMA's verdict line (`XTASK.25`) and notes for `.8` that untracking its files moves the processor digest the board pins.

## SEMULITH-GU-0034 (leaf GEN-UNTRACK.5 slice e2) — the nine generated sources leave tracking, and a fresh clone builds, tests and passes the gate

`git rm --cached` takes the six generated Rust modules and three data tables out of the index; their bytes stay on disk, ignored, and the ledger loses their nine rows (62 generated paths remain, in 16 rows). The gate reports judged a recorded run's `covers` rows only over tracked files, so untracking would have turned three green axes open; they now count the regenerated sources as held, and all five reports come out byte-identical. Every target that compiles or judges the crates now runs `make sources` first, and so does the commit chain's focused set, whose tests would otherwise compile a stale module that the book step regenerates before the drift checks could see it. On a fresh clone of the staged tree, a bare build stops at the build scripts naming the step; after `case_outcome.py --regenerate` and `make generated`, the nine come back byte-identical, the whole gate passes and 548 tests pass.

## SEMULITH-MCU-0003 (leaf MCU-DOCS.3) — every chip-documentation search starts at the chipdoc corpus's AGENTS.md

The director's instruction is now a decision record that every agent reads: for any CPU, DSP, MCU, board, GPU, NPU, ISA or SVD documentation, start at `$SEMULITH_CHIPDOC_ROOT/AGENTS.md`. The record gives the corpus's procedure (list the filter values first, so exit 2 means a bad filter and exit 1 an absence; `--retrieve`; prefer SVD data to PDFs; read the table of contents first; cite path, sha256 and pages; report an absence through the channel, never download) and cites the entry point rather than its changing counts. The request-channel card points to it. While here: the tree's root read `active` and named one of its children.

## SEMULITH-UT-0056 (leaf UPSTREAM-TRACK.5) — rustdoc's index growth is tracked as RUST-001, already fixed upstream, and the tracker takes a second vendor

Asked to report the rustdoc defect upstream, I first reproduced it on a standalone crate: re-documenting unchanged sources grows the search index on 1.95.0, 1.98.0, 1.99.1 and nightly 2026-09-12, and not on 1.90.0. Then I searched the tracker. It was already reported as rust-lang/rust#166236 and fixed by #166420 for 1.102.0, so I filed nothing. It is tracked as `RUST-001`, with its own reproduction, until our re-run at a pin carrying the fix. The tracker had a single-vendor assumption: the UPSTREAM-INDEX judge read only LinkedSpec's index, so a second vendor's issue was demanded there. It now judges each vendor's index against that vendor's own issues (three new arms, 24 pass), and the exposure command says "tracked since" instead of "reported".

## SEMULITH-GU-0033 (leaf GEN-UNTRACK.5 slice e1) — `make sources` writes the crates' generated files, and a build without them names it

`scripts/regenerate_sources.py` runs the eight generator invocations into scratch. It installs a file only when the file is missing or stale, and installs nothing unless every invocation succeeded, so a run that changes nothing leaves every modification time and cargo's cache alone. Each crate's build script refuses a missing generated file by naming the step; until now rustc suggested creating the file by hand. `rust.yml` and `portability.yml` run the step before compiling. It is a separate target for now: e2 untracks the nine files and makes `check`, `test`, the gate and `generated` run it first. This corrects the brief's count: eight invocations, not seven.

## SEMULITH-GU-0032 (leaf GEN-UNTRACK.5, brief) — the generated Rust modules stay where they are, ignored, and one step regenerates them

The nine tracked files (six Rust modules and three data tables) come from seven invocations of five Python generators. Written into scratch outputs, each is byte-identical to the tracked file under Python 3.14, 3.12 and 3.11; the seven take 1.17 s together. Thirteen files and nine evidence pins in three records name the paths, so a build script writing into `OUT_DIR` would move all of them, and a Rust port of the generators is too large for this leaf. Slice e1 adds the step to the two CI workflows that compile without one, and a build script that names the step when a file is missing; e2 untracks the nine. The closed checklists of .1 to .4 move to archive part 1.

## SEMULITH-XTASK-0107 (leaf XTASK.24) — API-DOCS refuses a failed build that names no denied lint, rather than listing a defect

Every failed `cargo doc` used to be announced as a link or HTML defect. An unusable target directory therefore read as one, with an empty listing, rc=1. A failure now counts as a defect only when its output names one of the lints the check denies, read from the same constant the build passes; any other failure is refused, rc=2, with cargo's last 12 lines (`Not a directory (os error 20)` for the reproduction). Two new self-test arms hold this, and the two noisy arms now judge the verdict as well: 18 pass; with every failure read as a defect, both new arms miss by name.

## SEMULITH-XTASK-0106 (leaf XTASK.23) — every documentation starts from an empty output, so no rustdoc reads a grown index

API-DOCS and `make book` run `cargo clean --doc` before `cargo doc`. In the chain's order, three times at cargo's default parallelism, the search index stays at 1,260 KiB and no rustdoc exceeds 188 MiB. Before the change it grew to 2,124 KiB over three chains with no Rust change, and a grown index had cost 7,158 MiB per rustdoc. A sixteenth self-test arm plants a file in the previous output and requires it gone; with the reset removed it misses by name. An output that cannot be removed is refused, rc=2. The controls exposed XTASK.24, opened: a `cargo doc` failure the lints did not cause is reported as a link defect with an empty listing. Knowledge card: `a-reused-rustdoc-output-only-grows.md`.

## SEMULITH-XTASK-0105 (leaf XTASK.23, brief) — the rustdoc peak is the output's: every run merges an index that only grows

Measured with `/usr/bin/time -l` per rustdoc in disposable target directories: `xtask` documents in 0.85 s and 153 MiB into an empty output, and in 16.6 s and 7,158 MiB peak footprint into a copy of the real one, whose shared `search.index` had grown to 104 MB in 746 files; the whole workspace into an empty output takes 5 s, each rustdoc under 190 MiB. Every re-documentation leaves the replaced data behind (1,260 to 1,880 KiB over four), and the flags differ between API-DOCS and `make book`, so each chain re-documents twice even without a Rust change. The footprint exceeds RSS, refuting the earlier shared-pages caveat. The fix, next, starts each documentation from an empty output (`cargo clean --doc`). The real output was reset once by hand; two finished checklists moved to archive part 13.

## SEMULITH-AC-0104 (leaf ARTIFACT-CLEANUP.47) — the recurring cleanup, run late after a pause: 3 orphan sessions and 6 approved outputs removed

Run 5 d 18 h after the last, past its due time while the session was paused. The orphan act removed 3 incremental sessions under `target/debug/incremental` (120 files, 20,286,962 B), left by builds of RED measurements; the guarded core removed the 6 approved outputs (15,781,928 B); residue 0 for both. 43 unrecorded candidates (351,125,414 B) are kept, 42 of them new since AC0103, under the same roots the commit chains leave. The scratch repositories are the same 4 keepers. `.48` is next, due 24 h after this run.

## SEMULITH-CR-0001 (leaf CAPTURE-REPLAY.1, opened) — captures that hosted CI can replay get their own tree

The structural remedy `decision_captured-evidence-stays-local.md` names: today a fresh clone, hosted CI included, verifies the outcome records and declarations, not the captures, which came from a macOS simulator and are not byte-reproducible. The tree is proposed, with a brief first: which bytes a verdict rests on, whether the reference's traces repeat across runs and platforms, whether a pinned build exists for the CI platform, and what a case costs to replay. It opens in its own unit because TASK-ACCEPTANCE judges every staged tree beside a code change.

## SEMULITH-GU-0031 (leaf GEN-UNTRACK.3 slice e2) — the 951 capture files leave tracking, and a fresh clone's gate passes

`git rm --cached` takes the captures out of the index; all 951 stay on disk, byte for byte by digest, as ignored storage. The ledger loses its three rows: 71 generated paths still tracked, in 25 rows. Git now tracks 89 files under `evidence/` (each case's declaration and outcome record, and the index), and the routes row bounds that part (95 files, 6 MiB), while the input probe keeps the local store's (1101 files, 660 MiB). On a fresh clone of the staged tree, after the regeneration step: the whole gate green, API-DOCS and PORT-WEB included (985 s), and `cargo test --all` 548 passed. The README's claim scope now says where the profile was verified. `GEN-UNTRACK.3` closes; captures CI can replay get their own tree next.

## SEMULITH-GU-0030 (leaf GEN-UNTRACK.3 slice e1) — on a clone without the captures one pin failed, and it now states both readings

Measured on a scratch clone with the 951 capture paths untracked and the regeneration step run: every check of the gate but API-DOCS and PORT-WEB (which build only the crates) passed except PROFILE-CONSISTENCY, whose self-test missed one pin in both Python modes, `1576 pass / 2 fail`. CONFIG-EFFECT's `declared-ignored` counts seven real arms, which skip without the bytes. The pin now states both readings, `10 failures` with the captures present and `3 failures … 12 skipped (absent here)` with them absent, and the probe's skip count selects one; a partial store matches neither. On the clone: `1578 pass / 0 fail`. Three unit tests hold the choice. Slice e2, the untracking itself, is next.

## SEMULITH-XTASK-0104 (leaf XTASK.23, opened) — the gate's API-DOCS rustdoc peaks near 6 GiB, twice a chain

Sampled through GU-0029's chain: two bursts of up to five `rustdoc` processes, the largest at 5.92 GiB and 5.68 GiB, one from the focused set and one from the gate; a peer's RAM guard had paused at 86% beside the previous chain's. Opened pending, brief first, after `GEN-UNTRACK.3` e; until it is bounded, a whole chain is announced to peers as heavy.

## SEMULITH-GU-0029 (leaf GEN-UNTRACK.4 slice e3) — the shard manifest leaves tracking, and GEN-UNTRACK.4 closes

Nothing read the manifest after e2; the sharder stops writing it and says it is derived (`scripts/shard_manifest.py --tree .` prints it). The command reproduced the tracked copy byte for byte before it was deleted. The ledger loses its row: 1,022 generated paths still tracked, in 28 rows. On a scratch clone with no manifest anywhere, a shard event was committed and the freeze held (431 rows), and an edit to that shard was refused. All 33 of the leaf's generated files are now untracked.

## SEMULITH-XTASK-0103 (leaf XTASK.22) — the CSR author-engine probe runs a private engine, so its own invocations no longer race

The gate's prefetch pool runs the probe's three invocations at once, and a `cargo build` with nothing to compile still replaces `target/debug/semulith`, so one invocation could find it absent: the refusal that stopped GU-0028's first chain. Each invocation now builds and copies the engine under a shared lock and runs only its copy. Three at once: 1 of 15 off their pins over 5 rounds before, 0 of 30 over 10 after; the pins and XTASK.21's named refusals hold. The closed checklists of XTASK.19 and XTASK.21 move to archive part 12.

## SEMULITH-GU-0028 (leaf GEN-UNTRACK.4 slice e2) — SHARD-FREEZE derives both manifests, and nothing reads the tracked one

`scripts/shard_manifest.py` prints the derived manifest of a revision or of the shards on disk and refuses a failed read. The driver hands HEAD's and the disk's to the unchanged partition checker; with the tracked file moved aside, the old call refused with 124 findings and this one reads `ok (430 …)`, while an edited committed shard still refuses as `MODIFIED ROW`. Arms: 14 become 11 (five retired by name, two added: a published revision's derivation equals the manifest recorded in it, and an unreadable revision refuses); each new arm fired RED by mutation. The arm total re-derives to 1791.

## SEMULITH-GU-0027 (leaf GEN-UNTRACK.4 slice e1) — the shard manifest is derived from the shards, and the history guard stops reading it

One derivation, `history_archive.live_manifest`, builds the manifest from shard bytes taken from a working tree, the index or a revision; the sharder writes through it, and here it equals the tracked file byte for byte. `history_predecessor.py`, a reader the brief's census missed, read the staged manifest; it now derives each snapshot's own, so a staged edit to a committed shard refuses as `MODIFIED ROW` against HEAD's blob. With the manifest out of the index, the old guard refused every commit (61 findings); this one accepts. Probe: 38 tests, one retired and one added; omissions lose 16/1/2/2/1.

## SEMULITH-GU-0026 (leaf GEN-UNTRACK.3, decision) — the two legacy cases retire with the next re-capture, and no outcome record is rewritten to keep them

Settled under the director's delegation: the regeneration step does not learn a transform only the two legacy cases need, since that would rewrite two written-once outcome records and let evidence move with tooling. Their 30 arms keep skipping by name on a fresh clone. They retire with `P4-SYSTEM.23` b, whose window re-declares the 42 credited cases anyway, so moving `matched_gpr_property.py`'s defaults off them costs no further credit; the skips then end at their root. `decision_legacy-cases-retire-with-the-next-recapture.md`; the obligation sits in `.23`'s leaf.

## SEMULITH-GU-0025 (leaf GEN-UNTRACK.4 slice e brief) — the shard freeze can rest on Git's blobs with its partition checker unchanged

Measured: the partition checker takes both manifests as file paths from its driver, which reads the tracked `SHARDS.sha256` and its committed copy. Design: one function derives a manifest from the shard files, or from a revision's tree; the driver passes both derivations, so a committed shard whose bytes moved still reads `MODIFIED ROW`, anchored on HEAD's immutable blobs. About ten of the driver's 45 arms judge the manifest's own form and are re-aimed or retired by name; the sharder and two archive readers derive instead of reading. Sub-slices e1 to e3.

## SEMULITH-AC-0103 (leaf ARTIFACT-CLEANUP.46) — the recurring cleanup removes 6 captured outputs; the day's build sessions are kept as unrecorded

Run at 24 h 21 min in a fresh work directory: the orphan act found no orphan directory; the strict selection approved 6 captured Cargo incremental outputs (15,781,926 B), which the guarded core removed under a fresh host census, residue 0, and kept 55 unrecorded candidates (368,749,891 B), 54 of them new since AC0102: the incremental sessions of the day's sixteen commit chains. The record is overwritten; `.47` is due 24 h on.

## SEMULITH-GU-0024 (leaf GEN-UNTRACK.4 slice d) — the knowledge map leaves tracking; the pre-commit hook regenerates it and stages nothing

`KNOWLEDGE_MAP.md` is untracked (−1; 1023 generated paths remain, 29 ledger rows). The pre-commit hook keeps regenerating it before the enforcer, so local readers and KNOWLEDGE-MAP see a current map, but no longer runs `git add` on it. Untracking changes none of the map's bytes. On a scratch clone with the slice applied, the map check refuses before `make generated`, naming it, and passes after, with the map equal to this host's.

## SEMULITH-XTASK-0102 (leaf XTASK.21) — a probe whose engine build fails says how it failed

`probe_csr_author_engine.py` printed only the build's stderr when `cargo build` failed, so a build killed by a signal refused PROFILE-CONSISTENCY's self-test with an empty reason (the first chain of `SEMULITH-GU-0023`; both arms passed on rerun). The refusal now names the signal, the exit code, or the absent binary, before any stderr; three controls drive each shape through the real `main()`, and the gate's pins hold. Maintenance: it counts as neither a feature nor an XTASK turn.

## SEMULITH-GU-0023 (leaf GEN-UNTRACK.4 slice c) — the five gate reports leave tracking, and the cross-architecture report attributes the declared reports

The four profile gate reports and BREADTH are untracked (−5; 1024 generated paths remain, 30 ledger rows). Measured first: untracked, BREADTH would have claimed that neither RISC-V unit has a gate report, since its axis 3 read reports from the tracked files only; it now reads the reports the generation step declares too. The runtime-root probe copies the new import. Here and on a scratch clone with the slice applied, all five regenerate byte-identical to the tracked versions.

## SEMULITH-GU-0022 (leaf GEN-UNTRACK.4 slice b) — the book index and the 25 materials pages leave tracking; CI writes them before the gate

The 26 generated pages are untracked (their working copies stay, ignored) and their two ledger rows go: 1029 generated paths remain tracked, owned by 32 rows. The doctrines workflow runs `case_outcome.py --regenerate` and `make generated` before `make gate`, since a fresh checkout holds none of them. On a scratch clone with the slice applied, the two steps restore all 26 pages, `git status` stays empty, every check's generator core agrees, and all seven books build.

## SEMULITH-GU-0021 (leaf GEN-UNTRACK.4 slice a3) — the materials, index and knowledge-map checks name an absent page as absent, and name the generation step

`gen_model_book.py --check` reports absent fragments apart from stale ones, and MATERIALS-BILL files them as `ABSENT`, not `DRIFT`; `gen_book_index.py --check` reports an absent index as `ABSENT`, which BOOK-INDEX reads as a defect naming `make generated` (it would have read an unknown line as unjudgeable); KNOWLEDGE-MAP names the step. Each was exercised here with its page deleted, then restored by `make generated`. The 25 materials fragments re-pin the generator's digest. Slice a closes: on a host without the generated pages, every check now refuses by name.

## SEMULITH-GU-0020 (leaf GEN-UNTRACK.4 slice a2) — GATE-REPORT judges the reports the generation step declares, so an absent one refuses instead of passing as `ok (0 …)`

`xtask/src/check_gate_report.rs` reads the declared reports from `scripts/regenerate_pages.py --reports` (profile, gate, path) instead of the `G?-REPORT.md` files present: a declared report absent here refuses, naming `make generated`, and a present report nothing declares refuses, since a fresh clone would never have it. The self-test generates each declared report from its generator and gains two presence controls. On this host the check reads `ok (5 …)` as before; with one report deleted it now refuses `ABSENT`, where it would have read `ok (4 …)`.

## SEMULITH-GU-0019 (leaf GEN-UNTRACK.4 slice a1) — `make generated` writes every generated page, and the books refuse a missing page instead of rendering it empty

`scripts/regenerate_pages.py` (`make generated`, which `make book` now runs first) runs each generated page's own generator in the order the pages read one another: the book index, the six units' materials pages, the four profile gate reports, then the cross-architecture report that reads one of them, then the knowledge map. On this host it rewrites every tracked page byte for byte. The seven `book.toml` set `create-missing = false`. On a scratch clone with the pages deleted, the main book now refuses to build, and the step restores all 32 pages identical to HEAD. Found on the way: the index generator refused to write its own absent index, so a fresh clone could never generate it; fixed.

## SEMULITH-GU-0018 (leaf GEN-UNTRACK.4 brief) — untracking the generated book and report pages exposes two silent passes; one generation step, absence-aware checks, the shard freeze on Git

Measured on a scratch clone with the 33 generated pages untracked: four checks refuse loudly, the materials check calls absence drift, and two pass silently. GATE-REPORT reads `ok (0 generated report(s) …)`, and `mdbook build` writes an empty `index.md`, since no `book.toml` sets `create-missing`. Design: `make generated` before the book and the gate, `create-missing = false`, checks that judge declared pages and name the step, the hook stops staging the knowledge map, and SHARD-FREEZE re-anchors on each shard's Git blob so the manifest can leave tracking; sub-slices a to e.

## SEMULITH-GU-0017 (leaf GEN-UNTRACK.3 slice d) — the CLI tests write the guest they run from the image the verify crate embeds, so `cargo test` reads no capture

The two `semulith-cli` tests that ran the binary on `evidence/rv64gc-svade-v2/guest.elf` now write that guest themselves, from the `svade-forms` image `semulith_verify::guests_rv64gc` embeds (equal to the ELF's payload, 510 B at `0x80000000`), as an ELF the loader reads, under Cargo's integration-test scratch directory. A fresh clone runs `cargo test` without the regeneration step. Slices a to d of `GEN-UNTRACK.3` are done; e follows `.4`.

## SEMULITH-GU-0016 (leaf GEN-UNTRACK.3 slice c6) — the method probe counts its runtime by declaration, and slice c closes with all nine probes green on a fresh clone

`probe_div_method.py` counts its runtime population by each member present or listed by the case's outcome record, since the capture's outputs it never copies are absent on a fresh clone; its real-tree arm predicts the method review's `unavailable` reading, exit 2, at a case's absent measured record where the record lists it. On a scratch clone with the captures untracked: 24 tests, 0 failures, and every RED tuple at its count, where it stopped in `setUpClass`; on this host its line and seams are unchanged. On that clone the nine probes the c brief measured now all exit 0, each naming its skips.

## SEMULITH-GU-0015 (leaf GEN-UNTRACK.3 slice c5) — the command probe builds the legacy configuration in scratch, checked against its pin, so its controls run on a fresh clone

`probe_div_command.py` copies the tools' default case, a legacy case whose `reference-config.json` no step rebuilds. Where that file is absent, the copy builds it from tracked sources (today's render without the key P4-SYSTEM.20 slice d added) and uses it only when it equals the case's pin; any other absence refuses by name. The transform moves to `prepare_div_inputs.py`, its one owner. The two arms whose subject is that case's own retained declarations and receipt skip by name. On a scratch clone with the captures untracked: 20 tests, 0 failures, 2 skipped, every RED tuple at its count, where it read 20 errors; on this host both probes' lines and seams are unchanged.

## SEMULITH-GU-0014 (leaf GEN-UNTRACK.3 slice c4) — the capture-inputs probe skips the two legacy classes by name and judges every other case on a fresh clone

`probe_div_capture_inputs.py`: a case class whose prepared input is absent here and recorded as not rebuildable offline (the two legacy cases' `reference-config.json`) skips every arm by name; an absent offline input, or one no record lists, refuses naming the step. The arms that copy every case copy the inputs present; the family-refusal arm moves to two regenerable cases, gains a control and names each refusal's own exception and reason; the census asserts every declared slot present or vouched absent. On a scratch clone with the captures untracked: 80 tests, 0 failures, 30 skipped, where it read 1 failure and 39 errors; on this host its line and seam are unchanged. Found on the way: the missing-case variant always refused through `FileNotFoundError`, which the old assertion accepted along with any other refusal.

## SEMULITH-GU-0013 (leaf GEN-UNTRACK.3 slice c3) — the dossier probe's mirror builds its own capture, so the qualification controls run where no capture exists

`probe_dossier_qualification.py`'s mirror no longer copies the legacy case's captured files: it builds a complete synthetic capture from tracked sources (the case's declaration, the frozen record's binding) and re-pins the frozen record `CR-GC-M-1`'s pins to it, as it re-pinned the policy pin since a49-1; the fixture file is untouched. Its real-tree arm skips, by name, a measured record absent here that its outcome record lists. On a scratch clone with the captures untracked: 6 tests, 0 failures, 44 skipped, and its three seams RED, where it read 6 errors; on this host its line and seams are unchanged. Recorded as an addendum to `decision_captured-evidence-stays-local.md`.

## SEMULITH-GU-0012 (leaf GEN-UNTRACK.3 slice c2b) — the status tool reads a captured case with no receipt here as `unavailable`, bound by what it declares, never `declared`

`requirement_status.py` reads a case whose receipt is absent here and whose outcome record lists it as captured: `unavailable`, bound by its planned record or, where that is absent too, by its declaration (`case.sexp`, whose binding equals the planned record's for all 44 cases), and counted as captured with no receipt here. On a scratch clone with the captures untracked the status line reads `44 case(s), 42 credited, 0 declared, 44 captured with no receipt here`, where it read `42 case(s) … 42 declared`, and the two legacy cases stay named. Its probe's real-tree arm predicts from presence; two tests and two RED seams, the gate's GREEN pin at 29 tests. This host's line is unchanged.

## SEMULITH-GU-0011 (leaf GEN-UNTRACK.3 slice c2a) — the policy and case-declaration probes predict an absent capture from its outcome record

`probe_div_policy.py`'s real-tree arm predicts a case whose results are absent here from its tracked outcome record: `unavailable`, with the five legs that read the capture unavailable, and `risk-method` too where the case declares a second method and an adversarial case, the record's words quoted and its credit unavailable here; never `satisfied`. `probe_matched_gpr_case.py` skips a legacy planned record absent here, naming it, and fails an absent one that regenerates offline. On a scratch clone with the captures untracked both probes read 0 failures (they read 43 and 1); on this host their lines and 62 RED tuples are unchanged. Found on the way: on that clone `requirement_status.py` reads 42 captured cases as `declared` and drops the two legacy cases unnamed; c2b owns it.

## SEMULITH-GU-0010 (leaf GEN-UNTRACK.3 slice c1) — the configuration-effect probe renders its stand-in trace from the prepared expectation, and names each absent effect it skips

`probe_config_effect.py`'s stand-in reference writes a trace rendered from the case's prepared baseline expectation, never a captured trace; its retained-effects arm skips an effect whose bytes are absent here and vouched for by an outcome record, naming each file, fails one no record lists, and counts the skips in its summary line. On a scratch clone with the captures untracked it reads 14 tests, 0 failures, 12 skipped (absent here), where it read 7 failures and 1 error; on this host its GREEN line and 12 RED tuples are unchanged. Found on the way: the oversized-trace arm wrote a 906 MB file each run; it now stops just past the 4 MiB bound (peak 939 MB to 37 MB).

## SEMULITH-GU-0009 (leaf GEN-UNTRACK.3 slice c brief) — on a fresh clone eight of the nine evidence probes fail, for four reasons; each arm will build its inputs or name its skip

Measured on a scratch clone with the captures untracked and regenerated: a stand-in that replays a captured trace, real-tree predictions of `satisfied`, the two legacy cases' unreproducible files used as subjects, and runtimes that copy and count a case's files. Design: build from tracked sources, skip by name where captured or legacy bytes are absent (this host's summary lines unchanged), predict `unavailable` from presence, and move a probe off a legacy case it uses only as a subject; six sub-slices.

## SEMULITH-GU-0008 (leaf GEN-UNTRACK.3 slice b3) — the GS report and the model book read a credit whose capture is absent here as credited, and say so

`gate_report.py` counts a case whose credit is `unavailable` with its sources checked as G-TRACE evidence, labelled `(unavailable here: its outcome record vouches)`; `gen_model_book.py` reads it `credited, … (unavailable here)` and takes a case with an outcome record as captured. On a scratch clone without the captures the GS verdict now reads this host's (3 open axes, G-TRACE green) and the cases page no longer reads every case `declared`; on this host both outputs are unchanged, and the 25 materials fragments re-pin the generator's digest.

## SEMULITH-GU-0007 (leaf GEN-UNTRACK.3 slice b2) — the policy review reads a vouched absent capture as `unavailable`, and never hides a failure behind it

`review_div_policy.py` reads a case whose receipt and measured record are absent, listed by its outcome record and where the finite method stopped, as `unavailable`: each leg that needs the capture quotes the record, the others are measured on the files present, a failing present part stays `pending`, and an absent offline file refuses naming `--regenerate`. On a scratch clone with the captures untracked, PROFILE-CONSISTENCY's `--every-retained` run reads 42 `unavailable`, 0 findings, rc=0; this host reads as before. The method review names a missing prepared input's path. Found on the way: two policy seams read RED through an assert, not their test (`XTASK.20` owns the 12 other probes).

## SEMULITH-GU-0006 (leaf GEN-UNTRACK.3 slice b1) — one step rebuilds what tracked sources can, and an absent capture reads `unavailable`, never `lapsed`

`case_outcome.py --regenerate` rebuilds each absent offline file through its own tool and writes it only when it equals its record. A case credit whose results are absent and vouched for by its outcome record reads `unavailable`, and credits a requirement only when its declarations were checked here; otherwise it is a finding naming the step. A simulated fresh clone: 42 drift before the step, none after; this host is unchanged.

## SEMULITH-GU-0005 (leaf GEN-UNTRACK.3 slice b brief) — on a fresh clone 42 credits lapse; an `unavailable` credit will credit only with its sources checked

Measured on a scratch clone with the captures untracked: 42 of 46 credits lapse, 42 statuses drift, the policy and method reviews exit 2, the model book and the GS report drift. Regenerating the offline cases' inputs and declarations leaves each credit missing only its results. Design: `case_outcome.py --regenerate`, a third credit disposition `unavailable`, which credits a requirement only when its declarations were checked here; sub-slices b1 to b3.

## SEMULITH-GU-0004 (leaf GEN-UNTRACK.3 slice a) — each captured case keeps a tracked outcome record, and a recorded case is never captured again

`schema/case-outcome.sexp` and `scripts/case_outcome.py`: 44 records hold each run's verdict, the re-derived effect and walk outcomes, and every one of 951 files' size, digest and measured replay (300 offline, 615 reference-binary, 36 unavailable); `--check` re-derives them at every commit through PROFILE-CONSISTENCY, and absence reads `unavailable`. The four capture tools refuse a recorded case; the input census declares the 23rd slot, so the family cap now holds 47 cases until slice e.

## SEMULITH-GU-0003 (leaf GEN-UNTRACK.3 brief) — captured evidence stays local; the record holds a concise outcome per case

Read-only census: 951 capture files, read at every commit by PROFILE-CONSISTENCY (three tools, nine probes), GATE-REPORT and MATERIALS-BILL, and by two CLI tests; the 42 case credits pin results that only a pinned macOS Sail binary produced and that do not regenerate byte for byte. Design: bytes stay in place, ignored; a tracked `outcome.sexp` per case; absent reads `unavailable`; slices a to e, `.4` before e.

## SEMULITH-GU-0002 (leaf GEN-UNTRACK.2) — `GENERATED-UNTRACKED`: a forced addition of a generated path is refused by name, at commit and in CI

The 44th project doctrine judges the index against the repository's own ignore rules: every tracked generated path falls under a repair-ledger row whose count is exactly what git decides, and the ledger never grows across its history; fourteen self-test arms; fired RED on a copy of the real index.

## SEMULITH-GU-0001 (leaf GEN-UNTRACK.1) — generated artifacts leave Git: the rule adopted, 1,055 tracked outputs declared and owned

The director's rule of 2026-11-18 adopted in `CLAUDE.md`, `COMMIT.md`, a decision and a book page; census 1,188 generated of 3,312 tracked files; 34 ignore rules declare 1,055 of them, each rule a row of the shrink-only `doctrine/generated_repair_ledger.tsv` owned by `.3` to `.8`.

## SEMULITH-AC-0102 (leaf ARTIFACT-CLEANUP.45) — the recurring cleanup

At 7 d 13 h, on a clean tree with `handoff: OK`: the orphan act removed 5 incremental directories (387,729,055 B), the guarded core the 6 approved files (15,781,925 B), residue 0; 13 unrecorded kept; scratch repositories the 4 known keepers; `.46` opened.

## SEMULITH-P4-0436 (leaf P4-SYSTEM.23 slice a) — the report holds the CSR set open, and growing it lapses 42 of the 46 credits

The manifest opens G-OBLIGATIONS, owned by `.23`, so CPU-SYSTEM reads 3 of 10 axes open; `.22`'s stale G-REGRESSION statement says what the record lacks. Measured: OB-CSR-SET is pinned in frozen contract v0 (the set needs a contract v5), every credited case pins `state.sexp`, and a dry run changing it lapses 42 of 46 credits, so `.23` is a re-capture window like version 1's.

## SEMULITH-P4-0435 (leaf P4-SYSTEM.22 slice f2) — the runner compares every trap, absorbed ones included, with Sail's

Each ACT4 experiment compares semulith's stores to the framework's `rvtest_trap_count` with Sail's, so a trap the M handler absorbs outside the signature still has to agree; under the f brief's candidate config `I-add-00` now fails by name (35 stores against 34, the `senvcfg` trap), and under the tracked config one file of each of the 11 suites agrees; the closed `.22` c to e records moved to archive part 43.

## SEMULITH-P4-0434 (leaf P4-SYSTEM.22 slice f1) — the runner and the report read privileged files, and the runner runs only the files that apply

A file's suite is its stem up to the first `-` or `_`; privileged suites live under `tests/priv/`, `${XLEN}` in MARCH resolves to the unit's XLEN, and `--all`/`--record` take each suite's applicable files from the slice-b judge (`--list` prints them): the 11 unprivileged suites list their old globs, the privileged ones the judge's 55, all of which build; `gate_report.py` reads a privileged row's suite by the same rule.

## SEMULITH-P4-0433 (leaf P4-SYSTEM.22 f brief) — the privileged boot passes three-way and hides a trap, and the CSR set is below its pinned minimum

A candidate privileged config passes three files three-way, but the engine traps the boot's `senvcfg` write where Sail does not, and the framework absorbs that outside the signature. Measuring each access found five required registers and `menvcfg.FIOM` missing from `D-CSR-SET`; new leaf `.23` owns the fix (`decision_the-csr-set-meets-its-pinned-minimum.md`), a fall-through artifact in the 2026-11-14 record is corrected, f splits into f1 to f4, and the closed `.22` records moved to archive part 42.

## SEMULITH-XTASK-0101 (leaf XTASK.13 slice n) — the capture-retention probe builds its runtime from a frozen copy

`probe_div_capture_retention.py` read 50 live files into its controls' runtimes; that data is now a frozen copy (515,872 B from 40518d3b, each file named `.frozen` so no tree-wide scanner judges it) beside the live tool, live reads 50 → 25, the rest traced to `probe_div_command.py`'s helper, the next slice.

## SEMULITH-P4-0432 (leaf P4-SYSTEM.22 slice e) — Zicntr runs three-way and agrees, under its own reference configuration

Neither reference implemented Zicntr as invoked (Sail trap loop at the first `cycle` read, spike faulting); the Zicntr suite now carries its own reference configuration, the counters case's Sail overlay (its pinned config, byte for byte) and spike `rv64gc_zicntr`, and both files pass three-way; every other suite unchanged; a workload-runner regression caught and fixed before commit.

## SEMULITH-P4-0431 (leaf P4-SYSTEM.22 slice d) — Zicsr runs three-way and agrees, on fflags

The runner's `SUITES` gains Zicsr; all 6 files pass on sail, spike and semulith with every signature agreeing, on `fflags`, the test CSR the framework picks under `F_SUPPORTED` (223 `fsflags`, 111 `frflags` in one ELF).

## SEMULITH-P4-0430 (leaf P4-SYSTEM.22 slice c) — Zcd and Zifencei run three-way and agree, with no macro of their own

The runner's `SUITES` gains Zcd (at `TEST_FLEN` 64) and Zifencei; all 5 files pass on sail, spike and semulith with every signature agreeing, under the unchanged M-mode config; the closed `.21` and `.20` h records moved to archive part 41.

## SEMULITH-P4-0429 (leaf P4-SYSTEM.22 slice b) — by header, 386 of the 530 arch-test files apply to rv64gc, 55 of them privileged

`scripts/probe_act4_applicability.py` judges each test file's own test-config header against the unit's tracked facts (profile, satp's MODE set, the reference override), refusing any name, param or line it cannot judge; rv64gc 386 of 530, rv64i 51, both rows' declarations confirmed; `--self-test` 22 arms, three mutants caught; toolbox rows for it and `fetch_act4.sh`.

## SEMULITH-LC-0058 (leaf LIVE-CONTAINMENT.5) — toolbox rows state the question and the invocation, and no count

Every row of `docs/toolbox/` lost the counts its tool prints and its port history (81,628 → 79,605 B); the family's bounds were re-derived from the measured rows (aggregate ceiling 80 → 128 KiB, health 40 → 96 KiB, per-part 16 KiB kept), with ten extra p90 rows passing under the new bounds and refused under the old.

## SEMULITH-AC-0101 (leaf ARTIFACT-CLEANUP.44) — the recurring cleanup

At 24 h, on a clean tree with `handoff: OK`: the orphan act removed 68 incremental directories (1,244,604,284 B), the guarded core the 6 approved files (15,781,929 B), residue 0; 43 unrecorded kept; scratch repositories the 4 known keepers; `.45` opened.

## SEMULITH-P4-0428 (leaf P4-SYSTEM.22 slice a) — the ACT4 clone holds exactly its declared suites, each counted, and nothing can push from it

`fetch_act4.sh` declares 26 suites with their counts at the pin (adding Zcd, Zicsr, Zicntr, Zifencei, MisalignD, MisalignF and the 11 privileged directories, and the two Misalign directories the clone held undeclared), refuses any other sparse path, and guards push with an unresolvable push URL and `pushInsteadOf` on every network prefix, proved offline on each run; `--self-test` 14 arms, three mutants caught.

## SEMULITH-P4-0427 (leaf P4-SYSTEM.22 brief) — 57 of the 179 privileged files can apply, and the privileged config boots every test in U-mode

Read-only, before the fetch: 122 of the 179 privileged arch-test files test Sv32, Sv48 or Sv57, which the profile does not have; each file's header is its contract; declaring S and U moves every test to U-mode, so the version-2 record re-runs every suite under one config; slices a to h planned.

## SEMULITH-P4-0426 (leaf P4-SYSTEM.22, decision) — a dependency clone the project's own script creates is project data

The ACT4 sparse clone under `target/refs` is a cache this project created, so its own fetch script may extend it, only at the pin, never pushing, never committing; `.22`'s fetch slice makes the no-push bound mechanical.

## SEMULITH-P4-0425 (leaf P4-SYSTEM.22, open question) — extending the ACT4 clone is the director's call

Running the four missing arch-test suites means extending the project's sparse clone under `target/refs/`, itself a git repository; the question is recorded on `.22`, and its brief measures read-only until it is ruled.

## SEMULITH-XTASK-0100 (leaf XTASK.13 slice m) — the policy review's blocked finding names the method's reason

A blocked policy measurement now carries the finite method's own reason, so PROFILE-CONSISTENCY's failure names the input whose pin refuses in one command; the probe gains a seam that restores the old line, and the driver runs it.

## SEMULITH-P4-0424 (leaf P4-SYSTEM.21 slice b) — an ACT4 row states the suites it requires, and the report holds the record to them

A gate manifest's external row now lists the campaign suites its unit requires and each exclusion with its reason, and a recorded campaign missing a required suite is no evidence. rv64gc's row requires eleven suites, so it reads that the record holds no Zcd until version 2 runs the four; rv64i's requires I, and the netboard's pin follows its dossier.

## SEMULITH-P4-0423 (leaf P4-SYSTEM.21 slice a) — an owned open item opens its axis, and the report reads version 2's window

The CPU-SYSTEM report no longer reads an axis green beside the manifest's own open item on it. The manifest opens G-REGRESSION, for the 13 unrun arch-test files, and G-RELEASE, for version 2's decision, both owned by `.22`; the report reads `incomplete`, 2 of 10 open, and version 1 stays accepted at `88a438c7`, qualified.

## SEMULITH-P4-0422 (leaf P4-SYSTEM.21 brief) — thirteen arch-test files the profile decodes are not run, and the report cannot see it

The pinned arch-test commit holds Zcd, Zicsr, Zicntr and Zifencei suites, 13 files the profile decodes, which the campaign never ran; the report judges G-REGRESSION by kinds, and an owned open item does not open its axis. Version 1's acceptance does not stand on these facts: the next slice reopens the gate for version 2, and `.22` runs the suites.

## SEMULITH-P4-0421 (leaf P4-SYSTEM.20 slice h) — rv64gc-lab-v0 version 1 is accepted, and CPU-SYSTEM reads passed again

Version 1's release decision pins the dossier's digest, and the report verifies it: 10 of 10 axes. The limits now name device regions held by a fixture and the missing interrupt sources; version 0's decision stays the record of version 0 at 194437d6, and the board's re-base onto the accepted processor is unblocked.

## SEMULITH-P4-0420 (leaf P4-SYSTEM.21 opened) — an ACT4 record is held to its own counts, not to the suites its unit requires

The slice g brief showed that a well-formed external-suite record covering one suite of seven passes every check while the gate's statement claims all seven. The re-run instruction no longer leads there, but nothing yet holds a record to the suites its unit requires; the leaf owns that, after the release decision.

## SEMULITH-P5-0021 (leaf P5-BOARD.14) — the platform generator takes a relative board directory

Run by hand with a relative board directory, the platform generator crashed with a traceback while checking the processor pin. It now resolves its directories first, as the board generator does; the relative and absolute runs write the same manifest, and the tracked one was regenerated because it names its generator's digest.

## SEMULITH-P4-0419 (leaf P4-SYSTEM.20 slice g2) — both units' recorded runs held to the version-1 engine; only the release decision stays open

The external suites, the workloads, the local portability legs and the hosted run were measured again on the version-1 engine for both units, and every one gave the result it gave before. Their evidence rows now name the new engine, so the system gate holds a single open axis: version 1's release decision, the next slice. The unit books say what the new runs showed.

## SEMULITH-P4-0418 (leaf P4-SYSTEM.20 slice g1) — the ACT4 record's re-run line runs what it holds, and the report reads an empty composition

Following the external-suite record's own re-run instruction would have measured one suite of seven for the larger unit; the record now writes the full command. The gate report tool crashed on the scalar unit's empty extension list, which its schema allows, and now reads it as none. Both fixes come with controls that fail on the old behaviour, and every tracked report is unchanged.

## SEMULITH-P4-0417 (leaf P4-SYSTEM.20, slice g brief) — the recorded runs re-measured on a clone: nothing moved but the engine's digest

Every lapsed record of both units was measured again on a throwaway copy: the external suites, the workloads, the local portability legs and the hosted run of the director's push all give the same results as before, and with the new engine's digest in their rows only the release decision stays open. Two tools need fixing first: the suite campaign's own re-run line leaves out the suites, and the report tool crashes on a gate a unit does not carry.

## SEMULITH-XTASK-0099 (leaf XTASK.19 closed) — hosted CI green again, on the pinned Rust

After the director's one push, all three hosted workflows passed on the pushed commit: the Rust checks, the doctrine gate, and the portability matrix with both native hosts agreeing and Miri. The runners built with exactly the Rust release this host uses. The leaf is closed; later pushes wait for the regular cadence.


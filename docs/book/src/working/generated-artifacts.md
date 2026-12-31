# Generated artifacts stay out of Git

Since the director's rule of 2026-11-18, this repository tracks what people write and the
programs that produce everything else. It does not track what those programs produce.
Generated code, generated pages, captures, traces, receipts, reports, logs, snapshots and
derived indexes are regenerated, never committed. No file is exempt for being small, compressed
or already tracked. The record is
`docs/decisions/decision_generated-artifacts-are-never-tracked.md`, and the work is the task tree
`GEN-UNTRACK`.

## Where the repository started

Until this rule, the project tracked many of its outputs on purpose. Its gates held each one
byte-exact to its generator, and its evidence kept every capture's bytes. The census of
2026-11-23 counted 3,312 tracked files. Of those, 1,188 are generated, 11,059,791 B in all.

| Class | Tracked files | Leaves tracking in |
| --- | --- | --- |
| Evidence cases: everything but each `case.sexp` | 924 | `GEN-UNTRACK.3` |
| Sail reference captures (`*.effect.*`, `*.walk.*`) | 27 | `GEN-UNTRACK.3` |
| Book index, unit-book materials pages, gate reports, the knowledge map, the shard manifest | 33 | `GEN-UNTRACK.4` |
| Generated Rust modules and test tables | 9 | `GEN-UNTRACK.5` |
| Board and platform outputs of `netboard-lab-v0` | 8 | `GEN-UNTRACK.6` |
| ISA fragments and retained specification excerpts | 40 | `GEN-UNTRACK.7` |
| Campaign, hosted-matrix, portability and selection records, ABI objects | 14 | `GEN-UNTRACK.8` |
| Still to be declared: 42 owned rv64gc guest expectations, 75 self-test fixtures that are generated or copy generated files, 16 history navigation stubs | 133 | `GEN-UNTRACK.8` to `.10` |

The census left 13 tracked files unclassified. `GEN-UNTRACK.10` settled them on 2026-12-07: four history descriptors,
the benchmark record, the push-approval record and seven upstream re-run captures are records, and stay tracked. The
16 navigation stubs of the two history seals are generated, and leave tracking in `.10` a and b. Slice a moved the
qualification seal's 4: `make sources` writes each from the authenticated seal (`scripts/write_history_stubs.py`), and
QUALIFICATION-PRESERVATION lets a stub leave the index while the reader still checks every stub on disk against its pin.
Slice b did the same for the P4 seal's 12, with TASK-PRESERVATION; none of the 16 stubs is tracked now.

Untracking a file does not remove the blobs older commits hold, and a push publishes them. Since `GEN-UNTRACK.11` the
pre-push boundary lists every blob the range adds at a declared-generated path (`scripts/push_range_inspect.py`, the
record in `target/push/range-generated.tsv`) and refuses the push unless the director accepts that record by its
digest. The range unpublished on 2026-12-07 carries 104 such blobs (601,767 bytes), which is the director's call. The first seven rows are already declared in
`.gitignore`: 1,055 files. Run this command to list
the tracked files that the declared rules match:

```sh
git ls-files -ci --exclude-per-directory=.gitignore
```

## Owned debt, not an exemption

A declared path that is still tracked is listed in `doctrine/generated_repair_ledger.tsv`. Each
row gives the ignore pattern exactly as `.gitignore` writes it, the number of tracked files it
decides, and the leaf that removes them:

```text
/evidence/*/*	924	GEN-UNTRACK.3
/crates/semulith-core/src/definition.rs	1	GEN-UNTRACK.5
```

The ledger only shrinks. A new row is refused, and so is a count that rises or a row that matches
nothing. Until its class is repaired, a tracked output stays in sync with its generator, because
its drift gate requires it. No new generated path lands meanwhile.

Since `.8` c (`SEMULITH-GU-0052`, 2026-12-02) the ledger is empty: no declared generated path is
tracked. It stays, empty, until the tree closes, so a class found later is untracked in the commit
that declares it.

## The check

`GENERATED-UNTRACKED` holds all of this at every commit, through the pre-commit hook, and in CI,
through `make gate`. It judges the index, which is what a commit records. It asks git which index
entries the repository's own ignore files ignore, and which rule decided each. Then every such entry
must fall under a ledger row whose count is exactly what git decides by that rule. It never reads a
host's global excludes or `.git/info/exclude`, so it judges the same on every machine.

```sh
bash scripts/check_generated_untracked.sh
```

```text
GENERATED-UNTRACKED: ok (1055 generated path(s) still tracked, each owned by one of 34 ledger row(s); the ledger never grew across 1 version(s))
```

A forced addition is refused by name. This is the check on a copy of the real index, with one
capture forced into an evidence case and one file forced from `target/`:

```text
GENERATED-UNTRACKED: a generated path is tracked, or the repair ledger does not tell the truth.
  ABOVE LEDGER: `/evidence/*/*` decides 925 tracked path(s) and the ledger owns 924; a generated path was added: evidence/rv64gc-svade-v2/extra.trace
  UNLEDGERED: target/gu0002-probe/out.bin is generated (.gitignore:2 `/target`) and tracked, and no ledger row owns it
```

A repair that untracks a file but forgets to lower its row is refused too, with the number to
write (`STALE COUNT: … lower the row to 923`). So is a row that no longer matches anything, and a
row no rule of `.gitignore` writes. A ledger version that adds a row or raises a count over its
predecessor is also refused, whether staged or anywhere in the ledger's committed history. The
check's limit: it sees only declared destinations. A generated class nobody has declared stays
invisible until its leaf declares it (`GEN-UNTRACK.8` to `.10`).

## The outcome records

Each captured case now holds a tracked concise outcome, `evidence/<case>/outcome.sexp`
(`schema/case-outcome.sexp`). It is what the repository keeps once the capture's bytes stop being
tracked. All 44 cases have one, written on 2026-11-23 (`GEN-UNTRACK.3` slice a). A record holds:

- the receipt's own words: the capture's disposition, that it was complete, the comparison's
  disposition, and the qualification it did not grant;
- each run's process exit and verdict;
- where the case has one, the configuration effect re-derived from its trace (verdict and first
  differing step) and the page-table comparison (whether it held, and why);
- for each class of file, the command that produced it and what a replay needs;
- for each file, its path, size, digest, and its replay.

This is an excerpt of `evidence/rv64gc-sv39-v2/outcome.sexp`, with the digests shortened here:

```text
(outcome (case_id "rv64gc-sv39-v2") (profile_id "rv64gc-lab-v0") (written "2026-11-23") (declaration_commit "8a50b9c566be47bd697e1969fa53ebf76d2d981b")
  (capture (disposition "pending") (complete yes) (comparison "satisfied") (qualification no))
  (run (kind baseline) (exit 0) (verdict "AGREE"))
  (run (kind repeat) (exit 0) (verdict "AGREE"))
  (run (kind control) (exit 0) (verdict "DIVERGE"))
  (config_effect (verdict "DIVERGE") (first_step 17) (detail "step 17 (csrrs x5, satp, x0): Sail {'x5': 10376293541462147075}, expectations {'x5': 0}"))
  (class (name prepared) (command "python3 -B scripts/prepare_div_inputs.py --case rv64gc-sv39-v2 --write"))
  (class (name observed) (command "python3 -B scripts/capture_guarded.py --case rv64gc-sv39-v2 --declaration-commit 8a50b9c5…") (needs "profiles/rv64gc-lab-v0/references.sexp"))
  (file (class prepared) (path "evidence/rv64gc-sv39-v2/guest.elf") (byte_size 4848) (sha256 "ee1ee892…") (replay offline))
  (file (class observed) (path "evidence/rv64gc-sv39-v2/baseline.trace") (byte_size 11144) (sha256 "cc0651f7…") (replay reference-binary))
  …)
```

A file's replay was measured when its record was written, not assumed:

| Replay | Meaning | Files |
| --- | --- | --- |
| `offline` | its class's command reproduced it byte for byte from tracked sources | 42 cases' 7 prepared inputs and declarations, and 3 prepared inputs in each legacy case |
| `reference-binary` | its class's command needs the pinned Sail binary, so it was not run | 42 cases' observations and results, and every effect and walk capture |
| `unavailable` | its command does not reproduce it, or refuses | the two legacy cases' (`rv64gc-signed-div-truncation-v2`, `rv64gc-m-forms-v3`) `reference-config.json`, declarations, observations and results |

The two legacy cases left the tree at `P4-SYSTEM.23` c (2026-12-08), and with them every `unavailable` row: their
records read back from history ([cases retired from the tree](../../../models/rv64gc-lab-v0/book/retired-cases.html)).

The check re-derives every record at every commit (PROFILE-CONSISTENCY runs it through
`scripts/probe_case_outcome.py`). Where a file's bytes are present, its size and digest must match,
and the record's verdicts must re-derive from the receipt and the traces. Where they are absent, the
file reads `unavailable`. That is never a finding:

```sh
python3 -B scripts/case_outcome.py --check
```

```text
CASE-OUTCOME: 44 record(s): 951 file(s) current, 0 unavailable; 0 declared case(s) not captured; 0 finding(s)
```

The same records, checked in a copy that holds only the case declarations and the records, as a
fresh clone will once slice e untracks the bytes:

```text
CASE-OUTCOME: 44 record(s): 0 file(s) current, 951 unavailable; 0 declared case(s) not captured; 0 finding(s)
```

A capture with no record is a finding. So are a file the record does not list, a byte that differs,
a symlink, and a verdict that no longer re-derives.

A record also marks its case as captured. `retain_div_capture.py`, `capture_guarded.py`,
`measure_config_effect.py` and `measure_walk_trace.py` refuse a case that holds one, whether or not
its bytes are present. So "never rerun a capture" still holds on a fresh clone:

```text
$ python3 -B scripts/retain_div_capture.py --case rv64gc-sv39-v2 --declaration-commit 8a50b9c5… --preflight-only
{"disposition": "refused", "case_id": "rv64gc-sv39-v2", "reason": "the case holds an outcome record: it was captured, and a capture is never rerun"}
```

A record therefore closes its case, so it is written last. Once the case's run, configuration
effect and page-table comparison are on disk, `python3 -B scripts/case_outcome.py --write --case
<id>` writes the record once, in the same unit. The 23rd file per case means the evidence family's
cap of 1101 files now holds 47 cases, not 50. Since slice e2 that cap bounds the local store, and the
part Git tracks has its own, smaller bound (below).

## A clone without the captured bytes

On a clone without the captured bytes, one step rebuilds everything that can be rebuilt offline.
For each recorded case, every absent file whose record says `offline` (the prepared inputs and
declarations) is regenerated by its own tool. It must equal its record before it is written, and a
present file is never touched:

```sh
python3 -B scripts/case_outcome.py --regenerate
```

```text
STALE rv64gc-m-forms-v8: evidence/rv64gc-m-forms-v8/planned-experiment.sexp: the regenerated bytes differ from the
  record; nothing of its class was written, nor of a class after it; no credit names the case, so it is stale here, not refused
CASE-OUTCOME: regenerated 298 file(s) in 43 of 43 recorded case(s), every one equal to its record; 0 file(s) in 0 of 0
  declared case(s), every prepared input equal to its declaration's pin; 1 class(es) stale in uncredited case(s)
```

That is `P4-SYSTEM.23` d's tree with every captured byte removed; each of the 298 files equals this
host's. Two rules came with that slice:

- **A declared case regenerates from its pins.** A case declared and not yet captured has no record.
  The step rebuilds its four prepared inputs, each held to the size and digest its declaration pins,
  then its three declarations, which its capture derives again and refuses if they differ. Before,
  a clone made between a declaration and its capture held none of the case's inputs: on a scratch
  clone of slice c's tree (42 declared) the step rebuilt nothing and the input probe read 68 errors;
  now it rebuilds 294 files, each equal to this host's, and the probe passes.
- **A stale case is named, not fatal.** A window that moves what every case pins (the CSR set's
  state table at `P4-SYSTEM.23` b1) leaves each recorded case's declarations rebuilding to other
  bytes. The step still writes none of them, and it still refuses when a credit names the case. When
  none does, it names the case `STALE` and goes on with the rest: until then the first such case
  stopped the whole step (at b1's commit, after 4 of some 300 files). A host holding the bytes reads
  the same case invalidated, not failed. On such a clone the policy review's `--every-retained`, the
  method probe and the case probe still refuse the stale case by name, until it leaves the tree at
  `P4-SYSTEM.23` e; reading it there as invalidated too is `GEN-UNTRACK.13`'s.

The observations and results cannot be rebuilt that way. A credit whose measured record and receipt
are absent reads `unavailable`, never `current` and never `lapsed`, when the case's outcome record
lists both with the credit's own digests and says the capture was complete. Its sources are checked
on this host through the regenerated declarations, so a moved source still lapses it. An
`unavailable` credit counts toward a requirement's status only when that check ran. If the
declarations are absent too, it counts for nothing and is a finding that names the step above.
These are the measurements on a scratch clone with the captures untracked (`GEN-UNTRACK.3` b1):

```text
before:  CREDIT-RECORDS: rv64gc-lab-v0: 46 credit(s), 4 current, 42 unavailable here, 0 lapsed; …
         REQUIREMENT-STATUS: drift or finding (… 42 drift, 42 finding(s); …)
           finding rv64gc-lab-v0: credit CR-GC-M-6 is unavailable here and credits nothing: its declarations
           are absent, so its sources were not checked here: python3 -B scripts/case_outcome.py --regenerate rebuilds them
after:   REQUIREMENT-STATUS: ok (rv64gc-lab-v0: 48 requirements derived 46 implemented, 2 not-applicable; …
         4 of 46 credit record(s) current, 42 unavailable here; 0 drift, 0 finding(s); …)
```

On a host that holds the bytes, nothing changes: every credit still reads `current`.

The policy review reads such a case the same way (`GEN-UNTRACK.3` b2). PROFILE-CONSISTENCY runs
`python3 -B scripts/review_div_policy.py --every-retained` at every commit. Take a case whose receipt
and measured record are both absent and both listed by its outcome record, and whose finite method
stopped at that absent measured record. The review measures every leg the present files decide: the
sources, the boundary rows, the feature disposition, the form coverage, the statement trace, and the
declared parts of the other legs. Each leg that needs the capture reads `unavailable` and quotes the
record. A leg that fails on the files present stays `pending`, so an absent capture never hides a
failure. The same holds for a retained configuration effect or page-table comparison: it reads
`unavailable` only when its record says it held, and a recorded failure stays `pending`. These are
the measurements on the scratch clone after the regeneration step:

```text
rv64gc-m-forms-v8: DIV-POLICY: unavailable — 6 of 11 legs satisfied; unavailable here
  matched-reference-comparison, repeated-execution, discriminating-control, record-linkage, currentness;
  its capture is absent here and evidence/rv64gc-m-forms-v8/outcome.sexp (written 2026-11-23) reads
  baseline AGREE, repeat AGREE, control DIVERGE; a replay needs profiles/rv64gc-lab-v0/references.sexp;
  credit CR-GC-M-6 unavailable here
```

All 42 reviewed cases read `unavailable` there, with no finding, and the run exits 0. On this host
all 42 still read `satisfied`. Some states still refuse the review (exit 2), each with its cause
named:

| State | What the review says |
| --- | --- |
| a file the record rebuilds offline is absent | `… 1 file(s) its outcome record rebuilds offline are absent here, first evidence/rv64gc-fence-v2/planned-experiment.sexp: python3 -B scripts/case_outcome.py --regenerate rebuilds them` |
| the receipt or measured record is absent and no outcome record lists it | `… are absent here, and no outcome record vouches for them` |
| one of the two is present and the other absent | `… a partial capture: …` |
| the record lists another measured record than the method's reviewed one | `… another digest or size than the finite method's reviewed capture` |

The finite method review itself (`scripts/review_div_method.py`) stays a review of bytes and never
reads the outcome record, so its reviewed set of modules does not grow. It names the absent file and
exits 2:

```text
unavailable | evidence/rv64gc-m-forms-v8/measured-experiment.sexp: file cannot be read: No such file or directory
unavailable | CaptureUnavailable: capture input unavailable: evidence/rv64gc-fence-v2/guest.elf: file cannot be read: …
```

The second line is a clone that has not run the regeneration step. Before b2 it read only
`CaptureUnavailable`.

The gate report and the model book read such a credit the same way (`GEN-UNTRACK.3` b3). A credit
whose capture is absent here counts as G-TRACE evidence in the GS report only when its sources were
checked here, and its row says so. The model book's retained-cases page reads it as credited and
unavailable here, and it takes a case with an outcome record as captured, bytes or not. On the scratch
clone, before b3 the GS report opened G-TRACE with 42 rows of "no current credit names the case", and
the cases page read all 44 cases `declared`. After b3:

```text
GS:    **Verdict: `incomplete`.** Open axes (3 of 10): `G-OBLIGATIONS`, `G-REGRESSION`, `G-RELEASE`.
       | `G-TRACE` | `experiment` | experiment `rv64gc-m-forms-v8` (unavailable here: its outcome record vouches) | yes |
cases: | `rv64gc-m-forms-v8` | `REQ-GC-M` | `m-forms.s` | 33 | 25 | the override | credited, `CR-GC-M-6` (unavailable here) |
       | `rv64gc-m-forms-v3` | `REQ-GC-M` | `m-forms.s` | 33 | 25 | the override | history: `rv64gc-m-forms-v8` holds the credit |
```

That verdict is the one this host reads. On this host every byte of both outputs is unchanged. The
two outputs now differ between a host with the bytes and one without, so `GEN-UNTRACK.4` stops
tracking the generated pages before slice e. The GS report's digest of the profile's tracked sources
also moves, once, when slice e stops tracking the 27 reference captures.

The probes come next (`GEN-UNTRACK.3` c). A probe builds what it can from tracked sources and the
regenerated inputs. An arm whose subject is a capture runs where the capture is present; where it is
absent here and vouched for by its case's outcome record, the arm is skipped and names each absent
file. An absent capture that no record vouches for fails. The summary line counts the skips, so this
host's line is unchanged and a fresh clone's says how much it could not check. A skip is never a
pass.

The configuration-effect probe is the first (c1). Its stand-in reference used to replay the case's
captured trace. It now renders that trace from the case's prepared expectation: one row per step,
then the step's declared writes. Against the case's two expectations the rendered trace compares
exactly as the capture did, agreeing with the baseline and differing from the control at step 130.
On the scratch clone:

```text
before: CONFIG-EFFECT: 14 tests / 7 failures / 1 errors; synthetic configuration-effect controls, no capture credit
after:  CONFIG-EFFECT: 14 tests / 0 failures / 0 errors; synthetic configuration-effect controls, no capture credit; 12 skipped (absent here)
skip:   profiles/rv64gc-lab-v0/reference/rv64gc-csr-set-v4.effect.sexp absent here (recorded replay: reference-binary); …
```

A clone that has not run the regeneration step gets an error, not a skip, because the prepared inputs
regenerate offline:

```text
FileNotFoundError: evidence/rv64gc-csr-set-v4/guest.elf is absent: `python3 -B scripts/case_outcome.py --regenerate` rebuilds the prepared inputs
```

One of the gate's pins for this probe counts arms that read real captures (`declared-ignored`: 10
failures here, 3 on the clone). It is the only such pin. A scratch clone with every capture untracked
ran each check of the gate, and this pin, in both Python modes, was all that failed (slice e1,
`1576 pass / 2 fail`). So the pin now states both readings, and the probe's own skip count selects
which one applies:

```text
captures present: CONFIG-EFFECT: 14 tests / 10 failures / 0 errors; synthetic configuration-effect controls, no capture credit
captures absent:  CONFIG-EFFECT: 14 tests / 3 failures / 0 errors; synthetic configuration-effect controls, no capture credit; 12 skipped (absent here)
```

Each reading is exact about its state. A store that holds some effect captures and not others skips
fewer than twelve, so it matches neither reading, and the gate refuses it.

A probe that predicts what the policy review reads now predicts it from what is present (c2a). Where
a case's results are absent here, the prediction comes from the case's tracked outcome record, never
from the review it checks. The case reads `unavailable`. The five legs that read the capture are
unavailable, and so is `risk-method` for the 17 cases that declare a second method and an adversarial
case, because executing that case is the capture's job. The record's verdicts are quoted, and the
credit reads "unavailable here". A capture that is absent is never predicted `satisfied`. On the
scratch clone:

```text
before: DIV-POLICY-PROBE: 86 tests / 43 failures / 0 errors; measurement only, no qualification credit
after:  DIV-POLICY-PROBE: 86 tests / 0 failures / 0 errors; measurement only, no qualification credit
        MATCHED-GPR-CASE: 11 tests / 0 failures / 0 errors; declarations as data, no capture; 2 skipped (absent here)
```

The two skips are the legacy cases' planned records, which cannot be rebuilt offline. A planned
record that can be rebuilt fails if it is absent, and names the regeneration step.

The same clone showed a fault in the requirement-status tool, fixed in c2b. It counted the 42
captured cases whose receipts are absent as `declared`, that is, awaiting capture. It also dropped the
two legacy cases, whose planned records cannot be rebuilt, from its count without naming them. A case
whose outcome record lists its receipt was captured, so it now reads `unavailable` when the receipt
is absent. It binds through its planned record, or, where that is absent too, through its declaration
(`case.sexp`), which names the same requirement and obligations for all 44 cases. On the clone:

```text
before: 42 case(s), 42 credited, 42 declared, 4 of 46 credit record(s) current, 42 unavailable here
after:  44 case(s), 42 credited, 0 declared, 44 captured with no receipt here, 4 of 46 credit record(s) current, 42 unavailable here
        REQ-GC-M uncredited: rv64gc-m-forms-v3:unavailable, rv64gc-signed-div-truncation-v2:unavailable
```

This host's line is unchanged.

The dossier-qualification probe judged a mirror built from the legacy case's captured files, credited
by a frozen copy of a retired credit record that pins those files by digest (c3). No fresh clone holds
those bytes, so all six of its tests errored there. The mirror now builds its own capture from tracked
sources: the case's declaration gives the program and step count, and the frozen record gives the
requirement and obligations. It re-pins the frozen record's pins to that capture, as it already did
for the policy pin. The fixture file itself is untouched. On the scratch clone the probe reads `6
tests / 0 failures / 0 errors; … 44 skipped (absent here)`, and its three mutation controls still
fail as they must. The qualification mechanism is now tested on a host with no capture at all. The
44 skips are the real measured records its real-tree arm judges wherever they are present.

The capture-inputs probe judges each case's four prepared inputs (c4). On a fresh clone one file is
missing for good: the two legacy cases' `reference-config.json`, which today's tools cannot rebuild
(its recorded replay is `unavailable`). The two classes whose subject is a legacy case now skip each
arm and name that file. A prepared input that can be rebuilt offline and is missing is an error naming
the regeneration step. Arms that only used the legacy file as a sample now copy what is present, or
use a case that can be rebuilt. On the scratch clone the probe reads `80 tests / 0 failures / 0
errors; … 30 skipped (absent here)`, where it read 1 failure and 39 errors. Those two legacy cases are history:
no credit names them, and they stay only because the tools name them as defaults. They leave the tree
with the next re-capture window, `P4-SYSTEM.23` b, which re-declares the credited cases anyway. Their
skips end then. No outcome record is rewritten to keep them
(`decision_legacy-cases-retire-with-the-next-recapture.md`).

The capture-command probe copies the tools' default case, which is one of the two legacy cases (c5).
All 20 of its tests errored on the clone, because the copy needs that case's configuration file. The
probe now builds that one file in its scratch copy from tracked sources: today's rendering of the
configuration, minus the one key a later slice added. It uses the file only if the result matches the
case's recorded digest exactly (7,609 bytes). Any other missing input still stops the probe and names
what is missing. On the scratch clone it reads `20 tests / 0 failures / 0 errors; … 2 skipped (absent
here)`. The two skips are the arms that judge the legacy case's own retained records. Every one of its
mutation controls still fails as it must, so the command's checks run on a host with no capture.

The finite-method probe counted the files of its case's directory, and stopped before running any test
on the clone (c6). It now counts each file that is present, or absent and listed by the case's
outcome record. It never needed the capture's own bytes: its deep tests already ran on a synthetic
capture built in scratch. Its real-tree test now expects the method review's answer for a missing
capture: `unavailable`, exit 2, naming the missing measured record. That closes slice c. On a scratch
clone with every capture absent, all nine probes it covers pass, each naming what it could not check:

```text
CONFIG-EFFECT:      14 tests / 0 failures / 0 errors; … 12 skipped (absent here)
WALK-TRACE:         16 tests / 0 failures / 0 errors
DIV-CAPTURE-INPUTS: 80 tests / 0 failures / 0 errors; … 30 skipped (absent here)
DIV-METHOD:         24 tests / 0 failures / 0 errors
DIV-COMMAND:        20 tests / 0 failures / 0 errors; … 2 skipped (absent here)
DIV-POLICY-PROBE:   86 tests / 0 failures / 0 errors
DOSSIER-QUALIFICATION-PROBE: 6 tests / 0 failures / 0 errors; … 44 skipped (absent here)
MATCHED-GPR-CASE:   11 tests / 0 failures / 0 errors; … 2 skipped (absent here)
REQUIREMENT-STATUS-PROBE: 29 tests / 0 failures / 0 errors
```

Two command-line tests ran the binary on a guest taken from a case's evidence folder (slice d). The verify
crate already embeds the same program, byte for byte, so the tests now write it as an ELF file in Cargo's
scratch directory and run that. `cargo test` on a fresh clone no longer needs the regeneration step.

The generated book and report pages come next (`GEN-UNTRACK.4`). The brief measured a scratch clone with
those 33 pages removed. Most checks refuse loudly, but two pass silently. The gate-report check reads
`ok (0 generated report(s) in sync with their inputs)`, because it judges only the reports it finds.
And `mdbook build` succeeds while writing an empty index page, because mdBook creates any page its
summary lists but cannot find. The plan:

- One generation step, `make generated`, writes every generated page before the book or the gate reads it.
- Each book sets `create-missing = false`, so a missing page fails the build.
- Checks judge the pages they expect, not the pages they find, and name the generation step when one is missing.
- The changelog's shard freeze is anchored on each shard's own Git history, so its digest manifest can leave tracking.

The generation step exists now (a1):

```text
make generated     # python3 -B scripts/regenerate_pages.py; `make book` runs it first
python3 -B scripts/regenerate_pages.py --list    # each page and the command that writes it
```

It runs 13 generators in order. The cross-architecture report reads one of the profile reports, so
it comes after them. On this host it rewrites every tracked page byte for byte. Every book now sets
`create-missing = false`. On a scratch clone with the pages deleted, the project book refuses to build
(`failed to read chapter index.md`) instead of showing an empty index, and the step restores all 32
pages, identical to the tracked ones. On the way, the index generator turned out to refuse to write
its own index when the file was absent, so a fresh clone could never have produced it. It now accepts
its own chapter being absent.

The gate-report check now judges the reports the generation step declares, not the ones it happens to
find (a2). The step lists them:

```text
$ python3 -B scripts/regenerate_pages.py --reports
rv64i-lab-v0   G0       profiles/rv64i-lab-v0/G0-REPORT.md
…
-              BREADTH  docs/BREADTH-REPORT.md
```

A declared report that is missing refuses the check, and names `make generated`. A report that no
generator writes refuses too, because a fresh clone would never have it. With one report deleted, the
check used to read `ok (4 …)`; now it reads:

```text
GATE-REPORT: ABSENT profiles/rv64gc-lab-v0/GS-REPORT.md: a declared report not written here — `make generated` writes it
```

The other three checks now say "absent" when a page is missing, rather than "drift", and name the
step that writes it (a3). Deleting each page in turn here gives:

```text
BOOK-INDEX: FAIL — docs/book/src/index.md is absent here. `make generated` writes it.
  ABSENT rv64gc-lab-v0: gen_model_book: ABSENT — reference-models.md not written here; `make generated` writes them.
KNOWLEDGE-MAP: generated/KNOWLEDGE_MAP.md is missing — `make generated` writes it
```

On a host without the generated pages, every check now refuses by name, and none passes silently.

The book index and the 25 materials pages are no longer tracked (b). Their copies on a working host
stay, ignored, and `make generated` writes them anywhere else. Hosted CI checks out a fresh tree, so
its doctrines workflow now runs the two steps before the gate:

```text
python3 -B scripts/case_outcome.py --regenerate
make generated
```

On a scratch clone with the slice applied, those two steps restored all 26 pages, Git saw no change,
and all seven books built. 1,029 generated paths are still tracked, down from 1,055.

The five gate reports are no longer tracked either (c). Untracking them showed one more silent fault.
The cross-architecture report credits each unit with its gate reports, and it found them by asking
Git which files are tracked. With the reports untracked, it would have printed "registered dossier;
no unit gate report" for both RISC-V units, which is false. It now also reads the reports the
generation step declares. All five regenerate byte-identical to their last tracked versions.

The knowledge map is no longer tracked either (d). The pre-commit hook still regenerates it before
the checks run, so the map on a working host stays current, but it no longer stages it.

The last generated page of this leaf is the changelog's shard manifest, a list of each shard's digest.
It is also the freeze proof: the shard check compares it with its committed copy, so editing a frozen
shard is refused. Git already holds every committed shard's exact bytes, so the plan (e brief) derives
both lists, one from the shards on disk and one from the last commit's tree, and hands them to the
unchanged checker. Editing a frozen shard is still refused, and the list stops being a tracked file.

The first step derives the list instead of reading it (e1). One function builds it from shard bytes,
whether they come from the working tree, the staged index or a past commit. The sharder writes the
file through it, and on this host its output equals the tracked file byte for byte. The check that
guards older history entries at every commit used to read the list from the commit and from the
index. It now derives both, so a staged edit to a committed shard is still refused, now as a changed
row measured against the last commit's copy of that shard:

```text
HISTORY-PREDECESSOR: changed — staged partition: MODIFIED ROW docs/changelog/shard-0427.md: …
```

The measurement behind it: with the list removed from the index, the old check would have refused
every later commit with 61 findings, one per shard. The new one accepts.

The shard check itself now derives both lists too (e2). A small command prints either one:

```text
python3 scripts/shard_manifest.py --revision HEAD    # from the last commit's shard blobs
python3 scripts/shard_manifest.py --tree .           # from the shards on disk
```

If it cannot read what it was asked for, it refuses rather than print an empty list, because an empty
list of committed shards would let any edit through. The check's own tests guard that too: one
derives the list of the last published commit and compares it with the copy recorded in that commit.
With the tracked list deleted from disk, the previous check refused with 124 findings. The new one
reads `SHARD-FREEZE: ok (430 shard row(s) frozen, …)`, and an edited committed shard is still refused:

```text
SHARD-FREEZE: the sharded history is thawed, incomplete, or rewritten.
  MODIFIED ROW docs/changelog/shard-0427.md: the manifest row changed after being committed — …
```

The list is no longer tracked, and nothing writes it (e3). The sharder used to rewrite it at every
shard event. Now it says where the list comes from instead:

```text
$ python3 scripts/shard_history.py --head DEV_NOTES.md --max-bytes 30000
…
manifest: derived, not written (63 shard row(s); scripts/shard_manifest.py --tree . prints it)
```

The command that prints the list reproduced the last tracked copy exactly before that copy was
deleted. On a scratch clone with no list anywhere, a shard event was cut and committed, and the shard
check passed. Editing that new shard afterwards was refused as a changed row. That closes
`GEN-UNTRACK.4`: all 33 of its generated files are untracked, and each is either written by
`make generated` or derived by the gate.

### The captures leave tracking

Slice e2 removed the 951 capture files from the index. It ran `git rm --cached` on each path, so every
file stayed where it was, ignored, on this volume. A digest of each file before and after showed all
951 byte-identical. Under `evidence/`, Git now tracks each case's declaration and outcome record, and
this index: 89 files, 1,068,047 bytes.

```text
$ git ls-files evidence | wc -l
89
$ git check-ignore -v evidence/rv64gc-sv39-v2/baseline.trace
.gitignore:51:/evidence/*/*	evidence/rv64gc-sv39-v2/baseline.trace
GENERATED-UNTRACKED: ok (71 generated path(s) still tracked, each owned by one of 25 ledger row(s); …)
```

The evidence family now has two bounds, because it is two populations:

| Population | Where | Bound | Enforced by |
| --- | --- | --- | --- |
| tracked: `case.sexp`, `outcome.sexp`, the index | Git | 95 files, 6 MiB, 64 KiB a member | the routes registry |
| local store: all 23 slots of each case | the capturing host's disk | 1101 files, 660 MiB, 4 MiB a member | the input probe |

Both hold 47 cases. The next window that adds cases re-derives both.

The captures still cannot be replayed on another host. Their observations came from live runs of a
pinned macOS simulator, and they are not byte-reproducible. Making them replayable is the structural
fix the decision names, and it gets its own tree, `CAPTURE-REPLAY`, which starts with a brief.

## The crates' generated sources

Nine files the crates compile or read are generated: the decode and state modules of both profiles, their guest
corpora, the floating-point vectors and fixtures, and the M-extension vectors. Five Python generators write them, in
eight invocations, from tracked inputs only. The brief (`GEN-UNTRACK.5`) measured each one byte-identical to the
tracked file under Python 3.11, 3.12 and 3.14, and all eight take about 1.2 s together. Thirteen files and nine
evidence pins name these paths; `gate.sexp`, for example, pins `guests_rv64gc.rs` by path and digest. So the files stay
where they are, and one step writes them before the build:

```text
make sources       # python3 -B scripts/regenerate_sources.py
python3 -B scripts/regenerate_sources.py --list    # each file and the command that writes it
```

```text
$ make sources
REGENERATE-SOURCES: 10 generator invocation(s) run; 0 file(s) written, 17 already current
```

The step's ten invocations and seventeen files include each board's outputs, described in the next section.

Every generator writes into scratch first. If any of them fails, no file changes. A file is replaced only when its
bytes differ, so a run that changes nothing leaves every modification time alone, and cargo recompiles nothing. A
checkout that lacks one of the files fails at the crate's build script with the step's name. Without the script,
rustc's own hint would be to create the file by hand:

```text
error: failed to run custom build command for `semulith-core v0.1.0 (…)`
  semulith-core: 1 generated source(s) missing: src/state_rv64gc.rs.
  Write them from the repository root with `make sources` (python3 -B scripts/regenerate_sources.py); never by hand.
```

The step needs `python3` and `rustfmt`: the Arm definition is formatted as it is written. Rust comes with `rustfmt` here, since
`rust-toolchain.toml` names it.

Hosted CI runs `make sources` before every job that compiles the crates. Since slice e2 the nine files are no longer
tracked. Every target that compiles or judges the crates (`make check`, `clippy`, `test`, `gate`, `bench` and
`generated`) runs the step first, and so does the commit chain's focused set, before rustfmt, clippy and the tests. A
bare `cargo` command does not regenerate anything. After editing a profile's encoding, state or guests, run
`make sources` (or any of those targets) before `cargo test`. The generator doctrines still compare each file with its
generator at every commit and refuse a stale one.

The gate records name two of these files by path and digest. `gate.sexp` covers `guests.rs` and `guests_rv64gc.rs`
in its regression and portability rows. The report generator counts a generated source as held when it is on disk,
like a tracked file; untracked and not counted, those rows would read as moved, and three green axes would turn open.

## The boards' outputs

`P5-BOARD.5` added two: `map.rs`, the same map as Rust constants (2026-12-23), and `probes.rs`, the board's firmware probes
(2026-12-24), for a board that has any. Since `GEN-UNTRACK.14` b (2026-12-23) all these files are written to `generated/profiles/<board>/`. The listing below shows the
places they had before. Four of them carry the names every other unit authors by hand, such as `requirements.sexp`, so a check
that walks `profiles/*/` would have passed without seeing the board. `scripts/unit_documents.py` knows both places, each check
asks it or looks in both, and a file that is in both places is refused by name.

A board's definition, `profiles/<board>/board.sexp`, generates eight files. `gen_board.py` writes the composition
manifest, the four composed catalogues (requirements, obligations, sources, encoding), the hardware description and the
map. `gen_platform.py` writes the platform capability export. The brief (`GEN-UNTRACK.6`) measured all eight
byte-identical to the tracked files under Python 3.11, 3.12 and 3.14, about 0.1 s per generator. An xtask test reads
two of them and the board's unit book includes two, so `make sources` writes them too, after the crates' nine:

```text
$ python3 -B scripts/regenerate_sources.py --list | grep netboard
profiles/netboard-lab-v0/composition.sexp	python3 -B scripts/gen_board.py --board-dir profiles/netboard-lab-v0
profiles/netboard-lab-v0/requirements.sexp	python3 -B scripts/gen_board.py --board-dir profiles/netboard-lab-v0
…
profiles/netboard-lab-v0/map.md	python3 -B scripts/gen_board.py --board-dir profiles/netboard-lab-v0
profiles/netboard-lab-v0/platform.sexp	python3 -B scripts/gen_platform.py --board-dir profiles/netboard-lab-v0
```

The step runs in two stages, because the platform export reads one of the board's outputs, the composed obligations.
The first stage writes the crates' files and each board's eight artifacts, whole or not at all. The second writes each
platform export. If the second fails, the first stays written and the step names what is missing. The likeliest cause
is a stale processor pin. The board pins its processor's dossier by digest, so an edit under `profiles/rv64i-lab-v0`
stops the step until the board is re-pinned:

```text
REGENERATE-SOURCES: python3 -B scripts/gen_platform.py --board-dir profiles/netboard-lab-v0 failed (exit 2):
REFUSED: dossier-sha256 pin is STALE: board.sexp pins b7803c7b…, the live dossier derives 99790baf… — re-pin deliberately (…)
REGENERATE-SOURCES: the first stage is installed (1 file(s) written); profiles/netboard-lab-v0/platform.sexp is not current, and PLATFORM-GEN will name it
```

Until this step, the commit's gate was the first to refuse a stale pin. Now `make sources` refuses it first, and with it
`make check` and `make test`. Since 2026-10-30 a commit moved the processor's digest 4 times in 203, and each of those
commits re-pinned the board.

The composer also checks what it writes. An untracked board directory is invisible to the doctrines that read their
documents from Git's index, and two of the composed catalogues, `sources.sexp` and `encoding.sexp`, had no other schema
check. So `compose_units.compose_resolved` holds each composed catalogue to its same-named schema and refuses one by
name. BOARD-GEN's controls include that refusal:

```text
REFUSED: the composed requirements.sexp is refused by schema/requirements.sexp — 1 finding(s), first: requirements.sexp: construct "requirement": field "obligation_ids" appears 0 time(s), min is 1 — an empty list is not a citation
```

Since slice e2 the eight files are untracked. Six doctrines that read their documents from Git's index now count fewer,
as the brief predicted (CITATION-QUOTES reads them too, but judged no quote in them):

| Doctrine | Before | After | What left |
| --- | --- | --- | --- |
| DOSSIER-SCHEMA | 345 validated | 338 | the seven `.sexp` files |
| SOURCE-FORMAT | 409 parsed | 402 | the seven `.sexp` files (`map.md` is only screened) |
| UNIT-COMPOSITION | 3 compositions | 2 | the board's encoding, the same union as its processor's |
| SEMANTICS | 14 checks | 13 | the same encoding |
| PROSE-SPACING | 144 documents | 143 | `map.md` |
| LIVE-DOC-CURRENCY | 620 files | 619 | `map.md` |

None of them loses a judgment that something else does not make. The composer validates the catalogues it writes; the
generators validate the manifest, the hardware description and the export; RECORD-SCHEMA finds the composed catalogues on
disk. The xtask corpus tests are different: the board's manifest, hardware description and export are the only documents
of their schemas. So the tests read the index's `.sexp` files plus those `regenerate_sources.py --list` names, 714 in all,
the same set as before. A listed file that is absent fails the test by name; on a fresh clone before the step:

```text
7 generated file(s) missing: profiles/netboard-lab-v0/composition.sexp, profiles/netboard-lab-v0/requirements.sexp, …, profiles/netboard-lab-v0/platform.sexp. Write them from the repository root with `make sources` (python3 -B scripts/regenerate_sources.py); never by hand.
```

## The definition fragments

Ten fragments under `definitions/riscv/` describe the RISC-V base and extensions every profile composes: each
instruction's fixed bits and operands, the field positions and the immediate layouts. `scripts/gen_fragments.py` writes
them from 20 opcode tables of the upstream riscv-opcodes repository. Each table is pinned by digest in a profile's
`references.sexp`, and `make refs` fetches it from one upstream commit (`GEN-UNTRACK.7` a1). The profiles' encodings
compose the fragments, so the crates' generated sources read them, and `make sources` writes them first, as a stage of
their own. Before reading a table, the generator checks that a ledger pins it and that the copy here has its pinned
bytes. On a clone that has not run `make refs`, the step stops at the fragments and installs nothing:

```text
gen_fragments: unavailable here — 20 of the 20 pinned opcode tables are absent from target/refs/riscv-opcodes (…): `make refs` acquires them (network, once)
```

A table with other bytes, or one no ledger pins, is refused by name. The fix is to re-acquire it, never to edit a
table or a pin. After `make refs`, which fetched the 23 pinned files on a scratch clone, `make sources` wrote the
fragments byte for byte (`GEN-UNTRACK.7` b).

The gate records cover `definitions` by path in 11 rows of the two `gate.sexp`. The report generator counts a generated
fragment that is on disk as held, as it counts the crates' sources (`_tracked`). On that clone, with the fragments
untracked and rewritten by the step, the covered digest read `bb41ed1e…`, the digest the rows pin. Without that rule it
read `a92ce734…`, and all 11 rows would have read as moved.

Since `GEN-UNTRACK.7` c the fragments are no longer tracked. They stay at their paths, ignored, and `make sources`
writes them on a checkout after `make refs`. The matched cases' assembler reads the GC profile's encoding, which
composes them, so a fresh clone runs `make sources` before `case_outcome.py --regenerate`; on a scratch clone that
step refused at its first case while the fragments were not yet written. `make refs` checks only the fragments present:
one absent is pending, since `make sources` writes it from the same checked tables, and one with other bytes fails. It also compares the
instructions that each RISC-V unit declares with the tables. An instruction of one maker only, as Hazard3 has two, comes from the unit's own
hand-written fragment. `make ci` begins with `make refs`, since a push of 2026-12-31 failed there on GitHub and nothing here had run it
(`CI-RECOVERY.5`). The Rust tests' corpus still holds them, because it reads every `.sexp` file
the step names besides the index's (`harness::sexp_corpus`): 714 files before the slice and after. The fragments are the
only documents of `schema/fragment.sexp`, so that keeps the schema layer's parity test judging one. SOURCE-FORMAT reads
the index and now counts 392 files instead of 402; the reader parity test still reads all ten with both readers.

## The retained specification excerpts

Thirty excerpts under `profiles/rv64gc-lab-v0/retained/` quote the RISC-V manual statements the matched cases cite.
Each one is the output of a retain module's pure transformation of two pages of the versioned specification site: the
page holding the statements and the page holding the licence. The module pins both pages and the excerpt by digest. Each
case's declared tool reads its excerpt, so `case_outcome.py --regenerate` needs all of them. On a scratch clone without
them, it refused at the first case and rebuilt none of the 44 (`GEN-UNTRACK.7` a2 measurement).

The pinned page bytes exist only in this host's untracked cache, `.materials/riscv/pinned-v20260120/`, because the site
re-rendered its theme in 2026. The quoted statements did not change: the modules' own transformations, run on the pages
served today, reproduce all 30 excerpts byte for byte. So one step writes them, and each excerpt's own pin is what binds
it. The step reads each page from the cache when the cache holds its pinned bytes, and otherwise from the pages
`--acquire` fetched. From a served page, the page's digest is provenance only: every other check the transformation makes
still runs, and the excerpt must then equal its pin. An excerpt already present with its pinned bytes is current, and the
step reads none of its pages:

```sh
python3 -B scripts/regenerate_excerpts.py --acquire
```

```text
REGENERATE-EXCERPTS: 30 excerpt(s): 0 current with their pinned bytes (no page read); 30 regenerated, 0 from the pinned pages and 30 from the served pages, each equal to its pin; 30 file(s) written
```

That run was on a scratch clone with the excerpts removed and no cache. Afterwards Git saw no change, all 44 cases
rebuilt, and the requirement statuses read as they do on any clone. A re-render that changes a quoted statement stops
the step and names the excerpt. The fix is a fresh review of that excerpt, never re-tracking it. Since `GEN-UNTRACK.7`
c the excerpts are no longer tracked, so a fresh clone runs the step with `--acquire`, once, after `make refs` and
`make sources` and before `case_outcome.py --regenerate`; hosted CI does the same. On a host that has them, the step finds all 30 current and
reads no page. Each case's dependency manifest pins its excerpt by digest of the bytes on disk, so untracking them
changed no credit.

## A run's record is its outcome

The census declared one more class by name: the run receipts and records. `GEN-UNTRACK.8`'s brief read each of its
files and found two kinds. Eleven are records of one run or one measurement: the two ACT4 campaigns, the workload
campaign, the hosted matrix and the local portability legs of both units, and the four selection records. Each holds
verdicts, digests, host and tool identities and the command that re-runs it, and none copies output. What they summarise
is untracked already: the suite clone, the reference binaries, the stores' traces, and the hosted run's logs, which the
service drops after a time. Nothing tracked replays them, so the record is what stays. These are the concise outcomes
the rule asks the repository to keep, as each case's `outcome.sexp` is, and they stay tracked. Since `.8` c no ignore
pattern declares them and no ledger row owns them (`decision_run-records-are-the-tracked-outcomes.md`).

The rest are outputs. The three objects beside the selections are the pinned compiler's output from a tracked source,
each pinned by digest in the ABI selection's record; `.8` b rebuilds them where that compiler is present and reads
them `unavailable` where it is not. The 42 owned rv64gc guest expectations re-derive byte for byte from the tracked guest
sources (`derive_rv64gc_expectations.py --check-owned`). Since `.8` a they are untracked, and `make sources` writes
them after the fragments and before the guests' modules that compose them:

```text
python3 -B scripts/gen_owned_expectations.py --out-dir DIR
gen_owned_expectations: 42 owned record(s) written under DIR
```

The generator imports the author unchanged, because every retained case pins the author by digest. Each record is the
text `--check-owned` already compares, derived from the guest's source alone. An encoding override is refused, since a
canonical record comes from the tracked unit only. The root `.gitignore` declares the 42 by path. An xtask test holds
every file `make sources` writes to an ignore rule, so an output the step gains without one fails `cargo test`.

Untracking them showed that two gates read their documents from Git's index alone. CITATION-QUOTES judged three
fewer quotes: `fp-fcsr-view`'s record carries spec quotes its source states only in comments. DOSSIER-SCHEMA had
validated neither the records nor, since `.6` e2, the board's seven generated documents. Both now add the files
`regenerate_sources.py --list` names to the index, as the xtask corpus does. A listed file that is absent is refused by
name, never skipped:

```text
DOSSIER-SCHEMA: ok (345 __SKIPPED__ 6 (baseline.sexp, hosted-matrix.sexp, portability.sexp, sail-identity.sexp))
```

Since `.8` b the objects are untracked too. `scripts/selections.py --regenerate` keeps an object that holds the bytes
the record pins, rebuilds the others with the pinned clang under `target/tmp`, and installs them only when each build
equals its pin. Where that clang is absent it writes nothing and exits 3. The record then vouches for the objects, as a
case's outcome record vouches for its absent captures: the review reads every other fact again, and the credit reads
`unavailable` with its sources checked, which still credits the requirement. A present object that differs still lapses
it.

```sh
python3 -B scripts/selections.py --profile rv64gc-lab-v0 --requirement REQ-D-ABI --regenerate
```

```text
SELECTIONS: 3 object(s) written, 0 already current; each equals its pin
```

## Fixtures that copy generated files

`GEN-UNTRACK.9`'s brief measured the self-test fixtures. Of the 364 tracked files under `scripts/fixtures/`, 60 are byte
copies of a generated file and 4 are golden snapshots, a generator's output that its own test compares with. The other
300 are frozen copies of tracked sources or authored inputs. A frozen copy exists so that a change to the live file
fails by name instead of moving the test. A pin keeps that without the bytes: each copy becomes a row of a tracked
manifest, and a step writes it from its live file only while the digest matches. Each snapshot becomes its expected
digest. One copy is of a capture, which no clone holds, and its probe reads only its keys, so an authored list of those
keys replaces it.

Slice a did this for the 13 copies of the definition fragments in DEF-GEN's and EXERCISE-COVERAGE's trees.
`scripts/fixtures/generated-copies.tsv` pins each one, and `scripts/write_fixture_copies.py`, the last stage of `make
sources`, writes it from its live file. A pin that no longer holds stops the step and names the row. The index-readers
ledger caught what the change would have broken: GUEST-GEN's cold probe copied those fixtures into its cold tree from
Git's index, and now lists through `index_corpus`.
Slice b pinned BOARD-VERDICT's three copies of the board's generated documents the same way. Since `P5-BOARD.13` they are the
frozen board's own: `make sources` composes `scripts/fixtures/board-verdict/board.sexp` into
`generated/frozen-boards/board-verdict/`, and the copies are made from there. The real board had moved to another processor,
and its files no longer matched the frozen definition; composed from that definition, the three came out byte-identical to
their pins.

Slice c corrected the brief's count. GUEST-GEN's frozen owned corpus holds 42 expectation records beside their frozen
guest sources, and the pinned deriver, pointed at that tree, reproduces all 42. 28 equal today's live records; the other
14 were frozen as copies of the live records as they then were, and their sources have drifted since, so no byte match
saw them. The class is 78, not 64. `scripts/write_frozen_owned.py`, a stage of `make sources`, now derives the 42 from
their frozen sources and holds each to its pin.

Slice d took the capture-retention probe's frozen runtime. Its 15 copies of generated files exist only after the
excerpts and the cases are rebuilt, so `make generated` writes them, held to their pins, and `--pages` names them. Its
copy of a captured receipt is gone: the probe compared only three key sets, which it now states itself.

Slice e closed the class. The four golden snapshots, the outputs that STATE-GEN's, GUEST-GEN's, DEF-GEN's and
BOOK-INDEX's self-tests compare their generators with, are regenerated by `make sources` from each family's frozen
inputs and held to their pins. None of the 78 fixtures that copy generated files is tracked now.

## Gates that read Git's index

A gate that lists its files from Git's index stops seeing a file once the file is untracked. Its count drops, and it
stays green. Leaf `GEN-UNTRACK.12` holds every such reader against every generated destination. 58 call sites in 49
files read the index. Four already add the files the regeneration step lists, and eight exclude generated files by
design: an output is not a source of truth, and some readers ask only what a commit holds. Seven miss files they should
judge:

| Readers | What they miss | Since |
| --- | --- | --- |
| UNIT-COMPOSITION, SEMANTICS | the board's encoding | `.6` e2, declared equal to its processor's, which nothing re-checks |
| PROSE-SPACING, LIVE-DOC-CURRENCY, CITATION-QUOTES' Markdown pass, TASK-HISTORY-LINKS, TABLE-ARITY | the 33 generated pages | `.4`, unrecorded (the board's `map.md`: `.6` e2) |

Each of the seven passes when run unmodified with those files added to a scratch copy of the index, which writes no
object (`git update-index --add --info-only`):

```text
PROSE-SPACING: ok (174 document(s), no word and number run together in their prose)
LIVE-DOC-CURRENCY: ok (657 tracked .md files, none self-reports a currency date)
UNIT-COMPOSITION: ok (3 unit composition(s) decided)
SEMANTICS: ok (14 check(s) — pairs, refinement rule, citations)
```

From the real index they read 143, 624, 2 and 13. The pages hold no table arity defect in 416 rows, no attributed
quote and no historical link.

Slice a restored the seven (`SEMULITH-GU-0049`). They share one listing, `scripts/index_corpus.py`: Git's index joined
to every file the two generation steps name (`regenerate_sources.py --list`, and `regenerate_pages.py --pages`, which
names each page, a unit's materials by the names its generator gives them), matched as Git matches a pathspec. A listed
file that is absent is refused by name, with the step that writes it. TABLE-ARITY and LIVE-DOC-CURRENCY belong to the
neutral spine that `update_scaffold.sh` re-syncs, so their scripts stay unmodified: the project doctrine SPINE-PAGES
runs them over a scratch index that lists only the generated pages.

Slice b holds the readers to a ledger, `doctrine/index_readers.tsv` (`SEMULITH-GU-0050`). It has one row for each line
of gate code that reads the index, keyed by the line's text rather than its number, with its class and what it does
about generated files. An xtask test fails on a line with no row, on a row whose line is gone, and on a reader declared
to meet no generated file whose pathspecs now meet one. It needs no generated file, because CI runs `cargo test` without
them: `index_corpus.py --named` gives the names the steps would write. The commit gate's skip rule reads the same data.
A document that only generated data names is an input, and when the generated files cannot be listed, nothing skips.

## One directory for generated files

Untracked is not the same as out of the way: 258 generated files still sat beside the sources they come from, under
more than a hundred ignore rules. On 2026-12-22 the director ruled that they belong in one directory Git ignores. A generated file whose
path would be `P` now lives at `generated/P`, so its old name still finds it, and one rule, `/generated`, covers all of them.

The files move one class at a time (`GEN-UNTRACK.14`), because the cost of a move depends on who names the old path. A script
or a page is edited. A dossier is different: editing it changes the digest its release decision pins. An evidence manifest
pins a path outright, so its credits would lapse. The knowledge map moved first, on 2026-12-23, to
`generated/KNOWLEDGE_MAP.md`. The board's eight files followed the same day. The generated Rust sources, the definition fragments, the retained
excerpts and the gate reports wait for the next version window, when those pins are renewed anyway.

An old location stays ignored after its file has moved, so a stale copy on a working host cannot be committed by accident.

## What changes for a reader

- **Evidence.** The capture bytes stay where they are, ignored, because the credits pin those exact
  paths and their readers refuse links and other volumes. Each case has a tracked outcome record
  (`evidence/<case>/outcome.sexp`, above): each run's verdict, each file's digest, the command that
  produced it, and whether replay is possible. A host without the bytes, such as a fresh clone or
  hosted CI, reads a credit as "unavailable here", never as current and never as lapsed. Observations
  and results came from live runs of a pinned macOS Sail simulator and are not byte-reproducible.
  So version 1's 42 case credits were verified on the host that captured them, and a fresh clone
  verifies their outcome records and declarations, not their captures
  (`decision_captured-evidence-stays-local.md`). Captures that CI can replay are the long-term
  remedy, the tree `CAPTURE-REPLAY`.
- **The books.** Generated pages are built by `make book` before mdBook runs, so the published
  book reads the same.
- **The crates.** Their nine generated files stay at their paths, written by `make sources` before
  the build (above); a checkout without them fails at the build script, naming the step.
- **The board.** Its eight generated files stay at their paths too, written by the same step. The
  dossier's links to its map, hardware description and export resolve on a checkout after the step,
  not on the hosted web view.
- **The definition fragments.** The ten fragments under `definitions/riscv/` stay at their paths,
  written by `make sources` from the opcode tables `make refs` fetches (above). The authored
  semantics beside them (`*.sem.sexp`) stay tracked.
- **The owned expectations.** The 42 owned rv64gc expectation records stay at their paths under
  `profiles/rv64gc-lab-v0/guests/`, written by `make sources` (above). Only these 42 leave
  tracking; the directory's other records do not change.
- **The retained excerpts.** The thirty excerpts under `profiles/rv64gc-lab-v0/retained/` stay at
  their paths, written by `scripts/regenerate_excerpts.py --acquire` from the versioned
  specification pages. The texts that link one resolve on a checkout after the step, not on the
  hosted web view.
- **The ABI objects.** The three objects beside the ABI selection stay at their paths, rebuilt by `scripts/selections.py
  --regenerate` where the pinned clang is. Elsewhere, hosted CI among them, the selection's credit reads "unavailable
  here" and still credits, its record vouching for them.

## History

The generated files already pushed stay in the published history. Rewriting published history is
the director's to coordinate, and it is not done. Before the next push, `GEN-UNTRACK.11` inspects
the unpublished range for generated files.

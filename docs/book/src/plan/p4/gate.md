# P4.10 — The CPU-SYSTEM gate report

**Status:** Landed and closed (a–c, 2026-10-06)

The processor gate has ten parts, called *axes*. Each one asks a different question: is the
profile exactly defined, is its state fully accounted for, is its contract with the
environment complete and tested, are the experiments real and reproducible, does every
requirement have its evidence, are the tricky combinations exercised, do the regression
suites pass, does it behave identically on both kinds of host, can every result be replayed,
and has a release decision been recorded? The gate report answers each question separately
— there is no single "it works" — and it is *generated* from the repository's files, so it
cannot say more than the files show.

This leaf builds that report for the Linux-capable profile. The measurement taken before
building it found that several axes have no evidence yet for this profile (see the P4 page:
"What the gate still needs"). So the report is built first, as an instrument that reads
`incomplete` honestly, and eight later leaves close the axes it finds open.

Slice (a) fixed how the contract axis counts. Every obligation in the contract names two
checks — one showing the promise holding, one showing what breaking it looks like. A check
used to count as "implemented" if any program in the repository mentioned its name. That was
safe while there was only one profile. But the Linux-capable profile reuses thirteen of the
scalar profile's obligations word for word, so the moment it ran one of those checks, the
scalar profile would have been credited with a check it never ran. This was shown directly:
in a scratch copy, the old count rose from 0 to 1 for the scalar profile. Now each profile
names its own *registry* of checks, and only the checks its registry runs are counted. Checks
replaced by a newer contract version no longer count either. The Linux-capable profile reads
**14 of 100** checks realized; the scalar profile still reads 0 of 72, and its existing reports
did not change.

Slice (b) built the report itself. It answers all ten questions for the Linux-capable profile,
and for each one it either measures the answer from the profile's own files or checks the
evidence the profile points to. Some evidence lives in places only the profile knows: which
test runs its example programs, where an external test campaign recorded its results. For
those, the profile keeps a small *evidence manifest*. The report generator verifies every
entry in it: a named test must really exist, a named record must really be in the repository
and show a pass. The list of what each question requires belongs to the generator, not to the
profile, so a profile cannot make a question easier by leaving something out.

The first report reads **incomplete**. Nine of the ten axes are open, and each open item names
the leaf that will close it. The one green axis is the interaction matrix: every one of its 28
combinations of faults, aliases, boundaries, events, progress and restart has a test program
or an argument recorded against it. The old scalar-profile report, run on this profile, would
have called the replay axis green by reading the *scalar* profile's replay tests. The new
report reads it as one of four required kinds present.

**The leaf is closed (2026-10-06).** The report was regenerated from scratch in a clean copy of
the repository that holds none of the downloaded reference tools or build outputs, and it came
out identical to the tracked file, byte for byte. That is what "reproducible from pinned
inputs" means here. The gate itself is not passed: the report is now the scoreboard the next
eight leaves work against, and each of them closes the axes it owns.

## An open item opens its axis — P4.21

Most axes are judged by the kinds of evidence the generator requires, and a kind can be present
while the axis still lacks something. On 2026-11-15, the day version 1 was accepted, a census of
the pinned arch-test commit found 13 test files for instructions the profile decodes that the
campaign had never run, while the regression axis read `5 of 5 required kinds evidenced`, green.
Appending an owned `open` item to the manifest by hand did not change that. Now it does: an axis
the manifest declares open, with an owner, reads `incomplete` whatever its kinds read, and the
report says who owns it (`decision_the-applicable-arch-test-suites.md`).

The second half came next. An external campaign row now states the suites it requires, by their
paths in the pinned campaign, and each suite it excludes with a reason, and the report holds the
recorded campaign to them: a required suite with no sparse path or no test row run, and the row
is no evidence. For the Linux-capable profile the row requires eleven suites, and the record
holds seven, so it reads `the record holds no tests/rv64i/Zcd` until the missing suites run.

## Verification policy — P4.14

The following policy is declared after the existing implementation and before
its forthcoming evidence requalification. It does not change the dated P4.10
receipts above. The included canonical document states every class, risk rule,
observation limit and status boundary; its presence earns no release credit.

{{#include ../../../../../profiles/rv64gc-lab-v0/EVIDENCE_POLICY.md:policy}}

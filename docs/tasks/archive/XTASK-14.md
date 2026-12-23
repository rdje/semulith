# XTASK ordinary history — part 14

Ordinary, directly readable task history: the records of the finished slices h, i, j, l, m and n of `XTASK.13`, retained verbatim from
`docs/tasks/XTASK.md` as staged for `SEMULITH-XTASK-0110` on top of commit `a4b7ae76b6b14e4dec770778637bf8b50a2e3990`. The live tree keeps one
pointer line. Relative links inside the retained text are written from `docs/tasks/`, their original base. No seal, reader or inverse map is
involved: moving closed records verbatim into an ordinary archive part is the task family's standing mechanism (decision_containment-reset, 2026-10-21).

| Span | Bytes | SHA256 |
| --- | --- | --- |
| slice paragraphs XTASK.13 n to h (source order) | 12275 | `f54d594d92775fbc65ea0d539fb3362fc13c1255f5af065e141fa4a2e7eb9367` |

<a id="slice-paragraphs-13h-to-13n"></a>

  Slice n (`2026-11-16`, `SEMULITH-XTASK-0101`; on clean 40518d3b; evidence target/xtask/xt0101): `probe_div_capture_retention.py` builds its runtime from a frozen copy. The 5:1 turn, after `P4-SYSTEM.22` a to e. **What measuring found.** `live_reads.py` counted 50 live reads, not the one the classification named (`live-reads-before.json`). The probe copied the method review's whole file set from the real tree into each control's runtime: definitions, the case's evidence, profile files, schemas and the contract-check registry. It also read the first receipt's shape from `evidence/rv64gc-signed-div-truncation-v2/verification.json`. **The change.** That data, 50 files and 515,872 B frozen from 40518d3b by `git show`, is `scripts/fixtures/profile-consistency/div-capture-retention/`: `runtime/` holds what the controls copy, and `first-receipt.json` sits beside it. Beside it, not inside: my first cut put the receipt in the case's directory, and the tool rightly refused to overwrite it ("outputs already exist"). Each frozen file carries `.frozen` after its name, and the copy drops it. **The chain's focused set caught the plain names:** RECORD-SCHEMA finds catalogues by basename anywhere in the tree, so it judged the frozen `schema/requirements.sexp` and `schema/contract-obligations.sexp` as records (`undeclared construct "schema"`), the trap slice i met. With the suffix it reads its 42 record files again. The code stays live, being the tool under test; `code.txt` lists the review's 38 modules, so building the runtime reads no live data. Same 11 tests, same counts. **Measured in clones** (`before-*.txt`, `after-*.txt`):

  | Damaged live state | Before | After |
  | --- | --- | --- |
  | none | `rc=0`, `11 tests / 0 failures` | `rc=0`, `11 tests / 0 failures` |
  | the first receipt deleted | `rc=1`, 1 error | `rc=0`, `11 tests / 0 failures` |
  | `state.sexp` garbled | `rc=1`, 0 tests run, `setUpClass` refused | `rc=1`, 10 errors, in `probe_div_command.synthesize_reference` |
  | `definitions/riscv/m.sexp` deleted | `rc=1`, 0 tests run, `setUpClass` refused | `rc=1`, 10 errors, the same helper |

  **What is left, and whose it is.** The live reads fell from 50 to 25 (`live-reads-after.json`). An audit hook traced every remaining one to `probe_div_command.synthesize_reference` (`who-reads-live.txt`). That helper resolves the case and assembles and authors the guest through modules rooted at the live tree. `probe_div_command.py` is the next probe on this leaf's list, and its slice owns the two damaged states that still reach here; they will be measured again then. The seven seams still fail (`mutation-*.txt`); PROFILE-CONSISTENCY passes (`check-profile-consistency.out`); 46 of 46 credits current. Next at the 5:1 turn: `probe_div_command.py`.
  Slice m (`2026-11-15`, `SEMULITH-XTASK-0100`; on clean 83d2acc3; evidence target/xtask/xt0100): the policy review's blocked finding names the method's reason, as slice l found it should. The 5:1 turn, after `P4-SYSTEM.20` g1, g2, h and `P4-SYSTEM.21` a, b. **The defect.** `review_div_policy.py` wrote `finite method not satisfied (refused)` and dropped the method record's `reason`, so PROFILE-CONSISTENCY's real judgement failed 42 lines without naming the file, and naming it took a second command (`target/xtask/xt0093/real-check-policy.txt`). **RED first:** `test_unsatisfied_method_is_blocked` now gives the method a reason and asserts the finding and the summary line carry it: `70 tests / 1 failures` before the fix. **The fix:** the finding reads `finite method not satisfied (<disposition>: <reason>)` when the method states a reason, and as before when it does not. The probe gains the seam `method-reason`, which restores the old line and fails that one test (`1 tests / 1 failures`, plain and `-O`), and PROFILE-CONSISTENCY's driver lists it beside `lock-stale`. **On the real tree:** one byte appended to `retained/sail-identity.sexp`, then restored with `git restore`, gives `FINDING finite method not satisfied (refused: capture input pin refuses: profiles/rv64gc-lab-v0/retained/sail-identity.sexp)` in one command (`real-damaged.txt`); the clean line is byte-identical before and after (`real-clean.txt`, `real-after-restore.txt`). No path a case pins moved: 46 of 46 credits current. Book: the unit book's `policy-adequacy.md`. Next at the 5:1 turn: the next probe, `probe_div_capture_retention.py` (one live read).
  Slice l (`2026-11-14`, `SEMULITH-XTASK-0093`; on clean 96b97664; evidence target/xtask/xt0093): `probe_retained_sail_identity.py` judges a frozen copy. The 5:1 turn, after `P4-SYSTEM.20` d, e, f1, f2 and f3. **The change.** Its eleven tests read the dossier's `references.sexp`, the published descriptor `retained/sail-identity.sexp` and `schema/references.sexp` live, and the identity owner read its schema from its own root. They now read `scripts/fixtures/profile-consistency/retained-sail-identity/`, the three files frozen from 96b97664 in their own layout (30,058 B), with the owner's root patched to it for the class. Same tests, same counts, plain and `-O`. **Measured in clones:** a deleted `references.sexp`, a garbled descriptor or a deleted schema failed the probe before (11 errors, 14 failures, 11 errors); after, 11 tests / 0 failures in every state. **Who holds the live files now.** I first wrote that the credit derivation authenticates the descriptor through each case's planned pin, and measured before committing: with the descriptor garbled, all 46 credits still read current. What does hold it is the method review: it refuses with `capture input pin refuses: profiles/rv64gc-lab-v0/retained/sail-identity.sexp`, and PROFILE-CONSISTENCY's real judgement runs the policy review over every retained case and fails, all 42 lines `FINDING finite method not satisfied (refused)` (target/xtask/xt0093/real-check-policy.txt). **Found, owned as slice m, before the next probe:** that policy line drops the method's reason, so naming the file takes a second command; the doctrine's aim is a failure by name.

  | Damaged live state | Before | After |
  | --- | --- | --- |
  | none | `rc=0`, `74 pass / 0 fail` | `rc=0`, `74 pass / 0 fail` |
  | `contract.sexp` deleted | `rc=1`, `73 pass / 1 fail` | `rc=0`, `74 pass / 0 fail` |
  | `references.sexp` deleted | `rc=1`, `FileNotFoundError` | `rc=0`, `74 pass / 0 fail` |
  | `requirements.sexp` garbled | `rc=1`, `SexpError` | `rc=0`, `74 pass / 0 fail` |

  The three mutations still fail (70/4, 73/1, 71/3), as the driver expects. No path a case pins moved. Next at the 5:1 turn: the next of the ten, `probe_retained_sail_identity.py` (two live reads), then `probe_div_capture_retention.py` (one).
  Slice j (`2026-11-07`, `SEMULITH-XTASK-0088`; on clean ee6829b7; evidence target/xtask/xt0088): `UNIT-BOOKS`' probes judge a fixture of their own. The 5:1 turn, after a51-14. **What measuring found.** The doctrine's arms and `probe_unit_books.py` already read synthetic trees. The real reads were in `probe_book_navigation.py`'s command-line tests, which ran the real tool, so its root was the real tree: `lan9118-lab-v0` and `netboard-lab-v0`, the real registry and the real `docs/tasks/P4-SYSTEM.md`. **The change.** Those tests run a copy of the tool inside the fixture, so its root is where it stands, and nothing it reads is the real tree's. The tool gains no knob for this.

  | Damaged state | Before | After |
  | --- | --- | --- |
  | none | `rc=0` | `rc=0` |
  | a unit's row removed from `materials/units.sexp` | `rc=2`, navigation probe failed | `rc=1`, `MODEL-CATALOGUE unregistered lan9118-lab-v0` |
  | the registry unreadable | `rc=2`, navigation probe failed | `rc=2`, `REFUSED — cannot read materials/units.sexp` |
  | `docs/tasks/P4-SYSTEM.md` moved | `rc=2`, navigation probe failed | `rc=1`, `BOOK DOES NOT BUILD project` |
  | the tool's renderer check removed | not measured | `rc=2`, navigation probe failed: the controls still discriminate |

  Self-test unchanged, and 27 probe tests. No path a case pins moved. Next at the 5:1 turn: PROFILE-CONSISTENCY's probes, case by case.
  Slice i (`2026-11-07`, `SEMULITH-XTASK-0087`; on clean 815c7afb; evidence target/xtask/xt0087): `RECORD-SCHEMA`'s controls judge a frozen copy, so a damaged real schema fails by its own name. The 5:1 turn, after a51-9. **The change.** `scripts/fixtures/record-schema/`, 21 files, 61,774 B: the 15 grammars the controls read, `schema-tokens.sexp` with one facet per token language, and five documents shrunk to what their schemas require. The names are flat because the judge finds catalogues by basename anywhere in the tree: the first layout kept a `schema/` directory in the fixture, and the first real run judged those grammars as records. The self-test's fixture root held a link to the real `schema/` and copied the real JSON schemas, so a damaged grammar missed arms about something else. It now copies the frozen grammars into scratch, so no arm can reach a real directory. A new real step runs before the judge, `probe_schema_token_facets.py --live`: every real facet, the inventory and the five complete documents, each finding by name. **A defect measuring found:** a JSON schema that is not JSON crashed the judge, and the report was a traceback, then "a record file contradicts its schema" with an empty body. It now refuses, naming the file, with an arm of its own. **Stated counts.** A new anchored facet now moves one number, `LIVE_FACETS` in the probe. It used to restate three, 143 in the probe and 148 and 864 in the driver.

  | Damaged state | Before | After |
  | --- | --- | --- |
  | none | `rc=0`, `ok` | `rc=0`, `ok` |
  | an unreviewed token language in a real schema | `rc=2`, self-test miss | `rc=1`, names the facet: `no reviewed token example` |
  | a real facet's end anchor lost | `rc=2`, self-test miss | `rc=1`, names the facet: `no reviewed token boundary` |
  | a real facet's `\Z` loosened to `$` | `rc=2`, self-test miss | `rc=1`, names the facet: `admits` |
  | a real facet's pattern removed | `rc=2`, self-test miss | `rc=1`, `142 anchored facet(s), the inventory states 143` |
  | `schema/contract-obligations.sexp` unreadable | `rc=2`, self-test miss | `rc=1`, names the file: `cannot load` |
  | `schema/contract.sexp` unreadable | `rc=2`, self-test miss, on an arm about something else | `rc=1`, names the file: `cannot load` |
  | a JSON schema that is not JSON | `rc=2`, self-test miss | `rc=2`, refuses, naming the file: `not valid JSON` |
  | a real document's token damaged | `rc=2`, self-test miss | `rc=1`, names the document and field |
  | the frozen copy's `schema-tokens.sexp` deleted | no such copy | `rc=2`, self-test miss naming it |

  Self-test: 89 arms, 1 of them new. No path a case pins moved. Next at the 5:1 turn: UNIT-BOOKS' probes.
  Slice h (`2026-11-07`, `SEMULITH-XTASK-0086`; on clean daadeb52; evidence target/xtask/xt0086): `CONTRACT-FREEZE`'s controls judge a frozen unit, and a lost contract is named. The 5:1 turn, after a51-4. **What measuring found.** Today's self-test was the only thing catching a deleted contract: the judge itself reads `ok (0 versioned unit(s), 0 version(s), 0 finding(s))`. Freezing the controls alone would have turned that refusal into a quiet pass. So the judge gains two findings, `CONTRACT MISSING` and `NO VERSIONED UNIT`, each with an arm. **The change.** `scripts/fixtures/contract-freeze/profiles/u/` holds four versions, six records and one supersession, verbatim from `rv64gc-lab-v0`, their pins still matching, and `probe_contract_ancestry.py` reads it too. A missing frozen file is named before any arm runs. Each state judged by the binary before and after on throwaway clones:

  | Damaged state | Before | After |
  | --- | --- | --- |
  | none | `rc=0` | `rc=0` |
  | `contract.sexp` deleted | `rc=2`, self-test miss | `rc=1`, `CONTRACT MISSING rv64gc-lab-v0` |
  | a version's catalogue part deleted | `rc=1`, `UNREADABLE CATALOG` | the same |
  | a frozen record edited | `rc=1`, `FROZEN RECORD EDITED` | the same |
  | a member removed | `rc=1`, `UNVERSIONED RECORD` | the same |
  | the frozen copy deleted | no such copy | `rc=2`, naming it |

  Self-test: 15 arms, 2 of them new. No path a case pins moved. Next at the 5:1 turn: RECORD-SCHEMA's probes.

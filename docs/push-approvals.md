# Push approvals — the append-only record of pushes

Every exceptional push (below the 300-commit cadence, with the director's approval) leaves
one entry here, written by `scripts/approved_push.sh` as PART of the act — never afterwards
from memory (PUSH-DISCIPLINE.3). Cadence pushes leave no entry: nothing exceptional
happened.

⛔ APPEND-ONLY. Entries are never edited or removed; a correction is a new entry. The
`PUSH-RECORD` doctrine (`scripts/check_push_record.sh`) refuses any staged change to this
file that is not a pure append (HEAD's content must be a prefix of the new content), and
refuses an entry missing a required field.

Entry shape (one `## SEMULITH-PUSH-NNNN — <timestamp>` block per act):

- **Approved by:** the director — the approval is theirs; the variable only carried it
- **Reason:** the reason they gave, verbatim
- **Range:** `<upstream>..<HEAD>` — the commits this push carried (derived from git, never typed)
- **Suite:** `make ci` green at the recorded HEAD before the record was written

## SEMULITH-PUSH-0001 — 2026-10-08T17:19:08+0200

- **Approved by:** the director
- **Reason:** pushes needed to fix GitHub CI are exceptional hence accepted
- **Range:** origin/main..5cd7ab65e192639c06b08e1189310097d2f27984 — 20 commit(s) since the last push, plus this record commit
- **Suite:** `make ci` green at 5cd7ab65e192639c06b08e1189310097d2f27984 before this record was written

## SEMULITH-PUSH-0002 — 2026-10-08T17:55:23+0200

- **Approved by:** the director
- **Reason:** pushes needed to fix GitHub CI are exceptional hence accepted
- **Range:** origin/main..1f25d4871fe73fc6e078f2f13fd78fa2ff7f6a25 — 3 commit(s) since the last push, plus this record commit
- **Suite:** `make ci` green at 1f25d4871fe73fc6e078f2f13fd78fa2ff7f6a25 before this record was written

## SEMULITH-PUSH-0003 — 2026-10-28T19:19:26+0100

- **Approved by:** the director
- **Reason:** director 2026-10-28: 'ok' to pushing the fix for the hosted doctrines failure on b917d1ba (ARTIFACT-COHORT on Linux, run 40713852259) once the gated commit lands
- **Range:** origin/main..62e807a71ecc698566b91021ea55ecb9f4e91960 — 7 commit(s) since the last push, plus this record commit
- **Suite:** `make ci` green at 62e807a71ecc698566b91021ea55ecb9f4e91960 before this record was written

## SEMULITH-PUSH-0004 — 2026-10-28T21:04:40+0100

- **Approved by:** the director
- **Reason:** director 2026-10-28: 'right now I need the GitHub CI to go green' - push the UNIT-BOOKS refusal diagnostic so the hosted doctrines run names what missed (run 40746652030 refused with no detail after a runner image change)
- **Range:** origin/main..300ffbf41d7c3d2fdd1936342ae5f277c5cba9be — 5 commit(s) since the last push, plus this record commit
- **Suite:** `make ci` green at 300ffbf41d7c3d2fdd1936342ae5f277c5cba9be before this record was written

## SEMULITH-PUSH-0005 — 2026-10-28T23:20:26+0100

- **Approved by:** the director
- **Reason:** director 2026-10-28: 'right now I need the GitHub CI to go green' - push the fix for the hosted UNIT-BOOKS refusal (a probe counted Python 3.12's pathlib calls; run 40763391753)
- **Range:** origin/main..48473252390a6852359dae96e89170d4a5ff957a — 2 commit(s) since the last push, plus this record commit
- **Suite:** `make ci` green at 48473252390a6852359dae96e89170d4a5ff957a before this record was written

## SEMULITH-PUSH-0006 — 2026-11-07T22:26:43+0100

- **Approved by:** the director
- **Reason:** director 2026-11-07: 'You can do the push if you deem it necessary, but that shall stay exceptional.' - hosted matrix for the CPU-SYSTEM release decision: 106 commits, last hosted run covered 171 of 210 guests
- **Range:** origin/main..21097de83d6bc3882fed422acd3b3775017a49ba — 106 commit(s) since the last push, plus this record commit
- **Suite:** `make ci` green at 21097de83d6bc3882fed422acd3b3775017a49ba before this record was written

## SEMULITH-PUSH-0007 — 2026-11-14T20:04:05+0100

- **Approved by:** the director
- **Reason:** director 2026-11-14: 'push granted' - the hosted matrix for version 1 (P4-SYSTEM.20 slice g): the native x86-64 leg on the version-1 engine, which slices c and e moved; 32 commits since the last push
- **Range:** origin/main..1c6424fd029bfe1de4fac96e8b904cc3bbc05fbc — 32 commit(s) since the last push, plus this record commit
- **Suite:** `make ci` green at 1c6424fd029bfe1de4fac96e8b904cc3bbc05fbc before this record was written

## SEMULITH-PUSH-0008 — 2026-11-15T00:56:30+0100

- **Approved by:** the director
- **Reason:** director 2026-11-14: 'Granted "Your call, later: turning hosted CI green needs one more push after XTASK.19 lands. I'll ask then."' - turn hosted CI green (XTASK.19): Rust pinned to 1.95.0 under TOOLCHAIN-PIN, and what 1.100.0 broke fixed (hosted runs 43633628211 rust, 43633628199 portability); 6 commits since the last push
- **Range:** origin/main..0f20515f02cfbda2b226e26f0d366c7ef9c24a83 — 6 commit(s) since the last push, plus this record commit
- **Suite:** `make ci` green at 0f20515f02cfbda2b226e26f0d366c7ef9c24a83 before this record was written

## SEMULITH-PUSH-0009 — 2026-12-23T00:23:04+0100

- **Approved by:** the director
- **Reason:** director 2026-12-22: 'Yes, exceptionaly you can git push.' and, told that November's commits go out with their old copies of generated files and that no history is rewritten, 'go ahead' - the native x86-64 run of version 2's engine (P4-SYSTEM.25); 128 commits since the last push
- **Range:** origin/main..4a5706bce4eb5ed1f22234a83f636e737b11f86c — 128 commit(s) since the last push, plus this record commit
- **Suite:** `make ci` green at 4a5706bce4eb5ed1f22234a83f636e737b11f86c before this record was written

## SEMULITH-PUSH-0010 — 2026-12-23T10:53:22+0100

- **Approved by:** the director
- **Reason:** director 2026-12-23: 'Yes of course until GitHub CI turns green pushes are exceptional, so go ahead' - asked for one more push of main once the full suite passes, so that GitHub's macOS portability jobs run again after their repair (P4-SYSTEM.25 a); 3 commits since the last push
- **Range:** origin/main..8bcf28cd4b1f4506291ad8205fbc9fc0512f17aa — 3 commit(s) since the last push, plus this record commit
- **Suite:** `make ci` green at 8bcf28cd4b1f4506291ad8205fbc9fc0512f17aa before this record was written

## SEMULITH-PUSH-0011 — 2026-12-23T15:07:57+0100

- **Approved by:** the director
- **Reason:** director 2026-12-23: 'Yes of course until GitHub CI turns green pushes are exceptional, so go ahead' - the same approval as SEMULITH-PUSH-0010, whose push the second suite run refused, so nothing went out; the repair (XTASK.26) goes with it; 5 commits since the last push
- **Range:** origin/main..569b05c99df097334c505f2fe7e2ef417b96ea36 — 5 commit(s) since the last push, plus this record commit
- **Suite:** `make ci` green at 569b05c99df097334c505f2fe7e2ef417b96ea36 before this record was written

## SEMULITH-PUSH-0012 — 2026-12-31T11:49:09+0100

- **Approved by:** the director
- **Reason:** director 2026-12-31: 'Can you try to do an exceptional git push now, I mean at the next handoff-ready checkpoint ?' - one push of main at the clean checkpoint after SEMULITH-PT-0014; 213 commits since the last push
- **Range:** origin/main..7b22ceb68188c3e5cc5390bfdf76adcc36f42299 — 213 commit(s) since the last push, plus this record commit
- **Suite:** `make ci` green at 7b22ceb68188c3e5cc5390bfdf76adcc36f42299 before this record was written

## SEMULITH-PUSH-0013 — 2026-12-31T13:18:25+0100

- **Approved by:** the director
- **Reason:** director 2026-12-31: 'ensuing git push to repair a GitHub CI are exceptional push, so please go ahead' - one push of main with the CI repair SEMULITH-CI-0011 and the commit below it, SEMULITH-PT-0015; all three hosted workflows had failed on 1f7349f4 in make refs
- **Range:** origin/main..e5a2cf900892793791a224f8fe65277929c2ce1c — 2 commit(s) since the last push, plus this record commit
- **Suite:** `make ci` green at e5a2cf900892793791a224f8fe65277929c2ce1c before this record was written

## SEMULITH-PUSH-0014 — 2026-12-31T14:40:48+0100

- **Approved by:** the director
- **Reason:** director 2026-12-31: 'Go ahead', to the question whether I may read the failed GitHub job's log, fix the cause and push the fix to main - one push of main with the CI repair SEMULITH-CI-0012 and the commit below it, SEMULITH-PT-0016; the portability workflow had failed on ea5dd935 in make sources
- **Range:** origin/main..72758fe4cde998c09902ccef24ffe3fc64128d2e — 2 commit(s) since the last push, plus this record commit
- **Suite:** `make ci` green at 72758fe4cde998c09902ccef24ffe3fc64128d2e before this record was written

## SEMULITH-PUSH-0015 — 2026-12-31T22:36:04+0100

- **Approved by:** the director
- **Reason:** director 2026-12-31: 'ensuing git push to repair a GitHub CI are exceptional push, so please go ahead' - one push of main with the CI repairs SEMULITH-CI-0013 and SEMULITH-CI-0014 and the 11 commits below them; GitHub had ended the Miri job of ea5dd935 and of d69fbe91 after six hours
- **Range:** origin/main..9cbc32ec6a9d0c6cbe3f10a5da9c277a82c1637b — 13 commit(s) since the last push, plus this record commit
- **Suite:** `make ci` green at 9cbc32ec6a9d0c6cbe3f10a5da9c277a82c1637b before this record was written

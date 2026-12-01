# CHANGELOG shard — SEMULITH-AC-0100 … SEMULITH-P5-0020

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-AC-0100 (leaf ARTIFACT-CLEANUP.42) — the recurring cleanup, and this session's own scratch removed

The daily cleanup ran through the supported acts: three orphan cache directories and six captured cache files went, nothing else. The cache population it leaves alone grew with the day's rebuilds, measured and explained, and two pieces of this session's own scratch, a throwaway crate's build and thirty small fixture repositories, were removed by hand. The next cleanup is due a day from now.

## SEMULITH-XTASK-0098 (leaf XTASK.19 slice b) — the Rust toolchain is pinned to 1.95.0, locally and in every workflow

Hosted CI no longer installs whatever Rust released that day: the toolchain file and all three workflows name 1.95.0, the exact build every local check already used, and a new check, `TOOLCHAIN-PIN`, refuses a commit that floats again or lets a workflow name another release. Moving to a newer Rust is now a unit of its own. The push that turns hosted CI green is next.

## SEMULITH-LC-0057 (leaf LIVE-CONTAINMENT.6) — the decisions index continues in parts, and every record is listed exactly once

The decisions index had 23 bytes left, so the next record could not be listed. It now continues in parts under `docs/decisions/index/`, which `INDEX.md` names; the second part holds the later half of the rows and every new one, with room for about seventy. The memory check reads every part and now also fails a record listed twice or a part nobody is sent to. The changelog was sharded to make room for this entry.

## SEMULITH-XTASK-0097 (leaf XTASK.19 slice a2) — the CLI's tests run the binary Cargo names for them

The hosted portability run failed too: Rust 1.100.0's cargo moved test executables, and ten CLI tests looked for the binary two directories above their own. They now run the path Cargo gives them, so all 539 tests pass on 1.100.0, as before on this host's 1.95.0. Closed checklists moved to an archive part to make room.

## SEMULITH-XTASK-0096 (leaf XTASK.19 slice a) — the four loops Rust 1.100.0's clippy flags iterate their arrays

The DSP crate's three register loops and one test loop now iterate what they index, so the newest clippy passes over the whole workspace, and the same check on the old files still fails with exactly the four errors. Nothing moved: this host's tests pass and the DSP runner prints byte-identical dumps on all six guests. Pinning the toolchain is the next slice.

## SEMULITH-XTASK-0095 (leaf XTASK.19) — the director's grant of the one push that turns hosted CI green, recorded

The director granted one push, after the toolchain fix lands, to turn hosted CI green, and cautioned that exceptional pushes must stay truly exceptional and never stand in for the 300-commit cadence. Both are recorded in the leaf in their words, so the push carries exactly that reason and nothing else.

## SEMULITH-XTASK-0094 (leaf XTASK.19 opened) — the toolchain floats, so a Rust release turned hosted CI red

The approved push went out, and the hosted Rust check failed though the full local suite had passed twice: every workflow installs that day's stable Rust, and 1.100.0, released five days ago, flags four loops in the DSP crate that this host's 1.95.0 accepts. Reproduced exactly here, on an on-volume toolchain. The leaf fixes the loops and pins one toolchain for local and hosted builds; the push that turns CI green is the director's.

## SEMULITH-XTASK-0093 (leaf XTASK.13 slice l) — the retained Sail identity probe judges a frozen copy

The probe that checks the published Sail descriptor now reads a frozen copy of the descriptor, its parent dossier and their schema, so damage to a live file no longer breaks the probe; the live files stay held by the real check, where the method review refuses a damaged descriptor and the policy review fails on every case. Measuring that showed the policy line does not say which file, which the next slice fixes.

## SEMULITH-P4-0416 (leaf P4-SYSTEM.20 slice f3) — the 42 credits re-issued, and the last two predecessors leave

Version 1's 42 case-backed credits are back, each against its case captured again under a new id, so every requirement but the two not applicable reads implemented and the live report leaves only the recorded runs and version 1's own decision open. The last two predecessors left the tree, listed. The book's examples were run again on the new cases, and two counts it had stated wrong since version 0 now read what the tools print.

## SEMULITH-P4-0415 (leaf P4-SYSTEM.20 slice f2) — the 42 captured exactly once each, and no behaviour moved

Each of the 42 re-declared cases was captured once through the capture guard: every trace, output, guest and expectation is byte-identical to its predecessor's, and so are the twelve configuration effects and the page-table comparison measured again under the new names. Nothing is credited yet; the next unit re-issues the credits. The task file's closed records for slices a to d moved to an archive part.

## SEMULITH-P4-0414 (leaf P4-SYSTEM.20 slice f1) — the 42 declared under new ids, and 40 predecessors leave in the same commit

The 42 cases version 1's window lapsed are declared again under new ids and contract version 4, and 40 of their predecessors leave the tree in the same commit, each listed on the retired-cases page and read back from history on every run. Two stay until their successors are captured, because a tool reads what they captured. A rehearsal captured all 42 with every trace, output, guest and expectation byte-identical to its predecessor's. The walk tool now says why a process failed, and four book pages that showed version 0's numbers as current say so.

## SEMULITH-P4-0413 (leaf P4-SYSTEM.20, slice f brief) — one batch, and each predecessor leaves in the unit that declares its successor

Rehearsed on two throwaway clones: the 42 cases re-declared under new ids and contract version 4, each captured once, and every trace, output, guest and expectation byte-identical to its predecessor's; with the credits re-issued, the report leaves only slices g and h open. Keeping the old cases until the new credits are current would hold 86 cases and break two bounds; retiring each in the commit that declares its successor holds 45. Slice f runs as three units.

## SEMULITH-P4-0412 (leaf P4-SYSTEM.20 slice e) — the atomic read crosses as its own kind, and contract version 4 admits device regions

LR and the AMOs now read through a boundary request of their own, answered exactly as a load is, so every guest observes what it did before. Contract version 4 lets a board declare device regions: a region answers loads and stores of its declared widths and refuses atomic reads, SC's permission check, fetches and page-table walks without side effect, and a new CPU guarantee says the hart reads at most once per explicit read. A census over every step of the 210 guests realizes it, and a device fixture shows each refusal becoming the right access fault.

## SEMULITH-P4-0411 (leaf P4-SYSTEM.20 slice e brief, correction) — AtomicLoad and contract version 4 land as one unit

The event-delivery rule lists the boundary's request kinds and the atomics checks assert load sequences, so the new kind could not enter without contract version 4 in the same commit; the brief's two-step split was withdrawn before the work began.

## SEMULITH-P4-0410 (leaf P4-SYSTEM.20, slice e brief) — the hart reads once, and an atomic read needs its own boundary kind

Measured over every step of the 210 guests: the hart issues a data read only for an explicit read instruction, at most once, and never for SC. But LR and AMOs read with an ordinary load request, so a device could not refuse an atomic access before its side-effecting read. The boundary gains an atomic read kind (e1), and contract version 4 admits device regions with the read-once guarantee (e2).

## SEMULITH-P4-0409 (leaf P4-SYSTEM.20 slice d) — the profile override selects the misaligned AMO for every case

The profile judges a misaligned AMO before translation, under the access fault; two cases selected that in overlays of their own, and every other case ran on the reference's default. The override now selects it, the two overlays are gone, and over the 44 cases the two configurations are byte-identical while the other 42 change by that one setting. No credit lapses; ten retained configuration effects that compared against the old override are now predicted stale until their cases are captured again.

## SEMULITH-XTASK-0092 (leaf XTASK.13 slice k) — the experiment-graph probe judges a frozen copy, not the live dossier

The first of PROFILE-CONSISTENCY's fragile probes: its three scope arms read a 8.4 KB frozen subset of the rv64gc dossier instead of the live one, so a damaged dossier no longer breaks the doctrine's self-test. Measured in copies: before, a deleted or garbled dossier file failed the probe; after, it reads 74/0 in every state, with the same counts and mutations. The XTASK turn after five feature units.

## SEMULITH-P4-0408 (leaf P4-SYSTEM.20 slice c) — the state table's medeleg narrows to 0xb3ff, and the engine moves

`medeleg` keeps a delegation bit only for causes the hart can deliver, as every retained configuration already said; the engine's state and definition mirrors regenerate, its tests pass, and the author and the engine still agree on every CSR. The recorded test runs that cover the engine now cover another, in both units, so `G-REGRESSION` and `G-PORTABILITY` read open until slice g runs them again. The report's own self-test no longer depends on the real unit's runs being current.

## SEMULITH-P4-0407 (leaf P4-SYSTEM.20 slice b2) — the author derives the reserved trap for what the profile leaves out

A CSR the state table does not declare, and a SYSTEM word the encoding does not decode, are reserved, and the laboratory traps a reserved instruction; the author now derives that trap instead of refusing, while still refusing what the profile has and it cannot derive. The probe compares 146 such accesses on both producers, none differing, with a control that restores the refusal. No guest's observations moved.

## SEMULITH-P4-0406 (leaf P4-SYSTEM.20, slice b2 brief) — what the author derives outside the profile, and what it keeps refusing

Measured: for 12 CSRs outside the state table and 8 SYSTEM words outside the encoding, the engine and the reference both trap, and the author refused all 20. The chapter calls such an access reserved, and the laboratory's `D-RESERVED-DECODE` makes a reserved instruction trap; so the author will derive that trap, while still refusing what the profile has and it cannot derive.

## SEMULITH-P4-0405 (leaf P4-SYSTEM.20 slice b1) — the expectations author writes medeleg, mtvec and stvec by the state table, and a probe holds it to the engine

The author stored `medeleg` whole and took the trap-vector MODE from bit 0 of any value. It now writes the three by the state table's fields with the engine's own rule. A new probe writes every CSR the author handles with chosen patterns on both the author and the engine: 9 of 100 cases differed before, none after, and `PROFILE-CONSISTENCY` runs it with a control that restores the old rule. No guest's observations moved.

## SEMULITH-P4-0404 (leaf P4-SYSTEM.20 slice a2) — a board's processor version is held to the unit's identity

The processor pin is unit, version and dossier digest, and the platform generator checked the unit and the digest but never the version. It now holds the version to the unit's `identity.sexp` and refuses a unit with none; two RED arms prove both. The closed `.15` to `.19` records and rows moved verbatim to archive part 38, which takes the P4 tree from 128,577 to 96,808 B.

## SEMULITH-P4-0403 (leaf P4-SYSTEM.20 slice a) — the version label leaves the pinned file, and the 42 credits it lapses are retired

`identity.sexp` in every profile now holds the version and status, which no case pins; `profile.sexp` and its schema lose them, and the report reads the identity. rv64gc is version 1, in development. The 42 case credits the move lapsed are retired (recoverable at a88b01a0) and their requirements read `planned`, so `CPU-SYSTEM` reads `incomplete` with four owned open axes until slice f; version 0 stays verifiable at `194437d6`. The report's decision controls no longer depend on the real unit's credits.

## SEMULITH-P4-0402 (leaf P4-SYSTEM.20, slice a brief) — a lapsed credit is a gate finding, so the slice that lapses one retires it

Measured on a clone: one comment line in `profile.sexp` makes the requirement-status derivation refuse, 42 drift and 42 findings, on every commit. The window's slices a to f therefore retire what they lapse, as a49-1 did, and slice f re-issues the 46 credits that stand at `194437d6`. The release identity becomes `identity.sexp` in every profile, since three have no `gate.sexp`.

## SEMULITH-AC-0099 (leaf ARTIFACT-CLEANUP.43) — the cleanup tools' usage text, which the book shows, says what is true today

Four usage blocks the book includes said that work finished on 2026-10-20 was pending and copied self-test counts the driver no longer held (100 outcomes where it measures 168); the toolbox and the doctrine row had the same drift. They now state the present and name the driver for the counts. Measured: editing a pinned source leaves selection approving 0 until the next capture, then 6 again.

## SEMULITH-AC-0098 (leaf ARTIFACT-CLEANUP.38) — the cleanup tree's completed checklists retire into a third ledger generation

The live narrative stood at 14,616 B, 129 B under the point where ordinary growth stops. Generation 3 retains df8f4043's live tree whole and its exact 15,120 B suffix, the chain re-derives generation 2's descriptor, and the live narrative is 2,814 B. The probe's latest-predecessor leaf count is re-pinned from 23 to 42, as `.23` re-pinned it from 19.

## SEMULITH-AC-0097 (leaf ARTIFACT-CLEANUP.41) — the fourteenth recurring cleanup

At 93 h, on a clean tree: the orphan act removed 21 directories (496,149,522 B), then 67 candidates planned and 6 captured Cargo incremental outputs (15,766,338 B) removed, residue 0. The 4 scratch repositories under `target/` are all known keepers: no landed unit left a clone.

## SEMULITH-XTASK-0091 (leaf XTASK.18) — the chain accepts a colon after the work-unit number, and says what it wants

`cargo xtask commit-unit` refused `SEMULITH-LC-0056: …`, which the commit-msg hook accepts, and its refusal gave no reason. It now accepts a space or a colon after the number, and a refusal prints the shape it wants and the first line it got. The XTASK turn after five feature units.

## SEMULITH-P4-0401 (leaf P4-SYSTEM.20) — the next pinned window is version 1: what each item lapses, and the label that should not

Measured on a throwaway clone: the expectations author, the state table and `profile.sexp` each lapse 42 of 46 credits; the override and the contract lapse none; the state table also moves the engine. The version label sits in a file every case pins, so the window first moves it out. Eight slices; version 1's hosted run needs a push. A stale goal clause I had written is corrected.

## SEMULITH-P5-0020 (leaf P5-BOARD.13) — a board on the accepted processor needs a processor contract that admits devices

Measured before composing: `rv64gc-lab-v0`'s effective contract has 10 environment assumptions, and `OB-GC-ENV-DATA-ACCESS` admits only main memory, with no MMIO. No board with a device composes version 0. The call: the device-region supersession rides in the next pinned window (`P4-SYSTEM.20`), and the netboard re-bases onto that version rather than a second board. `.13` is blocked on it.


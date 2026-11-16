# A dependency clone the project's own script creates under target/refs is project data, within four bounds

- **Type:** `decision`
- **Date:** `2026-11-16`
- **Status:** `active`
- **Owner / source:** `P4-SYSTEM.22`, `SEMULITH-P4-0426`. The open question recorded at `SEMULITH-P4-0425`, decided by the engineer under the director's ruling of 2026-11-16 ("Regarding the findings, it is yours to take any decisions and apply actions that need to be done, but it got to be sota, signoff and production-grade") and [`decision_findings-are-the-engineers-to-call.md`](decision_findings-are-the-engineers-to-call.md).
answers: May the project's own scripts write to a git clone they created under target/refs, such as the ACT4 sparse clone, given that the session rules treat every repository but this one as read-only?

## The question

Running the Zcd, Zicsr, Zicntr and Zifencei arch-test suites (`P4-SYSTEM.22`) means adding their paths to the sparse clone `target/refs/riscv-arch-test`. `scripts/fetch_act4.sh` does that with `git sparse-checkout add` at the unchanged pin, as `P4-SYSTEM.15` slices b and c did. The clone is a git repository of its own. The session rules say: "The only git repository you are allowed to amend anything is this project. Any other git repo shall be treat solely as strictly READ-ONLY." Read word for word, they could forbid the extension.

## What was measured

Read-only, on 2026-11-15:

- **Where it lives.** Under `target/`, which `.gitignore` ignores (`git check-ignore -v target/refs/riscv-arch-test` → `.gitignore:2:/target`), on the repository's volume.
- **Who writes to it.** One tracked script. `git grep -l 'refs/riscv-arch-test' -- scripts` lists `scripts/fetch_act4.sh`, the writer, and `scripts/run_act4_campaign.py`, which reads it, plus two frozen fixtures. No script commits, branches or pushes in it.
- **What it holds.** A blobless sparse clone at the pinned commit `e2216915…`. `fetch_act4.sh` refuses any other HEAD ("the pin moves by reviewed decision, never by a script"), so a write cannot change which commit's content the campaign reads.
- **Its remote.** `origin` is the public upstream for fetching. No `pushurl` is set, so a push would go to the upstream, which no credential here can write.
- **What the dossier says.** `profiles/rv64i-lab-v0/references.sexp` records the clone as "acquired (sparse partial)" under `target/refs`. It is the project's dependency store, and data-locality policy keeps every artifact the project owns there.

## The decision

The clone is **project data**: a dependency cache the project created, on the project's volume, the class the data-locality rule (§13) tells the project to own. The read-only rule (§21) protects other projects' repositories, from this project's siblings to the upstream itself, and none of them is written to. So `scripts/fetch_act4.sh` may extend the clone, within four bounds:

1. **Only tracked project scripts write to it,** and only to fetch objects and change its sparse paths. No commit, no branch, no rewrite of history.
2. **Only at the pinned commit.** The script already refuses another HEAD. A new pin is a reviewed decision, never a script's.
3. **It never pushes.** `P4-SYSTEM.22`'s fetch slice makes this mechanical: `fetch_act4.sh` sets the clone's push URL to one that cannot resolve, so even a mistaken `git push` from the clone cannot reach the upstream. A control proves the refusal.
4. **It stays under `target/`,** ignored, never tracked, and removable at any time: the script rebuilds it from the pin.

The same holds for any future dependency clone created by a project script under `target/refs`. A repository the project did not create is still read-only: sibling projects, submodules (public interfaces only), the policy sources the session rules name.

## Why not the alternatives

- **A tarball of the pinned commit, with no git at all.** It would sidestep the question. But the commit SHA is the campaign's identity: git verifies the content against it, and a tarball would need a new hash ledger to be as trustworthy. That costs more on every later use and buys nothing the four bounds do not.
- **A fresh clone per run.** It writes to a new repository each time, the same act, and costs a network fetch every time.

**Carried (2026-11-16, `P4-SYSTEM.22` slice a, `SEMULITH-P4-0428`):** bound 3 is mechanical. `scripts/fetch_act4.sh` sets the clone's push URL to `no-push://fetch-act4-disables-push`, a transport git has no helper for. A push URL covers only `git push origin`: measured, a push naming a URL still tried to connect. So the script also sets the `pushInsteadOf` of every network prefix (`https://`, `http://`, `ssh://`, `git://`, `git@`) to `no-push://`. Each run proves, offline, a dry-run push refused for that reason, to origin and to a URL under every prefix. Bound 1 is checked too: the clone's sparse paths must be exactly the ones the script declares, each suite counted at the pin. That brought in the two Misalign directories, added by hand on 2026-10-26, which the script had never declared. The controls are the script's `--self-test`, 14 arms, and three mutants that each miss by name.

## How to apply

- Extend the ACT4 clone only through `scripts/fetch_act4.sh`. `P4-SYSTEM.22`'s fetch slice adds the four suites to its sparse paths and census and disables push on the clone, with a control.
- Treat every repository the project did not create as read-only.

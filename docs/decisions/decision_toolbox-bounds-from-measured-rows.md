# The toolbox family's bounds, re-derived from its measured rows once the rows hold no counts

- **Type:** `decision`
- **Date:** `2026-11-16`
- **Status:** `active`
- **Owner / source:** `LIVE-CONTAINMENT.5`, `SEMULITH-LC-0058` (evidence target/live-containment/lc0058). Found `2026-11-10` by `P4-SYSTEM.18` slice b (`SEMULITH-P4-0396`), whose one new tool row took `docs/toolbox/` over its aggregate ceiling. Taken before `P4-SYSTEM.22` slice b, which adds a tool. The engineer's call under [`decision_findings-are-the-engineers-to-call.md`](decision_findings-are-the-engineers-to-call.md).
answers: What may a toolbox row say, and how large may the docs/toolbox/ family grow before it needs a new structure?

## What was measured

At `3c72036c` the family held 81,628 B of its 81,920 B aggregate ceiling, in 7 files. `guest-evidence.md` held 16,383 B of the 16,384 B per-part ceiling, and `governance.md` held 16,299 B. The bounds were derived at `LIVE-CONTAINMENT.3` (2026-10-06) from 76 rows at about 250 B each. The family has since grown to 207 rows, and 87 of them carried a number outside code spans.

Much of that was derived detail: a self-test's count of tests, controls, omissions or outcomes, which the tool prints itself, and port history, which the task trees keep. Two such counts were already wrong when the leaf was opened.

## The decision

1. **A row states the question the tool answers and how to invoke it, never a count the tool prints, and no port history.** Bounds and interfaces stay: exit codes, byte budgets, the modes a tool takes, and the leaf that owns a rule. Every row was stripped to that (81,628 → 79,605 B). A scan for a number or a number word before `tests`, `controls`, `omissions`, `outcomes`, `seams`, `arms`, `refusals`, `cases`, `steps`, `guests`, `files`, `pages` or `choices` now finds none (`grep`-style census in the leaf).
2. **The bounds, from the rows as they now stand** (207 rows, mean 353 B, p90 504 B, 7 files, the largest 16,148 B):

| Bound | Was | Now | Why |
| --- | --- | --- | --- |
| per-part | 16 KiB | 16 KiB | a family file stays readable in one sitting; a full family splits into a new one, as `div-evidence.md` and `guest-evidence.md` did |
| files: health / ceiling | 8 / 16 | 8 / 16 | unchanged; 7 files today |
| aggregate health | 40 KiB | 96 KiB | six full parts, about 270 rows; the old target had fired on every run since the family passed 40 KiB, so it warned of nothing |
| aggregate ceiling | 80 KiB | 128 KiB | eight full parts, about 360 rows; room for the next ten rows at p90 many times over, while still bounding the family to half its file ceiling's worth of full parts |

3. **The row is the surface's contract.** One row per tracked diagnostic (`TOOLBOX.md`), and the project added 131 tools in six weeks. A ceiling a stripped row set outgrows is a prompt for a new structure: a second-level index, or a family per milestone. It is not a reason to cut a tool's row.

## Why not the alternatives

- **Keep 80 KiB and strip harder.** The rows are now question and invocation. Stripping further would drop what makes a row findable, and it would buy about six rows.
- **Split a family and keep the aggregate.** Splitting moves bytes between files; the aggregate counts them all, so it would not make room.

## How to apply

- A new tool's row goes in its family's table with its question and its invocation, and no count.
- A family file at 16 KiB splits along a seam its rows already show, with `TOOLBOX.md`'s index naming the new family.
- When the aggregate nears 96 KiB, measure the rows again before raising anything.

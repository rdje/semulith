# Prepared steps land from a queue (2026-12-30)

- Status: in force
- Question: how does work go on that is finished and rehearsed but not landed, in whichever harness?

## Context

A landing runs every check of the project and takes 14 to 25 minutes. New models are finished faster than that. So each finished step is kept as a recipe, and a
script lands one after the other. On 2026-12-30 about forty steps wait. The user may continue this project in another harness at any time, and wants the repository
clean and ready for it.

## Decision

1. **A recipe is a folder** below `target/` with `apply.sh`, which edits the tree that it is started in, and `message.txt`, the message of the commit. Its other files are the sources of the new model, its tests and its records. The recipe is authored work: nothing else has it until it lands. So `target/` is not to be cleaned while steps wait.
2. **The list** is `target/queue/steps.txt`: a step's name and its folder, in the order in which they land. `target/queue/done.txt` has those that landed, and `target/queue/log.txt` says when.
3. **To go on**, from the root of the repository with a clean tree: `rm -f target/queue/stop target/queue/hold && bash target/queue/run.sh`. It applies the next recipe to the newest commit, runs the checks, commits, and takes the next one. It stops at the first failure and at the end of the list.
4. **To stop** between two steps: `touch target/queue/stop`. The tree is clean then. Nobody edits the tree while the queue runs.
5. **After a failure** `target/queue/restack-NAME.log` or `target/queue/land-NAME.log` has the reason. The recipe is repaired and not the tree. What was applied halfway goes to `git stash`, and the queue starts again.
6. **The state of the day** is `target/queue/HANDOFF.md`: what is running, which recipes are not in the list yet, what is proved of them, and what comes next. Whoever stops work brings it up to date first.
7. A recipe comes into the list only after a rehearsal on the stack of all recipes before it. There each of the 42 checks has to say `rc=0`, and the check of the staged files `8 runs, 0 refused`.

## Consequences

- No step depends on a conversation, on one harness or on its memory: the recipes, the list and the scripts are files of this clone.
- They are in ignored storage, so another clone does not have them. What waits there is lost with that disk. That ends for each step when it lands.
- Pushes stay as they are: `COMMIT.md` and `decision_push-cadence.md`.

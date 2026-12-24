# Why does a check say a text is missing when its own output shows the text?

answers: why does `printf … | grep -q` fail under pipefail although the text is there, and why only sometimes?

**Because `grep -q` leaves early, and `pipefail` then reports the writer's death.** `grep -q` exits at its first match. Bash's `printf` writes a multi-line text line by line. If the
writer still has lines to write when `grep` leaves, its next write gets SIGPIPE, it exits with 141, and under `set -o pipefail` the pipeline fails: found reads as
not found. Whether that happens depends on who runs first, so a quiet host passes and a busy one refuses now and then.

## Measured, 2026-12-24 (`XTASK.29`)

| Text | Writes | Missed by the pipe | Missed by a here-string |
| --- | --- | --- | --- |
| 1,129 bytes, 12 lines, quiet host | 12 | 0 of 4,000 | 0 of 4,000 |
| the same, the writer paused after its first line | 12 | 50 of 50 | 0 of 50 |
| 9,902 bytes, a reader that leaves after one read | many | 200 of 200 | not run |

## What to do

- Write `grep -qF "$want" <<<"$out"`. A here-string has no writer to kill.
- For a command's output: `grep -q x <<<"$(command)"`. With `-v`, test the text instead (`[ -n "$(… | grep -v x)" ]`), since a here-string of nothing is one empty line.
- Not `grep x >/dev/null`: GNU `grep` sees `/dev/null` and leaves at the first match as well.

An xtask test, `no_script_reads_a_pipe_with_grep_q_under_pipefail`, refuses the shape in every tracked shell script.

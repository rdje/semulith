# The tests of a class share one folder, which is put back between them

- **Type:** `decision`
- **Date:** `2026-12-31`
- **Status:** `active`
- **Owner / source:** `XTASK.36`, `SEMULITH-XTASK-0124` (evidence target/fsev). The user saw macOS's `fseventsd` at 33 GB of memory, with the computer's swap space used up, and another agent's report named our scratch folders as the source.
answers: Why may a test not build a folder of its own, what does it do instead, and how are file events counted?

## What was measured

- macOS makes an event for every file that is made, changed or removed. `fseventsd` keeps them in memory, and it had not given that memory back in four days.
- One commit of this project made 1,597,295 events below `target/` in 19 minutes. 88 % came from 20 places, nearly all of them the fixtures of probes that `PROFILE-CONSISTENCY` starts, about 1,600 times in a run.
- Reading makes no event. Neither a hard link nor a clone helps, since removing a folder makes one event for every file in it. What helps is to neither build nor remove.

## The decision

1. **One folder for a class.** `@reused_folder` (`scripts/reused_folder.py`) stands above the `setUp`, or above a method that `setUp` calls, that makes the folder. The first test builds it. Before each later test, every entry is compared with what was built, and only what differs is put back. Each test gets its own copy of the attributes.
2. **The file system decides what differs**, by kind, mode, inode, number of names, size and both times. A test need not say what it changed. A folder that cannot be put back is built anew.
3. **A module is still loaded for each test** where it was before: only the folder is shared.
4. **Nothing is tested less.** The number of tests, the planted mistakes and the expected lines are the same.
5. **It stays that way.** The xtask test `no_probe_makes_a_folder_for_every_test` refuses a script whose `setUp` makes a folder without it.

The tests and the complete gate make about 516,000 events now. A whole commit runs some checks twice and makes about 600,000 (counted while `713e0543` landed).

## How to apply

- **A new probe** that needs files puts `@reused_folder` above the method that makes the folder with `tempfile.TemporaryDirectory`, and registers the clean-up with `addCleanup`.
- **A big tree** inside `target/` that is made and thrown away is moved rather than copied, where both ends are ours.
- **To count:** `python3 -B scripts/file_events.py -- bash scripts/check_unit_books.sh`, for instance, prints how many events the command made and where. It needs no privilege.

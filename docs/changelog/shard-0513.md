# CHANGELOG shard — SEMULITH-BC-0002 … SEMULITH-BC-0001

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-BC-0002 (leaf BOARD-COMPOSE.2 slice a) — The registers of the parts are data, and boards are judged by them

Each of the eight devices has a file with its registers: place, size, widths and direction of access. A board is refused
now if a device's region is too small, begins at a wrong address or answers widths that no register has. A test loads
from and stores to every device and compares the models with these files.

## SEMULITH-BC-0001 (leaf BOARD-COMPOSE.1 slice a) — A list of rules that every board keeps

`python3 scripts/board_rules.py FILE` says which rules a board's description breaks, and why each rule is there. The list
has 35 rules with their sources; 29 are kept, each with a proof, and 6 are open, each with an owner. Four kinds of
broken board that passed before are refused now, among them two devices of one name.


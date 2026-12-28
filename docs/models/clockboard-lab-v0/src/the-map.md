# The generated map

`scripts/gen_board.py` derives this map from `board.sexp`, and the `BOARD-GEN` doctrine derives it again at every commit and refuses a
difference. It is the file `generated/profiles/clockboard-lab-v0/map.md`, included here, and `make sources` writes it. `hardware.sexp`, beside
it, has the same content for a program to read, and `map.rs` the plan that the machine is put together from.

{{#include ../../../../generated/profiles/clockboard-lab-v0/map.md}}

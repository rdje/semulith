# The generated map

`scripts/gen_board.py` derives this map from `board.sexp`, and the `BOARD-GEN` doctrine derives it again at every commit and refuses a
difference. It is the file `generated/profiles/virtboard-lab-v0/map.md`, included here, and `make sources` writes it. `hardware.sexp`, beside
it, has the same content for a program to read.

{{#include ../../../../generated/profiles/virtboard-lab-v0/map.md}}

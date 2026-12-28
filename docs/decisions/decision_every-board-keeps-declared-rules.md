# Every board keeps declared rules, and each rule has a source and a proof that it is kept

- **Type:** `decision`
- **Date:** `2026-12-28`
- **Status:** `active`
- **Owner / source:** `BOARD-COMPOSE.1` slice a, from the director's idea of `2026-12-24`: a tool that puts a board together only if its description keeps certain rules
answers: Which rules does a board's description have to keep, where are they written, and what refuses a board that breaks one?

## The fact / decision

1. **One catalogue**, `systems/board-rules-v0.sexp`: a record for each rule with what it says, why, where that comes from and who keeps it.
2. **A rule that is kept has a proof.** For the rules of `scripts/board_rules.py` and of the reader it is a control: a frozen board, broken in that point alone, is refused by that
   rule's name and by no other. For a rule that another tool keeps it is that tool's own control, by file and name.
3. **A rule that nothing keeps stands there as open**, with the leaf that will keep it and what a broken board does today. Silence about a gap is not allowed.
4. **The rules live where every board passes**: `gen_board.py` asks them before it writes anything. The project's crates have no reader for S-expressions
   (`docs/ARCHITECTURE.md` §1.1), so the command `semulith` does not judge a board's file by itself.

## Why

- Twelve boards that cannot work were tried on the generators before this. Four were refused. Eight passed both, among them one with two devices of one name, of which the map showed one.
- Five of our own controls expected a board to pass that had a serial port for its clock. A check without a list of its rules does not show what it does not ask.
- The same list is what a tool needs that makes boards (`BOARD-COMPOSE.4`, `.5`): what it makes keeps the rules, or breaks exactly one on purpose.

## How to apply

- A new rule: a record in the catalogue with its control, and a function of the same name in `scripts/board_rules.py`. `--check` refuses one without the other.
- A new kind of device that is a serial port, a clock or an interrupt controller joins the list of its kind there.
- A board that keeps all rules can be put together. Whether it is right is for its gate `BOARD` to say.

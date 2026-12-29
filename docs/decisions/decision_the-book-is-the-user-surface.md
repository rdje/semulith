# The book is what a user of Semulith sees

- **Type:** `decision`
- **Date:** `2026-12-29`
- **Status:** `active`
- **Owner / source:** the user, 2026-12-29: "Please always keep the codebase and the mdbook in sync, in lockstep, since the mdbook is the only user facing surface to
  SEMULITH". Tree `BOOK-APPARATUS`, leaf `.3`. It sharpens the directive of 2026-10-02 (`decision_mdbook-incremental-engaging`).

## The decision

What a user can do with Semulith, and what they can see of it, is in the book, and changes there in the same commit as in the code. What is only in the code, in a task tree or in the
change log does not exist for a user.

## Consequences

- The part "Using Semulith" of the project's book says how to begin and has every command, every option and every board. Tests of `semulith-cli` compare it with the program in both directions, so a commit that changes the
  one without the other fails.
- A step that adds something says in the book how it is used, with an example that was run, and what it does not do. A row in a list alone is not enough.
- A page in the book of one unit may have the details. The project's book has to lead there: it is where a user looks first.
- What the book tells a user to type is tried in a fresh clone when that text changes. The first such trial found that a clone does not build with the two lines that the co-simulation chapter gave.
- Statements about how far the project is stand in one place, or say where that place is. The introduction still spoke of a first board when there were five.

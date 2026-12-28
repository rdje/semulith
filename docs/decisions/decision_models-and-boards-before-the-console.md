# Models and boards come before the console page

- **Type:** `decision`
- **Date:** `2026-12-25`
- **Status:** `active`
- **Owner / source:** the user, on 2026-12-25, after they had watched Linux boot in the browser
answers: What is worked on next, and when does work on the console page go on?

## The fact / decision

The user's words: "please focus on SEMULITH product work, feature implementation, please do not work on the console anymore until later in the project. I saw Linux boot, perfect,
now I need you to model as much CPU, DSP, MCU, BOARD, ... as possible and also try create boards ARCHOGEN will be able to run on."

1. **The next unit of work is a model**: a processor, a microcontroller, a device or a board. Tools come when a model needs them.
2. **`LAB-BENCH.4`, the page with a console, is parked.** It goes on when the user asks for it.
3. **The rules of the boards and the parts' registers as data (`BOARD-COMPOSE`) go on**, because boards are made of them.

## Why

The page has shown what it was for. What the laboratory is worth is the number of its models and how well each one is proven, and ARCHOGEN needs boards that its software can run on.

## How to apply

- Between two leaves that could come next, take the one that adds a model or a board.
- `LAB-BENCH.4` stays `proposed` and says that it is parked; nothing else waits for it.

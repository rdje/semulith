# CHANGELOG shard — SEMULITH-CO-0005 … SEMULITH-CO-0004

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-CO-0005 (leaf COSIM.5 slice a) — A program on a board uses a timer that runs in NEXSIM

`semulith board run --design timer@0x60000000:12 --simulator COMMAND` puts a design at a free address of a board. The design runs in another simulator, and a program on the processor uses it
like any other device: it reads and writes its registers and sleeps until its interrupt. The processor waits as long as the design wants, and the rest of the board goes on.

The design can be a SystemVerilog file, which NEXSIM reads with PGEN's parser. A program ran 61,239 steps of the board with 1,802 accesses to NEXSIM's timer, built in and from its file, and everything it left is what it leaves
with Semulith's own model. A small device without a model works too. The book's new chapter "Co-simulation: a design on a board" explains every step, every limit and what could be better.

It is slow: a step of the board takes 951 microseconds, against 0.7 with the model. A run with a design cannot be saved. And a program that passes says little about the device: it noticed none of six planted
mistakes, and the comparison edge by edge found them all. 69 mistakes planted in Semulith's side were all caught, two of them only after a test had been made stricter.

## SEMULITH-CO-0004 (leaf COSIM.4) — Semulith's timer and NEXSIM's agree, edge by edge

Semulith and the event-driven simulator NEXSIM simulated together for the first time. Each had built the same small timer from one text, without a look at the other's work.
They agreed on the first run, and over 60,000 random steps: 129,903 clock edges with 14,933 reads and 1,611 interrupts. A second run of each program gave the same
answers word for word. Next, the timer becomes a part of a board, and a processor's program uses it while it runs in the other simulator.


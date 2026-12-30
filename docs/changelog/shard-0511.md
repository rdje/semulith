# CHANGELOG shard — SEMULITH-MC-0001 … SEMULITH-P5-0057

> Sharded from `CHANGELOG.md` under its 64 KiB ceiling (`doctrine/readme_routes.tsv`).
> Entries in a shard are **never edited after the shard** — git history is canonical.

## SEMULITH-MC-0001 (leaf MC-MULTICORE.1 slice a) — how several processor cores will run together

Semulith's processor has one core. We decided how several of them will work side by side on one memory: they take turns, and a run can always be repeated exactly. A trial with up to four cores showed that no work gets lost, and it showed that very short turns can leave one core waiting for ever, so turns are longer than that.

## SEMULITH-P5-0057 (leaf P5-BOARD.15 slice k) — A program by others runs on the second board

archogen is a sibling project that generates operating systems. Its first program, written for QEMU, now runs on our second board without a change and ends as it should.
On the way there the board showed two mistakes in it that QEMU cannot show, because in QEMU a character needs no time and a serial port no settings. Both are repaired at archogen.


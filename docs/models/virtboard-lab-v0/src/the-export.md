# The platform capability manifest

This is the board's description for a compatibility checker (`docs/ARCHOGEN_INTEGRATION.md` §3). `scripts/gen_platform.py` derives it from the board's
definition, the processor's dossier and the composed obligations, and `PLATFORM-GEN` derives it again at every commit and refuses a
difference. `make sources` writes it; it is not tracked.

What differs from the [first board's](../../netboard-lab-v0/src/the-export.md): this board offers a timer, with its device and its rate, and
the test device as a way to end a run.

Each facility says `offered`, `absent` or `limited`, so a missing one is stated and never left out. A compatible manifest proves neither that an
operating system is correct nor that the manifest matches the implementation, and no archogen tool reads this one yet.

```sexp
{{#include ../../../../generated/profiles/virtboard-lab-v0/platform.sexp}}
```

# ARTIFACT CLEANUP — last run

<!-- ANCHOR: latest -->
- `2026-12-07T10:35Z`: removed 5 orphan incremental session directories (1,448 files, 419,772,965 B: 4 under `target/debug/incremental`, 1 under the wasm target, all superseded `xtask` sessions) and 6 captured Cargo incremental `.bin` outputs (15,781,928 B) through the supported acts (fresh host census, guarded core, journal `complete`/`verified`); residue 0 each; 13 cache-named candidates (62,643,272 B) kept, unrecorded by any session, 12 of them new since AC0106, under no root not seen before; 4 scratch repositories under `target/`, every one a known keeper (`ARTIFACT-CLEANUP.50`, `SEMULITH-AC-0107`).
<!-- ANCHOR_END: latest -->

# ARTIFACT CLEANUP — last run

<!-- ANCHOR: latest -->
- `2026-12-02T12:03Z`: removed 36 orphan incremental session directories (2,098 files, 460,431,829 B: 30 under `target/debug/incremental`, 3 under the wasm target, 3 under `target/upstream/rustdoc-search-index`) and 6 captured Cargo incremental `.bin` outputs (15,781,930 B) through the supported acts (fresh host census, guarded core, journal `complete`/`verified`); residue 0 each; 43 cache-named candidates (361,004,601 B) kept, unrecorded by any session, 42 of them new since AC0105, under no root not seen before; 4 scratch repositories under `target/`, every one a known keeper (`ARTIFACT-CLEANUP.49`, `SEMULITH-AC-0106`).
<!-- ANCHOR_END: latest -->

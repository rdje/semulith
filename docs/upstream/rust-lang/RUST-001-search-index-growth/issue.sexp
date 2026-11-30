; issue.sexp — the single owner of this issue's identity and state (see the tracker's README: every index mirrors this
; file, and nothing in this directory points outside it).
;
; Raised upstream by a third party before we found it; we reproduced it independently, confirmed the report and its
; fix, and did not file a duplicate. We track it until our own re-run at a pin that carries the fix.

(issue
  (id "RUST-001")
  (project "rust-lang/rust")
  (title "rustdoc's search index grows on every re-documentation of an unchanged crate")
  (component "rustdoc: the search index written to target/doc/search.index/")
  (severity low)
  (state fixed-upstream)
  (blocks "")

  (affects
    (pin "rustc" "1.95.0")
    (pin "rustc" "1.98.0")
    (pin "rustc" "1.99.1")
    (pin "rustc" "1.100.0-nightly 2026-09-12"))
  (unaffected
    (pin "rustc" "1.90.0"))

  (upstream
    (issue "https://github.com/rust-lang/rust/issues/166236")
    (reported "2026-11-20")
    (fix "https://github.com/rust-lang/rust/pull/166420")
    (merged "2026-11-24")
    (milestone "1.102.0"))

  (fix
    (available yes)
    (validated-by-us no)
    (patch "")
    (upstream-fix "rust-lang/rust#166420, merged 2026-11-24, milestone 1.102.0")
    (evidence "not yet re-run: no toolchain carrying the fix is pinned here; repro.sh is the re-run"))

  (history
    (event (date "2026-11-30") (state fixed-upstream)
           (note "found 2026-11-25 as a 6 GiB rustdoc in our commit gate, measured 2026-11-30 (a 104 MB index made one
                  small crate take 16.6 s and a 7,158 MiB peak footprint); reproduced here on a standalone crate on
                  four toolchains, absent on 1.90.0 (bash repro.sh <toolchain> 10 <scratch>; outcomes in REPORT.md, the captured runs
                  untracked); the duplicate search found #166236 and its fix #166420, so no report was filed; our gate
                  documents from an empty output meanwhile"))))

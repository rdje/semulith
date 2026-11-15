;; hosted-matrix.sexp — the recorded hosted run of rv64gc-lab-v0's portability matrix: G-PORTABILITY's native
;; x86-64 and arm64 legs, on the service's own hardware. Frozen from one run's description, job logs and
;; artifacts by `scripts/hosted_matrix.py --record`, never typed. The service keeps those files for a
;; limited time; this record is what stays. `gate.sexp` names it with what it covers.
;; Re-derive, while the service still holds the run:
;;   python3 -B scripts/hosted_matrix.py --fetch 43659032609 --out target/hosted-matrix/43659032609
;;   python3 -B scripts/hosted_matrix.py --verify target/hosted-matrix/43659032609 --profile rv64gc-lab-v0

(hosted-matrix
  (for-gate G-PORTABILITY)
  (unit "rv64gc-lab-v0")
  (recorded "2026-11-15")
  (recorded-by "scripts/hosted_matrix.py --record DIR --profile rv64gc-lab-v0")
  (run (id "43659032609") (workflow "portability") (event "push") (head "becb13cc8ea0e7ec01e4e697b0a6c8844e487e53") (completed "2026-11-15T04:00:14Z"))
  (verdict "passed")
  (hosts
    (host (runner "macos-latest") (arch "arm64") (image "macos-26-arm64") (rustc "rustc 1.95.0 (59807616e 2026-04-14)")
          (tests "542 passed, 0 failed, in 14 suites")
          (manifest "sha256 0aaf081f941a5fb526ba5283f1e9948aa18729569902ee19378ad5e5bafaeafe over 210 guests"))
    (host (runner "ubuntu-latest") (arch "x86_64") (image "ubuntu-26.04") (rustc "rustc 1.95.0 (59807616e 2026-04-14)")
          (tests "542 passed, 0 failed, in 14 suites")
          (manifest "sha256 0aaf081f941a5fb526ba5283f1e9948aa18729569902ee19378ad5e5bafaeafe over 210 guests")))
  (agreement "the two hosts' manifests are byte-identical, and equal the digest profiles/rv64gc-lab-v0/portability.sexp records over the same guests")
  (miri (verdict "green") (tests "179 passed, 0 failed"))
  (cross-endian (verdict "green") (tests "179 passed, 0 failed")))

;; hosted-matrix.sexp — the recorded hosted run of rv64gc-lab-v0's portability matrix: G-PORTABILITY's native
;; x86-64 and arm64 legs, on the service's own hardware. Frozen from one run's description, job logs and
;; artifacts by `scripts/hosted_matrix.py --record`, never typed. The service keeps those files for a
;; limited time; this record is what stays. `gate.sexp` names it with what it covers.
;; Re-derive, while the service still holds the run:
;;   python3 -B scripts/hosted_matrix.py --fetch 51368485544 --out target/hosted-matrix/51368485544
;;   python3 -B scripts/hosted_matrix.py --verify target/hosted-matrix/51368485544 --profile rv64gc-lab-v0

(hosted-matrix
  (for-gate G-PORTABILITY)
  (unit "rv64gc-lab-v0")
  (recorded "2026-12-24")
  (recorded-by "scripts/hosted_matrix.py --record DIR --profile rv64gc-lab-v0")
  (run (id "51368485544") (workflow "portability") (event "push") (head "d2cb39e083db6decdd17f326514ebc014546d2e7") (completed "2026-12-23T21:13:49Z"))
  (verdict "passed")
  (hosts
    (host (runner "macos-latest") (arch "arm64") (image "macos-26-arm64") (rustc "rustc 1.95.0 (59807616e 2026-04-14)")
          (tests "584 passed, 0 failed, in 15 suites")
          (manifest "sha256 d90453069e267bfee5ef68bc54e660522af1786a054b4b9c65a4e42bb274164e over 210 guests"))
    (host (runner "ubuntu-latest") (arch "x86_64") (image "ubuntu-26.04") (rustc "rustc 1.95.0 (59807616e 2026-04-14)")
          (tests "584 passed, 0 failed, in 15 suites")
          (manifest "sha256 d90453069e267bfee5ef68bc54e660522af1786a054b4b9c65a4e42bb274164e over 210 guests")))
  (agreement "the two hosts' manifests are byte-identical, and equal the digest profiles/rv64gc-lab-v0/portability.sexp records over the same guests")
  (miri (verdict "green") (tests "179 passed, 0 failed"))
  (cross-endian (verdict "green") (tests "179 passed, 0 failed")))

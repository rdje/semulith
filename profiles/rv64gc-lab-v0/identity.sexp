;; identity.sexp — the release identity of rv64gc-lab-v0 (schema/identity.sexp; P4-SYSTEM.20 slice a).
;; The label no case pins. Validate with
;;   python3 scripts/check_sexp_schema.py profiles/rv64gc-lab-v0/identity.sexp schema/identity.sexp
;; Version 0 is the dossier at commit 194437d6, accepted there (decision_release-rv64gc-lab-v0.md);
;; version 1 is the dossier at commit 88a438c7, accepted there (decision_release-rv64gc-lab-v0-version-1.md) and
;; qualified the same day (decision_the-applicable-arch-test-suites.md); version 2 is accepted since
;; 2026-12-23 (decision_release-rv64gc-lab-v0-version-2.md).

(identity (unit "rv64gc-lab-v0") (version "2") (status development))

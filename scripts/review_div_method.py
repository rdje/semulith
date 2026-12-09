#!/usr/bin/env python3
"""Read-only finite DIV method review; complete policy qualification stays pending.

The selected capture origin is a reviewed historical fact, not independent
execution attestation. Current producer/declaration/byte owners and the supplied
native record establish the computed findings. No reference is launched.
"""

from __future__ import annotations

import argparse
from dataclasses import asdict, dataclass
import hashlib
import json
from pathlib import Path
import sys

sys.dont_write_bytecode = True

import capture_div as A
import matched_gpr_adequacy as Adequacy


ROOT = Path(__file__).resolve().parent.parent
# The checker's own code, reached from review_div_method. The excerpt extractor is a producer root (the capture's
# manifest pins it) but no checker code imports it since a44-2c bound excerpts to the case's own authority.
SOURCE_MODULES = frozenset((*(A.Review.REVIEWED_MODULES - {"retain_div_statement"}),
                            "matched_gpr_adequacy", "review_div_method"))
# The retained, captured cases this review reads. They live here, in a consumer no case pins, so
# adding the next captured case does not invalidate any declaration (a42av).
# a42ax: the m-forms capture (a42aw) retained in e775705; P4-SYSTEM.14 a44-5: the M case re-captured as v4 under the
# declaration-as-data manifest (declared 177b43a1, captured 3c464095); P4-SYSTEM.14 a43b-2e: the M case re-captured once
# more as v5, its control declared (declared 7b1a8f44, captured 2988d6a2; traces byte-identical to v4's); P4-SYSTEM.14 a43e-5: as v6
# in the window that opens SSTC (declared 18a09566, captured 178f9c6c; traces byte-identical to v5's). P4-SYSTEM.14 a49-3: as v7, in the window that carries fetch faults
# (declared 3b24bd52, captured 57544407; traces byte-identical to v6's). P4-SYSTEM.20 f2: as v8, in version 1's window
# (declared 8a50b9c5, captured 5c3d6737; traces byte-identical to v7's). P4-SYSTEM.23 d: as v9, in the CSR set's window
# (declared d79080c1, captured 9964e697; traces byte-identical to v8's). Earlier versions are retained history, reviewed by nothing. The default case keeps its named pins (the method probe's synthetic copy re-pins them).
RETAINED_CASE_ID = "rv64gc-m-forms-v9"
SOURCE_DECLARATION_COMMIT = "d79080c118f7bfcdea84093a7ea71163dfe89fe9"
RETAINED_CAPTURE_COMMIT = "9964e697fe896f2af2d62e850c8ba337e94e7085"
MEASURED_SHA256 = "041ee291058c8939732b68d22c6b3bcba339abe8f14ba53ee22758f94840215a"
MEASURED_BYTES = 16943
TOTAL_BYTES = A.Unit.Evaluation.Q.MAX_READ_BYTES


@dataclass(frozen=True)
class RetainedCapture:
    """Where one retained case was declared and captured, and its measured record: reviewed historical facts."""
    declaration_commit: str
    capture_commit: str
    measured_sha256: str
    measured_bytes: int


# P4-SYSTEM.14 a43a-2f: one row per reviewed capture, each case's own pins; a case without a row is unsupported.
RETAINED_CAPTURES = {
    RETAINED_CASE_ID: RetainedCapture(SOURCE_DECLARATION_COMMIT, RETAINED_CAPTURE_COMMIT, MEASURED_SHA256, MEASURED_BYTES),
    # The CSR set's window (P4-SYSTEM.23 c, d): the 42 successors declared in d79080c1 and captured once in 9964e697, the
    # 41 renewed ones' traces byte-identical to their predecessors'; the predecessors are listed on retired-cases.md. In the
    # order their predecessors stood.
    "rv64gc-xlen-forms-v6": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "4b92b5a9ec7457d1b5de1ab9822aecd06fb5cc8ae1b4aef6e96c6bc284dd5b49", 14980),
    "rv64gc-csr-set-v5": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "bac2a63bdd21f64733c7ac7a977d539fdf813073d6997136c6da55ace9c0eb16", 32961),
    "rv64gc-zicntr-v5": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "d1e5785a23f0aa9d4a6cb7da3699cb1edb601f3cc2b019d42c325f19e6a9e2e6", 24163),
    "rv64gc-sstc-v4": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "c218d8dfed6b021bc90d2eda99d937248c318a0f16af19058d671eb3615048c1", 22241),
    "rv64gc-alu-imm-v4": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "69737510261103b580a32ca4ca745e54adcacb33b498921b33b5df2dca4f1ba7", 13251),
    "rv64gc-alu-reg-v4": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "21b2e09f9d51f9dee05c720a13a35db0199d43072fb7a12bb54cead87a654142", 12154),
    "rv64gc-lui-auipc-v4": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "7e3da4e51148c425a71f976ef745cd4e5e354c727ee1ca9a7944eb4988f8029d", 12201),
    "rv64gc-jalr-lsb-v4": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "81b981b802129586e501d7cd718430a244123ac0b426d7333deeb5b9b1260206", 12476),
    "rv64gc-no-delay-slots-v4": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "e94958545c49058520beb1314c432ee1e7cc9ae1c88e0eb80828921607ec63bd", 13753),
    "rv64gc-shamt-v4": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "d3facde5d3f0077596fba2785904a739e937b58422583a9cbbfefb58b13c66bb", 13497),
    "rv64gc-wsuffix-v4": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "df78bb3e3cc699f22dd3e83cd8883f4ce0a30f35501e7f505fc1b4b4499e2e55", 12951),
    "rv64gc-load-ext-v4": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "4275cf6e841b067876b3db1922467ad0912ccb439034ba88b63eaeb054fdc5a6", 12832),
    "rv64gc-load-x0-v4": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "e7996e8d3637c65a492f737e8e7dc1864a668986932c17caa2cc0a540e609ad3", 14719),
    "rv64gc-ecall-ebreak-v4": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "b2624771a9b44a98eb3705db2cbb96801c20b623300e8045720f6d6b1953bb82", 17655),
    "rv64gc-csr-access-v4": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "4e289cd82dfcf3e173e5e2987ec102c28e1deda5ceedd6d13ed30e0ea58c5f38", 17178),
    "rv64gc-counters-v4": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "91cd0f712f17037232bbf2a206c166156947b7484f2a0b8b749934f7cae0d5a0", 12150),
    "rv64gc-fencei-v4": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "a2fd2ee9a8cb7924fc7c4e98df9ee848c3c2614a9934e942807f017a88575de2", 11052),
    "rv64gc-ialign-16-v4": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "100eb2be30f02d25502a301ac87dd785d64ae82d18941b62f36db308d4a06a86", 11405),
    "rv64gc-atomics-v3": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "d67fdce4b8640e148c0d9a58a971423261664e97cc2cafb3467f6136c88d66b2", 27721),
    "rv64gc-c-forms-v3": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "dd60e7e304b3b11420a51480de908b0d9349fcd2757400adf2d33542c5bfef3a", 23555),
    "rv64gc-f-forms-v3": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "ab8692c09baf8b88d753ef79505b517ead999648e8abd970e2700c4737597f03", 33297),
    "rv64gc-d-forms-v3": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "8ee8d88d62963321826e3f835a8dbd1592e518bbb1919fb2099e62e7aeedbfd5", 34607),
    "rv64gc-svade-v3": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "b36ed2f916d881675d369bcb85f260791c59f8e1a05916db87091e90556a397f", 13822),
    "rv64gc-atomic-misalign-v3": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "c3a19679c7e030b40bf70e098bdaaa87196e1b7bc3cf6864a86228197c81e686", 17750),
    "rv64gc-fault-priority-v3": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "35da3efd843bcaee647f2108bcfd693f2fe3c6fa25650f0dc9d67ca5a0a412ee", 21562),
    "rv64gc-priv-modes-v3": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "7552e00e0f1dca75062aaac66cf038d1add617619794d0d8f11d4989bd219c9a", 13782),
    "rv64gc-sv39-v3": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "b54e12bf6c337a6f6a73a970c9080d6ec787e5a303a44229f4b8c89aa2171a9c", 12765),
    "rv64gc-reservation-v3": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "c8018a7a2d57b9d19dbea59dc4ba49663b18184b5214936ddde9aa1ea4ce0c69", 17095),
    "rv64gc-sc-deterministic-v3": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "7823d09a1c2748fed4aa22d971b9d79e82f0b55b93fde4615bc7f923795a9e35", 16274),
    "rv64gc-composition-v3": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "6dbddb530a345a22a0008dfec4101a1e8e0cfe9304ab4f7c3a207867d2cdbbbd", 12769),
    "rv64gc-ext-closure-v3": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "e5f0b34e797eb67c803a6c165fe00601f1cbc9d8e97b18f2dea0c5f02bbcc4fc", 12981),
    "rv64gc-priv-revision-v3": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "2aa03eddc5bbb2f46ac8dbe43ca1cb79b2322b030d3e61124e69e20a54f4f554", 11259),
    "rv64gc-rvwmo-v3": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "b90c75af58658a7f1a735999dc9dfb317020ffa3f58b5b3f89ec1305632e25f3", 12483),
    "rv64gc-priv-insns-v3": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "44c4e3c1ded1280143d34cc47161a48f48ff6e0f33e4f27377783a9bc0480994", 10682),
    "rv64gc-priv-forms-v3": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "dba67742940bc72e972071c56fb9c13ddf85f263997cbe7ba1560aedf7db743a", 16584),
    "rv64gc-no-h-v3": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "d0846acf1948ec56650879521c7a76483314ef552cf21980d803bf8a292940d0", 10785),
    "rv64gc-no-pmp-v3": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "19bcd23b243523d60dc46178b91c46fe77d71e52724870d4b110f213db1b371b", 10960),
    "rv64gc-endian-v3": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "865d818bcc5634fe9f4ec9e6990082a06144dc2dd1c46269ce711f9fdb4510be", 11568),
    "rv64gc-fence-v3": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "694b27816eed3815f8800efd11a4886b36e4d339fadc4a02ac1dea21d3657b3f", 12448),
    "rv64gc-walk-implicit-v3": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "97afb8ce418081bb6a6bda31e16078e535183bf7a05907dc813962983997ce40", 11507),
    "rv64gc-partial-progress-v3": RetainedCapture(
        "d79080c118f7bfcdea84093a7ea71163dfe89fe9", "9964e697fe896f2af2d62e850c8ba337e94e7085",
        "8eb1c9a9d3fe02fe79db8c581dd109fa9e00dee173be115e33196de3098f9aaa", 15978),
}


@dataclass(frozen=True)
class SourceIdentity:
    object: str
    byte_size: int
    sha256: str


@dataclass(frozen=True)
class MethodCheck:
    disposition: str
    reason: str
    policy_disposition: str = "pending"
    replay_disposition: str = "not-checked"
    case_id: str = RETAINED_CASE_ID
    record_disposition: str | None = None
    capture_binding: str | None = None
    evaluation_disposition: str | None = None
    read_limit: int = TOTAL_BYTES
    charged_read_bytes: int = 0
    authenticated_files: int | None = None
    authenticated_bytes: int | None = None
    snapshot_bytes: int | None = None
    record_sha256: str | None = None
    planned_sha256: str | None = None
    evidence_key: str | None = None
    missing_findings: tuple[str, ...] = ()
    checker_disposition: str | None = None
    checker_sources: tuple[SourceIdentity, ...] = ()
    origin: tuple[tuple[str, str], ...] = ()
    supported_claims: tuple[str, ...] = ()


class _Stopped(Exception):
    def __init__(self, disposition, reason):
        self.disposition = disposition
        self.reason = reason
        super().__init__(reason)


class _ReadBudget:
    """Reserve before each public reader; failed calls retain their full allowance."""

    def __init__(self, limit):
        self.limit = limit
        self.charged = 0

    @property
    def remaining(self):
        return self.limit - self.charged

    def snapshot(self, kind, record, expected=None):
        allowance = min(A.SMALL_BYTES, self.remaining)
        self.charged += allowance
        snapshot = A.Artifacts.read_snapshot(ROOT, kind, record, max_bytes=allowance)
        if type(snapshot) is not A.Artifacts.Snapshot or type(snapshot.pin) is not A.Artifacts.PinResult:
            raise _Stopped("refused", "native reader returned an invalid result")
        pin = snapshot.pin
        if pin.disposition != "matched":
            disposition = {"mismatch": "stale", "unavailable": "unavailable", "refused": "refused"}.get(pin.disposition)
            if disposition is None:
                raise _Stopped("refused", "native reader returned an unknown disposition")
            raise _Stopped(disposition, record["path"] + ": " + pin.reason)
        if (type(snapshot.data) is not bytes or type(pin.byte_size) is not int
                or pin.byte_size != len(snapshot.data) or not 0 <= pin.byte_size <= allowance
                or (pin.record_kind, pin.record_id, pin.path, pin.sha256)
                != (kind, record["id"], record["path"], record["sha256"])):
            raise _Stopped("refused", "native snapshot differs from selected bounded pin")
        if expected is not None and snapshot.data != expected:
            raise _Stopped("refused", "native predeclaration differs from reviewed generator")
        self.charged -= allowance - pin.byte_size
        return snapshot.data

    def evaluate(self, raw, declaration):
        allowance = self.remaining
        self.charged += allowance
        result = A.Unit.Evaluation.evaluate_retained_unit(
            ROOT, raw_experiment=raw, scope=declaration.authorities.scope,
            current_candidate=dict(declaration.authorities.reference.fields),
            reviewed_inputs=declaration.inventory, author_review=declaration.author,
            impact_review=declaration.impact,
            property_authority=declaration.authorities.property_authority,
            case_id=declaration.authorities.case_id, max_read_bytes=allowance)
        if type(result) is not A.Unit.Evaluation.EvaluationCheck:
            raise _Stopped("refused", "retained evaluator returned an invalid result")
        authentication = result.authentication
        if authentication is not None:
            if (type(authentication) is not A.Unit.Evaluation.AuthenticationSummary
                    or type(authentication.charged_read_bytes) is not int
                    or not 0 <= authentication.charged_read_bytes <= allowance
                    or type(authentication.authenticated_bytes) is not int
                    or not 0 <= authentication.authenticated_bytes <= authentication.charged_read_bytes):
                raise _Stopped("refused", "evaluator read receipt exceeds delegated allowance")
            self.charged -= allowance - authentication.charged_read_bytes
        # Before authentication, partial manifest reads have no complete receipt.
        # Keep the reservation rather than inventing a smaller failed-read charge.
        return result


def _measured_record(case_id, retained):
    """The reviewed capture's measured record, pinned by its row: the capture origin both review paths read."""
    return dict(id="measured-experiment", path=A.prefix(case_id) + "/measured-experiment.sexp",
                sha256=retained.measured_sha256, byte_size=retained.measured_bytes)


def _stale_declaration_route(budget, case_id, retained):
    """Ask whether a capture the producer refuses to prepare is stale (P4-SYSTEM.14 a43b-2b); return if it is not.

    A declaration retained before a43b-2b names no control id/statement, so the producer refuses to prepare it and
    the regenerated declarations cannot name the first moved one. Staleness is a moved pin (a42as), so it is measured
    on the capture's own manifest instead, read through the measured record's dependency-manifest pin: the pins of the
    declaration's route (the case file and its schema, the inputs a preparation reads first) are re-checked in order
    and the first that moved stops the review `stale`, naming it. When none moved, the refusal stands.
    """
    measured = budget.snapshot("observation", _measured_record(case_id, retained))
    experiments = [form for form in A.S.parse(measured.decode()) if form[0] == "experiment"]
    graphs = A.S.children(experiments[0], "verification") if len(experiments) == 1 else []
    pins = [item for item in (A.S.children(graphs[0], "input") if len(graphs) == 1 else [])
            if A.S.field(item, "role") == "dependency-manifest"]
    if len(pins) != 1:
        raise _Stopped("refused", "measured record names no single dependency manifest")
    manifest = budget.snapshot("input", dict(id="dependency-manifest", path=str(A.S.field(pins[0], "path")),
                                             sha256=str(A.S.field(pins[0], "sha256"))))
    documents = [form for form in A.S.parse(manifest.decode()) if form[0] == "dependencies"]
    if len(documents) != 1:
        raise _Stopped("refused", "dependency manifest is not one dependencies form")
    rows = {str(A.S.field(item, "path")): (str(A.S.field(item, "id")), str(A.S.field(item, "sha256")))
            for item in A.S.children(documents[0], "input")}
    for path in A.Review.declaration_paths(A.P.reviewed_case(case_id)):
        if path in rows:
            budget.snapshot("input", dict(id=rows[path][0], path=path, sha256=rows[path][1]))


def review_method(*, case_id=RETAINED_CASE_ID, max_read_bytes=TOTAL_BYTES) -> MethodCheck:
    """Check one reviewed retained case without Git, acquired caches or a binary.

    One inclusive128MiB native/evaluation allowance and the existing16MiB evaluator
    snapshot ceiling apply. Producer/authority preparation retains its published
    separate limits; the checker import census uses one8MiB pass and a recheck.
    These bounds do not describe peak RAM, loaded-code attestation or an atomic set.
    """
    if type(case_id) is not str or not 0 < len(case_id) <= 256:
        return MethodCheck("refused", "invalid bounded case selector")
    if case_id not in RETAINED_CAPTURES:
        return MethodCheck("unsupported", "no reviewed capture for selected case", case_id=case_id)
    retained = RETAINED_CAPTURES[case_id]
    if type(max_read_bytes) is not int or not 0 <= max_read_bytes <= TOTAL_BYTES:
        return MethodCheck("refused", "invalid method read allowance")
    if max_read_bytes == 0:
        return MethodCheck("refused", "method artifact allowance is zero", read_limit=0)
    budget = _ReadBudget(max_read_bytes)
    sources = None
    source_review_complete = False
    binding = evaluation = None

    def finish(disposition, reason, missing=()):
        identities = ()
        checker_disposition = None
        if sources is not None and not source_review_complete:
            checker_disposition = "unavailable" if disposition == "unavailable" else "refused"
        elif sources is not None:
            try:
                sources.recheck()
            except OSError as error:
                checker_disposition = disposition = "unavailable"
                reason = "checker source recheck: " + type(error).__name__
            except A.Review.ReviewError as error:
                checker_disposition = disposition = "refused"
                reason = "checker source recheck: " + str(error)
            else:
                checker_disposition = "matched"
                identities = tuple(SourceIdentity(path, len(data), hashlib.sha256(data).hexdigest())
                                   for path, data in sorted(sources.data.items()))
        authentication = None if evaluation is None else evaluation.authentication
        case = A.P.reviewed_case(case_id)
        return MethodCheck(
            disposition, reason, case_id=case_id,
            record_disposition=None if evaluation is None else evaluation.record.disposition,
            capture_binding=None if binding is None else binding.disposition,
            evaluation_disposition=None if evaluation is None else evaluation.disposition,
            read_limit=max_read_bytes, charged_read_bytes=budget.charged,
            authenticated_files=None if authentication is None else len(authentication.files),
            authenticated_bytes=None if authentication is None else authentication.authenticated_bytes,
            snapshot_bytes=None if authentication is None else authentication.snapshot_bytes,
            record_sha256=None if binding is None else binding.record_sha256,
            planned_sha256=None if binding is None else binding.planned_sha256,
            evidence_key=None if binding is None else binding.evidence_key,
            missing_findings=missing, checker_disposition=checker_disposition, checker_sources=identities,
            origin=(("reviewed_source_declaration", retained.declaration_commit),
                    ("reviewed_retained_capture", retained.capture_commit),
                    ("trust", "reviewed tracked collector and capture procedure; no independent execution attestation")),
            supported_claims=tuple(item.statement for item in case.properties))

    try:
        if ROOT != A.ROOT or ROOT != A.Review.ROOT or ROOT != A.V.ROOT:
            raise _Stopped("refused", "method owners do not share the selected runtime root")
        sources = A.Review.Snapshots(ROOT)
        A.Review.import_census(sources, roots=frozenset({"review_div_method"}), reviewed=SOURCE_MODULES)
        source_review_complete = True
        try:
            declaration = A.prepare_capture(case_id)
        except A.AuthorityError:
            _stale_declaration_route(budget, case_id, retained)  # stops `stale` on a moved pin of the route
            raise
        context = Adequacy.freeze_review(
            planned_experiment=declaration.planned_experiment, dependencies=declaration.dependencies,
            scope=declaration.authorities.scope,
            current_candidate=dict(declaration.authorities.reference.fields),
            inventory=declaration.inventory, impact_review=declaration.impact, case_id=case_id)
        for name, payload in A.declaration_files(declaration):
            budget.snapshot("input", dict(id=name, path=A.prefix(case_id) + "/" + name,
                                          sha256=hashlib.sha256(payload).hexdigest()), expected=payload)
        measured = budget.snapshot("observation", _measured_record(case_id, retained))
        binding = Adequacy.bind_measured_capture(context, measured)
        if binding.disposition != "matched":
            return finish(binding.disposition, binding.reason)
        raw = next(form for form in A.S.parse(measured.decode()) if form[0] == "experiment")
        del measured
        evaluation = budget.evaluate(raw, declaration)
        finding = Adequacy.assess_findings(context, binding, evaluation)
        return finish(finding.disposition, finding.reason, finding.missing)
    except _Stopped as error:
        return finish(error.disposition, error.reason)
    except A.CaptureUnavailable as error:  # its own words name the repository path that is absent (GEN-UNTRACK.3 b2)
        return finish("unavailable", f"{type(error).__name__}: {error}")
    except OSError as error:
        return finish("unavailable", type(error).__name__)
    except (Adequacy.AdequacyError, A.AuthorityError, A.Review.ReviewError,
            A.F.ArtifactError, A.R.RecordRefused, A.Inputs.ReviewError,
            A.Author.AuthorReviewError, A.Impact.ImpactReviewError, A.Change.ImpactError,
            A.K.SchemaError, A.S.SexpError, A.C.CatalogRefused, A.D.DossierError,
            A.I.IdentityError, A.P.PropertyError, UnicodeError, KeyError, IndexError,
            TypeError, ValueError, RecursionError) as error:
        return finish("refused", str(error))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--case", default=RETAINED_CASE_ID)
    parser.add_argument("--max-read-bytes", type=int, default=TOTAL_BYTES)
    args = parser.parse_args()
    result = review_method(case_id=args.case, max_read_bytes=args.max_read_bytes)
    payload = json.dumps(asdict(result), indent=2)
    if len(payload.encode("utf-8")) > A.SMALL_BYTES:
        print(json.dumps(dict(disposition="refused", reason="method diagnostic exceeds65536 bytes")))
        return 1
    print(payload)
    if result.disposition == "satisfied":
        return 0
    return 2 if result.disposition in {"unavailable", "unsupported"} else 1


if __name__ == "__main__":
    sys.exit(main())

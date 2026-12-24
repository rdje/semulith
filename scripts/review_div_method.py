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
# (declared d79080c1, captured 9964e697; traces byte-identical to v8's). P4-SYSTEM.26 d: as v10, in version 3's window
# (declared a3f16890, captured 14f7fdbe; traces byte-identical to v9's). Earlier versions are retained history, reviewed by nothing. The default case keeps its named pins (the method probe's synthetic copy re-pins them).
RETAINED_CASE_ID = "rv64gc-m-forms-v10"
SOURCE_DECLARATION_COMMIT = "a3f16890b51ce06dbcfdf07829df446b2813ed7d"
RETAINED_CAPTURE_COMMIT = "14f7fdbe332fbca188c94a81d878bb911a103e59"
MEASURED_SHA256 = "51b477dc8ab841dd19a8cdc6ccd4e8f1c33ecf29df77041062def81012a2bc16"
MEASURED_BYTES = 16970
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
    # Version 3's window (P4-SYSTEM.26 c, d): the 42 cases declared in a3f16890 and captured once in 14f7fdbe, the traces of all but the CSR
    # case byte-identical to their predecessors', which retired-cases.md lists. In the order their predecessors stood.
    "rv64gc-xlen-forms-v7": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "9e74b7cbd727a6c75ee1ce657df2c54a07446e92b3653f780e5271a1b2e1005f", 14980),
    "rv64gc-csr-set-v6": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "14550fc8da6e901dfd5e269ad005948ed1b738a7b272f4346abfd5a6c06954da", 33359),
    "rv64gc-zicntr-v6": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "8f0bbaeccbee210ef24563c1bd61836c13b5ea55203efb016c0c3ec19f0c4b79", 24163),
    "rv64gc-sstc-v5": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "d7e5709c31e7724ad7fcbabb6e85c444d23c12b76295fff8331e1ae275ce16ca", 22241),
    "rv64gc-alu-imm-v5": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "ae00e957fb174d5a8fffed5a7108565b46dd2b40bad7c5fd65b69222a10e4cdd", 13251),
    "rv64gc-alu-reg-v5": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "c38a2f0b6c644bdb80efd9cb6a0b6fa1d144e0e6f5e579eba720d65b098687e8", 12154),
    "rv64gc-lui-auipc-v5": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "e2b520b6dc64fce9b80b4c841d2bfba7a69a8aab4f22f901e14eda97b28ec2c4", 12201),
    "rv64gc-jalr-lsb-v5": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "4406c16ca8d058ce6cde78111e69d014eaa55f713748815dfb34b26e242e5a12", 12476),
    "rv64gc-no-delay-slots-v5": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "6bf0d703e75a1f907715982c96008b7a8d156bdc22ffd279387f8a91f132ac8c", 13753),
    "rv64gc-shamt-v5": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "a2117560505e780621117584230ac19c8ed7091dde1818558886d1daf6eb46a1", 13497),
    "rv64gc-wsuffix-v5": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "8d5761dfa92cca269d44c790dfc15d2e1404f93693cde351f02ee1ec3ce94238", 12951),
    "rv64gc-load-ext-v5": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "aa70cbaf7d1d3eb2fa9ab0ad32880355226862a136b8fb4a79e0a02759685e27", 12832),
    "rv64gc-load-x0-v5": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "90ea878fe5778221b9bc53e5f9b3ce7ce2a6232536db803bd379442fe4267fba", 14719),
    "rv64gc-ecall-ebreak-v5": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "f88780208aef62ee912d7573ea9fb6afef10199d519f4bbe21b97b5ce7bf335a", 17655),
    "rv64gc-csr-access-v5": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "ebb3ac960952fcaa3d6408cb71a35be863404786fd7ae1ebcdcd0aabb70904bd", 17178),
    "rv64gc-counters-v5": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "ffe18ea94589c026e294c3cc98f4d443e82b79425948ed6fc2a20f026b1c4355", 12150),
    "rv64gc-fencei-v5": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "4037bd83d49bbbea8d1102ff65e79b40b6fd5729ceefb487fad93f19f06f51cd", 11052),
    "rv64gc-ialign-16-v5": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "339483b384ea142fe05cfbb8b837401015717af394789410e483eb7c1dd75f08", 11405),
    "rv64gc-atomics-v4": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "7c46a7fb85b0c8c7fd81c264f301d3de500d1e9536d40949e0fce247df430266", 27721),
    "rv64gc-c-forms-v4": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "bb3967b0c31d1a9915e3650c2a2fc77772aa02458f0c81e3f511670f6fabfffc", 23555),
    "rv64gc-f-forms-v4": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "613b61728feccaf9a12e5259fd37377ff8b6f1bf75951c30f457d3d268e4dc76", 33297),
    "rv64gc-d-forms-v4": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "d34784d6b6f4789a12e5d5d07326f46a792ad121e88188e3706025c04379a83d", 34607),
    "rv64gc-svade-v4": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "20e2e9b43419430303c92db941e750a565aca508beddb681c2625916dff11bb5", 13822),
    "rv64gc-atomic-misalign-v4": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "dde5ca49afd89a1245745e7afc2e4a76d53223f4431126b6cdee94981c99affa", 17750),
    "rv64gc-fault-priority-v4": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "e72ea5abeaa4c2971b4a06e15b60641f344fa6cdec2a88990a0db3dc5aec8e0d", 21562),
    "rv64gc-priv-modes-v4": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "dd874f2a832b0517104619c89426685ad0862f249773717e4bacd6ca2761d7ad", 13782),
    "rv64gc-sv39-v4": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "dc394166438d3255a2210d915b99d3b176a19f33df980948929a5e147d58f264", 12765),
    "rv64gc-reservation-v4": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "8c5299b6ddff4168e732f11745131b4073558bb11abe4816d389e215b89809dd", 17095),
    "rv64gc-sc-deterministic-v4": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "abe86ee186220dc3cb9c9f87f622c3cda6008aa4266dbc25c3716cce3bbb471b", 16274),
    "rv64gc-composition-v4": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "0755ab2d365ccc649320dcdb084342e924fc48b1846ad42b4c2a674edd386a83", 12769),
    "rv64gc-ext-closure-v4": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "ac80b457de3181b017f69e8694278fa30b4fd2c93c7af954db0801546bd81e16", 12981),
    "rv64gc-priv-revision-v4": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "86b59b18bde7bfeaf4448ff6044e701b11d88dbae657db77c53f7b34f9472e1e", 11259),
    "rv64gc-rvwmo-v4": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "245861ae913ad54385436c717a1de8e07089f00dd0322949bf912ff7382f7114", 12483),
    "rv64gc-priv-insns-v4": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "5bd78e27f12985f5a500b75ed9f3c860a8ba62f0c68fcabbc7dde81859d0bb52", 10682),
    "rv64gc-priv-forms-v4": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "49b7634f96c887b9997f77e5e733af86d0d0f40a856343378264c7dce54de9fc", 16584),
    "rv64gc-no-h-v4": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "501290fe011dd4fcd5552e82eb22dacba887bc95b8a3be83d70763305fea496f", 10785),
    "rv64gc-no-pmp-v4": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "0d291849830f6ac985cc1c63bcdd153a11a837e465527a8817c5f9601cc1e731", 10960),
    "rv64gc-endian-v4": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "d208ee0323ea90d976095d29e5ac3b676b74cbde70ec329012a2ef541016d78b", 11568),
    "rv64gc-fence-v4": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "71e103bd784b5b56e0260625ac4c566f43662cf986a27e2ff9837324636af35f", 12448),
    "rv64gc-walk-implicit-v4": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "224234a9f7800f4c3eac84fbb8f871b9714a445c1f01b8213c7250b2e4d33524", 11507),
    "rv64gc-partial-progress-v4": RetainedCapture(
        "a3f16890b51ce06dbcfdf07829df446b2813ed7d", "14f7fdbe332fbca188c94a81d878bb911a103e59",
        "0bce9b6d092bea618e5766286cbaf38df0ea1e7302b67da014f6b03f9ed94461", 15978),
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

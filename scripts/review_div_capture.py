#!/usr/bin/env python3
"""Review the proposed first DIV capture's producers and exercised data loaders.

This read-only diagnostic has an explicit source-reviewed population. It does not
produce a manifest, run Sail, prove arbitrary Python dependency completeness or
qualify evidence. A source edit still needs review even with identical imports.
"""

from __future__ import annotations

import argparse
import ast
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import platform
import re
import stat
import subprocess
import sys
from unittest.mock import patch

ROOT = Path(__file__).resolve().parent.parent
FILE_BYTES = 1024 * 1024
TOTAL_BYTES = 8 * 1024 * 1024
MODULE_LIMIT = 64
ROOT_MODULES = frozenset(
    {
        "matched_gpr_unit_collector",
        "matched_gpr_evaluation",
        "derive_rv64gc_expectations",
        "retain_div_statement",
        "capture_div",
    }
)
REVIEWED_MODULES = frozenset(
    """capture_div change_impact check_sexp_schema compare_traces derive_rv64gc_expectations
    dossier_sexp expectations_text experiment_artifacts experiment_verification
    effective_contract matched_gpr_artifacts matched_gpr_case matched_gpr_collector matched_gpr_comparison
    matched_gpr_evaluation matched_gpr_execution matched_gpr_expected_author
    matched_gpr_files matched_gpr_identity matched_gpr_image matched_gpr_impact
    matched_gpr_input_review matched_gpr_leaf matched_gpr_manifest
    matched_gpr_property matched_gpr_receipt matched_gpr_relations
    matched_gpr_source_image matched_gpr_unit_collector record_catalog records_sexp
    retain_div_statement review_div_capture riscv_asm run_rv64gc_sail sexp spec_c specfp""".split()
)
REVIEWED_EXTERNALS = frozenset(
    """__future__ argparse ast collections contextlib copy csv dataclasses decimal errno
    fractions functools hashlib itertools json math os pathlib platform re shutil
    signal stat struct subprocess sys tempfile time tomllib unittest""".split()
)
FRAGMENTS = ("a", "c", "d", "f", "m", "rv64i", "system", "zicntr", "zicsr", "zifencei")
DATA_PATHS = frozenset(
    [
        f"definitions/riscv/{name}{suffix}.sexp"
        for name in FRAGMENTS
        for suffix in ("", ".sem")
    ]
    + [
        f"profiles/rv64gc-lab-v0/{name}.sexp"
        for name in ("encoding", "profile", "state")
    ]
    + [
        f"schema/{name}.sexp"
        for name in (
            "expectations",
            "matched-gpr-dependencies",
            "references",
            "sail-gpr-capture",
        )
    ]
)
AUTHORITY_PATHS = frozenset(
    [
        f"profiles/rv64gc-lab-v0/{name}.sexp"
        for name in (
            "requirements", "contract-obligations", "contract-v0.obligations",
            "contract-v1.obligations", "contract", "sources", "references",
        )
    ]
    + [
        f"schema/{name}.sexp"
        for name in (
            "requirements", "contract-obligations", "contract", "sources", "references",
        )
    ]
    + ["crates/semulith-verify/src/contract_checks_rv64gc.rs"]
)
GUEST = "profiles/rv64gc-lab-v0/guests/m-forms.s"  # the default case's guest; guest_path() for any case
CASE_SCHEMA = "schema/matched-case.sexp"  # validates every case's declaration; declaration_paths() for any case
PRIMARY = "profiles/rv64gc-lab-v0/retained/div-statement.html"  # the M cases' excerpt; a case's own are its required inputs
RETAINED_INPUTS = 8  # a case's normative-source excerpts, at most
# The one original publication a retained excerpt's wrapper names (retain_div_statement.py and its siblings write it).
PUBLICATION = re.compile(rb"Original page SHA256: <code>([0-9a-f]{64})</code>")
POLICY = "profiles/rv64gc-lab-v0/EVIDENCE_POLICY.md"
SELF = "scripts/review_div_capture.py"
PRINCIPAL_CODE = frozenset(
    {"scripts/matched_gpr_unit_collector.py", "scripts/run_rv64gc_sail.py"}
)


class ReviewError(ValueError):
    """The proposed population or exercised context cannot be confirmed."""


def require(condition, reason):
    if not condition:
        raise ReviewError(reason)


def canonical(path):
    require(type(path) is str and 1 <= len(path) <= 4096, "invalid relative path")
    parts = PurePosixPath(path)
    require(
        not parts.is_absolute()
        and parts.as_posix() == path
        and path != "."
        and ".." not in parts.parts
        and "\\" not in path
        and ":" not in path
        and not any(ord(c) < 32 or 127 <= ord(c) <= 159 for c in path),
        "noncanonical relative path",
    )
    return parts.parts


class Snapshots:
    """Bounded trusted-repository reads; no cross-repository/volume traversal.

    Runtime imports and the exercised schema tools have their own I/O. These
    snapshots bound this diagnostic's direct reads, not Python process memory.
    """

    def __init__(self, root):
        self.root = root.resolve(strict=True)
        self.device = self.root.stat().st_dev
        self.data = {}
        self.total = 0

    def read(self, relative):
        parts = canonical(relative)
        path = self.root
        for index, part in enumerate(parts):
            path /= part
            info = path.lstat()
            require(not stat.S_ISLNK(info.st_mode), "symlink in reviewed path")
            require(info.st_dev == self.device, "reviewed path crosses a volume")
            if index < len(parts) - 1:
                require(
                    stat.S_ISDIR(info.st_mode), "reviewed parent is not a directory"
                )
                require(
                    not os.path.lexists(path / ".git"),
                    "reviewed path crosses a Git boundary",
                )
        require(stat.S_ISREG(info.st_mode), "reviewed input is not a regular file")
        require(
            0 <= info.st_size <= FILE_BYTES, "reviewed input exceeds per-file bound"
        )
        require(
            self.total + info.st_size <= TOTAL_BYTES, "review exceeds aggregate bound"
        )
        with path.open("rb") as stream:
            opened = os.fstat(stream.fileno())
            require(
                (opened.st_dev, opened.st_ino) == (info.st_dev, info.st_ino),
                "input replaced",
            )
            payload = stream.read(info.st_size)
            after = os.fstat(stream.fileno())
        end = path.lstat()

        def signature(item):
            return (
                item.st_dev,
                item.st_ino,
                item.st_size,
                item.st_mtime_ns,
                item.st_ctime_ns,
            )

        require(
            signature(info) == signature(after) == signature(end),
            "input changed during review",
        )
        require(len(payload) == info.st_size, "reviewed input size changed")
        self.total += len(payload)
        return payload

    def pin(self, relative):
        if relative not in self.data:
            self.data[relative] = self.read(relative)
        return self.data[relative]

    def recheck(self):
        # A second independent allowance; total direct reads are at most16 MiB.
        self.total = 0
        for path, data in sorted(self.data.items()):
            require(self.read(path) == data, "reviewed bytes changed: " + path)


def import_census(snapshots, *, roots=ROOT_MODULES, reviewed=REVIEWED_MODULES):
    pending = list(sorted(roots))
    seen, edges, external = set(), set(), set()
    while pending:
        name = pending.pop()
        if name in seen:
            continue
        require(len(seen) < MODULE_LIMIT, "module population exceeds bound")
        require(name.isidentifier(), "invalid project module name")
        seen.add(name)
        path = f"scripts/{name}.py"
        tree = ast.parse(snapshots.pin(path), filename=path)
        for node in ast.walk(tree):
            if isinstance(node, ast.ImportFrom):
                require(
                    node.level == 0 and node.module is not None,
                    "relative import needs review",
                )
                imports = [node.module]
            elif isinstance(node, ast.Import):
                imports = [alias.name for alias in node.names]
            else:
                imports = []
            if isinstance(node, ast.Call):
                called = (
                    node.func.id
                    if isinstance(node.func, ast.Name)
                    else getattr(node.func, "attr", "")
                )
                require(
                    called
                    not in {"__import__", "import_module", "spec_from_file_location"},
                    "dynamic import needs review",
                )
            for imported in imports:
                base = imported.split(".")[0]
                if (snapshots.root / "scripts" / (base + ".py")).exists():
                    require(imported == base, "project package import needs review")
                    edges.add((name, base))
                    pending.append(base)
                else:
                    require(
                        not os.path.lexists(snapshots.root / "scripts" / base),
                        "project package import needs review",
                    )
                    require(
                        base in REVIEWED_EXTERNALS,
                        "unreviewed external import: " + base,
                    )
                    external.add(base)
    require(
        seen == set(reviewed), "project module population differs from reviewed set"
    )
    return tuple(sorted(seen)), tuple(sorted(edges)), tuple(sorted(external))


def check_data_population(observed):
    require(
        set(observed) == DATA_PATHS,
        "exercised data population differs from reviewed set",
    )


def declaration_paths(case):
    """A reviewed case's declaration and the schema that validates it: pinned children of its manifest.

    The declaration is the case's own file, so a new case's declaration touches no other case's pins.
    """
    import matched_gpr_case as Case

    return (Case.case_path(case.case_id), CASE_SCHEMA)


def child_paths(modules, case):
    import matched_gpr_artifacts as F

    paths = (
        ({f"scripts/{name}.py" for name in modules} - PRINCIPAL_CODE)
        | DATA_PATHS
        | set(declaration_paths(case))
        | {item.path for item in case.required_inputs}
        | {POLICY, SELF}
    )
    require(len(paths) <= F.MANIFEST_INPUTS, f"proposed manifest exceeds {F.MANIFEST_INPUTS} children")
    return tuple(sorted(paths))


def guest_path(case):
    """The tracked guest source a reviewed case runs; the retained case's is GUEST."""
    return "profiles/rv64gc-lab-v0/guests/" + case.program


def exercise_loaders(source, snapshots, case=None):
    # Imports are ordinary, explicit and already covered by the producer census.
    import sexp as S
    import matched_gpr_image as G
    import derive_rv64gc_expectations as Author
    import matched_gpr_artifacts as F
    import matched_gpr_comparison as C
    import matched_gpr_identity as I
    import experiment_verification as V
    import matched_gpr_property as P

    if case is None:
        case = P.reviewed_case(P.CASE_ID)
    observed = []
    original = S.read_file

    def read(path):
        relative = Path(path).relative_to(snapshots.root).as_posix()
        # Reject an unreviewed read BEFORE delegating to the real loader.
        require(relative in DATA_PATHS, "unreviewed data read: " + relative)
        snapshots.pin(relative)
        observed.append(relative)
        return original(path)

    for loader in (F._schema, C._schema, I._schema, V._schema):
        loader.cache_clear()
    with patch.object(S, "read_file", read):
        image = G.build_guest_image(source, program=case.program, entry=0x80000000)
        derived = Author.derive_snapshot(
            source, program=case.program, instructions=case.instructions
        )
        F._schema("capture")
        F._schema("dependencies")
        C._schema()
        I._schema()
        V._schema()
    check_data_population(observed)
    require(
        image.payload_sha256 == derived.payload_sha256, "image/author payload differs"
    )
    require(
        image.payload_size == derived.payload_size, "image/author payload size differs"
    )
    require(len(derived.steps) == case.instructions, "author boundary budget differs")
    for item in case.properties:
        step = derived.steps[item.witness.step_n]
        require(
            dict(step.writes).get(int(item.witness.register[1:])) == item.expected_value,
            "reviewed property value differs: " + item.property_id,
        )
    return {
        "data_paths": sorted(set(observed)),
        "read_calls": len(observed),
        "image_bytes": image.image_size,
        "image_sha256": image.image_sha256,
        "payload_bytes": image.payload_size,
        "payload_sha256": image.payload_sha256,
        "boundaries": len(derived.steps),
    }


def check_declaration(case, snapshots):
    """The reviewed case is the one its pinned declaration bytes declare."""
    import matched_gpr_case as Case
    import matched_gpr_property as P

    path = declaration_paths(case)[0]
    try:
        declared = P._declared_case(Case.read_document(snapshots.data[path].decode("utf-8"), path))
    except (Case.CaseError, UnicodeDecodeError) as error:
        raise ReviewError("pinned case declaration refused: " + str(error)) from None
    require(declared == case, "reviewed case differs from its pinned declaration")


def check_retained_input(case, data):
    """Bind each curated excerpt's bytes and the original publication it names to the case's own authority.

    `data` maps each required input's path to its reviewed bytes. A case is accepted on its declared authority,
    not on a source this module knows (P4-SYSTEM.14 a44-2c): each excerpt is a normative source retained under
    the case's profile, its bytes are its pin, and the one publication its wrapper names is the case's source
    publication — which the authority review holds equal to the current source catalogue. An excerpt is never
    its own publication.
    """
    inputs = case.required_inputs
    require(type(inputs) is tuple and 1 <= len(inputs) <= RETAINED_INPUTS, "normative source population changed")
    require(
        len({item.input_id for item in inputs}) == len({item.path for item in inputs}) == len(inputs),
        "normative source population changed",
    )
    require(
        case.authority.source_id not in {item.input_id for item in inputs}
        and case.authority.source_sha256 not in {item.sha256 for item in inputs},
        "original publication authority changed",
    )
    for item in inputs:
        require(
            item.role == "normative-source"
            and item.path.startswith("profiles/" + case.profile_id + "/retained/"),
            "retained source identity changed",
        )
        payload = data.get(item.path) if type(data) is dict else None
        require(type(payload) is bytes, "retained source bytes unavailable: " + item.path)
        require(hashlib.sha256(payload).hexdigest() == item.sha256, "retained source pin differs")
        require(
            PUBLICATION.findall(payload) == [case.authority.source_sha256.encode()],
            "original publication authority changed",
        )


def exercise_authorities(snapshots, case=None):
    """Review the selected current-view loader without making its views inputs.

    The public authority owner keeps its own snapshot/tool-I/O contract. This
    trace covers its ordinary Path.open calls and process boundary, not arbitrary
    Python I/O. The independently reviewed namespace is checked before opens.
    """
    import capture_div as A
    import matched_gpr_property as P

    if case is None:
        case = P.reviewed_case(P.CASE_ID)
    require(
        set(A.VIEW_PATHS) == AUTHORITY_PATHS,
        "authority view declaration differs from reviewed set",
    )
    observed = []
    original = Path.open

    def opened(path, *args, **kwargs):
        try:
            relative = Path(path).relative_to(snapshots.root).as_posix()
        except ValueError:
            raise ReviewError("authority open leaves reviewed root") from None
        require(relative in AUTHORITY_PATHS, "unreviewed authority read: " + relative)
        mode = args[0] if args else kwargs.get("mode", "r")
        require(not any(flag in mode for flag in "wax+"), "authority write refused")
        # All reviewed views were pinned before tracing; this is a cached lookup.
        snapshots.pin(relative)
        observed.append(relative)
        return original(path, *args, **kwargs)

    def denied_process(*args, **kwargs):
        raise ReviewError("authority review attempted a process")

    with patch.object(Path, "open", opened), patch.object(
        subprocess, "Popen", denied_process
    ):
        context = A.review_authorities(case.case_id, case)
    require(set(observed) == AUTHORITY_PATHS, "authority read population differs")
    require(
        type(context) is A.CurrentAuthorities and type(context.views) is tuple
        and len(context.views) == len(AUTHORITY_PATHS), "invalid authority facts",
    )
    require(
        all(type(view) is A.ViewIdentity for view in context.views),
        "invalid authority view fact type",
    )
    require(
        type(context.scope) is A.V.Scope
        and type(context.reference) is A.I.ReferenceIdentity
        and type(context.property_authority) is A.P.PropertyAuthority,
        "invalid selected authority component types",
    )
    require(
        {view.path for view in context.views} == AUTHORITY_PATHS,
        "returned authority view population differs",
    )
    for view in context.views:
        expected_role = (
            "schema-tool" if view.path.startswith("schema/") else
            "registry-tool" if view.path.endswith(".rs") else "current-catalogue"
        )
        require(
            type(view.byte_size) is int
            and view.byte_size == len(snapshots.data[view.path])
            and view.sha256 == hashlib.sha256(snapshots.data[view.path]).hexdigest()
            and view.role == expected_role,
            "authority view pin differs from reviewed snapshot",
        )
    require(
        context.property_authority == case.authority and context.case_id == case.case_id,
        "authority facts differ from reviewed DIV case",
    )
    result = A.report(context)
    require(
        result["canonical_capture"] is False and result["qualification"] is False,
        "authority report claimed execution or qualification",
    )
    return dict(
        data_paths=sorted(set(observed)), open_calls=len(observed), context=result
    )


def review(case_id=None):
    """Review the producers for one reviewed case; the retained case when none is named."""
    import matched_gpr_artifacts as F
    import matched_gpr_property as P

    case = P.reviewed_case(P.CASE_ID if case_id is None else case_id)
    guest = guest_path(case)
    require(case.case_id != P.CASE_ID or guest == GUEST, "retained guest constant differs from its case")
    snapshots = Snapshots(ROOT)
    modules, edges, external = import_census(snapshots)
    children = child_paths(modules, case)
    for path in (*children, guest, *sorted(AUTHORITY_PATHS)):
        snapshots.pin(path)
    check_declaration(case, snapshots)
    require(
        len(snapshots.data[guest]) == case.source_size
        and hashlib.sha256(snapshots.data[guest]).hexdigest() == case.source_sha256,
        "guest differs from reviewed case",
    )
    check_retained_input(case, {item.path: snapshots.data[item.path] for item in case.required_inputs})
    exercised = exercise_loaders(snapshots.data[guest], snapshots, case)
    authorities = exercise_authorities(snapshots, case)
    snapshots.recheck()
    files = [
        {"path": path, "bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()}
        for path, data in sorted(snapshots.data.items())
    ]
    return {
        "disposition": "pending",
        "canonical_capture": False,
        "qualification": False,
        "case_id": case.case_id,
        "guest": guest,
        "module_roots": sorted(ROOT_MODULES),
        "modules": list(modules),
        "import_edges": edges,
        "external_imports": external,
        "exercised": exercised,
        "authorities": authorities,
        "proposed_children": children,
        "counts": {
            "modules": len(modules),
            "data_files": len(DATA_PATHS),
            "authority_files": len(AUTHORITY_PATHS),
            "all_data_files": len(DATA_PATHS | AUTHORITY_PATHS),
            "declaration_files": len(declaration_paths(case)),
            "children": len(children),
            "child_limit": F.MANIFEST_INPUTS,
            "reviewed_files": len(files),
            "reviewed_bytes": sum(row["bytes"] for row in files),
        },
        "files": files,
        "runtime": {
            "python": platform.python_version(),
            "implementation": platform.python_implementation(),
            "os": platform.system(),
            "kernel": platform.release(),
            "arch": platform.machine(),
        },
        "limits": {
            "file_bytes": FILE_BYTES,
            "per_pass_bytes": TOTAL_BYTES,
            "passes": 2,
        },
        "limitations": [
            "source review still required after code edits",
            "loader trace covers only declared route",
            "current authority views are not flat execution inputs",
            "public authority snapshots/tool I/O remain separate from outer snapshots",
            "native declarations, reference execution and full policy require separate verification",
        ],
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--review", action="store_true", required=True)
    parser.add_argument("--case", default=None, help="a reviewed case id (default: the retained case)")
    args = parser.parse_args()
    try:
        result = review(args.case)
    except OSError as exc:
        reason = str(exc).replace(str(ROOT) + os.sep, "")
        print(json.dumps({"disposition": "unavailable", "reason": reason}))
        return 2
    except (ReviewError, ValueError, SyntaxError, RuntimeError) as exc:
        print(json.dumps({"disposition": "refused", "reason": str(exc)}))
        return 1
    print(json.dumps(result, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())

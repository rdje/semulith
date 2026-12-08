#!/usr/bin/env python3
"""A captured case's concise outcome, `evidence/<case>/outcome.sexp`: written once from the local bytes, checked on every read.

A capture's bytes stay local and ignored (decision_captured-evidence-stays-local.md, GEN-UNTRACK.3). This record is what the
repository keeps in their place: the receipt's verdicts, the digest and size of every produced file and reference capture, the
command that produced each class of file, and whether a replay regenerates each file (schema/case-outcome.sexp).

  --write --case ID [--case ID ...] | --write --all
          derive each record from the local bytes and create it exclusively. A case whose capture is incomplete, that
          holds a file no class owns, or that already holds a record is refused. Each file's replay is measured here, by
          this checkout's own tools: prepared inputs through `prepare_div_inputs.py --verify`, declarations through
          `capture_div.py --declare`; a class that needs the reference binary is `reference-binary` when its inputs replay
          offline, `unavailable` otherwise.
  --check [--case ID ...] [--replay]
          every case (or each named): a record re-derives from the bytes that are present, part for part, and an absent
          file reads `unavailable`. A capture with no record, a file no record lists, a differing byte, a symlink and a
          record that does not re-derive are findings. `--replay` also measures each file's replay again.
  --regenerate [--case ID ...]
          the one regeneration step a clone without the captured bytes needs: every absent file a record calls
          `offline` is rebuilt by its class's tool, must equal its record, and is created exclusively. A case declared
          and not yet captured holds no record: its prepared inputs are rebuilt the same way and must equal the pins
          in its declaration, then its declarations, which its capture derives again and holds to that. A present
          file is never touched, and nothing is written for a class whose rebuilt bytes differ: that refuses, but in
          a recorded case no credit names, which is named STALE (its pinned inputs moved since its capture).

A record marks its case as captured: `retain_div_capture.py`, `capture_guarded.py`, `measure_config_effect.py` and
`measure_walk_trace.py` ask `recorded()` and capture nothing for a case that holds one, its bytes present or not. So the
record is written last, once every capture of the case (its runs, its effect, its walk) is on disk, in the same unit.

Exit: 0 written, or checked with no finding; 1 a finding, or a write refused; 2 unreadable input.
"""
from __future__ import annotations

import argparse
from dataclasses import dataclass, field
import datetime
import hashlib
import json
from pathlib import Path
import subprocess
import sys
from typing import Callable

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
if str(HERE) not in sys.path:
    sys.path.insert(0, str(HERE))
import check_sexp_schema as K  # noqa: E402
import records_sexp as R  # noqa: E402
import sexp as S  # noqa: E402

ROOT = HERE.parent
RECORD = "outcome.sexp"
CASE_FILE = "case.sexp"
SCHEMA = "schema/case-outcome.sexp"
RECORD_BYTES = 65536
FILE_BYTES = 16 * 1024 * 1024  # the credit path's pin read limit
RUN_KINDS = ("baseline", "repeat", "control")
DECLARED = ("planned-experiment.sexp", "dependencies.sexp", "authorities.sexp")
OBSERVED = tuple(f"{kind}.{suffix}" for kind in RUN_KINDS for suffix in ("trace", "stdout", "stderr", "receipt.sexp"))
RESULT = ("measured-experiment.sexp", "verification.json")
RECEIPT_FORMAT = "div-capture-verification-v1"
CLASSES = ("prepared", "declared", "observed", "result", "effect", "walk")
CAPTURED = ("observed", "result", "effect", "walk")  # what a capture writes; its presence without a record is a finding
NEEDS_BINARY = ("observed", "result", "effect", "walk")
COMMANDS = {
    "prepared": "python3 -B scripts/prepare_div_inputs.py --case {case} --write",
    "declared": "python3 -B scripts/capture_div.py --declare --case {case}",
    "observed": "python3 -B scripts/capture_guarded.py --case {case} --declaration-commit {commit}",
    "result": "python3 -B scripts/capture_guarded.py --case {case} --declaration-commit {commit}",
    "effect": "python3 -B scripts/measure_config_effect.py --case {case}",
    "walk": "python3 -B scripts/measure_walk_trace.py --case {case}",
}
REPLAYS = ("offline", "reference-binary", "unavailable")


class OutcomeRefused(Exception):
    """A record that cannot be written, or read, exactly; nothing was written."""


def _reference_tools():
    """The tools that own the reference captures' names and re-derive their outcomes. Imported here, not at load: they
    import this module for its never-rerun guard, and so does retain_div_capture.py, whose controls copy only its modules."""
    import measure_config_effect as Effect
    import measure_walk_trace as Walk
    return Effect, Walk


def _require(condition, reason: str) -> None:
    if not condition:
        raise OutcomeRefused(reason)


def record_path(root: Path, case_id: str) -> Path:
    return Path(root) / "evidence" / case_id / RECORD


def recorded(root: Path, case_id: str) -> bool:
    """Whether the case holds an outcome record: a captured case, whether or not its bytes are present."""
    path = record_path(root, case_id)
    return path.exists() or path.is_symlink()


# --------------------------------------------------------------------------- the inventory

@dataclass(frozen=True)
class Inventory:
    """Where each class of a case's files lives, by repository path."""

    case_id: str
    profile_id: str
    paths: dict  # class -> tuple of repository paths


def _relative(root: Path, path: Path) -> str:
    return path.relative_to(root).as_posix()


def _case_form(root: Path, case_id: str) -> list:
    """The case's one reviewed declaration form, naming this case."""
    case_path = Path(root) / "evidence" / case_id / CASE_FILE
    _require(case_path.is_file() and not case_path.is_symlink(), f"{case_id}: no reviewed declaration at evidence/{case_id}/{CASE_FILE}")
    try:
        forms = S.parse(case_path.read_text("utf-8"), str(case_path))
    except (S.SexpError, UnicodeError, OSError) as error:
        raise OutcomeRefused(f"{case_id}: its declaration does not read: {error}") from error
    cases = [form for form in forms if isinstance(form, list) and form and str(form[0]) == "case"]
    _require(len(cases) == 1, f"{case_id}: its declaration holds {len(cases)} case forms, not one")
    form = cases[0]
    _require(str(S.field(form, "id", case_id)) == case_id, f"{case_id}: its declaration names another case")
    return form


def inventory(root: Path, case_id: str) -> Inventory:
    """The case's classes and paths, from its reviewed declaration and the reference tools' own naming."""
    root = Path(root)
    Effect, Walk = _reference_tools()
    form = _case_form(root, case_id)
    profile_id = str(S.field(form, "profile_id", case_id))
    _require(profile_id == Effect.Prep.PROFILE, f"{case_id}: profile {profile_id} is not the one the reference tools serve")
    prepared = tuple(str(S.field(item, "name", case_id)) for item in S.children(form, "prepared"))
    _require(prepared and len(set(prepared)) == len(prepared), f"{case_id}: its declaration names no distinct prepared inputs")
    base = f"evidence/{case_id}/"
    paths = dict(prepared=tuple(base + name for name in prepared), declared=tuple(base + name for name in DECLARED),
                 observed=tuple(base + name for name in OBSERVED), result=tuple(base + name for name in RESULT),
                 effect=tuple(_relative(root, path) for path in Effect.effect_paths(root, case_id)),
                 walk=tuple(_relative(root, path) for path in Walk.walk_paths(root, case_id)))
    return Inventory(case_id, profile_id, paths)


def _digest(root: Path, path: str) -> tuple[str, int]:
    target = Path(root) / path
    _require(not target.is_symlink(), f"{path}: a symlink, not a regular file")
    _require(target.is_file(), f"{path}: not a regular file")
    size = target.stat().st_size
    _require(size <= FILE_BYTES, f"{path}: above the {FILE_BYTES}-byte read limit")
    return hashlib.sha256(target.read_bytes()).hexdigest(), size


def _present(root: Path, path: str) -> bool:
    target = Path(root) / path
    return target.exists() or target.is_symlink()


def _beside(root: Path, item: Inventory) -> list[str]:
    """Every file of the case but its declaration and its record: in its directory, and named for it in the reference directory."""
    root = Path(root)
    found = sorted(_relative(root, path) for path in (root / "evidence" / item.case_id).iterdir())
    reference = root / Path(item.paths["effect"][0]).parent
    if reference.is_dir():
        found += sorted(_relative(root, path) for pattern in (f"{item.case_id}.effect.*", f"{item.case_id}.walk.*")
                        for path in reference.glob(pattern))
    return [path for path in found if path not in (f"evidence/{item.case_id}/{CASE_FILE}", f"evidence/{item.case_id}/{RECORD}")]


def _unowned(root: Path, item: Inventory) -> list[str]:
    """Files beside the case that no class owns."""
    owned = {path for paths in item.paths.values() for path in paths}
    return [path for path in _beside(root, item) if path not in owned]


# --------------------------------------------------------------------------- what the bytes say

def _receipt(root: Path, item: Inventory) -> dict:
    path = Path(root) / item.paths["result"][RESULT.index("verification.json")]
    try:
        receipt = json.loads(path.read_bytes()[:RECORD_BYTES].decode("utf-8"))
    except (ValueError, UnicodeError, OSError) as error:
        raise OutcomeRefused(f"{item.case_id}: its receipt does not read: {error}") from error
    _require(isinstance(receipt, dict) and receipt.get("format_version") == RECEIPT_FORMAT,
             f"{item.case_id}: its receipt is not {RECEIPT_FORMAT}")
    _require(receipt.get("case_id") == item.case_id, f"{item.case_id}: its receipt names another case")
    return receipt


def derive_capture(root: Path, item: Inventory) -> dict:
    """The receipt's own words: the declaration commit, the capture's disposition and each run's exit and verdict."""
    receipt = _receipt(root, item)
    comparison = receipt.get("comparison") or {}
    compared, processes = comparison.get("runs") or [], receipt.get("runs") or []
    _require([run.get("run_kind") for run in compared] == list(RUN_KINDS) and len(processes) == len(RUN_KINDS),
             f"{item.case_id}: its receipt does not hold the three runs in order")
    runs = []
    # The kinds and verdicts are the comparison's; each exit is the process run at the same position, as
    # retain_div_capture.receipt pairs them. The first capture's hand-written receipt (P4-SYSTEM.14 a42am) put
    # the process disposition, `recorded`, where the later receipts name the kind.
    for kind, run, process in zip(RUN_KINDS, compared, processes):
        verdict = (run.get("comparison") or {}).get("verdict")
        _require(process.get("kind") in (kind, "recorded") and type(process.get("exit")) is int and isinstance(verdict, str),
                 f"{item.case_id}: its receipt's {kind} run has no exit or verdict")
        runs.append(dict(kind=kind, exit=process["exit"], verdict=verdict))
    commit = receipt.get("source_declaration_commit")
    _require(isinstance(commit, str) and len(commit) == 40, f"{item.case_id}: its receipt names no declaration commit")
    _require(receipt.get("complete_canonical_capture") is True, f"{item.case_id}: its capture is not complete")
    return dict(declaration_commit=commit,
                capture=dict(disposition=str(receipt.get("disposition")), complete="yes",
                             comparison=str(comparison.get("disposition")),
                             qualification="yes" if receipt.get("qualification") is True else "no"),
                runs=runs)


def derive_effect(root: Path, item: Inventory) -> dict:
    """The configuration effect, re-derived from its raw trace and the case's baseline expectation, as the policy review does."""
    Effect, _ = _reference_tools()
    trace = Path(root) / item.paths["effect"][1]
    expected = Path(root) / f"evidence/{item.case_id}/baseline.expected.sexp"
    try:
        result = Effect.Sail.compare_observations(Effect.D.load_expectations(expected), trace.read_bytes().decode("utf-8"))
    except (Effect.Sail.SailError, Effect.D.DossierError, UnicodeError, OSError) as error:
        raise OutcomeRefused(f"{item.case_id}: its configuration effect does not compare: {error}") from error
    step = None if result.gpr_difference is None else result.gpr_difference.step_n
    return dict(verdict=result.verdict, first_step=step, detail=result.detail)


def derive_walk(root: Path, item: Inventory) -> dict:
    """The page-table comparison, re-derived from its two raw traces."""
    _, Walk = _reference_tools()
    _, reference, engine = (Path(root) / path for path in item.paths["walk"])
    try:
        held, detail = Walk.compare(reference.read_bytes().decode("utf-8"), engine.read_bytes().decode("utf-8"))
    except (UnicodeError, OSError) as error:
        raise OutcomeRefused(f"{item.case_id}: its page-table comparison does not read: {error}") from error
    return dict(held="yes" if held else "no", detail=detail)


def _classes_present(root: Path, item: Inventory) -> list[str]:
    """The classes a complete capture holds: the four always, effect and walk when every one of their files is present."""
    classes = []
    for name in CLASSES:
        present = [_present(root, path) for path in item.paths[name]]
        if name in ("effect", "walk"):
            _require(all(present) or not any(present), f"{item.case_id}: its {name} capture is partial")
            if not any(present):
                continue
        else:
            _require(all(present), f"{item.case_id}: its {name} files are not all present: the capture is incomplete")
        classes.append(name)
    return classes


# --------------------------------------------------------------------------- replay, measured

def _tool_json(root: Path, *argv: str) -> tuple[int, object]:
    done = subprocess.run([sys.executable, "-B", *argv], cwd=root, capture_output=True, text=True, check=False)
    try:
        return done.returncode, json.loads(done.stdout)
    except ValueError:
        return done.returncode, None


def measure_replay(root: Path, item: Inventory, classes: list[str]) -> dict:
    """Each file's replay, measured by this checkout's own tools: path -> offline, reference-binary or unavailable."""
    root = Path(root)
    _require(root.resolve() == ROOT, "replay is measured by this checkout's own tools, on this checkout only")
    replay = {}
    _, prepared = _tool_json(root, str(HERE / "prepare_div_inputs.py"), "--root", str(root), "--case", item.case_id, "--verify")
    equal = {entry.get("name") for entry in (prepared or {}).get("inputs", []) if entry.get("retained") == "equal"} \
        if isinstance(prepared, dict) else set()
    for path in item.paths["prepared"]:
        replay[path] = "offline" if path.rsplit("/", 1)[1] in equal else "unavailable"
    code, declared = _tool_json(root, str(HERE / "capture_div.py"), "--declare", "--case", item.case_id)
    files = declared.get("files", {}) if code == 0 and isinstance(declared, dict) else {}
    for path in item.paths["declared"]:
        text = files.get(path)
        replay[path] = "offline" if isinstance(text, str) and (root / path).read_bytes() == text.encode("utf-8") else "unavailable"
    inputs = dict(observed="declared", result="declared", effect="prepared", walk="prepared")
    for name in classes:
        if name in inputs:
            ready = all(replay[path] == "offline" for path in item.paths[inputs[name]])
            for path in item.paths[name]:
                replay[path] = "reference-binary" if ready else "unavailable"
    return replay


# --------------------------------------------------------------------------- the record

def _form(head: str, fields: list) -> list:
    return [S.Symbol(head), *([S.Symbol(name), value] for name, value in fields if value is not None)]


def render(item: Inventory, written: str, derived: dict, replay: dict) -> str:
    """The record's text: one field per line under a header that names its schema and its writer."""
    commit = derived["declaration_commit"]
    capture = derived["capture"]
    children = [
        _form("capture", [("disposition", capture["disposition"]), ("complete", S.Symbol(capture["complete"])),
                          ("comparison", capture["comparison"]), ("qualification", S.Symbol(capture["qualification"]))]),
        *(_form("run", [("kind", S.Symbol(run["kind"])), ("exit", run["exit"]), ("verdict", run["verdict"])]) for run in derived["runs"]),
    ]
    if derived.get("config_effect") is not None:
        effect = derived["config_effect"]
        children.append(_form("config_effect", [("verdict", effect["verdict"]), ("first_step", effect["first_step"]),
                                                ("detail", effect["detail"])]))
    if derived.get("walk_comparison") is not None:
        walk = derived["walk_comparison"]
        children.append(_form("walk_comparison", [("held", S.Symbol(walk["held"])), ("detail", walk["detail"])]))
    for name in derived["classes"]:
        children.append(_form("class", [("name", S.Symbol(name)), ("command", COMMANDS[name].format(case=item.case_id, commit=commit)),
                                        ("needs", f"profiles/{item.profile_id}/references.sexp" if name in NEEDS_BINARY else None)]))
    for name in derived["classes"]:
        for path in item.paths[name]:
            digest, size = derived["files"][path]
            children.append(_form("file", [("class", S.Symbol(name)), ("path", path), ("byte_size", size), ("sha256", digest),
                                           ("replay", S.Symbol(replay[path]))]))
    head = (f"(outcome (case_id {R.quote_string(item.case_id)}) (profile_id {R.quote_string(item.profile_id)}) "
            f"(written {R.quote_string(written)}) (declaration_commit {R.quote_string(commit)})")
    body = "".join("\n  " + R.render_forms([child]).rstrip("\n") for child in children)
    return (f";; evidence/{item.case_id}/{RECORD} — the concise outcome of captured case {item.case_id} (schema/case-outcome.sexp).\n"
            ";; Written once from the local bytes by scripts/case_outcome.py; the bytes stay local and ignored\n"
            ";; (decision_captured-evidence-stays-local.md). `python3 -B scripts/case_outcome.py --check` re-derives it.\n"
            + head + body + ")\n")


def derive(root: Path, item: Inventory) -> dict:
    """Everything the record holds but the replay, from a complete capture's local bytes."""
    classes = _classes_present(root, item)
    derived = derive_capture(root, item)
    derived["classes"] = classes
    derived["files"] = {path: _digest(root, path) for name in classes for path in item.paths[name]}
    derived["config_effect"] = derive_effect(root, item) if "effect" in classes else None
    derived["walk_comparison"] = derive_walk(root, item) if "walk" in classes else None
    return derived


def _validate(text: str, root: Path, where: str) -> list:
    schema = Path(root) / SCHEMA
    _require(schema.is_file(), f"{SCHEMA} is missing")
    try:
        constructs, operators = K.load_schema(schema)
        errors = K.validate_text(text, constructs, operators, where, parse_where=where)
    except (K.SchemaError, S.SexpError) as error:
        raise OutcomeRefused(f"{where}: {error}") from error
    _require(not errors, "; ".join(str(error) for error in errors[:3]))  # each error names the file
    forms = [form for form in S.parse(text, where) if isinstance(form, list) and form and str(form[0]) == "outcome"]
    _require(len(forms) == 1, f"{where}: {len(forms)} outcome forms, not one")
    return forms[0]


def write(root: Path, case_id: str, written: str, *,
          replay: Callable[[Path, Inventory, list], dict] = measure_replay) -> str:
    """Derive the record from the local bytes and create it exclusively; refuse untouched when it cannot be exact."""
    root = Path(root)
    target = record_path(root, case_id)
    _require(not recorded(root, case_id), f"{case_id}: already holds an outcome record; it is written once")
    item = inventory(root, case_id)
    unowned = _unowned(root, item)
    _require(not unowned, f"{case_id}: files no class owns: {', '.join(unowned)}")
    derived = derive(root, item)
    text = render(item, written, derived, replay(root, item, derived["classes"]))
    _require(len(text.encode("utf-8")) <= RECORD_BYTES, f"{case_id}: the record exceeds {RECORD_BYTES} bytes")
    _validate(text, root, _relative(root, target))
    try:
        with target.open("x", encoding="utf-8") as stream:
            stream.write(text)
    except FileExistsError:
        raise OutcomeRefused(f"{case_id}: already holds an outcome record; it is written once") from None
    _require(target.read_text("utf-8") == text, f"{case_id}: the written record differs from its text")
    return text


# --------------------------------------------------------------------------- reading a record

def _one(form, name):
    found = S.children(form, name)
    return found[0][1] if len(found) == 1 and len(found[0]) == 2 else None


def read(root: Path, case_id: str) -> dict | None:
    """The case's record, schema-validated, as a dict; None when it holds none."""
    root = Path(root)
    target = record_path(root, case_id)
    if not recorded(root, case_id):
        return None
    _require(target.is_file() and not target.is_symlink(), f"{_relative(root, target)}: not a regular file")
    _require(target.stat().st_size <= RECORD_BYTES, f"{_relative(root, target)}: above {RECORD_BYTES} bytes")
    try:
        text = target.read_text("utf-8")
    except (UnicodeError, OSError) as error:
        raise OutcomeRefused(f"{_relative(root, target)}: {error}") from error
    form = _validate(text, root, _relative(root, target))
    capture = S.children(form, "capture")[0]
    effect, walk = S.children(form, "config_effect"), S.children(form, "walk_comparison")
    return dict(
        case_id=str(_one(form, "case_id")), profile_id=str(_one(form, "profile_id")), written=str(_one(form, "written")),
        declaration_commit=str(_one(form, "declaration_commit")),
        capture={name: str(_one(capture, name)) for name in ("disposition", "complete", "comparison", "qualification")},
        runs=[dict(kind=str(_one(run, "kind")), exit=int(_one(run, "exit")), verdict=str(_one(run, "verdict")))
              for run in S.children(form, "run")],
        config_effect=None if not effect else dict(
            verdict=str(_one(effect[0], "verdict")),
            first_step=None if _one(effect[0], "first_step") is None else int(_one(effect[0], "first_step")),
            detail=str(_one(effect[0], "detail"))),
        walk_comparison=None if not walk else dict(held=str(_one(walk[0], "held")), detail=str(_one(walk[0], "detail"))),
        classes=[dict(name=str(_one(entry, "name")), command=str(_one(entry, "command")),
                      needs=None if _one(entry, "needs") is None else str(_one(entry, "needs")))
                 for entry in S.children(form, "class")],
        files=[dict(cls=str(_one(entry, "class")), path=str(_one(entry, "path")), byte_size=int(_one(entry, "byte_size")),
                    sha256=str(_one(entry, "sha256")), replay=str(_one(entry, "replay")))
               for entry in S.children(form, "file")])


# --------------------------------------------------------------------------- regeneration

REGENERATED = ("prepared", "declared")  # the classes a record may call `offline`, in the order their tools need them


def offline_bytes(root: Path, case_id: str, cls: str) -> dict:
    """What this checkout's own tools derive for one offline class of the case: file name -> bytes.

    The prepared inputs come from `prepare_div_inputs.curate`; the declarations from `capture_div.prepare_capture`, which
    reads the prepared inputs, so they are derived only once those are on disk. Any refusal of either tool is reported
    as this regeneration's refusal, by the tool's own words."""
    _require(Path(root).resolve() == ROOT, "regeneration runs this checkout's own tools, on this checkout only")
    try:
        if cls == "prepared":
            import matched_gpr_property as P
            import prepare_div_inputs as Prep
            return {item.name: item.payload for item in Prep.curate(Path(root), P.reviewed_case(case_id))}
        import capture_div as A
        return dict(A.declaration_files(A.prepare_capture(case_id)))
    except Exception as error:  # the tools' own refusal types are many; each is named in the reason
        raise OutcomeRefused(f"{case_id}: its {cls} tool refuses: {type(error).__name__}: {error}") from error


def pinned(root: Path, case_id: str) -> list[dict]:
    """A case declared and not yet captured, in a record's entry shape: its prepared inputs at the size and digest its
    declaration pins, then its declarations. Nothing pins those before their capture, so their digest is None: the
    capture derives them again and refuses any difference (`retain_div_capture.preflight`)."""
    form = _case_form(Path(root), case_id)
    base = f"evidence/{case_id}/"
    entries = []
    for item in S.children(form, "prepared"):
        try:
            name, size, digest = (S.field(item, key, case_id) for key in ("name", "byte_size", "sha256"))
        except S.SexpError as error:
            raise OutcomeRefused(f"{case_id}: its declaration pins no name, size and digest for a prepared input: {error}") from error
        _require(type(size) is int and isinstance(digest, str) and len(digest) == 64,
                 f"{case_id}: its declaration pins no size and digest for {name}")
        entries.append(dict(cls="prepared", path=base + str(name), sha256=digest, byte_size=size, replay="offline"))
    _require(entries, f"{case_id}: its declaration pins no prepared input")
    return entries + [dict(cls="declared", path=base + name, sha256=None, byte_size=None, replay="offline")
                      for name in DECLARED]


def credited(root: Path, case_id: str) -> bool:
    """Whether a credit of the case's profile names the case (`profiles/<profile>/credits.sexp`; none there, none named)."""
    form = _case_form(Path(root), case_id)
    catalogue = Path(root) / "profiles" / str(S.field(form, "profile_id", case_id)) / "credits.sexp"
    if not catalogue.is_file():
        return False
    try:
        forms = S.parse(catalogue.read_text("utf-8"), str(catalogue))
    except (S.SexpError, UnicodeError, OSError) as error:
        raise OutcomeRefused(f"{_relative(Path(root), catalogue)}: does not read: {error}") from error
    return any(str(named[1]) == case_id for credit in forms if isinstance(credit, list) and credit and str(credit[0]) == "credit"
               for named in S.children(credit, "case_id") if len(named) == 2)


def regenerate(root: Path, case_id: str, *, derive: Callable[[Path, str, str], dict] = offline_bytes,
               stale: list | None = None) -> list[str]:
    """Rebuild each absent file of the case whose replay is `offline`, through its class's tool.

    A recorded case's files are the ones its record calls `offline`, each held to the record. A case declared and not yet
    captured holds no record: its prepared inputs are held to its declaration's pins, and its declarations follow them
    (`pinned`). Every pinned file must equal its pin, size and digest, before any of its class is written; each is then
    created exclusively. A present file is never read for this, nor touched. Returns the repository paths written.

    A class whose rebuilt bytes differ is never written, and refuses. With a `stale` list, a recorded case that no credit
    names is the one exception (P4-SYSTEM.23 d): its class is named there and the rest goes on. Its pinned inputs moved
    since its capture, as every case's do in a window that moves what they pin; nothing rests on it, and a host holding its
    bytes reads it invalidated, not failed."""
    root = Path(root)
    record = read(root, case_id)
    entries, pin = (record["files"], "the record") if record is not None else (pinned(root, case_id), "its declaration's pin")
    written = []
    for cls in REGENERATED:
        wanted = [entry for entry in entries
                  if entry["cls"] == cls and entry["replay"] == "offline" and not _present(root, entry["path"])]
        if not wanted:
            continue
        payloads = derive(root, case_id, cls)
        differs = []
        for entry in wanted:
            payload = payloads.get(entry["path"].rsplit("/", 1)[1])
            _require(isinstance(payload, bytes), f"{entry['path']}: its {cls} tool derives no such file")
            if entry["sha256"] is None:
                continue  # a declaration of a case not yet captured: its capture holds it to its regeneration
            if (hashlib.sha256(payload).hexdigest(), len(payload)) != (entry["sha256"], entry["byte_size"]):
                differs.append(entry["path"])
        if differs:
            reason = f"{differs[0]}: the regenerated bytes differ from {pin}; nothing of its class was written"
            _require(stale is not None and record is not None and not credited(root, case_id), reason)
            stale.append(f"{case_id}: {reason}, nor of a class after it; no credit names the case, so it is stale here, not refused")
            break  # the classes after it are derived from it (REGENERATED's order)
        for entry in wanted:
            with (root / entry["path"]).open("xb") as stream:
                stream.write(payloads[entry["path"].rsplit("/", 1)[1]])
            written.append(entry["path"])
    return written


# --------------------------------------------------------------------------- the check

@dataclass
class CaseReport:
    case_id: str
    state: str = "empty"  # recorded, declared (prepared or declared files only), or empty
    current: int = 0
    unavailable: int = 0
    findings: list = field(default_factory=list)


def _structure(record: dict, item: Inventory) -> list[str]:
    """What a record must say about its own case, whatever bytes are present."""
    findings = []
    case = item.case_id
    if record["case_id"] != case:
        findings.append(f"{case}: the record names case {record['case_id']}")
    if record["profile_id"] != item.profile_id:
        findings.append(f"{case}: the record names profile {record['profile_id']}, its declaration {item.profile_id}")
    if [run["kind"] for run in record["runs"]] != list(RUN_KINDS):
        findings.append(f"{case}: the record's runs are not the three kinds in order")
    names = [entry["name"] for entry in record["classes"]]
    expected = [name for name in CLASSES if name in names]
    if names != expected or len(set(names)) != len(names) or not set(CLASSES[:4]) <= set(names):
        findings.append(f"{case}: the record's classes are {names}: each once, in order, the first four always")
    for entry in record["classes"]:
        name = entry["name"]
        command = COMMANDS[name].format(case=case, commit=record["declaration_commit"])
        if entry["command"] != command:
            findings.append(f"{case}: class {name}'s command is not `{command}`")
        needs = f"profiles/{item.profile_id}/references.sexp" if name in NEEDS_BINARY else None
        if entry["needs"] != needs:
            findings.append(f"{case}: class {name} needs {entry['needs']}, not {needs}")
    listed = [(entry["cls"], entry["path"]) for entry in record["files"]]
    wanted = [(name, path) for name in names if name in item.paths for path in item.paths[name]]
    if listed != wanted:
        missing = sorted({path for _, path in wanted} - {path for _, path in listed})
        extra = sorted({path for _, path in listed} - {path for _, path in wanted})
        findings.append(f"{case}: the record's files are not its classes' files in order"
                        + (f"; missing {', '.join(missing)}" if missing else "") + (f"; extra {', '.join(extra)}" if extra else ""))
    if (record["config_effect"] is None) == ("effect" in names):
        findings.append(f"{case}: a config_effect belongs with an effect class, and only with one")
    if (record["walk_comparison"] is None) == ("walk" in names):
        findings.append(f"{case}: a walk_comparison belongs with a walk class, and only with one")
    replay = {entry["path"]: entry["replay"] for entry in record["files"]}
    inputs = dict(observed="declared", result="declared", effect="prepared", walk="prepared")
    for entry in record["files"]:
        if entry["cls"] in inputs:
            ready = all(replay.get(path) == "offline" for path in item.paths[inputs[entry["cls"]]])
            want = "reference-binary" if ready else "unavailable"
            if entry["replay"] != want:
                findings.append(f"{case}: {entry['path']} replays {entry['replay']}, but its inputs make it {want}")
        elif entry["replay"] == "reference-binary":
            findings.append(f"{case}: {entry['path']} is {entry['cls']}, which needs no reference binary")
    return findings


def check_case(root: Path, case_id: str, *, replay: Callable[[Path, Inventory, list], dict] | None = None) -> CaseReport:
    """One case: its record against its structure and every byte that is present; absence is `unavailable`."""
    root = Path(root)
    report = CaseReport(case_id)
    try:
        item = inventory(root, case_id)
        record = read(root, case_id)
    except OutcomeRefused as refused:
        report.findings.append(str(refused))
        return report
    if record is None:
        unowned = _unowned(root, item)
        captured = [path for name in CAPTURED for path in item.paths[name] if _present(root, path)]
        if captured:
            report.findings.append(f"{case_id}: captured with no outcome record ({len(captured)} file(s), first {captured[0]})")
        elif any(_present(root, path) for name in ("prepared", "declared") for path in item.paths[name]):
            report.state = "declared"
        report.findings += [f"{case_id}: {path}: no class owns it" for path in unowned]
        return report
    report.state = "recorded"
    report.findings += _structure(record, item)
    listed = {entry["path"] for entry in record["files"]}
    report.findings += [f"{case_id}: {path}: present, and the record does not list it"
                        for path in _beside(root, item) if path not in listed]
    current = set()
    for entry in record["files"]:
        path = entry["path"]
        if not _present(root, path):
            report.unavailable += 1
            continue
        try:
            digest, size = _digest(root, path)
        except OutcomeRefused as refused:
            report.findings.append(f"{case_id}: {refused}")
            continue
        if (digest, size) != (entry["sha256"], entry["byte_size"]):
            report.findings.append(f"{case_id}: {path}: SHA256 or size differs from the record")
            continue
        report.current += 1
        current.add(path)
    try:
        if set(item.paths["result"]) <= current:
            derived = derive_capture(root, item)
            for name in ("declaration_commit", "capture", "runs"):
                if derived[name] != record[name]:
                    report.findings.append(f"{case_id}: the record's {name} field does not re-derive from the receipt")
        if record["config_effect"] is not None and set(item.paths["effect"]) <= current:
            if derive_effect(root, item) != record["config_effect"]:
                report.findings.append(f"{case_id}: the record's config_effect does not re-derive from its trace")
        if record["walk_comparison"] is not None and set(item.paths["walk"]) <= current:
            if derive_walk(root, item) != record["walk_comparison"]:
                report.findings.append(f"{case_id}: the record's walk_comparison does not re-derive from its traces")
        if replay is not None and current == {entry["path"] for entry in record["files"]}:
            measured = replay(root, item, [entry["name"] for entry in record["classes"]])
            for entry in record["files"]:
                if measured.get(entry["path"]) != entry["replay"]:
                    report.findings.append(f"{case_id}: {entry['path']} replays {measured.get(entry['path'])} now, "
                                           f"recorded {entry['replay']}")
    except OutcomeRefused as refused:
        report.findings.append(str(refused))
    return report


def case_ids(root: Path) -> list[str]:
    """Every case directory: one holding a reviewed declaration."""
    return sorted(path.parent.name for path in (Path(root) / "evidence").glob(f"*/{CASE_FILE}"))


def check(root: Path, cases: list[str] | None = None, *, replay=None) -> tuple[list[CaseReport], str]:
    reports = [check_case(root, case, replay=replay) for case in (cases or case_ids(root))]
    findings = sum(len(report.findings) for report in reports)
    recorded_cases = [report for report in reports if report.state == "recorded"]
    summary = (f"CASE-OUTCOME: {len(recorded_cases)} record(s): {sum(r.current for r in recorded_cases)} file(s) current, "
               f"{sum(r.unavailable for r in recorded_cases)} unavailable; "
               f"{sum(1 for r in reports if r.state == 'declared')} declared case(s) not captured; {findings} finding(s)")
    return reports, summary


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--write", action="store_true", help="create each named case's record from its local bytes")
    action.add_argument("--check", action="store_true", help="check every case's record, or each named case's")
    action.add_argument("--regenerate", action="store_true",
                        help="rebuild every absent file a record calls offline, and a declared case's inputs from its pins, "
                             "for every case or each named one")
    parser.add_argument("--case", action="append", default=[], help="a case id; repeat for each")
    parser.add_argument("--all", action="store_true", help="with --write: every case that holds a complete capture and no record")
    parser.add_argument("--replay", action="store_true", help="with --check: measure each file's replay again")
    parser.add_argument("--date", default=datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%d"),
                        help="the record's written date (UTC today by default)")
    parser.add_argument("--root", type=Path, default=ROOT)
    args = parser.parse_args(argv)
    root = args.root.resolve()
    try:
        if args.write:
            if args.all == bool(args.case):
                parser.error("--write takes --case IDs or --all, not both")
            cases = args.case or [case for case in case_ids(root) if not recorded(root, case)
                                  and (root / "evidence" / case / "verification.json").is_file()]
            for case in cases:
                text = write(root, case, args.date)
                print(f"{case}: wrote evidence/{case}/{RECORD} ({len(text.encode('utf-8'))} bytes)")
            return 0
        if args.regenerate:
            cases = args.case or case_ids(root)
            kinds = {case: "recorded" if recorded(root, case) else "declared" for case in cases}
            stale = []
            written = {case: regenerate(root, case, stale=stale) for case in cases}
            for case, paths in written.items():
                if paths:
                    print(f"{case}: regenerated {len(paths)} file(s)")
            for line in stale:
                print(f"STALE {line}")
            def tally(kind):
                of = [paths for case, paths in written.items() if kinds[case] == kind]
                return f"{sum(map(len, of))} file(s) in {sum(1 for paths in of if paths)} of {len(of)} {kind} case(s)"
            print(f"CASE-OUTCOME: regenerated {tally('recorded')}, every one equal to its record; {tally('declared')}, "
                  f"every prepared input equal to its declaration's pin; {len(stale)} class(es) stale in uncredited case(s)")
            return 0
        reports, summary = check(root, args.case or None, replay=measure_replay if args.replay else None)
    except OutcomeRefused as refused:
        print(f"REFUSED: {refused}", file=sys.stderr)
        return 1
    except OSError as error:
        print(f"UNAVAILABLE: {error}", file=sys.stderr)
        return 2
    for report in reports:
        for finding in report.findings:
            print(f"FINDING {finding}")
    print(summary)
    return 1 if any(report.findings for report in reports) else 0


if __name__ == "__main__":
    sys.exit(main())

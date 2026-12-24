#!/usr/bin/env python3
"""Copied DIV command controls; synthetic processes, no Sail or qualification.

The synthetic controls run on a frozen copy, not on the live tree (XTASK.13 slice o): the data of
`scripts/fixtures/profile-consistency/div-capture-retention/` (slice n made it; probe_div_capture_retention shares it), whose
one case is `rv64gc-signed-div-truncation-v2`, frozen from 40518d3b, and the code under test copied live (`code.txt`). The
case's four prepared inputs are built inside the copy by its own preparer, from the copy's guest source, definitions, state
and configuration, and held to the bytes the copy was reviewed with; the synthetic reference authors its trace inside the
copy too. A damaged or moved live file therefore fails the real judgement by name instead of making these controls refuse.

Two arms are the live tree's on purpose, each a prediction about the tools' default case, `rv64gc-m-forms-v9` since
P4-SYSTEM.23 c, captured at d: its retained declarations against their regeneration (a42as), and its retained capture. The
first copies that case's reviewed files from the live tree, and an absent prepared input refuses, naming the regeneration
step that rebuilds it on a fresh clone. Both skip by name where the case's retained files are absent here and its outcome
record lists them."""
from __future__ import annotations

import argparse
from dataclasses import replace
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
import unittest

import capture_div as A
import case_outcome as Outcome

ROOT = Path(__file__).resolve().parent.parent
MUTATION = None
# The frozen copy the synthetic controls run on (XTASK.13 slice n made it, slice o shares it): `runtime/` holds the data
# the method review authenticates, `build/` what only the preparer reads besides; `code.txt` names the live modules copied.
FIXTURE = ROOT / "scripts/fixtures/profile-consistency/div-capture-retention"
# Its one case, named: until P4-SYSTEM.23 c the tools' default, which the frozen copy (from 40518d3b) holds and the live
# tree no longer does. The controls judge the tool on this case, not on today's default.
FIXTURE_CASE = "rv64gc-signed-div-truncation-v2"
# Its four prepared inputs as the copy's own preparer builds them (the configuration without the key P4-SYSTEM.20 slice d
# added), held to the bytes the copy was reviewed with.
BUILT = {"guest.elf": "38a327660cb1c699e15694fe98d0467e909726555688074d558768300138e153",
         "reference-config.json": "666d937305f503aa2754784186945f033ade43601f9c9d0073a9ffeefeb43ed2",
         "baseline.expected.sexp": "87a5b54c50e147017a2dc60d69869d36679067026d7f449d75db6a344199907e",
         "control.expected.sexp": "3f8d591db326a6a83a47921b7743297edc758eb602fa70660b770d37a07c758e"}
PREPARER = "scripts/prepare_div_inputs.py"
SEAMS = {
    "native-declarations": ('require(_read_pinned(binding, len(payload)) == payload, "native predeclaration differs")',
                            'require(True, "native predeclaration differs")'),
    "authority-stability": ('review["authorities"]["context"] == report(context)', 'True'),
    "retained-identity": ('identity.disposition == "matched", "selected retained identity differs"',
                          'True, "selected retained identity differs"'),
    "planned-schema": ('not issues, "planned record shape/scoped graph refuses: "',
                       'True, "planned record shape/scoped graph refuses: "'),
    "author-delegation": ('author_review=declaration.author,', 'author_review=None,'),
    "impact-delegation": ('impact_review=declaration.impact,', 'impact_review=None,'),
    "property-delegation": ('property_authority=declaration.authorities.property_authority,',
                            'property_authority=None,'),
    # a43b-2b (P4-SYSTEM.14 a43b-2a, D3): either first-case literal restored in the producer.
    "control-id-literal": ('control_run=[dict(id=case.control_id,', 'control_run=[dict(id="wrong-quotient",'),
    "control-statement-literal": ('control=case.control_statement)',
                                  'control="Predeclared target: wrong quotient must diverge.")'),
}
CHILD = r'''
from dataclasses import FrozenInstanceError
from pathlib import Path
from unittest.mock import patch
import hashlib,json,subprocess,sys
runtime=Path(sys.argv[1]);mode=sys.argv[2];case=sys.argv[3];sys.path.insert(0,str(runtime/'scripts'))
import capture_div as A

def declaration():
 return A.prepare_capture(case)

def publish(d):
 for name,payload in A.declaration_files(d):
  with (runtime/A.prefix(case)/name).open('xb') as stream:stream.write(payload)

def deny(*args,**kwargs):raise RuntimeError('unexpected reference process')

try:
 if mode=='integration':
  d=declaration();publish(d);r=A.capture(case);evaluation=r.evaluation
  findings={name:None if evaluation is None or getattr(evaluation,name) is None else getattr(evaluation,name).disposition
            for name in ('input_review','impact','expected_author','source_property','source_values','source_image')}
  result=dict(status=r.disposition,collection=None if r.collection is None else r.collection.disposition,
              evaluation=None if evaluation is None else evaluation.disposition,findings=findings,
              pids=0 if r.collection is None else len({run.process.pid for run in r.collection.runs if run.process}),
              measured=isinstance(r.experiment,bytes),charge=0<r.charged_read_bytes<=134217728,
              reuse=None,preserved=None,offline=None)
  if r.disposition=='pending':
   files={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in (runtime/A.prefix(case)).iterdir()}
   again=A.capture(case);result['reuse']=again.disposition
   result['preserved']=files=={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in (runtime/A.prefix(case)).iterdir()}
   # Offline checking uses the real public evaluator without the executable.
   binary=runtime/dict(d.authorities.reference.fields)['binary'];binary.unlink()
   raw=next(form for form in A.S.parse(r.experiment.decode()) if form[0]=='experiment')
   with patch.object(subprocess,'Popen',deny):
    checked=A.Unit.Evaluation.evaluate_retained_unit(runtime,raw_experiment=raw,
      scope=d.authorities.scope,current_candidate=dict(d.authorities.reference.fields),
      reviewed_inputs=d.inventory,author_review=d.author,impact_review=d.impact,
      property_authority=d.authorities.property_authority,case_id=case)
   result['offline']=checked.disposition
 elif mode=='audit':
  writes=[];opened=Path.open
  def traced(path,*args,**kwargs):
   access=args[0] if args else kwargs.get('mode','r')
   if any(flag in access for flag in 'wax+'):writes.append(str(path))
   return opened(path,*args,**kwargs)
  with patch.object(subprocess,'Popen',deny),patch.object(Path,'open',traced):d=declaration()
  documents=dict(A.declaration_files(d));manifest=A.F.parse_dependencies(d.dependencies,path=A.prefix(case)+'/dependencies.sexp')
  raw=next(form for form in A.S.parse(d.planned_experiment.decode()) if form[0]=='experiment')
  mapped=A.D.references_to_doc([A.S.Symbol('references'),raw])['experiment'][0]
  native=A.Unit.Evaluation.B.bind_relations(mapped,dict(d.authorities.reference.fields))
  principals=(*native.plan.execution.common_inputs,native.plan.execution.baseline_expectation,native.plan.execution.control_expectation)
  children=tuple(A.Execution.InputBinding(row['role'],row['id'],row['path'],row['sha256']) for row in manifest['input'])
  supplied=tuple(sorted((*principals,*children),key=lambda item:item.input_id))
  frozen=[]
  for obj,field in ((d,'dependencies'),(d.authorities,'scope'),(d.inventory,'inputs'),(d.author,'route'),(d.impact,'current')):
   try:setattr(obj,field,None)
   except FrozenInstanceError:frozen.append(True)
  result=dict(status='pending',children=len(children),inputs=len(d.inventory.inputs),
    exact_inventory=supplied==d.inventory.inputs,writes=writes,frozen=frozen,
    raw_issues=A.V.check_experiment(raw,d.authorities.scope),
    declarations={name:len(payload) for name,payload in documents.items()},
    witnesses=mapped['verification']['property'][0]['gpr_witness'],
    roots=(A.ROOT==runtime and A.Review.ROOT==runtime and A.V.ROOT==runtime))
 elif mode.startswith(('missing:','changed:')):
  operation,name=mode.split(':',1);d=declaration();publish(d);path=runtime/A.prefix(case)/name
  if operation=='missing':path.unlink()
  else:path.write_bytes(path.read_bytes()+b'\n')
  # A reached delegate is reported, so an omitted guard is an assertion failure.
  with patch.object(A.Unit,'capture_and_evaluate',return_value=A.Unit.UnitEvaluation('pending','injected')):
   result=dict(status=A.capture(case).disposition)
 elif mode=='drift':
  original=A.review_authorities;calls=0
  def change(*args,**kwargs):
   global calls
   context=original(*args,**kwargs);p=runtime/A.DIRECTORY/'requirements.sexp'
   if calls==0:p.write_bytes(p.read_bytes()+b'\n(comment "owned between-view drift")\n')
   calls+=1;return context
  with patch.object(A,'review_authorities',change):declaration()
  result=dict(status='pending')
 elif mode=='bad-raw':
  original=A.D.references_to_form
  def malformed(document):
   form=original(document)
   for exp in A.S.children(form,'experiment'):exp.append([A.S.Symbol('instructions'),A.S.field(exp,'instructions')])  # a duplicate equal to the case's own count
   return form
  with patch.object(A.D,'references_to_form',malformed):declaration()
  result=dict(status='pending')
 elif mode=='existing-output':
  d=declaration();publish(d);p=runtime/A.prefix(case)/'baseline.trace';p.write_bytes(b'old historical bytes')
  with patch.object(subprocess,'Popen',deny):r=A.capture(case)
  result=dict(status=r.disposition,runs=0 if r.collection is None else len(r.collection.runs),old=p.read_bytes().decode())
 elif mode=='failed-cli':
  with patch.object(sys,'argv',['capture_div.py','--capture','--case',case]),patch.object(A,'capture',return_value=A.Unit.UnitEvaluation('failed','synthetic failure')):
   code=A.main()
  print(json.dumps(dict(exit=code)));sys.exit(0)
 elif mode=='unavailable-kind':
  from types import SimpleNamespace
  binding=A.Execution.InputBinding('expectation','fixture','inputs/fixture','0'*64)
  pin=SimpleNamespace(disposition='unavailable',reason='permission denied')
  with patch.object(A.Artifacts,'read_snapshot',return_value=SimpleNamespace(pin=pin)):
   try:A._read_pinned(binding)
   except OSError as error:
    result=dict(status='unavailable',kind=type(error).__name__,reason=str(error))
 elif mode=='declarations':
  with patch.object(subprocess,'Popen',deny):d=declaration()
  print(json.dumps({name:payload.decode() for name,payload in A.declaration_files(d)}));sys.exit(0)
 else:
  with patch.object(subprocess,'Popen',deny):declaration()
  result=dict(status='pending')
except (FileNotFoundError,A.CaptureUnavailable) as error:result=dict(status='unavailable',reason=str(error))
except (A.AuthorityError,A.Review.ReviewError,A.F.ArtifactError,A.K.SchemaError,A.D.DossierError,A.S.SexpError) as error:
 result=dict(status='refused',reason=str(error))
print(json.dumps(result))
'''


# A copy of a historical case that a control plans must declare its control (P4-SYSTEM.14 a43b-2b, D1): the producer
# refuses a declaration without the control's id and statement. These are the words it wrote for every case before the
# literals left it, true for the signed-DIV and M cases alike (each control changes one quotient).
HISTORICAL_CONTROL = ("wrong-quotient", "Predeclared target: wrong quotient must diverge.")
# The prose the producer writes into every planned record whatever the case (the audit of P4-SYSTEM.14 a43b-2a: each
# string `_planned_record` emits). Any other prose string in a planned record must come from the case's own file.
NEUTRAL_PROSE = frozenset((
    A.P._PLACEHOLDER_LIMITATION,
    "Selected public reference; snapshot-parcels-v1 source author. Ancestry unexamined.",
    "No producer-independence or qualification credit.",
    "Predeclared target: fresh baseline and exact-byte repeat.",
    "Predeclared claims, not observations or qualification.",
))


REGENERATE = "python3 -B scripts/case_outcome.py --regenerate"


# P4-SYSTEM.26 c moved the default case to rv64gc-m-forms-v10, declared in that commit and captured in the next slice, which sets this False.
UNCAPTURED_DEFAULT = True


def recorded_replays(case_id: str) -> dict:
    """Each file the case's outcome record lists, and its recorded replay."""
    return {entry["path"]: entry["replay"] for entry in (Outcome.read(ROOT, case_id) or {"files": []})["files"]}


def refuse_absent_input(relative: str) -> None:
    """An input of the copy absent here refuses: every one the default case's outcome record lists is `offline`, so the
    regeneration step rebuilds it, and the copy builds none. An absence no record lists refuses as well."""
    replay = recorded_replays(A.P.CASE_ID).get(relative)
    if replay is None:
        raise FileNotFoundError(f"{relative} is absent here and no outcome record lists it")
    raise FileNotFoundError(f"{relative} is absent here (recorded replay: {replay}): `{REGENERATE}` rebuilds what is offline")


def skip_if_absent(test: unittest.TestCase, *names: str) -> None:
    """Skip an arm whose subject is the default case's own retained files where they are absent here and its outcome record
    lists them; an absent file no record lists fails."""
    absent = [A.PREFIX + "/" + name for name in names if not (ROOT / A.PREFIX / name).is_file()]
    if absent:
        replays = recorded_replays(A.P.CASE_ID)
        unlisted = [path for path in absent if path not in replays]
        test.assertEqual(unlisted, [], "absent here and no outcome record lists it")
        test.skipTest("; ".join(f"{path} absent here (recorded replay: {replays[path]})" for path in absent))


DECLARE = r'''
import sys
from pathlib import Path
runtime = Path(sys.argv[1]); case_id, control_id, statement = sys.argv[2:5]
sys.path.insert(0, str(runtime / "scripts"))
import matched_gpr_case as Case
relative = Case.case_path(case_id)
path = runtime / relative
declaration = Case.read_document(path.read_text(), relative)
declaration["control"] = {**declaration["control"], "id": control_id, "statement": statement}
path.write_text(Case.render(declaration))
'''


def declare_control(runtime: Path, case_id: str = A.P.CASE_ID, control=HISTORICAL_CONTROL) -> None:
    """Write a control id and statement (by default the historical ones) into a runtime copy's declaration. The copy's
    own case reader does it, against the copy's own schema (XTASK.13 slice o), so no live file is read."""
    result = subprocess.run([sys.executable, "-B", "-c", DECLARE, str(runtime), case_id, *control], cwd=runtime,
                            capture_output=True, text=True, timeout=120)
    if result.returncode != 0:
        raise RuntimeError(f"the copy's case reader refused {case_id}: {result.stderr.strip()[-1000:]}")


def string_atoms(form):
    """Every string atom of a parsed form, symbols excluded."""
    if isinstance(form, list):
        for child in form:
            yield from string_atoms(child)
    elif isinstance(form, str) and not isinstance(form, A.S.Symbol):
        yield form


def moved_inputs(root: Path, case_id: str = A.P.CASE_ID) -> list[str]:
    """Pinned inputs whose current bytes differ from the case's manifest — read without the capture code.

    The retained case is current when this is empty and invalidated otherwise (P4-SYSTEM.14 a42as,
    the director's ruling of 2026-10-22): a real-tree assertion predicts its outcome from this list
    instead of requiring the tree to stay frozen."""
    forms = A.S.parse((root / "evidence" / case_id / "dependencies.sexp").read_text())
    manifest = next(form for form in forms if isinstance(form, list) and form and str(form[0]) == "dependencies")
    moved = []
    for item in A.S.children(manifest, "input"):
        path, pin = str(A.S.field(item, "path")), str(A.S.field(item, "sha256"))
        target = root / path
        if not target.is_file() or hashlib.sha256(target.read_bytes()).hexdigest() != pin:
            moved.append(path)
    return moved


def manifest_pins(payload: bytes) -> dict:
    """path -> sha256 of one dependency manifest's input rows."""
    forms = A.S.parse(payload.decode())
    manifest = next(form for form in forms if isinstance(form, list) and form and str(form[0]) == "dependencies")
    return {str(A.S.field(item, "path")): str(A.S.field(item, "sha256")) for item in A.S.children(manifest, "input")}


def reference_candidate(runtime: Path):
    path = runtime / A.DIRECTORY / "references.sexp"
    forms = A.S.parse(path.read_text())
    document = next(form for form in forms if form[0] == "references")
    candidate = next(form for form in A.S.children(document, "candidate")
                     if A.S.field(form, "id") == "sail-riscv")
    return path, forms, candidate


def frozen_files(part: str) -> list[str]:
    """Every file of one part of the frozen copy, at the path it is served at (its `.frozen` suffix dropped). The suffix
    keeps RECORD-SCHEMA, which finds catalogues by basename anywhere in the tree, from judging a frozen copy as a record."""
    files = [p.relative_to(FIXTURE / part).as_posix() for p in (FIXTURE / part).rglob("*") if p.is_file()]
    if not files or any(not name.endswith(".frozen") for name in files):
        raise RuntimeError(f"the frozen copy's {part}/ is empty or holds a file without its .frozen suffix: {FIXTURE}")
    return sorted(name[:-len(".frozen")] for name in files)


def copy_frozen(root: Path, *code: str, parts=("runtime",)) -> None:
    """A root of the frozen data (the named parts) and the live code: `code.txt`'s modules and any named beside them."""
    modules = sorted(set((FIXTURE / "code.txt").read_text().split()) | set(code))
    copies = [(FIXTURE / part / (relative + ".frozen"), relative) for part in parts for relative in frozen_files(part)]
    copies += [(ROOT / relative, relative) for relative in modules]
    for source, relative in copies:
        path = root / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, path)


BUILD = r'''
import json, sys
from pathlib import Path
root = Path(sys.argv[1]); case_id = sys.argv[2]
sys.path.insert(0, str(root / "scripts"))
import capture_div as A
import prepare_div_inputs as Prep
case = A.P._declared_case(A.P.Case.read_document((root / A.P.Case.case_path(case_id)).read_text(), "frozen"))
print(json.dumps({item.name: (Prep.before_slice_d_bytes(item.payload) if item.name == "reference-config.json"
                              else item.payload).hex() for item in Prep.curate(root, case)}))
'''


def built_inputs(scratch: Path) -> dict[str, bytes]:
    """The frozen case's four prepared inputs (path -> bytes), built by the copy's own preparer in a root of the frozen
    data and the live code (its guest source, definitions, state and configuration, never the live tree's), and held to
    the reviewed bytes: a difference refuses by name. From P4-SYSTEM.23 c to XTASK.13 slice o the live preparer built them
    from the live tree, so a damaged live definition or state refused every control again."""
    root = scratch / "build"
    copy_frozen(root, PREPARER, parts=("runtime", "build"))
    result = subprocess.run([sys.executable, "-B", "-c", BUILD, str(root), FIXTURE_CASE], cwd=root,
                            capture_output=True, text=True, timeout=300)
    if result.returncode != 0:
        raise RuntimeError(f"the frozen copy's preparer refused {FIXTURE_CASE}: {result.stderr.strip()[-1000:]}")
    built = {name: bytes.fromhex(payload) for name, payload in json.loads(result.stdout.splitlines()[-1]).items()}
    if sorted(built) != sorted(BUILT):
        raise RuntimeError("the preparer built another set of inputs than the frozen case's four")
    for name, payload in built.items():
        if hashlib.sha256(payload).hexdigest() != BUILT[name]:
            raise RuntimeError(f"{FIXTURE_CASE}/{name} built inside the frozen copy differs from its reviewed bytes")
    return {A.prefix(FIXTURE_CASE) + "/" + name: payload for name, payload in built.items()}


AUTHOR = r'''
import sys
from pathlib import Path
from types import SimpleNamespace
runtime = Path(sys.argv[1]); case_id = sys.argv[2]
sys.path.insert(0, str(runtime / "scripts"))
import capture_div as A
import derive_rv64gc_expectations as Author
# The named case's declaration as the copy holds it, so a frozen copy's own case serves (its live directory may have left).
declared = A.P.Case.read_case(case_id, runtime)
case = SimpleNamespace(program=declared["program"], instructions=declared["instructions"])
derived = Author.derive_snapshot((runtime / A.Review.guest_path(case)).read_bytes(), program=case.program,
                                 instructions=case.instructions)
lines = []
for step in derived.steps:
    lines.append(f"[{step.n}] [M]: 0x{step.pc:016x} (0x{step.instruction_bits:08x}) synthetic fixture")
    lines.extend(f"x{reg} <- 0x{value:016x}" for reg, value in step.writes)
sys.stdout.write("\n".join(lines) + "\n")
'''


def mutate(runtime: Path) -> None:
    """Apply the selected seam to a runtime's copy of the command, once."""
    if MUTATION:
        path = runtime / "scripts/capture_div.py"
        source = path.read_text()
        before, after = SEAMS[MUTATION]
        if source.count(before) != 1:
            raise RuntimeError("command omission target must be singular")
        path.write_text(source.replace(before, after, 1))


def synthesize_reference(runtime: Path, *, exit_code=0, case_id=A.P.CASE_ID) -> None:
    """Change only owned fixture identities in a runtime copy; a child imports them fresh.

    The pinned reference binary becomes a script that writes the author-derived trace of the
    named case's guest, so the copy is a current, self-consistent package whose three runs need
    no Sail. The trace is authored inside the copy, by its own author and assembler over its own
    definitions and declaration (XTASK.13 slice o), so no live file is read. Shared with
    probe_div_method, whose deep arms run against such a synthetic current capture of the
    retained case (a42ax), and with probe_div_capture_retention."""
    authored = subprocess.run([sys.executable, "-B", "-c", AUTHOR, str(runtime), case_id], cwd=runtime,
                              capture_output=True, text=True, timeout=300)
    if authored.returncode != 0:
        raise RuntimeError(f"the copy's author refused {case_id}: {authored.stderr.strip()[-1000:]}")
    trace = authored.stdout.encode()
    path, forms, candidate = reference_candidate(runtime)
    old = A.S.field(candidate, "binary_sha256")
    binary = runtime / A.S.field(candidate, "binary")
    binary.parent.mkdir(parents=True, exist_ok=True)
    binary.write_text("#!" + sys.executable + " -B\nfrom pathlib import Path\nimport sys\n"
                      + "Path(sys.argv[9]).write_bytes(" + repr(trace) + ")\n"
                      + "sys.exit(" + str(exit_code) + ")\n")
    binary.chmod(0o755)
    digest = hashlib.sha256(binary.read_bytes()).hexdigest()
    A.S.children(candidate, "binary_sha256")[0][1] = digest
    path.write_text(A.R.render_forms(forms))
    identity = runtime / A.IDENTITY_PATH
    identity.write_bytes(identity.read_bytes().replace(old.encode(), digest.encode()))
    entry = runtime / "scripts/capture_div.py"
    entry.write_text(entry.read_text().replace(A.IDENTITY_ROW[-1], hashlib.sha256(identity.read_bytes()).hexdigest(), 1))


class CommandTests(unittest.TestCase):
    PREFIX = A.prefix(FIXTURE_CASE)

    @classmethod
    def setUpClass(cls):
        base = ROOT / "target/div-command-controls"
        base.mkdir(parents=True, exist_ok=True)
        cls.scratch = TemporaryDirectory(dir=base)
        cls.built = built_inputs(Path(cls.scratch.name))

    @classmethod
    def tearDownClass(cls):
        cls.scratch.cleanup()

    def setUp(self):
        temporary = TemporaryDirectory(dir=ROOT / "target/div-command-controls")
        self.addCleanup(temporary.cleanup)
        self.runtime = Path(temporary.name) / "runtime"
        # Data from the frozen copy, code from the live tree: the controls judge the tool, not today's dossier.
        copy_frozen(self.runtime)
        for relative, payload in self.built.items():
            (self.runtime / relative).write_bytes(payload)
        declare_control(self.runtime, FIXTURE_CASE)
        mutate(self.runtime)

    def live_copy(self) -> Path:
        """The tools' default case's reviewed files, copied from the live tree: the runtime of the deliberate real-tree
        arm. An absent prepared input refuses, naming the step that rebuilds it."""
        runtime = self.runtime.parent / "live"
        paths = {row["path"] for row in A.Review.review()["files"]} | {row[2] for row in A.prepared_inputs(A.P.CASE_ID)}
        for relative in sorted(paths):
            path = runtime / relative
            path.parent.mkdir(parents=True, exist_ok=True)
            if (ROOT / relative).is_file():
                shutil.copy2(ROOT / relative, path)
            else:
                refuse_absent_input(relative)
        declare_control(runtime)
        mutate(runtime)
        return runtime

    def inspect(self, mode="audit", *, runtime=None, case=FIXTURE_CASE):
        result = subprocess.run([sys.executable, *(["-O"] if sys.flags.optimize else []),
                                 "-B", "-c", CHILD, str(runtime or self.runtime), mode, case], cwd=ROOT,
                                capture_output=True, text=True, timeout=120)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        return json.loads(result.stdout.splitlines()[-1])

    def candidate(self):
        return reference_candidate(self.runtime)

    def synthetic_reference(self, *, exit_code=0):
        synthesize_reference(self.runtime, exit_code=exit_code, case_id=FIXTURE_CASE)

    def first_input(self) -> Path:
        """The frozen case's first prepared input in this runtime: its declaration's first `prepared` row, read as plain
        data (the case reader would validate it against the live schema)."""
        forms = A.S.parse((self.runtime / A.P.Case.case_path(FIXTURE_CASE)).read_text())
        case = next(form for form in forms if isinstance(form, list) and form and str(form[0]) == "case")
        return self.runtime / self.PREFIX / str(A.S.field(A.S.children(case, "prepared")[0], "name"))

    def test_exact_declaration_inventory_and_readonly_copy(self):
        result = self.inspect()
        self.assertEqual((result["status"], result["children"], result["inputs"]), ("pending", 67, 76))
        self.assertTrue(result["exact_inventory"])
        self.assertEqual(result["writes"], [])
        self.assertEqual(result["frozen"], [True] * 5)
        self.assertEqual(result["raw_issues"], [])
        self.assertEqual(result["witnesses"], dict(step_n=2, register="x7"))  # the frozen case's one claim, signed-quotient
        self.assertTrue(result["roots"])
        self.assertTrue(all(0 < size <= 65536 for size in result["declarations"].values()))
        self.assertFalse((self.runtime / ".git").exists())
        self.assertFalse((self.runtime / ".materials").exists())
        # The four prepared inputs and the case's declaration; nothing is written beside them.
        self.assertEqual(sorted(path.name for path in (self.runtime / self.PREFIX).iterdir()), sorted(["case.sexp", *BUILT]))

    def test_retained_native_declarations_match_the_current_actual_package(self):
        """A declaration naming no control id/statement is history since a43b-2b (D1): its preparation is refused by name
        before any process, held on the default case without one. The copy regenerates the declarations — every pin
        current: each retained declaration equals its regeneration; a pinned input moved: the regenerated manifest differs
        from the retained one in exactly the moved inputs, the retained manifest pin reports mismatch, and no declaration is
        silently borrowed (a42as). The default was the legacy signed-DIV case, itself history, until P4-SYSTEM.23 c; it is
        rv64gc-m-forms-v9, captured at d, so what moved is measured on a live copy of it (whose control the copy may
        rewrite) against the retained manifest, and the regenerated manifest names exactly the retained one's inputs. This
        arm is the live tree's on purpose (XTASK.13 slice o): its subject is the retained package."""
        from unittest.mock import patch

        skip_if_absent(self, "planned-experiment.sexp", "dependencies.sexp", "authorities.sexp")

        with patch.object(subprocess, "Popen", side_effect=AssertionError("unexpected declaration process")):
            case = A.P.reviewed_case(A.P.CASE_ID)
            with patch.object(A.P, "reviewed_case", return_value=replace(case, control_id=None, control_statement=None)):
                with self.assertRaisesRegex(A.AuthorityError, "declares no control id/statement"):
                    A.prepare_capture()
        live = self.live_copy()
        pins = manifest_pins((ROOT / A.PREFIX / "dependencies.sexp").read_bytes())
        moved = [path for path, pin in pins.items() if not (live / path).is_file()
                 or hashlib.sha256((live / path).read_bytes()).hexdigest() != pin]
        regenerated = {name: text.encode() for name, text in
                       self.inspect("declarations", runtime=live, case=A.P.CASE_ID).items()}
        for name, payload in regenerated.items():
            with self.subTest(name=name):
                record = dict(id=name, role="declaration", path=A.PREFIX + "/" + name,
                              sha256=hashlib.sha256(payload).hexdigest())
                snapshot = A.Artifacts.read_snapshot(ROOT, "input", record, max_bytes=65536)
                if not moved or name != "dependencies.sexp" and snapshot.pin.disposition == "matched":
                    self.assertEqual(snapshot.pin.disposition, "matched", snapshot.pin.reason)
                    self.assertEqual(snapshot.data, payload)
                else:
                    self.assertEqual(snapshot.pin.disposition, "mismatch", snapshot.pin.reason)
        if moved:
            tracked = manifest_pins((ROOT / A.PREFIX / "dependencies.sexp").read_bytes())
            current = manifest_pins(regenerated["dependencies.sexp"])
            self.assertEqual((sorted(set(tracked) - set(current)), sorted(set(current) - set(tracked))), ([], []))
            self.assertEqual(sorted(path for path in tracked if tracked[path] != current[path]), sorted(moved))

    def test_planned_record_carries_the_declared_control_and_no_producer_case_prose(self):
        """D3 (P4-SYSTEM.14 a43b-2a): a declaration whose control id and statement are unique tokens plans a record
        carrying exactly those tokens, and every prose string of the record comes from the case file or the
        producer's reviewed neutral set — a case-specific literal in the producer fails here by name."""
        token = ("token-a43b-control", "Token a43b: the declared control target, not a producer literal.")
        declare_control(self.runtime, FIXTURE_CASE, control=token)
        planned = self.inspect("declarations")["planned-experiment.sexp"]
        forms = A.S.parse(planned)
        experiment = next(form for form in forms if isinstance(form, list) and form[0] == "experiment")
        graph = A.S.children(experiment, "verification")[0]
        self.assertEqual(([A.S.field(item, "id") for item in A.S.children(graph, "control_run")],
                          A.S.field(experiment, "control")), ([token[0]], token[1]))
        declared = set(string_atoms(A.S.parse((self.runtime / A.P.Case.case_path(FIXTURE_CASE)).read_text())))
        foreign = sorted({atom for atom in string_atoms(forms) if " " in atom} - declared - NEUTRAL_PROSE)
        self.assertEqual(foreign, [], "prose the producer wrote that the case does not declare")

    def test_actual_canonical_capture_is_intact_and_its_declaration_prepares(self):
        from unittest.mock import patch

        if UNCAPTURED_DEFAULT:
            # Declared and uncaptured: no result is present, no outcome record lists one to vouch for it, and the declaration prepares.
            self.assertFalse((ROOT / A.PREFIX / "verification.json").exists())
            self.assertIsNone(Outcome.read(ROOT, A.P.CASE_ID))
            self.assertEqual(A.prepare_capture().authorities.case_id, A.P.CASE_ID)
            return
        skip_if_absent(self, "verification.json")

        with patch.object(subprocess, "Popen", side_effect=AssertionError("unexpected retained-check process")):
            path = A.PREFIX + "/verification.json"
            observed = A.Artifacts.observe_bounded_file(ROOT, path, max_bytes=65536)
            self.assertEqual(observed.disposition, "observed", observed.reason)
            snapshot = A.Artifacts.read_snapshot(
                ROOT, "input", dict(id="verification", path=path, sha256=observed.sha256), max_bytes=65536)
            self.assertEqual(snapshot.pin.disposition, "matched", snapshot.pin.reason)
            report = json.loads(snapshot.data)
            self.assertEqual(report["format_version"], "div-capture-verification-v1")
            self.assertFalse(report["qualification"])
            self.assertTrue(report["complete_canonical_capture"])
            outputs = [item for run in report["runs"] for item in run["outputs"]]
            self.assertEqual(len(outputs), 12)
            self.assertEqual({item["object"] for item in outputs}, {
                A.PREFIX + "/" + kind + suffix
                for kind in ("baseline", "repeat", "control")
                for suffix in (".trace", ".stdout", ".stderr", ".receipt.sexp")})
            for item in outputs:
                with self.subTest(observation=item["observation_id"]):
                    record = {**item, "id": item["observation_id"], "path": item["object"]}
                    bound = A.Unit.C.TRACE_BYTES if item["role"] == "raw-gpr" else A.Unit.C.STREAM_BYTES
                    observed = A.Artifacts.read_snapshot(ROOT, "observation", record, max_bytes=bound)
                    self.assertEqual(observed.pin.disposition, "matched", observed.pin.reason)
                    self.assertEqual(len(observed.data), item["byte_size"])
            retained = report["measured_experiment"]
            pin = {**retained, "path": retained["object"]}
            self.assertEqual(pin["path"], A.PREFIX + "/measured-experiment.sexp")
            measured = A.Artifacts.read_snapshot(ROOT, "observation", pin, max_bytes=65536)
            self.assertEqual(measured.pin.disposition, "matched", measured.pin.reason)
            forms = [form for form in A.S.parse(measured.data.decode()) if form[0] != "comment"]
            self.assertEqual(len(forms), 1)
            # Every retained output above is intact. The case's declaration names its control, so its inventory prepares,
            # before any process; whether its pins still hold is the declarations arm's prediction (a42as). Until
            # P4-SYSTEM.23 c the default was history, a declaration naming no control, refused by name here.
            self.assertEqual(A.prepare_capture().authorities.case_id, A.P.CASE_ID)

    def test_three_fresh_synthetic_processes_offline_evaluation_and_preserved_reuse(self):
        self.synthetic_reference()
        result = self.inspect("integration")
        self.assertEqual(result, dict(status="pending", collection="recorded", evaluation="pending",
                                     findings={name: "matched" for name in (
                                         "input_review", "impact", "expected_author", "source_property", "source_values", "source_image")},
                                     pids=3, measured=True, charge=True, reuse="refused", preserved=True, offline="pending"))

    def test_failed_process_remains_data_and_stops_collection(self):
        self.synthetic_reference(exit_code=7)
        result = self.inspect("integration")
        self.assertEqual((result["status"], result["collection"], result["evaluation"], result["pids"]),
                         ("failed", "failed", None, 1))
        receipt = self.runtime / self.PREFIX / "baseline.receipt.sexp"
        self.assertTrue(receipt.is_file())
        self.assertFalse((self.runtime / self.PREFIX / "repeat.trace").exists())

    def test_each_missing_native_declaration_stops_before_delegate(self):
        for name in ("planned-experiment.sexp", "dependencies.sexp", "authorities.sexp"):
            with self.subTest(name=name):
                try:
                    result = self.inspect("missing:" + name)
                    self.assertEqual(result["status"], "unavailable", result)
                finally:
                    self.clear_declarations()

    def test_each_changed_native_declaration_stops_before_delegate(self):
        for name in ("planned-experiment.sexp", "dependencies.sexp", "authorities.sexp"):
            with self.subTest(name=name):
                try:
                    result = self.inspect("changed:" + name)
                    self.assertEqual(result["status"], "refused", result)
                finally:
                    self.clear_declarations()

    def clear_declarations(self):
        for name in ("planned-experiment.sexp", "dependencies.sexp", "authorities.sexp"):
            path = self.runtime / self.PREFIX / name
            if path.exists():
                path.unlink()

    def test_assertion_failures_cannot_contaminate_later_declaration_subcases(self):
        from unittest.mock import patch

        for method in ("test_each_missing_native_declaration_stops_before_delegate",
                       "test_each_changed_native_declaration_stops_before_delegate"):
            observed = []

            def injected(case, mode):
                paths = [case.runtime / case.PREFIX / name for name in (
                    "planned-experiment.sexp", "dependencies.sexp", "authorities.sexp")]
                observed.append(not any(path.exists() for path in paths))
                for path in paths:
                    path.write_bytes(b"owned injected fixture")
                return dict(status="pending")

            result = unittest.TestResult()
            with patch.object(CommandTests, "inspect", injected):
                CommandTests(method).run(result)
            self.assertEqual(result.errors, [])
            self.assertEqual(len(result.failures), 3)
            self.assertEqual(observed, [True] * 3)

    def test_missing_prepared_input_is_unavailable(self):
        self.first_input().unlink()
        self.assertEqual(self.inspect("prepare")["status"], "unavailable")
        result = self.inspect("unavailable-kind")
        self.assertEqual((result["status"], result["kind"]), ("unavailable", "CaptureUnavailable"))
        self.assertIn("permission denied", result["reason"])

    def test_changed_prepared_input_refuses(self):
        self.first_input().write_bytes(b"changed")
        self.assertEqual(self.inspect("prepare")["status"], "refused")

    def test_oversized_prepared_input_refuses(self):
        self.first_input().write_bytes(b"x" * 65537)
        self.assertEqual(self.inspect("prepare")["status"], "refused")

    def test_linked_prepared_input_refuses_even_with_correct_bytes(self):
        path = self.first_input()
        payload = path.read_bytes()
        path.unlink()
        target = path.with_name("owned-copy")
        target.write_bytes(payload)
        path.symlink_to(target.name)
        self.assertEqual(self.inspect("prepare")["status"], "refused")

    def test_nested_repository_boundary_refuses(self):
        (self.runtime / "evidence/.git").write_text("owned fixture")
        self.assertEqual(self.inspect("prepare")["status"], "refused")

    def test_changed_selected_binary_pin_does_not_match_retained_identity(self):
        path, forms, candidate = self.candidate()
        A.S.children(candidate, "binary_sha256")[0][1] = "0" * 64
        path.write_text(A.R.render_forms(forms))
        self.assertEqual(self.inspect("prepare")["status"], "refused")

    def test_authority_view_drift_between_reviews_refuses(self):
        self.assertEqual(self.inspect("drift")["status"], "refused")

    def test_duplicate_raw_field_refuses_before_mapping(self):
        self.assertEqual(self.inspect("bad-raw")["status"], "refused")

    def test_existing_observation_refuses_without_process_or_replacement(self):
        self.synthetic_reference()
        result = self.inspect("existing-output")
        self.assertEqual(result, dict(status="refused", runs=0, old="old historical bytes"))

    def test_failed_cli_findings_return_nonzero(self):
        self.assertEqual(self.inspect("failed-cli"), dict(exit=1))

    def test_cli_declaration_is_readonly_and_capture_is_unavailable(self):
        command = [sys.executable, *(["-O"] if sys.flags.optimize else []), "-B",
                   str(self.runtime / "scripts/capture_div.py")]
        result = subprocess.run([*command, "--declare", "--case", FIXTURE_CASE], cwd=ROOT, capture_output=True, text=True, timeout=120)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        declared = json.loads(result.stdout)
        self.assertEqual((declared["canonical_capture"], declared["qualification"]), (False, False))
        self.assertEqual(len(declared["files"]), 3)
        result = subprocess.run([*command, "--capture", "--case", FIXTURE_CASE], cwd=ROOT, capture_output=True, text=True, timeout=120)
        self.assertEqual(result.returncode, 2, result.stdout + result.stderr)
        self.assertEqual(json.loads(result.stdout)["disposition"], "unavailable")


def main():
    global MUTATION
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--mutation", choices=sorted(SEAMS))
    MUTATION = parser.parse_args().mutation
    suite = unittest.defaultTestLoader.loadTestsFromTestCase(CommandTests)
    result = unittest.TextTestRunner(stream=sys.stderr, verbosity=1).run(suite)
    skipped = f"; {len(result.skipped)} skipped (absent here)" if result.skipped else ""
    print(f"DIV-COMMAND: {result.testsRun} tests / {len(result.failures)} failures / {len(result.errors)} errors; synthetic processes, no Sail or qualification{skipped}")
    return 0 if result.wasSuccessful() else 1


if __name__ == "__main__":
    sys.exit(main())

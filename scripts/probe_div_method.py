#!/usr/bin/env python3
"""Finite DIV method controls in isolated runtime copies; never execute Sail."""

from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
import unittest
from reused_folder import reused_folder

sys.dont_write_bytecode = True

import capture_div as A
import case_outcome as Outcome
import probe_div_command as Command  # the synthetic reference and the manifest reading (a42as)
from hang_guard import HANG
import review_div_method as M


ROOT = Path(__file__).resolve().parent.parent
DECLARATIONS = ("planned-experiment.sexp", "dependencies.sexp", "authorities.sexp")
# Builds a CURRENT synthetic retained case in a runtime copy: current declarations, three
# synthetic processes, the measured experiment persisted. No Sail, no reference binary.
SYNTHESIZE = r'''
from pathlib import Path
import json, sys
runtime = Path(sys.argv[1]); sys.path.insert(0, str(runtime / "scripts")); sys.dont_write_bytecode = True
import capture_div as A
import review_div_method as M
case, prefix = M.RETAINED_CASE_ID, A.prefix(M.RETAINED_CASE_ID)
declaration = A.prepare_capture(case)
for name, payload in A.declaration_files(declaration):
    with (runtime / prefix / name).open("xb") as stream: stream.write(payload)
result = A.capture(case)
if result.disposition == "pending":
    with (runtime / prefix / "measured-experiment.sexp").open("xb") as stream: stream.write(result.experiment)
print(json.dumps(dict(status=result.disposition, reason=result.reason)))  # a42bb: the reason is kept
'''
MUTATION = None
SEAMS = {
    "declaration-binding": ("review_div_method.py", '''        for name, payload in A.declaration_files(declaration):
            budget.snapshot("input", dict(id=name, path=A.prefix(case_id) + "/" + name,
                                          sha256=hashlib.sha256(payload).hexdigest()), expected=payload)
''', ""),
    "capture-origin": ("review_div_method.py", "sha256=retained.measured_sha256, byte_size=retained.measured_bytes",
                       'sha256=A.Artifacts.observe_bounded_file(ROOT, A.prefix(case_id) + "/measured-experiment.sexp", max_bytes=A.SMALL_BYTES).sha256, byte_size=retained.measured_bytes'),
    "record-binding": ("matched_gpr_adequacy.py", '''        _need(normalized == planned_forms, "measured record changes non-observation predeclaration data")
''', ""),
    "influence-selection": ("matched_gpr_adequacy.py", '''            _need(len(selected) == 1
                  and (selected[0].kind, selected[0].profile_ids, selected[0].fingerprint, selected[0].path)
                  == ("evidence", (frozen.profile_id,), digest, None),
                  "reviewed evidence fingerprint differs from actual predeclaration")
''', ""),
    "finding-completeness": ("matched_gpr_adequacy.py", '''        if missing:
            return MethodFinding("pending", "required method findings have not been computed", missing)
''', ""),
    "evaluation-selection": ("matched_gpr_adequacy.py", '''        _need(type(evaluation.manifest.plan) is M.ManifestPlan
              and evaluation.manifest.plan == review.manifest,
              "evaluated manifest/relations differ from independently reviewed selection")
''', ""),
    "artifact-selection": ("matched_gpr_adequacy.py", '''            _need((item.role, item.path, item.pin.disposition, item.pin.sha256)
                  == (role, path, "matched", digest) and item.data is None
                  and (size is None or item.pin.byte_size == size),
                  "authenticated file differs from bound record or retains payload")
''', ""),
    "typed-findings": ("matched_gpr_adequacy.py", '''            _need(type(value) is expected_types[name], "invalid required finding type: " + name)
''', ""),
    "shared-budget": ("review_div_method.py", "        self.charged -= allowance - pin.byte_size\n",
                      "        self.charged -= allowance\n"),
    "evaluation-accounting": ("review_div_method.py", '''            if (type(authentication) is not A.Unit.Evaluation.AuthenticationSummary
                    or type(authentication.charged_read_bytes) is not int
                    or not 0 <= authentication.charged_read_bytes <= allowance
                    or type(authentication.authenticated_bytes) is not int
                    or not 0 <= authentication.authenticated_bytes <= authentication.charged_read_bytes):
                raise _Stopped("refused", "evaluator read receipt exceeds delegated allowance")
''', ""),
    "checker-census": ("review_div_method.py", '''        A.Review.import_census(sources, roots=frozenset({"review_div_method"}), reviewed=SOURCE_MODULES)
''', ""),
    "checker-recheck": ("review_div_method.py", "                sources.recheck()\n", "                pass\n"),
    "stale-route": ("review_div_method.py", "            _stale_declaration_route(budget, case_id, retained)  # stops `stale` on a moved pin of the route\n",
                    "            pass\n"),
    "runtime-root": ("review_div_method.py", '''        if ROOT != A.ROOT or ROOT != A.Review.ROOT or ROOT != A.V.ROOT:
            raise _Stopped("refused", "method owners do not share the selected runtime root")
''', ""),
    "native-envelope": ("matched_gpr_adequacy.py", '''    _need(type(payload) is bytes and 0 < len(payload) <= F.DOCUMENT_BYTES,
          "native record must be immutable bytes within 1..65536")
''', ""),
    # GEN-UNTRACK.3 b2: an absent file is named by its repository path; the policy review reads the measured record's.
    "unavailable-path": ("review_div_method.py", '''            raise _Stopped(disposition, record["path"] + ": " + pin.reason)
''', '''            raise _Stopped(disposition, pin.reason)
'''),
    "capture-unavailable-reason": ("review_div_method.py",
                                   "    except A.CaptureUnavailable as error:  # its own words name the repository path that is absent (GEN-UNTRACK.3 b2)\n",
                                   "    except ZeroDivisionError as error:\n"),
}

# Each omission runs its discriminating test. Both ordinary suites run all 24
# tests; repeating unrelated cold-runtime cases under every broken fixture adds
# no evidence about the omitted predicate.
MUTATION_TESTS = {
    "declaration-binding": "test_missing_and_changed_predeclarations_cannot_borrow_current_parent",
    "capture-origin": "test_self_consistent_unreviewed_capture_is_not_the_curated_origin",
    "record-binding": "test_only_measured_metadata_may_change_the_predeclaration",
    "influence-selection": "test_influence_evidence_selects_the_actual_predeclaration",
    "finding-completeness": "test_partial_and_unsupported_findings_never_become_satisfied",
    "evaluation-selection": "test_evaluation_cannot_supply_another_selected_plan",
    "artifact-selection": "test_authenticated_selection_and_payload_release_bind",
    "typed-findings": "test_plain_public_finding_types_are_required",
    "shared-budget": "test_native_and_evaluator_reads_share_exact_and_short_allowances",
    "evaluation-accounting": "test_bad_evaluator_accounting_keeps_the_full_reservation",
    "checker-census": "test_checker_import_census_and_late_recheck_are_required",
    "checker-recheck": "test_late_checker_change_keeps_independent_computed_findings",
    "runtime-root": "test_runtime_root_cannot_fall_back_to_valid_parent_data",
    "stale-route": "test_history_the_producer_refuses_is_stale_naming_its_moved_declaration",
    "native-envelope": "test_native_envelope_precedes_parsing",
    "unavailable-path": "test_an_absent_capture_is_named_where_the_policy_review_reads_it",
    "capture-unavailable-reason": "test_an_absent_prepared_input_is_named_by_its_path",
}


CHILD = r'''
from pathlib import Path
from dataclasses import asdict,replace,FrozenInstanceError
from copy import deepcopy
from unittest.mock import patch
from types import SimpleNamespace
from contextlib import redirect_stdout,redirect_stderr
from io import StringIO
import hashlib,json,subprocess,sys
root=Path(sys.argv[1]);mode=sys.argv[2];argument=sys.argv[3] if len(sys.argv)>3 else None
sys.path.insert(0,str(root/'scripts'));sys.dont_write_bytecode=True
processes=[]
def denied(*args,**kwargs):
 processes.append(True);raise RuntimeError('unexpected reference process')
subprocess.Popen=denied
import capture_div as A
import matched_gpr_adequacy as K
import review_div_method as M
PREFIX=A.prefix(M.RETAINED_CASE_ID)
def digest(data):return hashlib.sha256(data).hexdigest()
def fixture(evaluate=True):
 d=A.prepare_capture(M.RETAINED_CASE_ID)
 c=K.freeze_review(planned_experiment=d.planned_experiment,dependencies=d.dependencies,
                  scope=d.authorities.scope,current_candidate=dict(d.authorities.reference.fields),
                  inventory=d.inventory,impact_review=d.impact,case_id=M.RETAINED_CASE_ID)
 data=(root/PREFIX/'measured-experiment.sexp').read_bytes()
 b=K.bind_measured_capture(c,data)
 e=None
 if evaluate:
  raw=next(f for f in A.S.parse(data.decode()) if f[0]=='experiment')
  e=A.Unit.Evaluation.evaluate_retained_unit(root,raw_experiment=raw,scope=d.authorities.scope,
    current_candidate=dict(d.authorities.reference.fields),reviewed_inputs=d.inventory,
    author_review=d.author,impact_review=d.impact,property_authority=d.authorities.property_authority,case_id=M.RETAINED_CASE_ID)
 return d,c,data,b,e
def report(result):
 value=asdict(result);value['checker_source_count']=len(value.pop('checker_sources'))
 value['root']=M.ROOT==root and A.ROOT==root and A.Review.ROOT==root and A.V.ROOT==root
 value['processes']=len(processes);return value
if mode=='normal':
 result=report(M.review_method())
elif mode=='refused-unmoved':
 with patch.object(A,'prepare_capture',side_effect=A.AuthorityError('synthetic refusal')):
  result=report(M.review_method())
elif mode=='unknown':
 with patch.object(A,'prepare_capture',side_effect=RuntimeError('unexpected preparation')):
  result=report(M.review_method(case_id='not-reviewed'))
elif mode=='invalid-budget':
 bad={'boolean':True,'negative':-1,'large':M.TOTAL_BYTES+1,'zero':0}[argument]
 with patch.object(A.Review,'Snapshots',side_effect=RuntimeError('unexpected source I/O')):
  result=report(M.review_method(max_read_bytes=bad))
elif mode=='budget':
 result=report(M.review_method(max_read_bytes=int(argument)))
elif mode=='bad-accounting':
 d,c,data,b,e=fixture()
 bad={'boolean':True,'negative':-1,'overflow':M.TOTAL_BYTES+1,
      'under':e.authentication.authenticated_bytes-1}[argument]
 corrupt=replace(e,authentication=replace(e.authentication,charged_read_bytes=bad))
 with patch.object(A.Unit.Evaluation,'evaluate_retained_unit',return_value=corrupt):
  result=report(M.review_method())
elif mode=='read-only':
 before={p.relative_to(root).as_posix():p.read_bytes() for p in root.rglob('*') if p.is_file()}
 r=M.review_method();after={p.relative_to(root).as_posix():p.read_bytes() for p in root.rglob('*') if p.is_file()}
 result=report(r);result['unchanged']=before==after
elif mode=='immutable':
 r=M.review_method();blocked=[]
 for value,field in [(r,'disposition'),(r.checker_sources[0],'sha256')]:
  try:setattr(value,field,None)
  except FrozenInstanceError:blocked.append(True)
  else:blocked.append(False)
 result=report(r);result['frozen']=blocked
elif mode=='root-mismatch':
 (root/PREFIX/'baseline.trace').unlink();M.ROOT=Path.cwd().resolve()
 result=report(M.review_method())
elif mode=='late-source':
 original=A.Unit.Evaluation.evaluate_retained_unit
 def late(*args,**kwargs):
  result=original(*args,**kwargs)
  p=root/'scripts/review_div_method.py';p.write_bytes(p.read_bytes()+b'\n# owned late source change\n')
  return result
 with patch.object(A.Unit.Evaluation,'evaluate_retained_unit',side_effect=late):
  result=report(M.review_method())
elif mode=='bad-import':
 # The fixture appended the harmless stdlib import before this fresh child loaded.
 result=report(M.review_method())
elif mode=='forged':
 p=root/PREFIX/'baseline.stdout';p.write_bytes(p.read_bytes()+b'\n')
 receipt=root/PREFIX/'baseline.receipt.sexp';doc=A.F.parse_capture(receipt.read_bytes(),path=PREFIX+'/baseline.receipt.sexp')
 item=next(row for row in doc['observation'] if row['role']=='process-stdout')
 item.update(sha256=digest(p.read_bytes()),byte_size=p.stat().st_size)
 receipt.write_bytes(A.F.encode_capture(doc,path=PREFIX+'/baseline.receipt.sexp'))
 measured=root/PREFIX/'measured-experiment.sexp';forms=A.S.parse(measured.read_text())
 raw=next(f for f in forms if f[0]=='experiment');graph=A.S.children(raw,'verification')[0]
 for row in A.S.children(graph,'observation'):
  identity=A.S.field(row,'id')
  if identity in {'baseline-process-stdout','baseline-process-receipt'}:
   source=p if identity.endswith('stdout') else receipt;payload=source.read_bytes()
   A.S.children(row,'sha256')[0][1]=digest(payload);A.S.children(row,'byte_size')[0][1]=len(payload)
 measured.write_text(A.R.render_forms(forms))
 d,c,data,b,e=fixture();result=report(M.review_method());result.update(lower=e.disposition,binding=b.disposition)
elif mode=='changed-parent':
 d,c,data,b,e=fixture(False);forms=A.S.parse(data.decode());raw=next(f for f in forms if f[0]=='experiment')
 graph=A.S.children(raw,'verification')[0]
 if argument=='prose':A.S.children(raw,'reproduced')[0][1]='changed historical prose'
 elif argument=='comment':next(f for f in forms if f[0]=='comment')[1]='changed original comment'
 elif argument=='control':A.S.children(A.S.children(graph,'control_run')[0],'reason')[0][1]='changed control reason'
 elif argument=='property':A.S.children(A.S.children(graph,'property')[0],'statement')[0][1]='different property claim'
 result=asdict(K.bind_measured_capture(c,A.R.render_forms(forms).encode()))
elif mode=='allowed-metadata':
 d,c,data,b,e=fixture(False);forms=A.S.parse(data.decode());raw=next(f for f in forms if f[0]=='experiment')
 graph=A.S.children(raw,'verification')[0]
 row=A.S.children(graph,'observation')[0];A.S.children(row,'sha256')[0][1]='0'*64;A.S.children(row,'byte_size')[0][1]=0
 A.S.children(A.S.children(graph,'run')[0],'process_exit')[0][1]=7
 result=asdict(K.bind_measured_capture(c,A.R.render_forms(forms).encode()))
elif mode=='envelope':
 d,c,data,b,e=fixture(False)
 bad={'mutable':bytearray(data),'empty':b'','oversized':b' '*65537}[argument]
 result=asdict(K.bind_measured_capture(c,bad))
elif mode=='graph-evidence':
 d,c,data,b,e=fixture(False);key=A.Impact.project_inputs(d.inventory).evidence_key
 def corrupt(graph):
  nodes=tuple(replace(n,**({'fingerprint':'0'*64} if argument=='digest' else {'path':'evidence/unrelated.sexp'})) if n.key==key else n for n in graph.nodes)
  return replace(graph,nodes=nodes)
 impact=replace(d.impact,previous=corrupt(d.impact.previous),current=corrupt(d.impact.current))
 try:
  K.freeze_review(planned_experiment=d.planned_experiment,dependencies=d.dependencies,scope=d.authorities.scope,
    current_candidate=dict(d.authorities.reference.fields),inventory=d.inventory,impact_review=impact,case_id=M.RETAINED_CASE_ID)
 except K.AdequacyError as error:result=dict(disposition='refused',reason=str(error))
 else:result=dict(disposition='accepted')
elif mode=='exact-charge':
 # The accounting invariant, read independently of the budget: every declaration's bytes, the measured
 # record's bytes and the evaluator's own read receipt — nothing refunded, nothing counted twice.
 d,c,data,b,e=fixture()
 declared=sum((root/PREFIX/name).stat().st_size for name in ('planned-experiment.sexp','dependencies.sexp','authorities.sexp'))
 result=dict(expected=declared+len(data)+e.authentication.charged_read_bytes,evaluator=e.authentication.charged_read_bytes)
elif mode=='missing-finding':
 d,c,data,b,e=fixture();result=asdict(K.assess_findings(c,b,replace(e,**{argument:None})))
elif mode=='unsupported-finding':
 d,c,data,b,e=fixture();partial=replace(e,source_values=replace(e.source_values,disposition='unsupported',facts=None),expected_author=None,source_property=None)
 result=asdict(K.assess_findings(c,b,partial))
elif mode=='terminal-finding':
 d,c,data,b,e=fixture();result=asdict(K.assess_findings(c,b,replace(e,disposition=argument,reason='owned terminal fixture')))
elif mode=='foreign-plan':
 d,c,data,b,e=fixture();plan=replace(e.manifest.plan,relations=replace(e.manifest.plan.relations,control_property_id='other-property'))
 result=asdict(K.assess_findings(c,b,replace(e,manifest=replace(e.manifest,plan=plan))))
elif mode=='foreign-file':
 d,c,data,b,e=fixture();items=list(e.authentication.files)
 if argument=='digest':items[0]=replace(items[0],pin=replace(items[0].pin,sha256='0'*64))
 else:items[0]=replace(items[0],data=b'unreleased')
 result=asdict(K.assess_findings(c,b,replace(e,authentication=replace(e.authentication,files=tuple(items)))))
elif mode=='typed-finding':
 d,c,data,b,e=fixture();fake=SimpleNamespace(**asdict(e.input_review))
 result=asdict(K.assess_findings(c,b,replace(e,input_review=fake)))
elif mode=='cli':
 if argument=='missing':(root/PREFIX/'authorities.sexp').unlink()
 sys.argv=['review_div_method.py',*({'valid':[],'unknown':['--case','other'],'zero':['--max-read-bytes','0'],'missing':[]}[argument])]
 output=StringIO()
 with redirect_stdout(output):exitcode=M.main()
 result=dict(exit=exitcode,payload=json.loads(output.getvalue()),bytes=len(output.getvalue().encode()))
else:raise RuntimeError('unknown fixture mode')
result['processes']=len(processes)
print(json.dumps(result))
'''


# The method's two modules beyond the frozen copy's code.txt, and the template's population: the frozen runtime's 45
# files, its 39 code modules and these two, and the four inputs its preparer builds (XTASK.13 slice p).
METHOD_MODULES = ("scripts/matched_gpr_adequacy.py", "scripts/review_div_method.py")
TEMPLATE_FILES = 90


WITHDRAW = r'''
import sys
from pathlib import Path
runtime = Path(sys.argv[1]); case_id = sys.argv[2]
sys.path.insert(0, str(runtime / "scripts")); sys.dont_write_bytecode = True
import matched_gpr_case as Case
relative = Case.case_path(case_id)
path = runtime / relative
declaration = Case.read_document(path.read_text(), relative)
declaration["control"] = {**declaration["control"], "id": None, "statement": None}
path.write_text(Case.render(declaration))
'''


def withdraw_control(runtime: Path, case_id: str) -> None:
    """Clear a runtime copy's control id and statement, the history the producer refuses to prepare. The copy's own case
    reader does it, against the copy's own schema (XTASK.13 slice p), as `Command.declare_control` writes one."""
    result = subprocess.run([sys.executable, "-B", "-c", WITHDRAW, str(runtime), case_id], cwd=runtime,
                            capture_output=True, text=True, timeout=HANG)
    if result.returncode != 0:
        raise RuntimeError(f"the copy's case reader refused {case_id}: {result.stderr.strip()[-1000:]}")


def pin(runtime: Path, before: str, after: str) -> None:
    """Rewrite one singular line of the copy's method review."""
    path = runtime / "scripts/review_div_method.py"
    source = path.read_text()
    if source.count(before) != 1:
        raise RuntimeError("the method review's pin must be singular: " + before)
    path.write_text(source.replace(before, after, 1))


class MethodTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        # The deep arms exercise the method's logic against a CURRENT synthetic retained case: the frozen copy's case (slice
        # n made the copy, slice o's builder builds its inputs inside it), its data frozen and its code live, so a damaged
        # live dossier refuses no control (XTASK.13 slice p). Until then the template was the live default case's 106
        # reviewed files. Only the real-tree arm reads the curated capture and predicts its outcome from the manifest
        # (P4-SYSTEM.14 a42as). The copy's method takes the frozen case as its retained case and pins the synthetic
        # measured experiment the way the live one pins the curated capture.
        cls.case, cls.prefix = Command.FIXTURE_CASE, A.prefix(Command.FIXTURE_CASE)
        base = ROOT / "target/div-method-controls"
        base.mkdir(parents=True, exist_ok=True)
        cls.template_directory = TemporaryDirectory(dir=base)
        scratch = Path(cls.template_directory.name)
        built = Command.built_inputs(scratch)
        cls.template = scratch / "runtime"
        Command.copy_frozen(cls.template, *METHOD_MODULES)
        for relative, payload in built.items():
            (cls.template / relative).write_bytes(payload)
        population = sum(1 for path in cls.template.rglob("*") if path.is_file())
        if population != TEMPLATE_FILES:
            raise RuntimeError(f"the method's frozen runtime holds {population} files, not {TEMPLATE_FILES}")
        pin(cls.template, f'RETAINED_CASE_ID = "{M.RETAINED_CASE_ID}"', f'RETAINED_CASE_ID = "{cls.case}"')
        Command.declare_control(cls.template, cls.case)  # a43b-2b, D1: a planned case declares its control
        Command.synthesize_reference(cls.template, case_id=cls.case)
        done = subprocess.run([sys.executable, "-B", "-c", SYNTHESIZE, str(cls.template)], cwd=ROOT,
                              capture_output=True, text=True, timeout=HANG)
        if done.returncode != 0 or json.loads(done.stdout.splitlines()[-1]).get("status") != "pending":
            raise RuntimeError("synthetic current capture failed: " + done.stdout + done.stderr)
        measured = (cls.template / cls.prefix / "measured-experiment.sexp").read_bytes()
        pin(cls.template, f'MEASURED_SHA256 = "{M.MEASURED_SHA256}"',
            f'MEASURED_SHA256 = "{hashlib.sha256(measured).hexdigest()}"')
        pin(cls.template, f"MEASURED_BYTES = {M.MEASURED_BYTES}", f"MEASURED_BYTES = {len(measured)}")

    @classmethod
    def tearDownClass(cls):
        cls.template_directory.cleanup()

    @reused_folder
    def setUp(self):
        base = ROOT / "target/div-method-controls"
        self.temporary = TemporaryDirectory(dir=base)
        self.addCleanup(self.temporary.cleanup)
        self.runtime = Path(self.temporary.name) / "runtime"
        shutil.copytree(self.template, self.runtime)
        if MUTATION:
            name, before, after = SEAMS[MUTATION]
            target = self.runtime / "scripts" / name
            source = target.read_text()
            if source.count(before) != 1:
                raise RuntimeError("method omission target must be singular: " + MUTATION)
            target.write_text(source.replace(before, after, 1))

    def inspect(self, mode="normal", argument=None):
        result = subprocess.run(
            [sys.executable, *(["-O"] if sys.flags.optimize else []), "-B", "-c", CHILD,
             str(self.runtime), mode, *([] if argument is None else [str(argument)])],
            cwd=ROOT, capture_output=True, text=True, timeout=HANG)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        payload = json.loads(result.stdout)
        self.assertEqual(payload["processes"], 0, payload)
        return payload

    def test_history_the_producer_refuses_is_stale_naming_its_moved_declaration(self):
        """A captured case whose declaration names no control id/statement is history the producer refuses to prepare
        (P4-SYSTEM.14 a43b-2b, D1): the review reads the capture's manifest through the measured record and stops
        `stale` at the first moved pin of the declaration route; a refusal with nothing moved stands."""
        r = self.inspect("refused-unmoved")
        self.assertEqual((r["disposition"], r["reason"]), ("refused", "synthetic refusal"), r)
        withdraw_control(self.runtime, self.case)
        measured = self.runtime / self.prefix / "measured-experiment.sexp"
        manifest = self.runtime / self.prefix / "dependencies.sexp"
        r = self.inspect()
        self.assertEqual((r["disposition"], r["record_disposition"], r["capture_binding"]), ("stale", None, None), r)
        self.assertTrue(r["reason"].startswith(A.Case.case_path(self.case) + ": "), r["reason"])
        self.assertEqual(r["charged_read_bytes"], measured.stat().st_size + manifest.stat().st_size + A.SMALL_BYTES, r)

    def test_synthetic_current_capture_is_finite_satisfied_and_policy_pending(self):
        r = self.inspect()
        self.assertEqual((r["disposition"], r["policy_disposition"], r["record_disposition"],
                          r["capture_binding"], r["evaluation_disposition"]),
                         ("satisfied", "pending", "valid", "matched", "pending"), r)
        self.assertEqual(r["authenticated_files"], 88, r)  # 67 children + 9 principals + 12 observations (a44-2b)
        self.assertGreater(r["authenticated_bytes"], 0, r)
        self.assertGreater(r["snapshot_bytes"], 0, r)
        self.assertEqual((r["checker_disposition"], r["checker_source_count"]), ("matched", 39), r)  # +matched_gpr_case (a44-2b), -retain_div_statement (a44-2c)
        self.assertTrue(r["root"])
        self.assertEqual(r["replay_disposition"], "not-checked")
        self.assertFalse((self.runtime / ".git").exists())
        self.assertFalse((self.runtime / ".materials").exists())
        # The only thing under the copy's target/ is the synthetic reference script the copy pins.
        _, _, candidate = Command.reference_candidate(self.runtime)
        binary = (self.runtime / str(A.S.field(candidate, "binary"))).resolve()
        self.assertEqual([p.resolve() for p in (self.runtime / "target").rglob("*") if p.is_file()], [binary])

    def test_actual_retained_method_is_satisfied_or_stale_as_its_manifest_predicts(self):
        """Every reviewed capture on the real tree (P4-SYSTEM.14 a43a-2f: the M case's v4 and the XLEN case), each
        through its own row: finite satisfied while every pin is current; stale, naming the first moved declaration
        and reading nothing beyond it, once a pinned input moved (the policy then measures `invalidated`). The
        expectation comes from each manifest, not the tree. Retained history without a row reads nothing. Where a case's
        results are absent here and its outcome record lists them, unavailable at the absent measured record, exit 2
        (GEN-UNTRACK.3 c6)."""
        # Version 1's window re-captured all 42 under new ids (P4-SYSTEM.20 f1, f2) and re-issued their credits (f3). Each count
        # is its predecessor's but for the authenticated bytes: +7,233 B, the five pinned inputs slices a to d moved, and +60 B in 40
        # cases, slice d's key in the prepared configuration. The groups below are their predecessors'.
        # The CSR set's window did the same (P4-SYSTEM.23 c, d, e): each renewed case authenticates 4,207 B more than its
        # predecessor, the pinned inputs b1 to c moved, with its snapshot unchanged; the CSR-SET case, whose guest grew to the 38,
        # 58,218 B more, and 43,989 B more snapshot.
        # Version 3's window did the same (P4-SYSTEM.26 c, d, e), each count measured again on its successor.
        authenticated = {"rv64gc-m-forms-v10": (88, 1036580, 40459),
                         "rv64gc-xlen-forms-v7": (88, 1031541, 35646),
                         "rv64gc-csr-set-v6": (88, 1218302, 187798),
                         "rv64gc-zicntr-v6": (88, 1236664, 207186),
                         "rv64gc-sstc-v5": (88, 1245718, 216358),
                         "rv64gc-alu-imm-v5": (88, 1025413, 29555),
                         "rv64gc-alu-reg-v5": (88, 1022077, 27194),
                         "rv64gc-lui-auipc-v5": (88, 1012748, 22161),
                         "rv64gc-jalr-lsb-v5": (88, 1022891, 27996),
                         "rv64gc-no-delay-slots-v5": (88, 1026476, 30489),
                         "rv64gc-shamt-v5": (88, 1026105, 31315),
                         "rv64gc-wsuffix-v5": (88, 1022390, 28414),
                         "rv64gc-load-ext-v5": (88, 1030933, 36672),
                         "rv64gc-load-x0-v5": (88, 1068259, 65957),
                         "rv64gc-ecall-ebreak-v5": (88, 1100410, 94604),
                         "rv64gc-csr-access-v5": (88, 1077497, 74103),
                         "rv64gc-counters-v5": (88, 1068273, 70019),
                         "rv64gc-fencei-v5": (88, 1015864, 26797),
                         "rv64gc-ialign-16-v5": (88, 1011183, 22252),
                         "rv64gc-atomics-v4": (88, 1216729, 187645),
                         "rv64gc-c-forms-v4": (88, 1215218, 188474),
                         "rv64gc-f-forms-v4": (88, 1293308, 249364),
                         "rv64gc-d-forms-v4": (88, 1302259, 256669),
                         # The seven with a switch (a50-4).
                         "rv64gc-svade-v4": (88, 1117102, 111495),
                         "rv64gc-atomic-misalign-v4": (88, 1159017, 145177),
                         "rv64gc-fault-priority-v4": (88, 1228788, 207432),
                         "rv64gc-priv-modes-v4": (88, 1092560, 90076),
                         "rv64gc-sv39-v4": (88, 1116972, 111043),
                         "rv64gc-reservation-v4": (88, 1158975, 145178),
                         "rv64gc-sc-deterministic-v4": (88, 1136595, 125866),
                         # The six `defined` of the last 17 (a51-3).
                         "rv64gc-composition-v4": (88, 1036256, 42118),
                         "rv64gc-ext-closure-v4": (88, 1053581, 57750),
                         "rv64gc-priv-revision-v4": (88, 1031235, 38998),
                         "rv64gc-rvwmo-v4": (88, 1028875, 37035),
                         "rv64gc-priv-insns-v4": (88, 1025834, 33559),
                         "rv64gc-priv-forms-v4": (88, 1280449, 252334),
                         # The two with a switch of the last 17 (a51-6).
                         "rv64gc-no-h-v4": (88, 1019297, 28573),
                         "rv64gc-no-pmp-v4": (88, 1032776, 41165),
                         # The four with no switch of the last 17 (a51-10).
                         "rv64gc-endian-v4": (88, 1038256, 44359),
                         "rv64gc-fence-v4": (88, 1038264, 44042),
                         "rv64gc-walk-implicit-v4": (88, 1080837, 80585),
                         "rv64gc-partial-progress-v4": (88, 1139673, 131597)}
        self.assertEqual(list(M.RETAINED_CAPTURES), list(authenticated))
        for case_id, counts in authenticated.items():
            with self.subTest(case=case_id):
                moved = Command.moved_inputs(ROOT, case_id)
                done = subprocess.run([sys.executable, *(["-O"] if sys.flags.optimize else []), "-B",
                                       str(ROOT / "scripts/review_div_method.py"), "--case", case_id],
                                      cwd=ROOT, capture_output=True, text=True, timeout=HANG)
                r = json.loads(done.stdout)
                row = M.RETAINED_CAPTURES[case_id]
                self.assertEqual((r["case_id"], r["origin"][:2]),
                                 (case_id, [["reviewed_source_declaration", row.declaration_commit],
                                            ["reviewed_retained_capture", row.capture_commit]]), r)
                measured = A.prefix(case_id) + "/measured-experiment.sexp"
                if not moved and not (ROOT / measured).is_file():
                    # GEN-UNTRACK.3 c6: its results are absent here. The method review stays a review of bytes (b2): it names
                    # the absent measured record and exits 2, which this arm predicts only where the outcome record lists it.
                    self.assertIn(measured, {entry["path"] for entry in (Outcome.read(ROOT, case_id) or {"files": []})["files"]},
                                  "absent here and no outcome record lists it")
                    self.assertEqual(done.returncode, 2, done.stdout + done.stderr)
                    self.assertEqual((r["disposition"], r["policy_disposition"], r["record_disposition"],
                                      r["capture_binding"], r["evaluation_disposition"]),
                                     ("unavailable", "pending", None, None, None), r)
                    self.assertTrue(r["reason"].startswith(measured + ": "), r["reason"])
                    self.assertEqual((r["authenticated_files"], r["authenticated_bytes"], r["snapshot_bytes"]), (None, None, None), r)
                elif moved:
                    self.assertEqual(done.returncode, 1, done.stdout + done.stderr)
                    self.assertEqual((r["disposition"], r["policy_disposition"], r["record_disposition"],
                                      r["capture_binding"], r["evaluation_disposition"]),
                                     ("stale", "pending", None, None, None), r)
                    if A.Case.read_case(case_id)["control"]["id"] is None:
                        # History since a43b-2b: the producer refuses to prepare it, so the review measures the
                        # declaration route on the capture's own manifest; predicted here from that manifest.
                        route = [path for path in A.Review.declaration_paths(A.P.reviewed_case(case_id))]
                        first = next(path for path in route if path in moved)
                        unmoved = route[:route.index(first)]
                        manifest = ROOT / A.prefix(case_id) / "dependencies.sexp"
                        self.assertTrue(r["reason"].startswith(first + ": "), r["reason"])
                        self.assertEqual(r["charged_read_bytes"], row.measured_bytes + manifest.stat().st_size
                                         + sum((ROOT / path).stat().st_size for path in unmoved) + A.SMALL_BYTES, r)
                    else:
                        self.assertTrue(r["reason"].startswith(A.prefix(case_id) + "/"), r["reason"])
                        self.assertEqual(r["charged_read_bytes"], A.SMALL_BYTES, r)
                    self.assertEqual((r["authenticated_files"], r["authenticated_bytes"], r["snapshot_bytes"]),
                                     (None, None, None), r)
                else:
                    self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
                    self.assertEqual((r["disposition"], r["policy_disposition"], r["record_disposition"],
                                      r["capture_binding"], r["evaluation_disposition"]),
                                     ("satisfied", "pending", "valid", "matched", "pending"), r)
                    self.assertEqual((r["authenticated_files"], r["authenticated_bytes"], r["snapshot_bytes"]), counts, r)
                self.assertEqual((r["checker_disposition"], len(r["checker_sources"])), ("matched", 39), r)
                self.assertEqual(r["replay_disposition"], "not-checked")
        done = subprocess.run([sys.executable, "-B", str(ROOT / "scripts/review_div_method.py"), "--case", "rv64gc-m-forms-v3"],
                              cwd=ROOT, capture_output=True, text=True, timeout=HANG)
        r = json.loads(done.stdout)
        self.assertEqual((done.returncode, r["disposition"], r["charged_read_bytes"], r["origin"]), (2, "unsupported", 0, []), r)

    def test_all_runtime_files_remain_exact_and_results_are_immutable(self):
        self.assertTrue(self.inspect("read-only")["unchanged"])
        self.assertEqual(self.inspect("immutable")["frozen"], [True, True])

    def test_unknown_case_and_invalid_allowances_stop_before_preparation(self):
        self.assertEqual(self.inspect("unknown")["disposition"], "unsupported")
        for value in ("boolean", "negative", "large", "zero"):
            with self.subTest(value=value):
                r = self.inspect("invalid-budget", value)
                self.assertEqual((r["disposition"], r["charged_read_bytes"]), ("refused", 0), r)

    def test_missing_and_changed_predeclarations_cannot_borrow_current_parent(self):
        for name in ("planned-experiment.sexp", "dependencies.sexp", "authorities.sexp"):
            path = self.runtime / self.prefix / name
            original = path.read_bytes()
            for change, expected in (("missing", "unavailable"), ("changed", "stale")):
                with self.subTest(name=name, change=change):
                    if change == "missing":
                        path.unlink()
                    else:
                        path.write_bytes(original + b"\n")
                    self.assertEqual(self.inspect()["disposition"], expected)
                    path.write_bytes(original)

    def test_missing_or_changed_observations_preserve_their_dispositions(self):
        path = self.runtime / self.prefix / "baseline.trace"
        original = path.read_bytes()
        path.unlink()
        self.assertEqual(self.inspect()["disposition"], "unavailable")
        path.write_bytes(original + b"\n")
        self.assertEqual(self.inspect()["disposition"], "stale")

    def test_an_absent_capture_is_named_where_the_policy_review_reads_it(self):
        """GEN-UNTRACK.3 b2: the policy review reads a vouched absent capture as `unavailable` only when the method stops
        there, with a reason that starts at the measured record's repository path."""
        (self.runtime / self.prefix / "measured-experiment.sexp").unlink()
        r = self.inspect()
        self.assertEqual(r["disposition"], "unavailable")
        self.assertTrue(r["reason"].startswith(f"{self.prefix}/measured-experiment.sexp: "), r["reason"])

    def test_an_absent_prepared_input_is_named_by_its_path(self):
        """A clone that has not run the regeneration step: the method names the prepared input it lacks, not a bare type."""
        (self.runtime / self.prefix / "guest.elf").unlink()
        r = self.inspect()
        self.assertEqual(r["disposition"], "unavailable")
        self.assertTrue(r["reason"].startswith(f"CaptureUnavailable: capture input unavailable: {self.prefix}/guest.elf: "), r["reason"])

    def test_self_consistent_unreviewed_capture_is_not_the_curated_origin(self):
        r = self.inspect("forged")
        self.assertEqual((r["lower"], r["binding"]), ("pending", "matched"), r)
        self.assertEqual(r["disposition"], "stale", r)

    def test_only_measured_metadata_may_change_the_predeclaration(self):
        for field in ("prose", "comment", "control", "property"):
            with self.subTest(field=field):
                self.assertEqual(self.inspect("changed-parent", field)["disposition"], "refused")
        self.assertEqual(self.inspect("allowed-metadata")["disposition"], "matched")

    def test_native_envelope_precedes_parsing(self):
        for value in ("mutable", "empty", "oversized"):
            with self.subTest(value=value):
                self.assertEqual(self.inspect("envelope", value)["disposition"], "refused")

    def test_influence_evidence_selects_the_actual_predeclaration(self):
        for value in ("digest", "path"):
            with self.subTest(value=value):
                r = self.inspect("graph-evidence", value)
                self.assertEqual(r["disposition"], "refused", r)
                self.assertIn("actual predeclaration", r["reason"])

    def test_partial_and_unsupported_findings_never_become_satisfied(self):
        for value in ("input_review", "impact"):
            with self.subTest(value=value):
                r = self.inspect("missing-finding", value)
                self.assertEqual((r["disposition"], r["missing"]), ("pending", [value]), r)
        self.assertEqual(self.inspect("unsupported-finding")["disposition"], "unsupported")

    def test_terminal_findings_keep_their_separate_kind(self):
        for value in ("failed", "stale", "unavailable", "refused", "unsupported"):
            with self.subTest(value=value):
                self.assertEqual(self.inspect("terminal-finding", value)["disposition"], value)

    def test_evaluation_cannot_supply_another_selected_plan(self):
        self.assertEqual(self.inspect("foreign-plan")["disposition"], "refused")

    def test_authenticated_selection_and_payload_release_bind(self):
        for value in ("digest", "payload"):
            with self.subTest(value=value):
                self.assertEqual(self.inspect("foreign-file", value)["disposition"], "refused")

    def test_plain_public_finding_types_are_required(self):
        self.assertEqual(self.inspect("typed-finding")["disposition"], "refused")

    def test_native_and_evaluator_reads_share_exact_and_short_allowances(self):
        exact = self.inspect("exact-charge")["expected"]  # independent of the method's own accounting
        self.assertGreater(exact, A.SMALL_BYTES)
        for limit in (134217728, exact):
            with self.subTest(limit=limit):
                r = self.inspect("budget", limit)
                self.assertEqual((r["disposition"], r["charged_read_bytes"]), ("satisfied", exact), r)
        r = self.inspect("budget", exact - 1)
        self.assertNotEqual(r["disposition"], "satisfied", r)
        self.assertLessEqual(r["charged_read_bytes"], exact - 1)

    def test_bad_evaluator_accounting_keeps_the_full_reservation(self):
        for value in ("boolean", "negative", "overflow", "under"):
            with self.subTest(value=value):
                r = self.inspect("bad-accounting", value)
                self.assertEqual((r["disposition"], r["charged_read_bytes"]), ("refused", 134217728), r)

    def test_checker_import_census_and_late_recheck_are_required(self):
        path = self.runtime / "scripts/review_div_method.py"
        path.write_bytes(path.read_bytes() + b"\nimport socket\n")
        r = self.inspect("bad-import")
        self.assertEqual((r["disposition"], r["checker_disposition"], r["checker_source_count"]),
                         ("refused", "refused", 0), r)

    def test_late_checker_change_keeps_independent_computed_findings(self):
        r = self.inspect("late-source")
        self.assertEqual((r["disposition"], r["checker_disposition"]), ("refused", "refused"), r)
        self.assertEqual((r["record_disposition"], r["capture_binding"], r["evaluation_disposition"]),
                         ("valid", "matched", "pending"), r)

    def test_runtime_root_cannot_fall_back_to_valid_parent_data(self):
        self.assertEqual(self.inspect("root-mismatch")["disposition"], "refused")

    def test_cli_exit_statuses_and_bounded_derived_json(self):
        for value, expected in (("valid", 0), ("unknown", 2), ("zero", 1), ("missing", 2)):
            with self.subTest(value=value):
                r = self.inspect("cli", value)
                self.assertEqual(r["exit"], expected, r)
                self.assertLessEqual(r["bytes"], 65536)
                self.assertEqual(r["payload"]["policy_disposition"], "pending")


def main():
    global MUTATION
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--mutation", choices=sorted(SEAMS))
    MUTATION = parser.parse_args().mutation
    if set(MUTATION_TESTS) != set(SEAMS):
        raise RuntimeError("every omitted guard needs its own discriminating test")
    suite = (unittest.TestSuite([MethodTests(MUTATION_TESTS[MUTATION])]) if MUTATION else
             unittest.defaultTestLoader.loadTestsFromTestCase(MethodTests))
    result = unittest.TextTestRunner(stream=sys.stderr, verbosity=1).run(suite)
    print(f"DIV-METHOD: {result.testsRun} tests / {len(result.failures)} failures / {len(result.errors)} errors; retained finite method, no Sail or policy credit")
    return 0 if result.wasSuccessful() else 1


if __name__ == "__main__":
    sys.exit(main())

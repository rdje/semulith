# Prepared inputs for the finite division capture

> **The two legacy cases left at `P4-SYSTEM.23` c (2026-12-08).** `rv64gc-signed-div-truncation-v2` and
> `rv64gc-m-forms-v3`, which this page describes, were the tools' default case and fixture until the CSR set's window moved
> `scripts/matched_gpr_property.py`; they retired then ([cases retired from the tree](retired-cases.md)) and read back
> from history. The default became `rv64gc-m-forms-v9`, and is `rv64gc-m-forms-v10` since `P4-SYSTEM.26` c. The measurements
> below stay as what was measured; the commands that run today name the current case.

The first proposed canonical case now has four retained inputs under
`evidence/rv64gc-signed-div-truncation-v2/`. They were curated without launching a
reference process. Preparation checks source/image correspondence and all 27
source-derived GPR-change boundaries; it grants no execution or qualification
credit. The [reviewed finite property](source-property.md) remains the signed
quotient change at boundary 2, rather than complete M-extension coverage.

| File under the case directory | Bytes | SHA256 |
| --- | --- | --- |
| `guest.elf` | 4416 | `38a327660cb1c699e15694fe98d0467e909726555688074d558768300138e153` |
| `reference-config.json` | 7609 | `666d937305f503aa2754784186945f033ade43601f9c9d0073a9ffeefeb43ed2` |
| `baseline.expected.sexp` | 5847 | `87a5b54c50e147017a2dc60d69869d36679067026d7f449d75db6a344199907e` |
| `control.expected.sexp` | 5443 | `3f8d591db326a6a83a47921b7743297edc758eb602fa70660b770d37a07c758e` |

The four files total 23,315 bytes. The selected [Sail identity](selected-identity.md)
and retained DIV statement remain separate existing inputs in the profile.
An acquired executable is a separately pinned replay dependency.

## Canonical sources and construction

The guest source is `profiles/rv64gc-lab-v0/guests/m-div.s`, 2512 bytes with SHA256
`a7cbbe8c3005a7c0da68bf356a0fb6b072dbe0cdcc659eff523e465c60ae907f`.
`matched_gpr_image.build_guest_image` constructs the complete ELF at the fixed
cold entry `0x80000000` through the canonical GC assembler. The public
`check_source_image` verifies every supplied ELF byte against that construction.
Header, padding and instruction bytes are all included.

The baseline is a byte-exact copy of the existing canonical `m-div.expected.sexp`
beside that source. It declares 27 boundaries and 54 fetches. The public
`compare_source_expectation` rederives every declared GPR change through the
existing snapshot author and binds the reviewed x7 witness. This finite check
does not observe every architectural state dimension.

The control maps that baseline through the existing expectations schema and
dossier owner, changes only boundary 2's x7 value from `0xfffffffffffffffd` (`-3`)
to `0xfffffffffffffffc` (`-4`), and renders through the existing serializer.
A structured comment labels the deliberately wrong value. Every mapped field
outside that one value, including the correct baseline derivation text, remains
equal. The source author reports a difference at boundary 2. That is a prepared
negative expectation; the fresh reference control run still has to occur.

The configuration's canonical source remains
`profiles/rv64gc-lab-v0/reference/sail-rv64gc-lab-v0.override.sexp`, 6993 bytes with
SHA256 `9d27a970c42bdcccfdf948c39868a788d0dd3ecb7eb961767a143af1d3545935`.
Raw override-schema validation precedes its sole dossier mapping. The retained
JSON is exactly `json.dumps(mapped_override, indent=2) + "\n"`, the representation
used by the existing public `materialize_sail_override` route. It is an
interoperability artifact for Sail's published interface. S-expression remains
the source of truth. A byte/dictionary equality check supplies no new observed
configuration-effect or platform-equivalence credit.

## Verify the retained inputs

Run from the trusted repository root:

```bash
python3 scripts/probe_div_capture_inputs.py
python3 -O scripts/probe_div_capture_inputs.py
```

Both modes report `DIV-CAPTURE-INPUTS: 16 tests / 0 failures / 0 errors`. The
controls authenticate actual pins through the anchored snapshot reader, check
complete image/value/config correspondence, distinguish unavailable files from
changed bytes, and refuse an oversized artifact even with a matching pin.
The loader checks the declared member list and per-role bounds, refuses links
and foreign-volume members, and never descends into unknown directories. Omitting
that actual loader check loses five assertions in both modes, with zero harness
errors. Repinning a changed image does not restore source correspondence. A second
wrong control value is detected at its actual earlier source boundary.

The supplied-byte checks start no process and perform no artifact reopen;
canonical schema/assembler data remain explicit tool dependencies. A separate
75-file copied runtime/data set passes with neither the binary nor `.materials`.
Ten damaged or missing input/authority/layout cases refuse in normal and optimized
Python. The current [producer review](capture-plan.md#reviewing-the-authority-loader-within-the-producer-route)
covers 38 modules, 27 execution-data files, the case's declaration and its schema, 13 current views and 67
proposed children (37 modules and 64 children for the two retained captures, before `P4-SYSTEM.14` a44-2b made the
declaration a pinned child).
Preparation's canonical override/schema and baseline remain curation inputs,
separate from that declared execution-loader trace.
The final manifest must still be constructed from the complete reviewed route.

## Reproduce the four files in a disposable directory

This example ran against the retained case's bytes before it left the tree; it stays as the record of how the
tool was accepted, and `prepare_div_inputs.py --verify` below is today's check. It used existing public producers and mappers. It writes
only inside a temporary directory under `target/`, compares every reproduced
byte with the retained inputs and removes the temporary files. It launches no
reference process and changes no retained artifact.

```bash
PYTHONPATH=scripts python3 - <<'PY_PREPARED_DIV'
from copy import deepcopy
from pathlib import Path
from tempfile import TemporaryDirectory
import json
import check_sexp_schema as K
import dossier_sexp as D
import matched_gpr_comparison as C
import matched_gpr_image as G
import matched_gpr_property as P
import records_sexp as R
import sexp as S

root = Path.cwd()
profile = root / "profiles/rv64gc-lab-v0"
retained = root / "evidence/rv64gc-signed-div-truncation-v2"
case = P.reviewed_case(P.CASE_ID)
def read(path):
    with path.open("rb") as stream:
        data = stream.read(65537)
    if not 1 <= len(data) <= 65536:
        raise ValueError("curation input exceeds bound")
    return data
def map_document(data, kind, mapper):
    text = data.decode("utf-8")
    constructs, operators = K.load_schema(root / "schema" / (kind + ".sexp"))
    issues = K.validate_text(text, constructs, operators, kind)
    if issues:
        raise ValueError(issues[0])
    forms = [form for form in S.parse(text, kind) if form[0] != "comment"]
    if len(forms) != 1 or forms[0][0] != kind:
        raise ValueError("expected one canonical document")
    return mapper(forms[0])
source = read(profile / "guests/m-div.s")
baseline = read(profile / "guests/m-div.expected.sexp")
expected = map_document(baseline, "expectations", D.expectations_to_doc)
override = map_document(read(profile / "reference/sail-rv64gc-lab-v0.override.sexp"),
                        "override", D.override_to_doc)
values = C.compare_source_expectation(source=source, baseline_expectation=baseline,
    instructions=case.instructions, program=case.program, witness=case.control().witness)
if values.disposition != "matched" or values.facts.witness_value != case.control().expected_value:
    raise ValueError(values.reason)
changed = deepcopy(expected)
changed["step"][2]["writes"]["x7"] = f"0x{case.control_value:016x}"
note = ("Deliberately incorrect negative control: only boundary 2 x7 changes from -3 to -4. "
        "Baseline derivation text is retained to show why the value is wrong; no execution evidence.")
control = R.render_forms([[S.Symbol("comment"), note], D.expectations_to_form(changed)]).encode()
image = G.build_guest_image(source, program=case.program, entry=0x80000000)
outputs = {"guest.elf": image.image,
           "reference-config.json": (json.dumps(override, indent=2) + "\n").encode(),
           "baseline.expected.sexp": baseline, "control.expected.sexp": control}
base = root / "target/prepared-div-inputs-example"
base.mkdir(parents=True, exist_ok=True)
with TemporaryDirectory(dir=base) as directory:
    for name, payload in outputs.items():
        with (Path(directory) / name).open("xb") as stream:
            stream.write(payload)
        print(name, len(payload), payload == read(retained / name))
PY_PREPARED_DIV
```

The four lines report `guest.elf 4416 True`, `reference-config.json 7609 True`,
`baseline.expected.sexp 5847 True` and `control.expected.sexp 5443 True`.
Curating the baseline, deriving source values and observing Sail remain separate
activities. The existing source author is named once; preparation adds no
independent expected-result producer.

## Declared output namespace and retention

The bounded `evidence/README.md` index owns the family: one directory per declared case, each
with the same 22 slots — its `case.sexp` declaration, four prepared inputs, three native
declarations, twelve observations and two results (the first case's single-case layout of a42af
counted the index among its 22). Runs use `baseline`, `repeat`
and `control`, each with `.trace`, `.stdout`, `.stderr` and `.receipt.sexp`.
The metadata names are `planned-experiment.sexp`, `dependencies.sexp`,
`authorities.sexp`, `measured-experiment.sexp` and `verification.json`.
The three native declarations are now [retained](capture-plan.md#retained-native-predeclarations);
the twelve observations and two result files are now [retained](canonical-division.md).

From a49-1 to `GEN-UNTRACK.3` e2 the registry capped the family at 1101 files, 660 MiB aggregate and 4 MiB per member —
fifty cases, the peak of `decision_the-window-that-carries-fetch-faults.md` (`decision_evidence-family-two-cases.md`, its tenth re-derivation). A case holds
at most 13,828,096 bytes: three traces at the collector's 4 MiB bound, six streams and three
receipts at 64 KiB, ten prepared and metadata slots at 64 KiB; fifty cases and the 4 KiB index held at
most 691,408,896 bytes. Since `GEN-UNTRACK.3` a each case also holds its outcome record, `outcome.sexp`, a 23rd slot
at 64 KiB: a case holds at most 13,893,632 bytes, the 44 declared today 611,323,904 (`retention_limits()`), and the cap
holds 47 cases, not fifty. Since `GEN-UNTRACK.3` e2, Git tracks two of the 23 slots, `case.sexp` and `outcome.sexp`, and the rest is ignored local storage on the host that captured it. So the family has two bounds: the registry caps the tracked part at 95 files, 6 MiB and 64 KiB per member, on the same 47-case envelope, and the input probe caps the local store at the 1101 files and 660 MiB above. The index also has an 80-line ceiling. Existing family caps,
the 128 MiB combined artifact-read allowance and 16 MiB snapshot ceiling stay
unchanged. These payload/retention ceilings do not bound total process RAM.

The [capture declaration](capture-plan.md#complete-the-capture-declaration) and
composed entrypoint are now retained; commit the exact native files before
reference execution. Collection must use the combined allowance API,
refuse existing output names and preserve real failed/partial observations.
Offline retained evaluation must work without an acquired reference cache;
fresh replay separately needs the actual pinned binary. Full method/policy
adequacy and qualification remain pending; canonical observations are retained.

## The m-forms case's prepared inputs (a42au)

The second reviewed case, `rv64gc-m-forms-v3`, has its four prepared inputs under
`evidence/rv64gc-m-forms-v3/`, curated through the same public owners by the tracked tool
`scripts/prepare_div_inputs.py`, without launching a reference process:

| File under the case directory | Bytes | SHA256 |
| --- | --- | --- |
| `guest.elf` | 4440 | `208865142e1569636925a5cea6abff6fc4495f317d5d8e79a06e48d3b0f061b1` |
| `reference-config.json` | 7609 | `666d937305f503aa2754784186945f033ade43601f9c9d0073a9ffeefeb43ed2` |
| `baseline.expected.sexp` | 7937 | `561b5da3cf87ea4825fca4e1a001a9c7d26321e491d86515c571f47b0019f44f` |
| `control.expected.sexp` | 7440 | `ba99e4eca2e784d8389859e35cf04590c180162807311361eef70add589f4ba0` |

The guest source is `profiles/rv64gc-lab-v0/guests/m-forms.s` (3,886 bytes, SHA256
`232b4d96d87125c3ab876b2ec415d250a572433df57d5696afffde6a95f8d7a6`); the image is its
complete ELF at the fixed cold entry; the configuration is the same mapped override as the
retained case's, so its bytes and digest are identical; the baseline is the byte-exact copy of
`m-forms.expected.sexp` (33 boundaries, 66 fetches); the control changes only boundary 12's x15
from `0xfffffffffffffffd` (−3) to `0xfffffffffffffffc` (−4) under a structured comment, the same
wrong rounding the retained case's control carries. The source author reports the difference at
boundary 12 and nowhere else.

```bash
python3 scripts/prepare_div_inputs.py --verify --case rv64gc-m-forms-v10
python3 scripts/prepare_div_inputs.py --show --case rv64gc-m-forms-v10
python3 scripts/probe_div_capture_inputs.py
```

`--verify` re-derives the four artifacts from the canonical sources and reports each one `equal`
to the retained bytes (`disposition: pending`); it does so for the retained case too, which is how
the tool was accepted: it reproduces the a42af bytes exactly. `--show` prints the sizes and digests
without writing; `--write` creates the files exclusively and refuses any that already exists, so a
retained input is never replaced. The probe runs its controls over five declared cases (80 tests in
each Python mode) and holds the family census to 1101 files / 660 MiB, the fifty-case envelope of
`decision_evidence-family-two-cases.md` (735 files present at the window's declarations, a49-1; 1057 after their captures, a49-2; 551 after a49-4 retired 23 directories; 607 at the seven's declarations, a50-2; 705 after their captures, a50-3; 753 at the six's declarations, a51-1; 837 after their captures, a51-2; 853 at the two's declarations, a51-4; 881 after their captures, a51-5; 913 at the four's declarations, a51-8; 969 after their captures, a51-9; 1013 with their 44 outcome records, `GEN-UNTRACK.3` a; of which Git tracks 89 since e2); omitting the actual layout census loses six assertions. For a re-capture the tool proves
the prepared inputs case-independent: `--show --case rv64gc-xlen-forms-v2` reported xlen-v1's four
pins byte for byte, both since [retired](retired-cases.md), because every artifact derives from the canonical program, override and
expectation, never from the case id. The one thing a case may add is its own reference configuration,
an overlay file named for it ([references](references.md)): the CSR-SET case's `reference-config.json` is 8,748 B where every
other case's is 7,609 B, and that one pin is why (ZICNTR's and SSTC's render the same 8,748 B).
**The window's five (a43e-3).** `m-forms-v6`, `csr-set-v2` and `zicntr-v2` report their predecessors' four pins byte for byte. `xlen-forms-v3`'s guest and configuration do too; its two expectations differ in 21 lines of derivation prose alone (a43e-2: `{new}` now reads the value), so they grew 273 B each and no value moved. `sstc-v1` is new: guest 5,080 B, baseline 53,750 B, control 51,552 B. Each case differs from its predecessor in its id, the contract (`rv64gc-lab-env-v3`, version 3) and the control reason's one lost space (`boundary 109`, not `boundary109`), which the prepared control's comment never carried.
The m-forms case was captured once on 2026-10-22 ([the m-forms capture](canonical-division.md#the-m-forms-capture-a42aw)); its prepared inputs are unchanged by that, and no credit follows from it.

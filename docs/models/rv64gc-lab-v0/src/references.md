# References and comparison limits

> **Version 3's window, open since 2026-12-24 (`P4-SYSTEM.26` c).** The CSR set gained `mcountinhibit`. Every case pins the state table, so the
> 42 case credits were retired and the cases declared again, one id on. What this page measured, it measured on their predecessors
> ([cases retired from the tree](retired-cases.md); the catalogue that credited them stands at commit `95a60f99`), and it is measured
> again when the successors are captured. Until then a command that names a retired case refuses.

The generated [reference table](materials.md#reference-candidates) identifies each
candidate and its recorded matching scope. `references.sexp` is canonical;
`reference/sail-rv64gc-lab-v0.override.sexp` declares the public configuration.
Adapters and author scripts are tracked project tools. Dependency interaction uses
published configuration, builds, APIs and outputs; source access grants no license
to infer a submodule's internal implementation or ancestry.

## What the earlier comparisons mean

Earlier privilege, Sv39, atomic, interrupt/wake, FENCE.I, FP, fault, M and C runs
are historical finite observations. They name agreement, architectural latitude
and platform differences separately. The live adapter compares declared GPR changes
and witnessed delivery gaps. It does not infer complete PC, instruction-word, FP,
memory, CSR or request equality from the same text output.

For example, the compressed timer guest differs at the boundary where the
laboratory delivers STI and the matched reference proceeds with C.ADDI. Public
configuration and fresh public traces identify an unmatched timer source.
That result is not a compressed arithmetic defect and is not acceptance for
Sstc timing. Likewise disabled reference Zicntr and absent injected physical
refusal regions leave those observations unmatched.

## A case's own reference configuration (`P4-SYSTEM.14` a43b-3a, a43b-3c)

"Disabled reference Zicntr" is a fact about the profile override, not about the
reference: the pinned binary implements Zicntr. It only asks for a source of time
in a defined memory region. So a case may carry its own configuration, a small
overlay beside the profile override, `reference/<case-id>.overlay.sexp`. The
CSR-SET case's, with its `reason` shortened here:

```lisp
(overlay (case_id "rv64gc-csr-set-v5")
  (reason "The profile selects Zicntr, so ...")
  (extension "Zicntr")                       ; the profile selects it
  (clint (base 0x2000000) (size 0xC000))     ; Sail's only source of time, in its own device region
  (instructions_per_tick 1))                 ; the laboratory's rate: one tick per step boundary
```

`scripts/prepare_div_inputs.py` applies it over the mapped profile override when the
case's prepared inputs are curated, and nowhere else. The case pins the result as its
`reference-config.json`, so a retained case can never change under a later edit, and no
other case's configuration moves. The vocabulary is closed (`schema/overlay.sexp`): a
new knob is a schema change a reviewer sees. The tool refuses an overlay that would
change nothing: an extension already on, a CLINT or tick rate the override already
declares. It also refuses one that overlaps a region or names another case. Since a51-1 an
overlay can also turn off the override's `wfi_is_nop`, so the reference's own `wfi` waits, which is how
`rv64gc-priv-forms-v2` compares `wfi` refused under `TW`. To see
what an overlay does before declaring a case on it:

```console
$ python3 -B scripts/census_reference_config.py --case rv64gc-csr-set-v5
210 guests
 183  profile AGREE -> case AGREE
  11  profile DIVERGE -> case DIVERGE
   ...
```

Measured over the guest corpus, with the same binary and no re-pin:

| Guest | Profile override | With the overlay |
| --- | --- | --- |
| `mm-counters` (52 steps) | REFUSED | AGREE |
| `mm-csr-ro-counters` (49 steps) | DIVERGE | AGREE |
| `c-irq` (19 steps) | DIVERGE | AGREE |
| `w-sw` | AGREE | DIVERGE at `csrrs x7, mip, x0` (130 where the laboratory reads 2) |
| 151 others | AGREE | AGREE |

The `w-sw` row is the cost. The reference's CLINT resets `mtimecmp` to 0, so
`mip.MTIP` reads set, while the laboratory declares no such device; that is why the
overlay belongs to a case and the profile override does not move. A case on this
configuration reads `mip` with `rd` = x0 and witnesses its bits through `sip`, and
names the device in its limitations: a passing case claims nothing about a CLINT.

The overlay also gives the policy's `implementation-defined` row its observed effect.
The same guest under the profile override traps at its first counter read:
`DIVERGE step 34 (csrrs x20, mcycle, x0): Sail {}, expectations {'x20': 34}`. A
configuration without an observed effect would be insufficient; this one has one.
That run is retained beside the overlay, measured exactly once per case (a43b-3f on the first, then a49-2 and `P4-SYSTEM.20` f2 on its re-captures, each byte-identical, and `P4-SYSTEM.23` d on `rv64gc-csr-set-v5`, whose guest grew to the 38 CSRs at b1: the same first difference, at the same step). The record shown here is that one's:

```text
$ python3 -B scripts/measure_config_effect.py --case rv64gc-csr-set-v5
step 34 (csrrs x20, mcycle, x0): Sail {}, expectations {'x20': 34}

(config_effect (case_id "rv64gc-csr-set-v5")
  (binary_sha256 "16de42a8…")             ; the binary of the case's capture
  (guest_sha256 "16c68731…")              ; the case's guest image
  (case_config_sha256 "d0896b9a…")        ; the case's configuration
  (alternative_config_sha256 "795320f7…") ; the profile override, as every case without an overlay renders it
  (instructions 213)
  (trace_sha256 "c0a84ae4…") (trace_bytes 19634))
```

The record, `reference/<case-id>.effect.sexp`, says what ran and carries no verdict: the
first difference is re-derived from the raw `.effect.trace` and the case's own baseline
expectation, by the [policy review](policy-adequacy.md) on every read. The two raw traces
are the same up to line 67, step 34, where the case's reads `x20 <- 0x0000000000000022` and this
one `trapping from M to M to handle illegal-instruction`. A second run refuses: existing names
refuse reuse. A run that agrees retains nothing and exits 1: that configuration would have no
observed effect there. `schema/config-effect.sexp` holds the shape, and
`scripts/probe_config_effect.py` runs thirteen controls and eleven guard omissions in both Python modes, and judges each of the twelve retained effects.

`REQ-D-ZICNTR` follows on the same route. Its program, `guests/zicntr.s` (a43c-2), 163 instructions and 292 steps, reads:

| Section | What it witnesses | Example |
| --- | --- | --- |
| M, no gate | `cycle`, `time`, `instret`, and the machine views | `rdtime x7` at boundary 8 reads 8 |
| Progress | `instret` moves by what retired, `cycle` by every boundary | `sub x16, x14, x11` reads 5 |
| Read-only, in M | five write attempts refused, `rd` kept; `rs1` = x0 and `uimm` = 0 legal | `csrrw x18, cycle, x6`: cause 2, `x18` kept |
| A trap retires nothing | `cycle` minus `instret` grows by the refused boundary | reads 1 |
| S, each gate bit | closed, CY alone, then all three: each bit gates its own counter | `rdtime x20` refused while `rdcycle x22` reads |
| U, both gates | `scounteren` clear, IR alone, then `mcounteren.IR` clear | `rdinstret x20` refused though `scounteren.IR` is set |
| One count, two names | `mcycle`/`cycle`, `minstret`/`instret`, at adjacent boundaries | the difference reads 1 |

All three producers agree on it: the spec-side author, the lab engine, and the reference under `rv64gc-zicntr-v5`'s overlay, whose rendered configuration is byte-identical to CSR-SET's (`d0896b9a…`); under the profile override the reference first differs at `rdcycle x5`. The case predeclares 44 witnesses, each value written from the chapters and held to the derivation, with one control: S's refused `rdcycle` at boundary 102 leaves `x20` at its sentinel, copied to `x21` at boundary 109, and the control's expectation holds the count it would have committed, 102 instead of 21. Two things stay out, both named in the limitations:
a write through `mcycle` or `minstret`, which the spec-side deriver refuses, and Zihpm's absence, which its 33-CSR vocabulary cannot state. The laboratory's `time` is a view of
`mcycle` (`state.sexp`), and the reference's comes from its CLINT, so a write would separate them; that is one more reason the deriver's refusal stands until someone models it.

Its observed effect is retained the same way, measured exactly once per case (a43c-4 on the first, then a49-2, `P4-SYSTEM.20` f2 and `P4-SYSTEM.23` d on its re-captures, each byte-identical):

```text
$ python3 -B scripts/measure_config_effect.py --case rv64gc-zicntr-v5
step 6 (rdcycle x5): Sail {}, expectations {'x5': 6}
```

The record names the case's guest (`41f2cbc2…`), the case's configuration (`d0896b9a…`) and the same alternative as CSR-SET's (`795320f7…`, the profile override), and the raw trace (27,617 B, `896814f3…`). The two traces are the same up to line 13, step 6, where the case's reads `x5 <- 0x0000000000000006` and this one `trapping from M to M to handle illegal-instruction`: under the override the reference has no Zicntr at all, so the first counter read in the program traps.

`REQ-D-SSTC` is the last on this route, and its design changes what `sstc.s` could say (a43d-1, before a case could carry its own configuration): delivery was named out, because the override had no timer source. Its program, `guests/sstc-timer.s` (a43d-3), 192 instructions and 315 steps, reads:

| Section | What it witnesses | Example |
| --- | --- | --- |
| `stimecmp` in M | readable with both gates clear; all 64 bits hold | written 2^40, read back |
| The gates, each alone | S refused with TM clear, with STCE clear, and with either alone; U refused whatever they say | `csrrs x20, stimecmp, x0`: cause 2, `x20` kept |
| The kernel's own timer | S reads the value M wrote and programs its own | written 2^41, read back |
| Pending | `sip.STIP` follows `time` against `stimecmp`, unsigned | compare all-ones reads 0, compare 0 reads `0x20` |
| Suppressed | STIE clear; SIE clear in S; delegated, in M; STCE clear | the next instruction retires in sequence |
| Delivered | to S, from S and from U, whatever SIE says below S; to M when not delegated | `scause` reads `0x8000000000000005`, `sepc` the next instruction |
| Scheduled | S reads `time`, adds 8, writes `stimecmp` | the interrupt lands after 5 of 12 counted instructions |
| Acknowledged | writing a compare above `time` clears it, with no M-mode action | `sip` reads 0 in the handler |

All three producers agree on it: the spec-side author, the lab engine, and the reference on the same configuration as CSR-SET's and ZICNTR's; under the profile override the reference first differs at `rdtime x5`. **What the exact boundary means.** The manual guarantees a changed comparison reaches STIP "eventually, but not necessarily immediately",
so the scheduled row's boundary is what both producers do on this configuration, not a claim about latency, and the case's limitations will say so. An explicit write to a CSR the conditions depend on is different: they "must also be evaluated immediately following" it, so the delivery right after writing `sstatus.SIE` is normative.

**Its case needs a window, open since a43e-1.** A delivered interrupt is a boundary with no instruction word, and the case format could not say so. Since `P4-SYSTEM.14` a43e-1 (2026-11-05) it can: `word` and `length` are optional in a `step`, and a boundary may fetch nothing exactly when its record declares an interrupt delivered there, and it then writes nothing. Those tools are pinned by all four credited cases, so the binding retired every credit until each is re-captured (`decision_sstc-delivery-needs-the-pinned-window.md`). A throwaway clone proved the route first (a43e-0): SSTC reaches `DIV-POLICY: satisfied — 10 of 10 legs satisfied`. Its case is declared since a43e-3, on contract v3: 39 witnesses, the control `compare-read-as-signed` at x11 of boundary 172, 67 manifest children and no report or book generator among them. Captured since a43e-4 ([the captures](canonical-division.md#the-windows-five-a43e-4)), `CR-D-SSTC-1` credits it since a43e-5.

Its observed effect is retained the same way as CSR-SET's and ZICNTR's, measured exactly once per case (a43e-4 on the first, then a49-2, `P4-SYSTEM.20` f2 and `P4-SYSTEM.23` d on its re-captures, each byte-identical):

```text
$ python3 -B scripts/measure_config_effect.py --case rv64gc-sstc-v4
step 8 (rdtime x5): Sail {}, expectations {'x5': 8}
```

The record names the case's guest (`e4b9a6c8…`), the case's configuration (`d0896b9a…`) and the same alternative as the other two (`795320f7…`, the profile override), and the raw trace (25,773 B, `2b673858…`). The two traces are the same up to line 16, step 8, where the case's reads `x5 <- 0x0000000000000008` and this one `trapping from M to M to handle illegal-instruction`: under the override the reference has no Zicntr, so the program's first read of `time` traps before any Sstc behaviour is reached. `rv64gc-csr-set-v2` and `rv64gc-zicntr-v2` re-measured theirs on the same terms (step 34, step 6), and each raw trace is byte-identical to its predecessor's (14,236 B, 27,617 B).

## When the override is the selection

The effect above compares a case's own configuration with the profile override. For seven requirements the override already is the selection: `SVADE` says the hart faults instead of updating A and D, and the override says so too, so there is nothing to compare it with. So a case may declare the choice the profile did not make, `reference/<case-id>.alternative.sexp` (`P4-SYSTEM.14` a50-1, `decision_declared-alternative-configuration.md`):

```lisp
(alternative (case_id "rv64gc-svade-v3")
  (reason "The specification's other A and D scheme: the hart updates the bits itself and raises no fault.") (extension_off "Svade"))
```

The vocabulary is closed (`schema/alternative.sexp`): extensions off and on, and the three misaligned checks, and how many PMP entries the hart implements (`pmp_count`, a51-4). A switch that changes nothing refuses. It selects no capture, so the case's own `reference-config.json`, the override and every other case stay exactly as they were; only `scripts/measure_config_effect.py` runs it. See what one does across the corpus before declaring a case on it:

```console
$ python3 -B scripts/census_reference_config.py --case rv64gc-svade-v3 --alternative
210 guests
 182  case AGREE -> alternative AGREE
  19  case DIVERGE -> alternative DIVERGE
   6  case REFUSED -> alternative REFUSED
   2  case AGREE -> alternative DIVERGE
   1  case NOT-COMPARED -> alternative NOT-COMPARED
sv39-svade            AGREE    -> DIVERGE  | step 90 (ld x14, x13, 0): Sail {'x14': 1111638594}, expectations {}
svade-forms           AGREE    -> DIVERGE  | step 93 (csrrs x22, scause, x0): Sail {}, expectations {'x22': 13}
```

Measured over the corpus for each:

| Requirement | What selects otherwise | Guests moved | First difference |
| --- | --- | --- | --- |
| `SVADE` | `Svade` off | 1 and its own | `svade-forms` step 93: `scause` reads nothing, expected 13 |
| `FAULT-PRIORITY` | no misaligned check before translation | 1 and its own | `fault-priority` step 159: `scause` 13, expected 4 |
| `ATOMIC-MISALIGN` | misaligned LR/SC and AMO raise the misaligned causes | 1 and its own | `atomic-misalign` step 24: `mcause` 4, expected 5 |
| `PRIV-MODES` | `S`, `Sv39`, `Svade` and `Sstc` off | 53 and its own | `priv-modes` step 5: `misa` with S clear |
| `SV39` | `Sv48` on | 1, a guest written for it | `sv39-modes` step 17: `satp` takes the write |

`RESERVATION` and `SC-DETERMINISTIC` need no alternative: each runs on [its own overlay](#a-cases-own-reference-configuration-p4-system14-a43b-3a-a43b-3c), which selects the exact reservation address, so the profile override is what selects otherwise. A misaligned AMO is judged before translation only with `misaligned_amo AccessFault` selected, so `ATOMIC-MISALIGN` and `FAULT-PRIORITY` each carry that overlay too: under the override the pinned binary judges it after, which no guest had exercised (`decision_seven-with-a-switch.md`).

The binary refuses `S`, `U` or `Sv39` turned off alone, which is why a declaration holds a set. A zero says the corpus has no witness, not that the switch does nothing. An observed effect shows this configuration matters to this guest at this step. It does not show that the selection is right, or that the alternative is a coherent machine: only that the pinned binary accepts it.

A deliberately wrong C.LI result must diverge through a fresh reference run.
An adapter that accepts a failed producer, stale trace or changed expected value
is itself a defect, even if the reference program normally succeeds. Controls
must exercise the actual execution/comparison path and then prove restoration.

## Independence has a denominator too

No current claim authenticates Sail/Spike implementation ancestry. Agreement is
useful on named inputs, but it does not establish independent numeric derivation.
The spec-side author and engine can share opcode tables or arithmetic producers;
record those common inputs and do not count two wrappers as two methods.

For an FP requirement, a source-derived exact arithmetic fixture can provide a
second method when its producer and scope are explicit. A Sail GPR-only trace
cannot by itself qualify FP result bits/flags. For translation, a separately
specified request-path expectation can expose a walk or fault-order defect that
a final handler register masks. The policy requires methods to address the same
property, with their controls and limitations recorded.

## Artifact syntax you can inspect

Two prospective artifact documents now have schemas and one mapping owner,
`scripts/dossier_sexp.py`. `schema/matched-gpr-dependencies.sexp` describes a
`dependencies` root with version `matched-gpr-dependencies-v1` and 1–96 `input`
children (the ceiling `MANIFEST_INPUTS`; 64 before `P4-SYSTEM.14` a44-2b). Each input has `id`, `role`, canonical repository-relative `path` and
lowercase 64-hex `sha256`. IDs and paths are unique. The document cannot name
itself or declare a child with role `dependency-manifest`. Detecting manifest
content hidden behind another role is now covered by [leaf inspection](closure.md#inspecting-one-selected-dependency-leaf)
and the shared reader. Completeness of the relevant closure remains pending.

For example, this is valid **syntax with a dummy pin**, not a verified file:

```lisp
(dependencies (format_version "matched-gpr-dependencies-v1")
  (input (id "mapper") (role "mapping") (path "scripts/dossier_sexp.py")
    (sha256 "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb")))
```

`schema/sail-gpr-capture.sexp` describes a `capture` root with version
`sail-gpr-capture-v1`. It records the following data:

| Field/child | Content |
| --- | --- |
| `run_id`, `run_kind` | Run identity and `baseline`, `repeat` or `control` |
| Repeated `argv`, integer `process_exit` | Exact argument order, including repeated/empty arguments; actual process result |
| `reference_candidate_id`, `reference_binary_sha256`, `collector_input_id` | Recorded executable identity and the collector's input identity |
| Repeated `input` | Unique `id` and exact SHA256; collector ID must occur in this inventory |
| Three `observation` children | Unique `id`/`path`, nonnegative `byte_size`, SHA256; exactly one each of `raw-gpr`, `process-stdout`, `process-stderr` |
| `host`, repeated `tool` | Nonempty host `os`/`kernel`/`arch`; unique tool `id` with nonempty `version` |

The receipt never contains its own hash or names itself as an output. Empty output
files and nonzero or signal exits are valid recorded data; they do not meet the
method's success requirements. Versions and provenance are recorded observations,
not attestation that a process executed. The bounded receipt-binding check below
now matches selected run/argv/input/output/candidate fields; complete graph and
method evaluation remain separate obligations.

From the repository root, these commands print complete illustrative documents to
stdout and run the controls. They create no capture and their dummy pins do not
authenticate anything:

```bash
python3 scripts/probe_matched_gpr_artifacts.py --emit dependencies
python3 scripts/probe_matched_gpr_artifacts.py --emit capture
python3 scripts/probe_matched_gpr_artifacts.py
python3 -O scripts/probe_matched_gpr_artifacts.py
bash scripts/check_dossier_schema.sh --self-test
```

The public `parse_dependencies(payload, path=...)` and `parse_capture(payload,
path=...)` in `scripts/matched_gpr_artifacts.py` accept immutable bytes plus the
artifact's canonical relative location. Each refuses more than 64 KiB **before**
decoding/parsing, malformed UTF-8, extra/missing roots, unknown fields, duplicate
singulars and invalid types/facets. They validate raw shape before dictionary
mapping, then check the identities above. They never open an artifact or launch
a process; consumers pass bytes from the anchored authenticated
snapshot reader. Parsing does not authenticate a pin. Schema files themselves
are read as project tools. These are payload limits, not total process RAM caps.
The convenience encoders refuse unknown keys, lossy mappings and oversized
serialized documents; rendering a caller-owned dictionary has no separate RAM
budget guarantee.

DOSSIER-SCHEMA runs these offline controls before its existing tracked dossier
sweep. That sweep covers `profiles/*/*.sexp`; it does not yet sweep a prospective
nested capture store. No such store or canonical v1 capture exists. The future
retention/capture slice must explicitly connect its files to evaluation and gates.

## Retained method checks

The [retained Sail method chapter](retained-method.md) contains the complete
identity, receipt and invocation examples, plus witness/control/derivation/pair
bindings. [Authenticated evaluation](evaluation.md) composes them with bounded
comparison and [source/ELF correspondence](image-binding.md#compose-authenticated-source-and-elf-snapshots).
Complete method/policy adequacy and qualification remain pending.

## What comes next

A27 repairs the terminal-newline defect found at a26: all project exact-token
facets now use strict end anchors. For example a 64-hex SHA256 followed by a newline,
`"AGREE\n"`, `"baseline\n"` or `"x31\n"` refuses schema validation, rather than
becoming a subtly different identity/verdict. Generic `pattern "needle"` still
accepts `"hayneedlehay"`; the schema kernel deliberately implements substring
search, so exactness belongs to the declared token pattern. The repair changed
83 declarations in 13 schemas. Every patterned field has positive and boundary
controls, including five complete canonical-document regressions. The controls and
their mutations judge a frozen copy, one facet per token language. `--live` judges the
real schemas and documents, and RECORD-SCHEMA runs it before the records, so a damaged
real schema fails by its own name. Run:

```bash
python3 scripts/probe_schema_token_facets.py
python3 -O scripts/probe_schema_token_facets.py
python3 scripts/probe_schema_token_facets.py --live
bash scripts/check_requirements.sh --self-test
```

These offline controls preserve all canonical document bytes. They prove grammar
behavior, not file authenticity, producer execution or evidence qualification.

Historical comparisons remain prose in the canonical dossier. Optional structured
graphs, typed witnesses/baselines, bounded pin/snapshot readers and these artifact
formats and a [bounded byte comparison](evidence.md#bounded-three-run-byte-comparison)
and retained reference-identity authentication, [receipt binding](retained-method.md#authenticating-and-binding-a-process-receipt)
and [execution binding](retained-method.md#binding-the-declared-sail-invocations) exist. The composed evaluator also binds
source/ELF bytes, input/impact reviews and a finite source-grounded property.
Reviewed fresh collection and the [first retained DIV capture](canonical-division.md)
now exist. PROFILE-CONSISTENCY refuses a v1 block unless a CURRENT credit record names its
case and the dossier record is the case's measured record, form for form (a42bc); the M
case is the first so qualified, the dossier's one experiment record. The [policy](policy.md) was declared after
implementation and is prospective; this book does not backdate it. Candidate
availability, a successful book build and syntax checks do not advance requirement
status or close G-TRACE: the credit did the first (REQ-GC-M), the qualified record the second
(G-TRACE green since a42bc). Full policy/status consumers follow verified captures.

At composition checkpoint `3e5a3ea`, full local CI passed all 443 Rust tests,
doctrines, browser bench, 53 smoke controls and seven book builds. All 1,370
tracked files/modes/submodule pins remained unchanged. This regression checkpoint
provides no experiment qualification or CPU acceptance credit.

## Reviewed input inventory

A42m adds an optional `reviewed_inputs` argument to `evaluate_retained_unit`.
It supplies a separate current `InputReview(profile_id, experiment_id, inputs)`
from `scripts/matched_gpr_input_review.py`. The caller selects and owns that
review, just as it owns the current scope/candidate. Copying the experiment's
own declaration into this argument supplies no independent coverage review.
There is no new serialized format, review producer or canonical capture here.

Before artifact reads, the evaluator validates the selected profile/experiment
and copies every input binding. After authenticating the manifest, it compares
its complete declared inventory with this frozen review before reading the file
set. Equality covers input ID, role, canonical path and SHA256; ordering does not
matter. Missing reviewed IDs, unreviewed declared IDs and changed identities
return separate sorted `missing_ids`, `unreviewed_ids` and `changed_ids` tuples.
A mismatch makes evaluation `refused` with `authentication=None`; the independent
manifest finding remains available.

The appended optional `input_review` finding has `matched`/`refused`, reason,
profile/experiment IDs, both inventory counts and those three tuples. `matched`
means metadata equality, not file authentication or complete source coverage.
It can coexist with later stale files or failed process evidence. Malformed
review context refuses before artifact I/O; a manifest failure leaves this
finding absent. Omitting the argument preserves the existing API and yields
`input_review=None`. Every positive complete evaluation still remains `pending`;
PROFILE-CONSISTENCY continues to refuse qualification.

The boundary accepts plain frozen `InputReview` and `InputBinding` objects with
plain tuples of 9–105 unique IDs/paths: nine principals plus at most 96 distinct
manifest children. Role/ID and selected profile/experiment text is nonempty,
at most 65,536 characters; canonical paths at most 4,096 characters, and digests
are lowercase 64-hex SHA256. Existing child IDs may contain spaces. Bounds apply
before member indexing/copying. Returned facts contain no artifact payloads.
This validates the declared set against caller authority; relevance/completeness
of that review, conservative old/new impact, source-grounded properties,
collector provenance and full policy adequacy remain separate obligations.

This complete **synthetic metadata example** opens no artifact files and runs
no reference process. Its dummy digests confer no authentication or qualification:

```bash
PYTHONPATH=scripts python3 - <<'PY_REVIEW'
from matched_gpr_execution import COMMON_ROLES, InputBinding
from matched_gpr_input_review import InputReview, freeze_review, compare_inputs
roles = (*COMMON_ROLES, "expectation", "expectation", "implementation")
pins = tuple(InputBinding(role, f"pin-{i}", f"inputs/{i}.dat", "a" * 64)
             for i, role in enumerate(roles))
review = freeze_review(InputReview("example", "unit", pins),
                       profile_id="example", experiment_id="unit")
for declared in (tuple(reversed(pins)), pins[:-1],
                 pins + (InputBinding("source", "extra", "inputs/extra", "b" * 64),)):
    result = compare_inputs(review, declared)
    print(result.disposition, result.missing_ids, result.unreviewed_ids)
PY_REVIEW
```

It prints `matched () ()`, `refused ('pin-9',) ()`, then
`refused () ('extra',)`. To use a genuinely reviewed inventory in evaluation:

```python
checked = evaluate_retained_unit(root, raw_experiment=raw_form, scope=scope,
                                current_candidate=candidate, reviewed_inputs=review)
```

The library performs no dependency discovery or review attestation. Tests use
separate synthetic authority and real on-volume artifact files; missing/extra/
changed inventories refuse even when every declared file pin matches. Additional
controls check context copying, bounds/types, coherent failed processes, legacy
behavior and guard omissions in normal/optimized Python. Run them with
`python3 scripts/probe_matched_gpr_input_review.py`; no reference process runs.

## Snapshot expectation author contract (a42o)

P4-0257 implements this API under a contract declared before implementation.
It reuses the existing bounded spec-side author; it introduces no second numerical interpreter or canonical
capture. `derive_snapshot(source, program=..., instructions=...)` in
`scripts/derive_rv64gc_expectations.py` accepts plain immutable UTF-8 bytes
(1–1,048,576), at most 8,192 `splitlines` lines, a plain nonempty program
label (1–65,536 characters) and a plain integer budget (1–4,096). Invalid input
must refuse before canonical tool-data reads. The program is an opaque exact
label; it is never opened as a source path.

Use the current canonical RV64GC assembler with IALIGN 16, independent of the
legacy pre-bind `DERIVE_ENCODING` override. Share source preflight/context owners
with image construction. Execute the exact assembled initial bytes, at most
32 KiB, for exactly the budget; branches, modified instruction memory and
compressed parcels use the existing rules. The selected author starts cold at
`0x80000000` in its 64 KiB region and declared laboratory reset/time state. This
API supports that fixed author domain, not arbitrary entry/reset configuration.
Running off, `#|end`, halt or delivery does not silently shorten the budget.

Snapshot observations use the stock numeric rules and their stock derivation/
source notes. `#:` annotations cannot supply evidence or overwrite those notes;
they are ignored on this route. Source-side `#|refuse:` and `#|never:` controls
are unsupported here and must explicitly refuse. This does not alter either
legacy file route's supported annotations, controls or 10,000-boundary limit.
Unknown valid instruction shapes remain unsupported rather than fabricated traps;
reserved behavior retains the author's selected, source-located laboratory rule.

The result is a frozen `SnapshotDerivation`: exact program, author/encoding paths,
route `snapshot-parcels-v1`, entry/region, source size/SHA256, initial payload
size/SHA256, instruction count and an immutable tuple of `SnapshotStep` facts.
Each step has index, starting PC, actual fetched instruction bits/length when
available, fetch count, sorted immutable GPR `(register, value)` changes, stock
derivation and source note. Delivery/halt/fetch-fault steps have no complete
instruction bits/length. GPR changes preserve the existing unchanged-value/x0
elision; they are not a write-count, memory, FP or full-state observation.

Do not return the mutable hart/step records, source bytes or initial image.
The facts make no original-capture chronology claim. Metadata comes from this
producer; its authenticity, correctness, complete dependency/source review and
relationship to a claimed requirement remain separate obligations. A numeric
match alone does not qualify an experiment, establish implementation ancestry or
advance CPU status. Full source-grounded property binding and reviewed fresh
collection still follow.

`SnapshotError` distinguishes malformed metadata/source or assembly refusal,
`SnapshotUnsupported` a control or semantic shape outside this bounded route,
and `SnapshotUnavailable` unavailable/invalid current canonical tools. Diagnostics
must not echo arbitrary source. The API performs no source-path reads/writes or
reference execution; canonical project tool-data reads remain explicit. Bounds
cover supplied source, initial image and step count, not exact process RAM/time.

### Complete snapshot-author example

From the repository root, this derives observations from supplied bytes. It reads
current canonical project tool data, creates no source/output file and executes
no reference or production CPU engine:

```bash
PYTHONPATH=scripts python3 - <<'PY_SNAPSHOT_AUTHOR'
from derive_rv64gc_expectations import derive_snapshot, SnapshotError, SnapshotUnsupported
source = b"addi x1, x0, 5\nc.addi x1, 1\n"
run = derive_snapshot(source, program="example.s", instructions=2)
print(run.route, run.instructions, run.payload_size)
for step in run.steps:
    print(step.n, hex(step.pc), hex(step.instruction_bits),
          step.instruction_length, step.fetches, step.writes)
try:
    derive_snapshot(bytearray(source), program="example.s", instructions=2)
except SnapshotError:
    print("mutable source refused")
try:
    derive_snapshot(b"#|never: x31\n" + source, program="example.s", instructions=2)
except SnapshotUnsupported:
    print("source control unsupported")
PY_SNAPSHOT_AUTHOR
```

It prints:

```text
snapshot-parcels-v1 2 6
0 0x80000000 0x500093 4 2 ((1, 5),)
1 0x80000004 0x85 2 1 ((1, 6),)
mutable source refused
source control unsupported
```

The payload identity describes the initial assembled image. A later store into
instruction memory changes the actual recorded instruction bits, not that initial
fingerprint. Halt/delivery/fetch-fault facts preserve their absence of a complete
instruction. A repeated same-value destination and x0 produce no GPR change.
These are the author's existing rules, not new model semantics or evidence for
unobserved effects.

Normal and optimized controls run with `python3 scripts/probe_gc_snapshot_author.py`
and `python3 -O scripts/probe_gc_snapshot_author.py`. They check immutable input,
preflight before tool reads, fixed canonical context, exact budget, source-path
independence, stock notes, explicit unsupported controls, actual modified bytes,
copying/immutability and named failures. The initial API's leaked assembler
exception is fixed: malformed assembly now gives the declared bounded
`SnapshotError`. Its permanent assertion failed before conversion and passes after.

The old 167 parcel and 41 historical word routes reproduce their prior complete
serialized output byte for byte. The snapshot route matches 133 canonical guests'
4,044 GPR boundaries and explicitly refuses 34 source-control guests. These are
regression/capability checks, not new reference runs, original-capture chronology,
source proof for every claimed property, or CPU acceptance. Existing files are
never regenerated or rewritten by the snapshot API.

Legacy controls also preserve their intended failure reasons for reserved bits,
division rounding, page permissions and explicit budgets past the source end.
The temporary mutant loaders and map target follow the shared author's new shape;
an import/type crash cannot substitute for a discriminating semantic failure.

## Source-derived GPR expectation binding (a42p)

The pure byte API `compare_source_expectation` in
`scripts/matched_gpr_comparison.py` implements this bounded value check:

```python
checked = compare_source_expectation(
    source=source_bytes, baseline_expectation=expectation_bytes,
    instructions=3, program="division.s", witness=GprWitness(2, "x3"))
```

Both payloads must be plain immutable bytes, nonempty and at most 1 MiB.
The program is an exact plain string of 1–65,536 characters; the instruction
budget is an exact integer of 1–4,096. The copied typed witness names an in-budget
step and canonical `x1`–`x31`. Preflight source UTF-8/8,192 lines and all supplied
shapes/bounds before schema or assembler tool reads. There is no artifact path,
source reopen, output or reference process. Tool/schema reads are explicit; payload
bounds are not exact RAM or time limits. The caller owns authentication and the
aggregate read/payload budgets when composing this API.

The existing expectation mapper validates exactly one complete ordered baseline
document and RV64 GPR values; no second loader is introduced. Require the exact
program/budget and an explicit RV64 entry. A valid entry outside the snapshot
author's fixed cold context is unsupported. Cross-model exclusions, declared
profile divergence and fault injection remain unsupported. A boundary without a
complete fetched instruction needed a later typed event binding. Since `P4-SYSTEM.14`
a43e-1 it binds when the record declares an interrupt delivered there and the
boundary reads no parcel and writes nothing, and since a49-1 when the record spells a
fetch fault, `<fetch page fault>` or `<fetch fault>`, and the boundary reads at most
one parcel, the one before the parcel that faulted, and writes nothing. A wait or a
half-fetched step stays unsupported, and so do other declared `<…>` labels. This
consumer therefore credits fetched GPR changes, delivery boundaries and fetch faults, including mixed widths and changed
instruction memory. Source directives cannot override the stock numerical rules.

Derive once through `derive_snapshot`; bind its complete context/step sequence
to the request. Compare every step's complete GPR change set as RV64 integers,
including missing/extra changes, before accepting the named witness. Matching
only the witness is insufficient. The witness must actually change its selected
register; x0 and unchanged-register invariants need another observation method.
Expectation instruction labels and source/derivation prose confer no semantic
authority. Fetch-count and negative-observation metadata earn no additional credit.

The frozen `SourceExpectationCheck` has `disposition`, `reason`, optional `facts`
and optional structured `difference`. `facts` contains the frozen public snapshot
derivation, baseline byte size/SHA256, copied witness and its derived RV64 value
(`None` when the register does not change).
The snapshot includes source/payload identities, actual instruction bits/PCs and
stock source/derivation text. It contains no raw source or expectation bytes.
A difference records the first step and complete derived/expected GPR sets;
matched and failed value checks retain their independent derivation facts.

`matched` means the supplied source derives all these GPR changes and the witness;
`failed` means coherent GPR data differs or the witness is not an actual change.
Malformed inputs or contradictory returned context are `refused`; unavailable
canonical author context is `unavailable`; unsupported source/event/context is
`unsupported`. Existing schema-tool failure classification stays with the shared
expectation decoder. Unexpected programming failures propagate. No result grants
artifact authenticity, original-capture chronology, producer authenticity or
ancestry, source/requirement adequacy, reference PC/encoding equality, full method
qualification or CPU acceptance. The existing three-run and retained-evaluator
APIs keep their contracts; composition is a later owned slice.

Run this complete synthetic example from the repository root. It derives both
boundaries, then detects a changed value in the supplied expectation; no reference
process or capture is involved.

```bash
python3 - <<'PY'
import sys
sys.path.insert(0, 'scripts')
import dossier_sexp as D
import records_sexp as R
from matched_gpr_comparison import GprWitness, compare_source_expectation

source = b'addi x1, x0, 5\nc.addi x1, 1\n'
doc = dict(program='example.s', entry='0x80000000', instructions=2, step=[
    dict(n=n, insn='example', writes={'x1': hex(value)},
         derivation='synthetic example', source='illustration')
    for n, value in enumerate((5, 6))])

def compare():
    return compare_source_expectation(
        source=source, baseline_expectation=R.render_forms([D.expectations_to_form(doc)]).encode(),
        program='example.s', instructions=2, witness=GprWitness(1, 'x1'))

matched = compare()
print(matched.disposition, matched.facts.witness.step_n,
      matched.facts.witness.register, matched.facts.witness_value)
doc['step'][1]['writes']['x1'] = '0x7'
failed = compare()
print(failed.disposition, failed.difference.step_n,
      failed.difference.observed, failed.difference.expected)
doc['entry'] = '0x80000002'
print(compare().disposition)
PY
```

```text
matched 1 x1 6
failed 1 (('x1', 6),) (('x1', 7),)
unsupported
```

`python3 scripts/probe_matched_gpr_derivation.py` and its `python3 -O` variant
each pass 27 tests; 23 omissions each lose assertions with zero errors. Existing
52-test byte-comparison controls and 14 omissions retain identical normal/optimized
results. Canonical capability checks account for all 167 guests: 125 match over
3,794 steps, 41 are explicitly unsupported (17 source-control/semantic, 17 event-boundary,
seven expectation-exclusion cases). `min-fencei.s` has no changing GPR witness and
gets no credit from this method. Those checks neither regenerate the fixtures nor
qualify a capture, requirement or processor.

The original entry-context probes retain 25 tests/16 omissions, and program
context retains 23/7, normally and optimized. Their selectors target the original
public guards explicitly; all 56 omission sites across the four comparator
consumers are singular. An ambiguous selector is a harness refusal and earns no
semantic-control credit.

## Authenticated source-value composition (a42q)

`evaluate_retained_unit` now calls `compare_source_expectation` after its
successful three-run comparison and complete source/ELF correspondence. It uses
the exact retained source/baseline snapshots and the existing frozen parent
program, budget and witness. It neither reopens artifact paths nor runs another
expected-result implementation. Existing identity, receipt, authentication,
comparison, input-review, impact and image findings stay separate.

Append optional `EvaluationCheck.source_values: SourceExpectationCheck | None`
after all existing positional fields. It is absent before this phase, including
failed/unsupported byte comparisons and unsuccessful source/image checks. Once
reached, return the public source-value result with its frozen metadata and no
raw payload. A returned matched/failed derivation must agree with the independent
image finding's program, entry, encoding path, source size/SHA256 and initial
payload size/SHA256. Contradictory contexts refuse. Actual retained ELF equality
remains the image owner's check; this does not duplicate or replace that rule.

Source-value `failed`, `refused` and `unavailable` results make evaluation return
that disposition while retaining all earlier findings. The source API's ordinary
fetched-boundary scope is narrower than the prospective complete method. Its
`unsupported` result therefore leaves evaluation **pending**, with the explicit
unsupported finding and no source-value credit. It does not turn a byte-supported
historical record into a claim that the full method can never support it. Invalid
or unknown source-result shapes refuse; an invalid/misbound source finding is not
retained. Unexpected programming failures propagate.

A source-value match also leaves evaluation **pending complete method/policy
adequacy**. Frozen selection proves which declared witness was checked; it does
not establish the meaning of a requirement, the declared producer's authenticity,
complete dependency/source adequacy, collector provenance, ancestry or capture
freshness. No stored success flag, canonical qualification, requirement status or
CPU acceptance is added. PROFILE-CONSISTENCY's qualification refusal remains.

Shared artifact-read and retained-payload ceilings stay 128 MiB and 16 MiB, with
the existing per-role bounds. The author uses at most 32 KiB of temporary initial
instruction bytes after the image reconstruction has released its at-most-64-KiB
ELF. Reuse the existing reserved temporary payload room; do not add artifact reads
or retain either rebuilt byte image in the result. Parsed objects, hart state,
steps and immutable copies remain outside these payload-only bounds; they are
not exact RAM ceilings. Canonical schema/assembler data reads remain explicit
tool I/O with complete current dependency adequacy still separately required.

This complete synthetic example makes every temporary artifact under the
repository's `target` directory and removes it afterward. The existing fixture
helper builds example pins/receipts; no reference executable is run and no
capture is qualified.

```bash
python3 - <<'PY'
from copy import deepcopy
from pathlib import Path
import sys
import tempfile
sys.path.insert(0, 'scripts')
import matched_gpr_evaluation as E
from probe_matched_gpr_evaluation import Fixture, PC

scratch = Path('target/source-value-example')
scratch.mkdir(parents=True, exist_ok=True)
with tempfile.TemporaryDirectory(dir=scratch) as directory:
    fixture = Fixture(Path(directory))
    matched = E.evaluate_retained_unit(fixture.root, **fixture.arguments())
    print(matched.disposition, matched.source_values.disposition,
          matched.source_values.facts.witness_value)

    fixture.base['step'][0]['writes']['x1'] = '0x9'
    fixture.control = deepcopy(fixture.base)
    fixture.control['step'][0]['writes']['x1'] = '0xa'
    fixture.write(fixture.inputs['expectation'], PC.encode(fixture.base))
    fixture.write(fixture.inputs['mutant-expectation'], PC.encode(fixture.control))
    trace = (b'[0] [M]: 0x0000000080000000 (0x00100093) addi x1, x0, 1\n'
             b'x1 <- 0x0000000000000009\n')
    for kind in fixture.runs:
        fixture.write(fixture.observation(kind, 'raw-gpr'), trace)
    fixture.publish_receipts()
    failed = E.evaluate_retained_unit(fixture.root, **fixture.arguments())
    print(failed.disposition, failed.comparison.disposition,
          failed.source_image.disposition, failed.source_values.difference.observed,
          failed.source_values.difference.expected)
PY
```

```text
pending matched 1
failed satisfied matched (('x1', 1),) (('x1', 9),)
```

The first result earns no complete-method credit. The second retains a satisfied
three-run byte comparison and matching source/ELF bytes while the source-derived
GPR values fail. The trace/expectation pair cannot supply its own source proof.

## What a walk reads, on both producers (`P4-SYSTEM.14` a51-7)

The matched comparison is of GPRs, so it can't see a page-table read: the policy says "a successful final load alone cannot establish the absence of an extra access". But the pinned binary can print them (`--trace-ptw`, `--trace-mem`), and the engine records each as its own request kind, which `semulith run --trace-walks` prints:

```console
$ target/debug/semulith run evidence/rv64gc-svade-v3/guest.elf --profile rv64gc-lab-v0 --steps 137 --trace-walks | grep -m1 '^ptw'
ptw[0x0000000080003010] -> 0x00000000200000cf
```

`scripts/measure_walk_trace.py --case <id>` runs a case's guest through both, once, and retains the two raw traces. The policy review re-derives the comparison from them on every read. What must hold:

| Holds | Otherwise |
| --- | --- |
| Both read the same PTEs, with the same values | the leg reads pending, with how many each side alone read |
| Each read is 8 bytes | named |
| Each walk reads at most 3 | named |
| Nothing writes a PTE that was read, from the first walk on | named |

The order and the number of reads may differ, because TLB replacement is not architectural. Measured on the corpus: 23 of the 30 translating guests read in the same order, 3 read nothing in the steps they run, and in the other 7 the reference walks again for a page the engine still holds.

## What a CSR write keeps, on the author and the engine (`P4-SYSTEM.20` slice b1)

The expectations author and the lab engine must keep the same bits of a CSR after a write, or an expectation reads as
a divergence the engine never made. In 2026-11 a census found that they did not, in two places
(`decision_csr-write-three-producers.md`): the author stored `medeleg` whole, and took `mtvec`'s and `stvec`'s MODE from
bit 0 of any value, where the state table says `one-of 0 1` and an illegal value keeps the old one.

Since slice b1 the author writes those three CSRs by the state table's own fields, with the rule the engine applies. The
table is the one beside the encoding the derivation uses, so a self-test on a frozen copy reads the copy's table:

| A field's rule in `state.sexp` | What a write does |
| --- | --- |
| `(discipline wpri)` | keeps the old value |
| `(legalize (any))` | takes the written bits |
| `(legalize (read-only N))`, `(legalize (computed))` | keeps the old value |
| `(legalize (one-of …))` | takes a listed value, and otherwise keeps the old one |
| bits no field covers | keep the old value |

`scripts/probe_csr_author_engine.py` holds the author to the engine for every CSR the author writes. Each case is a
short guest that writes one or more values and reads the CSR back; the author derives the read-back spec-side and the
engine runs the same image. Before the fix it named the census's nine:

```text
  medeleg <- 0xffffffffffffffff: author 0xffffffffffffffff, engine 0x1cf7ff
  mtvec <- 0xffffffffffffffff: author 0xfffffffffffffffd, engine 0xfffffffffffffffc
  mtvec <- 0x1 then 0x2: author 0x0, engine 0x1
  …
CSR-AUTHOR-ENGINE: 100 cases over 23 CSRs, 9 differ
```

and after it:

```text
CSR-AUTHOR-ENGINE: 100 cases over 23 CSRs, 0 differ
```

The values reach every field: all ones, zero, the two alternating patterns, and for a `one-of` field each legal value
followed by each illegal one. `PROFILE-CONSISTENCY` runs it on every commit, and its control restores the old tvec rule,
which the probe must name (6 cases). No tracked guest's derived observations moved: under the old and the new rule, every
observation line of the 210 derivations is identical, because every value the corpus writes lies inside both.

### What the profile leaves out (`P4-SYSTEM.20` slice b2)

Until slice b2 the author refused any CSR outside its own list and any SYSTEM word it did not handle, so no case could
witness the hart refusing one. Measured on one guest each (`decision_the-author-derives-what-the-profile-leaves-out.md`):
for twelve CSRs outside the state table (`hstatus`, `pmpcfg0`, `tselect`, …) and eight SYSTEM words outside the encoding
(`hfence.vvma`, `sinval.vma`, `dret`, `wrs.nto`, …), the engine and the reference both trap with cause 2, and the author
refused all twenty.

The chapter does not say such an access traps: "Instructions that access a non-existent CSR are reserved" (RVP-CSR §1.1.1),
and a reserved instruction's behaviour is unspecified. The laboratory's `D-RESERVED-DECODE` convention traps it, with
`xtval` the word, as the engine does. Since b2 the author derives that trap where the profile's own data says the access
is reserved:

| The access | The author |
| --- | --- |
| a CSR address `state.sexp` does not declare (the closed set of 39 since `P4-SYSTEM.26` c, `D-CSR-SET`) | illegal-instruction, `xtval` the word, no register or CSR effect |
| a SYSTEM-opcode word no row of the encoding decodes | the same |
| an instruction the profile has whose semantics the author does not model, such as a write to `mcycle` | refuses, as before |

The probe's second family holds this: each of the seventeen (`senvcfg` and `mconfigptr` joined the state table at
`P4-SYSTEM.23` b1, `mcountinhibit` at `P4-SYSTEM.26` c), and every `funct7 << 25 | 0x73` the encoding does not decode, run under a handler on both producers
(143 accesses), with a control that restores the refusal:

```text
CSR-AUTHOR-ENGINE: 124 write cases over 29 CSRs and 143 reserved accesses, 0 differ
```

Under the profile override the reference implements `mcountinhibit` and `tselect`: an earlier reading that it trapped on
them, and on `senvcfg` and `mconfigptr`, measured a guest falling off its image
(`decision_the-csr-set-meets-its-pinned-minimum.md`), so a case that witnesses one of the two must select it. No tracked guest's observations moved.

### The misaligned AMO is the override's (`P4-SYSTEM.20` slice d)

The profile judges a misaligned AMO high, before translation, under the access fault (`D-ATOMIC-MISALIGN`,
`D-FAULT-PRIORITY`); the pinned binary's default judges it after. Until slice d the profile override left that choice
to the binary, and the two cases that reach it, `rv64gc-atomic-misalign-v1` and `rv64gc-fault-priority-v1`, each
selected it in an overlay. Now the override selects it for every case:

```lisp
(memory (misaligned (exceptions (load_store (some (value "AlignmentException")))
                                (amo (some (value "AccessFault"))))) …)
```

and the two overlays are gone, since an overlay that repeats the override is refused ("overlay selects a misaligned AMO
the profile override already declares"). Measured over the 44 cases' prepared configurations: the two cases' are
byte-identical before and after, and the other 42 differ by that one key and nothing else. A retained case keeps the
configuration it was captured with, so no credit lapses; the next capture of each case uses the new one. Ten of the
twelve retained configuration effects compared their case with the override, or with an alternative over it, so they
now name a configuration that no longer exists; a retained effect is never measured again under its name, so they
stay, and the probe predicts them stale until slice f captures their cases again.

### The extensions the override turns on are the unit's own (`P4-SYSTEM.24`)

The override denied `Svbare` until `P4-SYSTEM.26` c, while the unit's `satp.MODE` accepts Bare. Sail then ignored every write of Bare, and the
privileged arch-test suites needed an overlay to run. Nothing compared the two files. Now `scripts/check_reference_override.py` derives the list: the profile's
extensions, the modes `mstatus.MPP` can hold, and the translation modes `satp.MODE` accepts.

```text
REFERENCE-OVERRIDE: 14 of 111 extensions on, 15 selected, 1 not offered, 0 differ
```

The one not offered is `Zicntr`: the pinned binary has no time without its CLINT, so a case that needs the counters carries an overlay.
`PROFILE-CONSISTENCY` runs the check at every commit with four controls. Putting the old denial back is one of them.

## Each CSR access, on the engine and Sail (`P4-SYSTEM.23` slice b3)

The author probe holds the expectations author to the engine; nothing held the engine to the pinned reference CSR by
CSR until the set grew to 38 (`decision_the-csr-set-meets-its-pinned-minimum.md`). `scripts/probe_csr_engine_sail.py`
does. Each of the 39, and each of the author probe's nine reserved CSRs, gets one guest per mode, M, S and U: the reset
value read, then zero, all ones and the two alternating patterns written and each read back. Every access runs under a
handler that records `mcause` and `mtval` and returns by `mret` to the mode the trap came from. Both producers run the
image under the profile's matched configuration, and each trace is read as one outcome per access: a trap with its
cause and value, a write that completed, or the value a read returned. A trap on one side therefore cannot shift the
rest of the comparison.

An access may differ only where the probe names it, with the latitude that allows it, and a named access that agrees
fails as stale:

| Residual | Accesses | Why the two may differ |
| --- | --- | --- |
| `mstatus` | M, read-back of `0x55…` | MPP is WARL and 2 is reserved: the engine keeps the old value, Sail writes U |
| `mie` | M, read-back of all ones and `0xAA…` | the matched configuration has no machine interrupt source and holds MSIE, MTIE and MEIE read-only zero |
| `mcause`, `scause` | M (and S for `scause`), three read-backs | the Exception Code is WLRL, guaranteed to hold only supported codes |
| `mcounteren`, `scounteren` | M (and S for `scounteren`), three read-backs | `HPM3` to `HPM31` are WARL: read-only zero here, writable under Sail's default |
| `mcycle`, `minstret`, `cycle`, `time`, `instret` | M | Zicntr is disabled in the matched configuration; the counters case's overlay holds them |
| `mcountinhibit` | M, three read-backs | its bits are WARL: read-only zero here, writable in Sail but for bit 1 |
| `tselect` | M, every access | optional; Sail implements it and the laboratory's set leaves it out |

```text
CSR-ENGINE-SAIL: 144 guests over 48 CSRs from M, S and U, 1296 accesses: 0 differ, 66 named residual (13 residuals)
```

`PROFILE-CONSISTENCY` runs it at every commit, with four controls. Two change the reference through its published
configuration keys, `platform.vendorid` 1 and `medeleg`'s bit 0 withdrawn from delegation, and the probe must name the
five `mvendorid` reads and the two `medeleg` read-backs. Two change the list, one residual dropped and one stale one
added. Setting `writable_fiom` false is no control: the reference refuses it while Sv39 is supported, the rule
`P4-SYSTEM.23` b1 applied to `menvcfg` and `senvcfg`. Pointed at b1's parent engine, the probe names exactly the
accesses b1 changed, `40 differ`: the four identity registers' 20 reads, `senvcfg`'s nine accesses in M and in S, and
`menvcfg`'s two FIOM read-backs. The pinned binary is a host acquisition, so where it is absent, in a fresh clone or hosted CI, which acquires
only the encoding tables, every arm reads `144 skipped (absent here)`, never a pass.

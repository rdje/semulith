#!/usr/bin/env bash
# scripts/check_doctrines.project.sh — THE PROJECT-SPECIFIC DOCTRINE SLOT.
#
# Semulith's own mechanizable doctrines. Runs LAST in scripts/check_doctrines.sh; exit 0 = all
# project doctrines pass, nonzero (with a message on stderr) = a breach that blocks the commit.
#
# ⭐ Every check registered here MUST ship a `--self-test` whose RED arms have been observed
# failing, and must assert the REASON as well as the verdict. `docs/CLAIM_VERIFICATION.md`:
# a control never seen RED is not known to work, and one that goes red for the wrong reason
# cannot fail on the thing it was written for. Each check re-runs its own self-test before
# judging and REFUSES (exit 2) rather than passing if it no longer discriminates.
#
# Keep each check cheap and deterministic. Anything heavier than a few seconds belongs in CI.
set -uo pipefail
ROOT="$(git rev-parse --show-toplevel)"; cd "$ROOT"

# id|what it proves|script
PROJECT_DOCTRINES=(
  "DELIVERY-PROVENANCE|every delivered manifest row has a declared disposition, and the frozen ones still hash to the delivered bytes|scripts/check_delivery_provenance.sh"
  "FIXTURE-FINGERPRINT|every record pinning a file's sha256 still describes the tree — a carried constant is derived or gated, never trusted|scripts/check_fixture_fingerprints.sh"
  "README-ROUTING-CLOSURE|every routed destination is governed and bounded; failed or diagnostic reads and malformed registry rows refuse before green|scripts/check_readme_routes.sh"
  "SEAM-INTEGRITY|current tracked acceptance boxes match declared signatures, prose and behaviour classify correctly, gates agree on instruments, and temporary-allocation/child-default controls discriminate|scripts/check_seam_integrity.sh"
  "PROFILE-CONSISTENCY|a profile dossier's declared counts equal its enumeration, and every decision carries an authority and a source — a laboratory policy must never read as an architectural rule; experiment IDs and distinct model/pair identities resolve; raw capture shape/scoped identities/declared edges/file pins and optional witness/baseline links are checked; bounded pins/snapshots and identity/receipt/manifest/leaf/files/images/bytes/evaluation/program and method bindings have explicit controls; authenticated source/image/value composition preserves findings and ordering; reviewed-author/finite-property composition binds actual context; fresh bounded processes distinguish observed files from supplied pins; requirement statuses derive from the evidence graph and are drift-checked; the retained case's policy legs are measured and a receipt cannot claim qualification the legs refuse; qualification stays closed pending a crediting capture|scripts/check_profile_consistency.sh"
  "FRONTIER-SYNC|the task-tree index mirrors the trees it indexes — the frontier leaf, the status and the leaf counts are re-derived, never remembered|scripts/check_frontier_sync.sh"
  "REGISTRY-MIRROR|the doctrine documents list exactly the doctrines the drivers register — a mirror that falls behind withholds a guarantee rather than inventing one|scripts/check_registry_mirror.sh"
  "UPSTREAM-INDEX|a defect raised against a dependency is tracked like our own — the issue subtree owns its state and is self-contained, and every index of it is a checked mirror|scripts/check_upstream_index.sh"
  "TREE-CLAIMS|every LIVE document states leaf counts, the active trees and the frontier leaf exactly as the trees do — scope read from the routes registry, so history is never rewritten|scripts/check_tree_claims.sh"
  "DERIVED-COUNTS|a live document that states a count of something this repository can enumerate has it RE-DERIVED — a running total is a memory of a measurement, not a measurement|scripts/check_derived_counts.sh"
  "RECORD-SCHEMA|exact-token facets refuse terminal newlines while generic patterns remain searches; every tracked record file validates against its schema, cites only sources the profile pinned, and states what its profile states — a catalogue that looks checkable and is not is worse than none|scripts/check_requirements.sh"
  "SOURCE-FORMAT|every source of truth the engine extracts from is in the one format — a retired-format file in a source-of-truth family is refused by name, and every .sexp there parses with the one reader, whose named refusals and optimization-safe controls must discriminate|scripts/check_source_format.sh"
  "UNIT-COMPOSITION|a unit's composed encoding space is decided — the composition document is schema-conformant, its fragments resolve with dependencies met through the one shared resolver, the union is collision-free, and a partial composition is declared, never inferred from silence|scripts/check_unit_composition.sh"
  "SEMANTICS|the execution authority's corpus holds — every semantics document checks against its fragment (well-formed, complete, cited), the refinement rule refuses a silent override across a unit's fragments, and locators resolve against the pinned artifact offline, with a named skip rather than a green lie when the cache cannot judge|scripts/check_semantics_corpus.sh"
  "EXTRACTION|the definition is sufficient for an engine — every declared instruction has an encoding AND semantics AND a requirement (one set, four ways), every state element a reset, every obligation its checks; P1-LAB cites this verdict instead of a judgement call|scripts/check_extraction.sh"
  "FACT-OWNERSHIP|the no-duplicated-fact rule holds — every fact kind has exactly one owning file in doctrine/fact_ownership.tsv, every derived mirror names a governing doctrine that runs, and every restatement pair the corpus actually has is registered; an ungoverned mirror is how one fact quietly becomes two|scripts/check_fact_ownership.sh"
  "SCOPE-COVERAGE|no model code starts against an uncovered scope — a unit's registry declares the categories its scope requires, and the gate refuses the day a required category is missing or has no census row; P1-LAB's precondition is this verdict, composed with (never duplicated from) EXTRACTION|scripts/check_scope_coverage.sh"
  "GATE-REPORT|the tracked gate report is still the function of its inputs that generated it — a hand-edited report is how a project comes to hold a verdict nothing produced|scripts/check_gate_report.sh"
  "SHARD-FREEZE|live/sealed history is frozen and unique; predecessor rows and full head entries remain exact in index/working views through published sharding; the complete staged partition authenticates; failed Git reads refuse|scripts/check_changelog_shards.sh"
  "PORT-WEB|the crate skeleton builds for the browser target — the workspace compiles for wasm32-unknown-unknown, so a host-only API cannot slip into the engine unnoticed; fired RED before registration|scripts/check_wasm_build.sh"
  "API-DOCS|the API reference is rustdoc and its links and HTML are sound — the workspace documents offline with broken and private intra-doc links and invalid HTML tags denied, naming file, line and lint; the undocumented public items per crate may only fall (doctrine/undocumented_items.tsv, RUSTDOC.3); fired RED on the real tree (20 defects; a 62nd undocumented item in semulith-core) before registration|scripts/check_rustdoc.sh"
  "STATE-GEN|the generated state module is still the byte-exact function of the state descriptor that generated it — a hand-edited accessor is how a descriptor and its executable half quietly become two facts; fired RED before registration|scripts/check_state_gen.sh"
  "DEF-GEN|the generated definition module is still the byte-exact function of the canonical definition that generated it — encoding tables, lowered semantics trees, and OWN-03's manifest with definition, generator, configuration and source fingerprints; a hand-edited decode row or effect tree is OWN-01's duplicate owner arriving as drift; fired RED before registration|scripts/check_definition_gen.sh"
  "GUEST-GEN|the generated guest fixture is still the byte-exact function of the tracked guests and their specification-derived expectations — a hand-edited expectation or word list is how the offline differential (the commit gate's re-run of the first execution slice) quietly stops testing what the tracked documents declare; the generator refuses by name what it cannot emit; Sail validates whole budgets, structured differences and bounded three-run byte controls; ELF layout, bounded source/image construction/correspondence and explicit entry context checked normal/optimized; fired RED before registration|scripts/check_guest_gen.sh"
  "BOARD-GEN|a board's manifest, composed catalogues, hardware description and map are still the byte-exact function of its canonical board definition — the freshness proof compose_units.py defers to the first tracked board; a hand-edited wiring row or a stale composed catalogue is how the definition and its downstream quietly become two facts; fired RED before registration (P5-BOARD.3)|scripts/check_board_gen.sh"
  "BOARD-VERDICT|a board's composition verdict is decided, not narrated — every CPU environment-assumption in the composed unit names guarantees that exist and is claimed by exactly one part of the board (satisfies), and every device obligation the dossier defers to the board (composition_disposition required) is answered by exactly one decision answers edge; an unmatched assumption or a dangling edge is a REJECTION by name, never a note (CPU_ENVIRONMENT.md §5, ENV-02; P5-BOARD.4, .13)|scripts/check_board_verdict.sh"
  "PLATFORM-GEN|a board's platform capability manifest is still the byte-exact function of its canonical inputs (the board definition, the pinned processor's profile dossier, the composed obligations) — and the board's dossier-sha256 pin is verified against the live dossier at derivation, so the measured display-only pin became load-bearing (OWN-06; P5-BOARD.6)|scripts/check_platform_gen.sh"
  "EXERCISE-COVERAGE|every form a profile DECLARES in its scope is EXECUTED by a tracked guest — coverage reported with its denominator (count_total re-derived against the enumeration), the SCP-02 closure resolved through the one shared resolver; composes with EXTRACTION (static sufficiency) by measuring the dynamic half; fired RED against the real corpus at 15/52 before registration, GREEN at 52/52 (P2-SCALAR.1)|scripts/check_exercise_coverage.sh"
  "INTERACTION-MATRIX|the declared fault × alias × boundary × event × progress × restart matrix is declared first and exercised — the cells are RE-DERIVED from the declared axes (an omitted cell fails, named), every disposition resolves (a guest with source AND expectations, the closed mechanism registry, a degenerate cell with its reason), no tracked guest is an orphan, and every difference id the matrix names exists in references.sexp; fired RED against the real corpus before registration (P2-SCALAR.4)|scripts/check_interaction_matrix.sh"
  "MATERIALS-BILL|every modelled unit's book carries a materials bill whose identity tables are GENERATED from the pinned dossier (drift refused — a digest cannot rot) and whose prose states, for every material, what it does NOT supply — a missing section or a missing negative statement fails by name; fired RED against the real corpus before registration (MODEL-BOOKS.1)|scripts/check_materials_bill.sh"
  "UNIT-BOOKS|registered source paths safe; registry IDs/kinds match the catalogue; no orphan books; owned includes validate before expansion with mandatory execution/typed refusals; project and unit books build fresh; rendered local paths/HTML fragments resolve, including print; remote/semantic completeness unclaimed (MODEL-BOOKS.6)|scripts/check_unit_books.sh"
  "DOSSIER-SCHEMA|every tracked dossier document whose basename (or document family) has a schema validates against it through the one checker — a schema nothing enforces is documentation, not a contract; documents without a same-named schema are skipped and counted BY NAME, never silently; nested matched-GPR grammar, typed witness/baseline and lossless mapping controls; bounded artifact-byte grammar/identity controls (no capture-store sweep or qualification); expectation write keys refuse duplicates after shape validation; fired RED before registration against the pre-fix D-FENCE document recovered from git history (the duplicated-note drift it exists to catch, P3-BREADTH.7)|scripts/check_dossier_schema.sh"
  "PUSH-RECORD|the push-approval ledger is append-only and every entry well-formed — a staged change must keep HEAD's content a PREFIX of the new content (history is never rewritten), and every entry carries who/when/why/range with sequential ids; fired RED against the real corpus before registration (PUSH-DISCIPLINE.3)|scripts/check_push_record.sh"
  "COMMIT-PREFIX|the commit-msg hook pins the SEMULITH- work-unit prefix — a SEMILITH- subject is refused with SEMULITH named, a SEMULITH- subject passes; the probe is behavioural, so a scaffold sync that reverts the neutral hook turns the very next commit RED; fired RED against the real tree before the pin existed (PREFIX-DISCIPLINE.1)|scripts/check_commit_prefix.sh"
  "PROSE-SPACING|no word and number run together in the prose of a book or a unit document - a lost space reads wrong in the surface the director reviews, and nothing else marks it; a real name ending in a number is listed in doctrine/prose_identifiers.txt|scripts/check_prose_spacing.sh"
  "BOOK-INDEX|the book's index is still what the book's own text derives — a hand-edited or stale index is a running total, and a running total is a memory of a measurement, not a measurement; raw-source index scope; unjudgeable reads/writes/launches refuse2, named drift stays1; generator refusals are named; fired RED against the real book before registration (BOOK-APPARATUS.1)|scripts/check_book_index.sh"
  "CITATION-QUOTES|every quoted phrase a tracked source-of-truth document attributes to a pinned section occurs IN that section — a locator that resolves but names the wrong section is refused, naming where the phrase is; judged when the pinned pages are present, a NAMED SKIP otherwise|scripts/check_citation_quotes.sh"
  "FP-VECTORS|the floating-point model layer's unit vectors are still the byte-exact output of the spec-side exact-rational IEEE reference, and that reference still agrees with the host's hardware IEEE on directed ties and seeded cases — an expected value edited by hand is DRIFT|scripts/check_fp_vectors.sh"
  "CONTRACT-FREEZE|an environment contract is versioned, not edited in place — every obligation record belongs to exactly one version of its unit's contract.sexp, of that version, and a frozen version's records still match their sha256 pins; a wrong statement is superseded by a later version, never rewritten|scripts/check_contract_freeze.sh"
  "M-VECTORS|the M extension's instruction vectors (run through the engine) are still the byte-exact output of the spec-side exact-integer reference, and that reference still obeys the chapter's own stated identities (dividend = divisor × quotient + remainder, the remainder's magnitude and sign, Table 1's zero-divisor and overflow rows, the 2·XLEN product split, the word forms' sign extension) — an expected value edited by hand is DRIFT|scripts/check_m_vectors.sh"
  "TASK-HISTORY|finite P4 and qualification captures authenticate originals without Git or extraction; publishing guards preserve bytes/modes in both views and authenticate the qualification source at first publication; failed reads refuse|scripts/check_task_history.sh"
  "ARTIFACT-COHORT|bounded planning/history/journal/provenance checks protect inputs, source identity, retained populations and exclusive output; ordered attempt records preserve unresolved progress; normal/O owned-fixture guard omissions discriminate; no project cleanup|scripts/check_artifact_cleanup.sh"
  "TOOLCHAIN-PIN|the compiler is chosen, not floated — rust-toolchain.toml names one exact Rust release and every workflow step that installs or selects Rust names the same one, so a Rust release can no longer turn hosted CI red with no code change|scripts/check_toolchain_pin.sh"
  "GENERATED-UNTRACKED|no generated artifact is tracked — the index holds no path the repository's own ignore rules ignore, a forced addition included, unless a row of the repair ledger owns it within its count, and that ledger only shrinks across its history|scripts/check_generated_untracked.sh"
  "SPINE-PAGES|the spine's two Markdown checks judge the pages the generation steps write, which their index listing cannot see — LIVE-DOC-CURRENCY and TABLE-ARITY, unmodified, run over a scratch index that lists only the pages (an absent page refused by name); currency must pass, the arity count must be 0|scripts/check_spine_pages.sh"
)

# XTASK.8 (2026-10-26): the checks run through a bounded pool and are REPORTED in registry order, so the
# output is what the serial loop printed — a failing check's complete output, nothing for a green one.
# Each check owns its scratch (mktemp under target/doctrine-selftest, or a path only it uses), and no check
# writes the index, so the order of EXECUTION is free; only the order of REPORTING is kept. The pool is
# `xargs -P` (POSIX), so the hook runs under any bash. DOCTRINE_JOBS=1 runs them one after another;
# DOCTRINE_TIMES=<file> records each check's wall time (id, rc, seconds) for the gate's own census.
# XTASK.27 (2026-12-24): two `cargo run` of one binary race for it (measured 2026-10-27), so the checks whose
# script names cargo used to run one after another in a lane beside the pool. By the last port to Rust that was
# every check, and the pool was empty. Now xtask is built once, here, and a private copy of it stands first on
# the checks' PATH under the name `cargo`: it runs `cargo xtask <check>` itself, and hands any other cargo
# command to the real one, one at a time (xtask/src/gate_cargo.rs). So no check waits for another one's cargo
# unless it needs cargo too, and a check that starts using it needs no list to be kept in step.
# XTASK.8 slice d (2026-10-27, docs/decisions/decision_docs-only-gate-path.md), turned round at XTASK.16 (2026-11-10):
# a check `scripts/doctrine_skip.sh` declares may be answered from its last GREEN run, but only on a commit whose
# every staged path is LEDGER documentation — the short list that file keeps, less any document tracked data names —
# and only while every tracked byte outside the ledger (each blob id `git ls-files -s` lists, as the commit will
# carry it) is identical to that run's. A staged path anywhere else runs the check: a driver under xtask/, the
# engine, a manifest, a hook, a unit book, a document nobody listed. No staged set (a run outside a commit), a
# differing key, or an undeclared check: the check runs. A refusal is never recorded. DOCTRINE_DOCS_ONLY=0 disables
# the path (the control); DOCTRINE_TIMES records a skip as `skipped`.
# Until XTASK.16 each check declared the prefixes it READ and skipped when nothing staged lay inside them. Two
# declarations were incomplete: none named xtask/, where all six drivers live, and PROFILE-CONSISTENCY's named no
# document, though it reads four. The rule and its controls now live in their own files, read here.
# shellcheck source=scripts/doctrine_skip.sh
. "$ROOT/scripts/doctrine_skip.sh" || { echo "PROJECT: cannot read scripts/doctrine_skip.sh" >&2; exit 2; }
GREEN_DIR="$ROOT/target/doctrine-gate/green"; export GREEN_DIR
staged=""
if [ "${DOCTRINE_DOCS_ONLY:-1}" != "0" ]; then staged="$(git diff --cached --name-only --diff-filter=ACMRD 2>/dev/null)"; fi
# The rule is held to its own controls before it may skip anything, as every doctrine is. If they stop
# discriminating, the commit is refused at once and by name: nothing is skipped on a broken rule's word, and
# twenty minutes of checks are not spent before saying so.
if [ -n "$staged" ] && ! skip_probe="$(bash "$ROOT/scripts/probe_doctrine_skip.sh" 2>&1)"; then
  echo "PROJECT/SKIP-RULE: scripts/doctrine_skip.sh fails its own controls, so the commit is refused before any check runs:" >&2
  printf '%s\n' "$skip_probe" | sed 's/^/  /' >&2
  exit 1
fi
# decided once for the commit: whether it is ledger-only, and the key of everything outside the ledger
ledger_only=0; gate_key="-"
if [ -n "$staged" ]; then
  named_documents="$(doctrine_named_documents)"
  if doctrine_only_ledger "$named_documents"; then ledger_only=1; fi
  gate_key="$(doctrine_inputs_key "$named_documents")"; [ -n "$gate_key" ] || gate_key="-"
fi
fails=0
# half the cores: the longest checks fill the rest with pools of their own
cores="$(sysctl -n hw.ncpu 2>/dev/null || nproc 2>/dev/null || echo 8)"
case "$cores" in ''|*[!0-9]*) cores=8;; esac
jobs="${DOCTRINE_JOBS:-$(( (cores + 1) / 2 ))}"
case "$jobs" in ''|*[!0-9]*|0) jobs=4;; esac
mkdir -p "$ROOT/target/tmp" || exit 2
work="$(mktemp -d "$ROOT/target/tmp/doctrines.XXXXXX")" || exit 2
trap 'rm -rf "$work"' EXIT
if ! SEMULITH_GATE_CARGO="$(command -v cargo)"; then
  echo "PROJECT: cargo is not on the PATH, and every check needs it" >&2; exit 2
fi
built="$(cargo build --quiet --offline --package xtask --message-format=json 2>"$work/build.err" | sed -n 's/.*"executable":"\([^"]*\)".*/\1/p')"
if [ ! -x "$built" ] || ! mkdir "$work/front" || ! cp "$built" "$work/front/cargo"; then
  echo "PROJECT: xtask, which runs every check, does not build:" >&2; cat "$work/build.err" >&2; exit 1
fi
SEMULITH_GATE_CARGO_LOCK="$work/cargo.lock"; export SEMULITH_GATE_CARGO SEMULITH_GATE_CARGO_LOCK
unset SEMULITH_GATE_CARGO_HELD
n=0
: > "$work/queue"
for entry in "${PROJECT_DOCTRINES[@]}"; do
  id="${entry%%|*}"; rest="${entry#*|}"; proves="${rest%%|*}"; path="${rest##*|}"
  if [ ! -x "$path" ]; then
    # reported at its registry position, as the serial loop reported it: recorded now, printed in order
    echo "PROJECT/$id: missing or not executable: $path ($proves)" > "$work/$n.out"; echo 127 > "$work/$n.rc"
  else
    key="-"; skip=0
    if [ -n "$staged" ] && doctrine_skips "$id"; then
      key="$gate_key"
      if [ "$key" != "-" ] && [ "$ledger_only" = 1 ] && [ -f "$GREEN_DIR/$id" ] && [ "$(cat "$GREEN_DIR/$id")" = "$key" ]; then skip=1; fi
    fi
    if [ "$skip" = 1 ]; then
      : > "$work/$n.out"; echo 0 > "$work/$n.rc"
      [ -n "${DOCTRINE_TIMES:-}" ] && printf '%s\tskipped\t0\n' "$id" >> "$DOCTRINE_TIMES"
    else
      printf '%s\t%s\t%s\t%s\n' "$n" "$id" "$path" "$key" >> "$work/queue"
    fi
  fi
  n=$((n+1))
done
# one worker per queued check: its output and exit status to files named by its queue index
run_doctrine() { # work index id path key
  local s; s=$(date +%s)
  PATH="$1/front:$PATH" "$4" > "$1/$2.out" 2>&1; local rc=$?
  printf '%s\n' "$rc" > "$1/$2.rc"
  [ -n "${DOCTRINE_TIMES:-}" ] && printf '%s\t%s\t%s\n' "$3" "$rc" "$(( $(date +%s) - s ))" >> "$DOCTRINE_TIMES"
  # a GREEN run of a check that may skip records the key it ran against — never a refusal
  if [ "$rc" -eq 0 ] && [ "${5:--}" != "-" ]; then mkdir -p "$GREEN_DIR" && printf '%s\n' "$5" > "$GREEN_DIR/$3"; fi
  return 0
}
export -f run_doctrine; export DOCTRINE_TIMES
if [ -s "$work/queue" ]; then
  tr '\t' '\n' < "$work/queue" | xargs -P "$jobs" -L 4 bash -c 'run_doctrine "$0" "$1" "$2" "$3" "$4"' "$work"
fi
i=0
while [ "$i" -lt "$n" ]; do
  if [ ! -f "$work/$i.rc" ]; then
    id="$(awk -F'\t' -v k="$i" '$1==k{print $2}' "$work/queue")"
    echo "PROJECT/$id: the check did not report (its worker left no exit status)" >&2
    fails=$((fails+1))
  elif [ "$(cat "$work/$i.rc")" != "0" ]; then
    cat "$work/$i.out" >&2
    fails=$((fails+1))
  fi
  i=$((i+1))
done

[ "$fails" -eq 0 ] || exit 1
exit 0

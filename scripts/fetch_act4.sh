#!/usr/bin/env bash
# fetch_act4.sh — acquire the pinned ACT4 generated suite (P2-SCALAR.5 strand 2), and keep the clone within
# the bounds of docs/decisions/decision_dependency-clones-are-project-data.md (P4-SYSTEM.22 slice a).
#
# A blobless sparse clone of github.com/riscv/riscv-arch-test at the pinned commit
# e2216915d9a17acc142610831d88de8b65683866 (branch act4). It lives at target/refs/riscv-arch-test/:
# untracked, on the repository volume (data-locality policy), the same standing as the reference binaries.
# The docs/test-plan half of the suite is a separate acquisition: the catalogued material
# RISCV-ARCH-TEST-ACT4 (materials/catalog.sexp, .materials/).
#
# The clone holds exactly tests/env (the macro headers), config (the example DUT configs) and the suites
# CENSUS declares: those a campaign runs, the four Misalign suites a row excludes by their headers, and the
# privileged suites P4-SYSTEM.22 measures. Each suite is counted at the pin; the census is the verification.
#
# The decision's four bounds, as this script keeps them:
#   1. It writes to the clone only to fetch objects, set its sparse paths and guard its push configuration.
#   2. It works only at the pin, and refuses a clone at any other HEAD.
#   3. It never pushes, and nothing else can push from the clone: the push URL, and the pushInsteadOf of
#      every network URL prefix, name a transport git has no helper for. Each run proves a dry-run push to
#      origin, and to every prefix, refused for that reason, offline.
#   4. The clone stays under target/. Delete it at will: this script rebuilds it from the pin.
#
# Needs the network, so it is deliberately NOT a commit gate: the same reasoning as
# scripts/fetch_references.sh. A clone at the WRONG commit is refused, never silently re-pinned.
#
# usage: scripts/fetch_act4.sh              acquire or extend the clone, guard it, verify it
#        scripts/fetch_act4.sh --self-test  the RED/GREEN controls of the guard, the sparse check and the
#                                           census, offline, on scratch repositories under target/tmp
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"; cd "$ROOT"
PIN=e2216915d9a17acc142610831d88de8b65683866
DIR="$ROOT/target/refs/riscv-arch-test"
URL=https://github.com/riscv/riscv-arch-test

# A transport git has no helper for: a push through it fails before any connection is attempted, with this
# refusal (measured with git 2.54, P4-SYSTEM.22 slice a). Fetching is untouched.
NO_PUSH_BASE=no-push://
NO_PUSH="${NO_PUSH_BASE}fetch-act4-disables-push"
NO_PUSH_REFUSAL="remote helper 'no-push' aborted session"
# The URL prefixes of every network transport. A push to any URL starting with one is rewritten to the
# no-push transport, so a push naming the upstream explicitly is refused too: a push URL covers only origin.
NETWORK_PREFIXES=(https:// http:// ssh:// git:// git@)

# path:files at the pin. A tests/rv64i suite names its files <Suite>-<mnemonic>-<nn>.S, a tests/priv suite
# <Suite>_<test>-<nn>.S.
CENSUS=(
  tests/rv64i/I:51 tests/rv64i/M:13 tests/rv64i/Zmmul:5 tests/rv64i/Zaamo:18 tests/rv64i/Zalrsc:4 tests/rv64i/Zca:32
  tests/rv64i/F:84 tests/rv64i/D:116
  tests/rv64i/Zcd:4 tests/rv64i/Zicsr:6 tests/rv64i/Zicntr:2 tests/rv64i/Zifencei:1
  tests/rv64i/Misalign:8 tests/rv64i/MisalignD:2 tests/rv64i/MisalignF:2 tests/rv64i/MisalignZca:8
  tests/priv/ExceptionsSv:4 tests/priv/ExceptionsSvSm:8 tests/priv/ExceptionsSvZaamo:4
  tests/priv/ExceptionsSvZaamoSm:6 tests/priv/ExceptionsSvZalrsc:4 tests/priv/ExceptionsSvZalrscSm:6
  tests/priv/Sv:109 tests/priv/SvSm:27 tests/priv/Svade:8 tests/priv/Svbare:2 tests/priv/SvbareSm:1
)

refuse() { echo "fetch_act4: $1" >&2; exit 2; }

# The sparse paths the clone must hold, one per line.
declared_paths() {
  printf '%s\n' tests/env config
  local entry
  for entry in "${CENSUS[@]}"; do printf '%s\n' "${entry%%:*}"; done
}

# guard_push CLONE: set the push URL, and the pushInsteadOf of every network prefix, to the no-push transport.
# Idempotent: the prefixes are replaced, never appended twice.
guard_push() {
  local clone=$1 key="url.${NO_PUSH_BASE}.pushInsteadOf" prefix
  git -C "$clone" remote set-url --push origin "$NO_PUSH"
  if git -C "$clone" config --get-all "$key" >/dev/null; then
    git -C "$clone" config --unset-all "$key"
  fi
  for prefix in "${NETWORK_PREFIXES[@]}"; do
    git -C "$clone" config --add "$key" "$prefix"
  done
}

# push_refused CLONE: succeed only when the push URL is the guard's and a dry-run push to origin, and to a URL
# under every network prefix, is refused for the guard's reason. Offline even when the guard is missing: each
# target is local (port 9 on localhost refuses), ssh is replaced by `false`, and nothing prompts. A dry run
# sends no object even when a push is accepted. On failure, prints the reason on stdout.
push_refused() {
  local clone=$1 url target out prefix
  url=$(git -C "$clone" remote get-url --push origin)
  [ "$url" = "$NO_PUSH" ] || { echo "the push URL is $url, not $NO_PUSH"; return 1; }
  for prefix in origin "${NETWORK_PREFIXES[@]}"; do
    case $prefix in
      origin) target=origin ;;
      git@) target="git@localhost:fetch-act4-control.git" ;;
      *) target="${prefix}localhost:9/fetch-act4-control.git" ;;
    esac
    if out=$(GIT_SSH_COMMAND=false GIT_TERMINAL_PROMPT=0 GIT_ASKPASS=false \
             git -C "$clone" push --dry-run "$target" HEAD:refs/heads/fetch-act4-control 2>&1); then
      echo "a dry-run push to $target was accepted"
      return 1
    fi
    case $out in
      *"$NO_PUSH_REFUSAL"*) ;;
      *) echo "a dry-run push to $target failed, but not for the guard's reason: ${out##*$'\n'}"; return 1 ;;
    esac
  done
}

# check_sparse CLONE PATH...: succeed only when the clone's sparse paths are exactly PATH...; name every
# difference on stderr.
check_sparse() {
  local clone=$1 want held
  shift
  want=$(printf '%s\n' "$@" | sort)
  held=$(git -C "$clone" sparse-checkout list | sort)
  [ "$want" = "$held" ] && return 0
  comm -13 <(echo "$want") <(echo "$held") | sed 's/^/fetch_act4: held, not declared: /' >&2
  comm -23 <(echo "$want") <(echo "$held") | sed 's/^/fetch_act4: declared, not held: /' >&2
  return 1
}

# check_census CLONE PATH:FILES...: succeed only when each path holds exactly FILES test files named by its
# directory's rule, and no other .S file; name every mismatch on stderr.
check_census() {
  local clone=$1 entry path want suite sep named all bad=0
  shift
  for entry in "$@"; do
    path=${entry%%:*} want=${entry##*:} suite=${path##*/}
    case $path in tests/priv/*) sep=_ ;; *) sep=- ;; esac
    if [ ! -d "$clone/$path" ]; then
      echo "fetch_act4: $path is not in the clone" >&2
      bad=1
      continue
    fi
    named=$(find "$clone/$path" -maxdepth 1 -name "$suite$sep*.S" | wc -l | tr -d ' ')
    all=$(find "$clone/$path" -maxdepth 1 -name '*.S' | wc -l | tr -d ' ')
    if [ "$named" != "$want" ] || [ "$all" != "$want" ]; then
      echo "fetch_act4: expected $want $path test files, counted $named named $suite$sep*.S of $all .S files" >&2
      bad=1
    fi
  done
  return $bad
}

SCRATCH=""  # the self-test's scratch directory: global, because the EXIT trap runs after self_test returns

self_test() {
  local scratch pass=0 fail=0 why
  mkdir -p "$ROOT/target/tmp"
  SCRATCH=$(mktemp -d "$ROOT/target/tmp/fetch-act4-selftest.XXXXXX")
  case $SCRATCH in "$ROOT"/target/tmp/fetch-act4-selftest.?*) ;; *) refuse "unexpected scratch path '$SCRATCH'" ;; esac
  trap 'rm -rf "$SCRATCH"' EXIT
  scratch=$SCRATCH
  local bare="$scratch/upstream.git" clone="$scratch/clone"
  arm() {  # arm NAME OK DETAIL WANT: OK is 0 for a pass; WANT must appear in DETAIL
    if [ "$2" = 0 ] && [[ $3 == *"$4"* ]]; then
      pass=$((pass + 1))
    else
      fail=$((fail + 1))
      echo "fetch_act4 self-test MISS: $1 (detail: $3)" >&2
    fi
  }

  # A scratch upstream that accepts pushes, and a clone of it with three directories to sparsely check out.
  git init -q --bare "$bare"
  git init -q "$clone"
  [ "$(git -C "$clone" rev-parse --show-toplevel)" = "$clone" ] || refuse "the scratch clone is not its own repository"
  mkdir -p "$clone/a" "$clone/b" "$clone/c"
  touch "$clone/a/x" "$clone/b/y" "$clone/c/z"
  git -C "$clone" add a b c
  git -C "$clone" -c user.name=self-test -c user.email=self-test@invalid commit -q -m fixture
  git -C "$clone" remote add origin "$bare"

  why=$(push_refused "$clone") && arm "RED   an unguarded clone pushes" 1 "$why" "" \
    || arm "RED   an unguarded clone pushes" 0 "$why" "is $bare, not $NO_PUSH"
  git -C "$clone" remote set-url --push origin "$NO_PUSH"
  why=$(push_refused "$clone") && arm "RED   a push URL alone leaves an explicit URL open" 1 "$why" "" \
    || arm "RED   a push URL alone leaves an explicit URL open" 0 "$why" "push to https://localhost:9"
  git -C "$clone" config "url.${bare}.pushInsteadOf" "https://localhost:9/fetch-act4-control.git"
  why=$(push_refused "$clone") && arm "RED   a push some URL can reach is accepted" 1 "$why" "" \
    || arm "RED   a push some URL can reach is accepted" 0 "$why" "push to https://localhost:9/fetch-act4-control.git was accepted"
  git -C "$clone" config --unset "url.${bare}.pushInsteadOf"
  guard_push "$clone"
  why=$(push_refused "$clone") && arm "GREEN the guard refuses every push, for its reason" 0 "ok" "ok" \
    || arm "GREEN the guard refuses every push, for its reason" 1 "$why" ""
  guard_push "$clone"
  why=$( (git -C "$clone" config --get-all "url.${NO_PUSH_BASE}.pushInsteadOf" || true) | wc -l | tr -d ' ')
  arm "GREEN the guard is idempotent" "$([ "$why" = "${#NETWORK_PREFIXES[@]}" ] && echo 0 || echo 1)" \
    "$why prefixes" "${#NETWORK_PREFIXES[@]} prefixes"
  git -C "$clone" push -q origin HEAD:refs/heads/fetch-act4-control >/dev/null 2>&1 && why=accepted || why=refused
  why="$why, upstream refs: $(git -C "$bare" for-each-ref | wc -l | tr -d ' ')"
  arm "GREEN a real push after the guard leaves the upstream untouched" 0 "$why" "refused, upstream refs: 0"
  git -C "$clone" remote set-url --push origin "${NO_PUSH_BASE}something-else"
  why=$(push_refused "$clone") && arm "RED   another unresolvable push URL is not the guard" 1 "$why" "" \
    || arm "RED   another unresolvable push URL is not the guard" 0 "$why" "not $NO_PUSH"
  guard_push "$clone"

  git -C "$clone" sparse-checkout set a b
  why=$(check_sparse "$clone" a b 2>&1) && arm "GREEN the declared sparse paths" 0 "ok" "ok" \
    || arm "GREEN the declared sparse paths" 1 "$why" ""
  git -C "$clone" sparse-checkout add c
  why=$(check_sparse "$clone" a b 2>&1) && arm "RED   a path held and not declared" 1 "$why" "" \
    || arm "RED   a path held and not declared" 0 "$why" "held, not declared: c"
  why=$(check_sparse "$clone" a b c d 2>&1) && arm "RED   a path declared and not held" 1 "$why" "" \
    || arm "RED   a path declared and not held" 0 "$why" "declared, not held: d"

  local fake="$scratch/fake"
  mkdir -p "$fake/tests/rv64i/Zx" "$fake/tests/priv/Px"
  touch "$fake/tests/rv64i/Zx/Zx-add-00.S" "$fake/tests/rv64i/Zx/Zx-sub-00.S" "$fake/tests/priv/Px/Px_sv39_a-00.S"
  why=$(check_census "$fake" tests/rv64i/Zx:2 tests/priv/Px:1 2>&1) && arm "GREEN both naming rules counted" 0 "ok" "ok" \
    || arm "GREEN both naming rules counted" 1 "$why" ""
  why=$(check_census "$fake" tests/rv64i/Zx:3 tests/priv/Px:1 2>&1) && arm "RED   a count off by one" 1 "$why" "" \
    || arm "RED   a count off by one" 0 "$why" "expected 3 tests/rv64i/Zx test files, counted 2"
  touch "$fake/tests/priv/Px/Px-other-00.S"
  why=$(check_census "$fake" tests/priv/Px:1 2>&1) && arm "RED   a privileged file outside its naming rule" 1 "$why" "" \
    || arm "RED   a privileged file outside its naming rule" 0 "$why" "counted 1 named Px_*.S of 2 .S files"
  why=$(check_census "$fake" tests/rv64i/Zy:1 2>&1) && arm "RED   a declared path the clone lacks" 1 "$why" "" \
    || arm "RED   a declared path the clone lacks" 0 "$why" "tests/rv64i/Zy is not in the clone"

  echo "fetch_act4 --self-test: $pass pass / $fail fail"
  [ "$fail" = 0 ]
}

# missing_tests CLONE COMMIT: the blob ids of every test file under tests/rv64i and tests/priv at COMMIT that the clone does
# not hold, one per line. Lazy fetching is off, so asking fetches nothing.
missing_tests() {
  git -C "$1" ls-tree -r "$2" -- tests/rv64i tests/priv | awk '$4 ~ /\.S$/ { print $3 }' | sort -u |
    GIT_NO_LAZY_FETCH=1 git -C "$1" cat-file --batch-check='%(objectname) %(objecttype)' | awk '$2 == "missing" { print $1 }'
}

# fetch_tests CLONE COMMIT: hold every one of those objects, in one request. They stay in the object store: the sparse paths
# do not change. scripts/probe_act4_applicability.py reads their headers for the inventory of every suite at the pin
# (materials/act4-suites.sexp, P4-SYSTEM.22 slice g).
fetch_tests() {
  local clone=$1 commit=$2 missing
  missing=$(missing_tests "$clone" "$commit")
  if [ -n "$missing" ]; then
    printf '%s\n' "$missing" | git -C "$clone" -c fetch.negotiationAlgorithm=noop fetch -q origin --no-tags \
      --no-write-fetch-head --recurse-submodules=no --filter=blob:none --stdin || return 1
  fi
  missing=$(missing_tests "$clone" "$commit")
  [ -z "$missing" ] || { echo "$(printf '%s\n' "$missing" | wc -l | tr -d ' ') test files at $commit are still not held" >&2; return 1; }
}

main() {
  local fresh=0 head reason
  if [ -d "$DIR/.git" ]; then
    [ "$(git -C "$DIR" rev-parse --show-toplevel)" = "$DIR" ] || refuse "$DIR is not a repository of its own"
    head=$(git -C "$DIR" rev-parse HEAD)
    [ "$head" = "$PIN" ] || refuse "$DIR is at $head, not the pinned $PIN — remove the directory and re-run (the pin moves by reviewed decision, never by a script)"
    echo "fetch_act4: already at the pinned $PIN"
  else
    git clone --filter=blob:none --no-checkout "$URL" "$DIR"
    fresh=1
  fi
  guard_push "$DIR"
  # `set` makes the clone hold exactly the declared paths: it fetches what a new path needs and drops a path
  # no longer declared. The paths hold no whitespace, so word splitting is safe here.
  # shellcheck disable=SC2046
  git -C "$DIR" sparse-checkout set $(declared_paths)
  [ "$fresh" = 0 ] || git -C "$DIR" checkout -q "$PIN"

  head=$(git -C "$DIR" rev-parse HEAD)
  [ "$head" = "$PIN" ] || refuse "$DIR is at $head after the fetch, not the pinned $PIN"
  # shellcheck disable=SC2046
  check_sparse "$DIR" $(declared_paths) || refuse "the clone's sparse paths are not the declared ones"
  check_census "$DIR" "${CENSUS[@]}" || refuse "the census does not match the pin"
  fetch_tests "$DIR" "$PIN" || refuse "the clone does not hold every test file at the pin"
  reason=$(push_refused "$DIR") || refuse "the clone can push: $reason"

  local sigupd rv64i=0 priv=0 entry
  sigupd=$(grep -h -c "RVTEST_SIGUPD(" "$DIR"/tests/rv64i/I/I-*.S | paste -sd+ - | bc)
  for entry in "${CENSUS[@]}"; do
    case $entry in tests/priv/*) priv=$((priv + ${entry##*:})) ;; *) rv64i=$((rv64i + ${entry##*:})) ;; esac
  done
  echo "fetch_act4: ok — 51 RV64I test files, $sigupd RVTEST_SIGUPD invocations"
  echo "fetch_act4: ok — ${#CENSUS[@]} suites at the pin, each counted: $rv64i tests/rv64i files, $priv tests/priv files"
  echo "fetch_act4: ok — every test file under tests/rv64i and tests/priv at the pin is held as an object"
  echo "fetch_act4: ok — a dry-run push to origin and to ${#NETWORK_PREFIXES[@]} network prefixes is refused ($NO_PUSH)"
}

case "${1:-}" in
  --self-test) self_test ;;
  "") main ;;
  *) echo "usage: scripts/fetch_act4.sh [--self-test]" >&2; exit 2 ;;
esac

#!/usr/bin/env python3
"""Check a semantics fragment: every form known, every instruction covered, every rule cited.

⛔ THE LANGUAGE IS DELIBERATELY TINY, and the checker REFUSES anything outside it. A semantics
notation that quietly accepts an unknown operator produces a definition whose meaning nobody can
state — which is worse than no definition, because it looks like one. Every form was added
because an RV64I instruction needed it; none was added in anticipation.

⭐ THE LANGUAGE IS DATA, NOT CODE. The form table — every operator and its arity — lives
as `(operator …)` declarations in `schema/semantics.sexp` (SOT-FORMAT.2) and is loaded below
through the schema kernel; adding a semantic form is a schema edit, zero lines of Python. This
file owns what the schema cannot state: whether a bare symbol is an operand the instruction
actually has (the encoding provides the operands — a cross-file fact), whether every declared
instruction is covered, and whether every rule cites the specification locator it was derived
from.

⚠️ WHAT THIS CHECKS AND WHAT IT DOES NOT. It checks that the semantics are *well-formed, complete
and cited*: every declared instruction has an effect, every form is known, every operand it names
is one the encoding actually provides, and every rule carries the specification locator it was
derived from. It does **not** check that the semantics are *correct* — that is what a differential
experiment against a reference model is for, and why `P0-PROFILE.6` exists. A green result here
means the definition says something checkable, not that what it says is true.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import sexp as _sexp                        # noqa: E402
import check_sexp_schema as _schema         # noqa: E402

REPO = Path(__file__).resolve().parent.parent
LANGUAGE = REPO / "schema" / "semantics.sexp"

# The operator table, loaded from schema/semantics.sexp by load_language(): head -> arity,
# where `None` means variadic (at least one argument), exactly the mapping this walk implements.
FORMS: dict[str, int | None] = {}

# Operand names an instruction may reference come from its encoding, plus these implicit ones.
IMPLICIT = {"pc", "xlen"}


def load_language() -> None:
    """The semantic language, AS DATA: `(operator …)` declarations in schema/semantics.sexp.

    A variadic operator with a minimum other than 1 has no faithful mapping here (this walk
    states "at least one") — refused loudly rather than silently approximated.
    """
    try:
        _, operators = _schema.load_schema(LANGUAGE)
    except (_schema.SchemaError, _sexp.SexpError) as exc:
        raise SemError(f"the semantic language itself does not read: {exc}")
    forms: dict[str, int | None] = {}
    for name, op in operators.items():
        if op.fixed is not None:
            forms[name] = op.fixed
        elif op.min == 1:
            forms[name] = None
        else:
            raise SemError(f"({name} …) is variadic with min {op.min}, which this checker "
                           f"cannot state — the language admits only fixed arities or "
                           f"\"at least one\"")
    FORMS.clear()
    FORMS.update(forms)


class SemError(Exception):
    """A refusal."""


def check_expr(form, where: str, allowed: set[str] | None) -> None:
    if isinstance(form, int):
        return
    if isinstance(form, str):
        # `allowed is None` is the compose mode: operand scoping is a cross-file fact (the
        # encoding provides the operands), and compose mode has no encoding — arity still bites
        if allowed is not None and form not in allowed and form not in IMPLICIT:
            raise SemError(f"{where}: {form!r} is not an operand this instruction has "
                           f"(it provides {sorted(allowed)}) nor an implicit value")
        return
    if not isinstance(form, list) or not form:
        raise SemError(f"{where}: empty form")
    op = str(form[0])
    if op not in FORMS:
        raise SemError(f"{where}: unknown form {op!r}. The language is deliberately small and this "
                       f"checker refuses what it cannot state the meaning of — declare the form "
                       f"with its arity in schema/semantics.sexp, or express the rule with the "
                       f"forms that exist")
    arity = FORMS[op]
    args = form[1:]
    if arity is None:
        if not args:
            raise SemError(f"{where}: ({op} …) needs at least one argument")
    elif len(args) != arity:
        raise SemError(f"{where}: ({op} …) takes {arity} argument(s), got {len(args)}")
    for a in args:
        check_expr(a, where, allowed)


# The floating-point block (P4-SYSTEM.7 slice c3): the operators whose FIRST argument is a
# format literal, and the two conversions whose first three are (format, integer width,
# signedness) literals. The schema states their arities; these are the facts it cannot.
FP_FORMAT_FIRST = {"fbox", "funbox", "fadd", "fsub", "fmul", "fdiv", "fsqrt", "fmadd",
                   "fmin", "fmax", "feq", "flt", "fle", "fclass"}
FP_CONVERSIONS = {"f2i", "i2f"}
# P4-SYSTEM.7 slice (d2): the format conversion — TWO format literals (target, source),
# distinct: a conversion to its own format is no conversion.
FP_FORMAT_PAIR = {"f2f"}
FP_WIDTHS = {32, 64}


def check_fp(effect, where: str, operands: set[str]) -> None:
    """The floating-point block's per-rule rules — what the schema's arities cannot state.

    - An encoding that carries `rm` RESOLVES it: the rule contains `(rounding (field rm))`.
      A reserved static rounding mode is illegal even where the operation cannot round
      ("implementations must treat the rm field as usual", RVI-F §20.1.2); a rule that never
      resolves its rm would execute a reserved encoding silently.
    - `(rounding X)` takes the instruction's own `(field rm)` — never a computed value.
    - A format is a literal 32 or 64; f2i/i2f's integer width a literal 32 or 64 and their
      signedness a literal 0 or 1 — the lowering states them as data, never evaluates them.
      f2f's target and source formats are both literals, and distinct.
    - One operand, one register file: a field read as `(reg x)` AND as `(freg x)` names two
      different registers, and no assembler could spell it.
    """
    reg_ops: set[str] = set()
    freg_ops: set[str] = set()
    resolved = False

    def lit_in(arg, allowed: set[int], what: str, op: str) -> None:
        if not (isinstance(arg, int) and arg in allowed):
            raise SemError(f"{where}: ({op} …) takes its {what} as a literal "
                           f"{' or '.join(str(a) for a in sorted(allowed))}, got {arg!r} — "
                           f"the lowering states it as data")

    def walk(f) -> None:
        nonlocal resolved
        if not isinstance(f, list) or not f:
            return
        op, args = str(f[0]), f[1:]
        if op == "reg" and args:
            reg_ops.add(str(args[0]))
        elif op == "freg" and args:
            freg_ops.add(str(args[0]))
        elif op == "rounding":
            a = args[0] if args else None
            if not (isinstance(a, list) and [str(x) for x in a] == ["field", "rm"]):
                raise SemError(f"{where}: (rounding …) resolves the instruction's own "
                               f"(field rm), got {a!r} — a rounding mode is the encoding's "
                               f"field or frm through DYN, never a computed value")
            resolved = True
        elif op in FP_FORMAT_FIRST and args:
            lit_in(args[0], FP_WIDTHS, "format", op)
        elif op in FP_FORMAT_PAIR and len(args) >= 2:
            lit_in(args[0], FP_WIDTHS, "target format", op)
            lit_in(args[1], FP_WIDTHS, "source format", op)
            if args[0] == args[1]:
                raise SemError(f"{where}: ({op} {args[0]} {args[1]} …) converts a format to "
                               f"itself — no conversion; read the value instead")
        elif op in FP_CONVERSIONS and len(args) >= 3:
            lit_in(args[0], FP_WIDTHS, "format", op)
            lit_in(args[1], FP_WIDTHS, "integer width", op)
            lit_in(args[2], {0, 1}, "signedness", op)
        for a in args:
            walk(a)

    walk(effect)
    if "rm" in operands and not resolved:
        raise SemError(f"{where}: the encoding carries rm, but the rule never resolves it "
                       f"through (rounding (field rm)) — a reserved static rounding mode must "
                       f"raise illegal-instruction even where the operation cannot round "
                       f"(RVI-F §20.1.2)")
    both = sorted(reg_ops & freg_ops)
    if both:
        raise SemError(f"{where}: operand(s) {', '.join(both)} read as BOTH (reg …) and "
                       f"(freg …) — one field names one register; no assembler could spell it")


def _schema_validate_sem_file(path: Path) -> None:
    """Refuse, by name, a sem file the schema layer refuses — before the refinement rule runs.

    `MODEL-COMPOSE.6`: before this, a sem file was checked against the language only when
    someone ran the per-fragment mode by hand; the corpus is schema-validated here, in the mode
    the gate calls.
    """
    try:
        constructs, operators = _schema.load_schema(LANGUAGE)
        errors = _schema.validate_file(path, constructs, operators)
    except (_schema.SchemaError, _sexp.SexpError) as exc:
        raise SemError(f"the semantics schema itself does not read: {exc}")
    if errors:
        raise SemError(f"refused by schema/semantics.sexp — " + "; ".join(errors))


def compose(paths: list[Path]) -> int:
    """MODEL-COMPOSE.6 — decide the refinement rule over sem files in COMPOSITION ORDER.

    A name defined in file j that an earlier file already defines is an override, legal iff
    file j declares `(refines "name")`. Both lies are refused too: a refinement declaration
    naming nothing the file defines (REFINES WITHOUT OVERRIDE), and one naming nothing any
    earlier file defines (REFINES NOTHING). A silent override is the defect this rule exists
    to refuse: an extension that changes a base behaviour — CSRs changing trap handling, C
    changing IALIGN — must say so, or the composition is not sound even when every fragment
    is well-formed alone.
    """
    try:
        load_language()
    except SemError as exc:
        print(f"REFUSED: {exc}", file=sys.stderr)
        return 2
    files: list[tuple[Path, list[str], set[str]]] = []
    errors: list[str] = []
    base_reads: dict[str, set[str]] = {}            # a later refinement replaces the base's
    expansions: dict[str, tuple[str, str, set[str]]] = {}
    for p in paths:
        try:
            load_ok = True
            _schema_validate_sem_file(p)
            root = _sexp.read_file(p)[0]
            if _sexp.head(root, str(p)) != "semantics":
                raise SemError(f"expected a (semantics …) document, got "
                               f"({_sexp.head(root, str(p))} …)")
        except SemError as exc:
            # a file the layer refuses is a REJECTION of the corpus (rc=1), not a refusal to
            # judge (rc=2) — only a broken language earns rc=2
            errors.append(f"{p.name}: {exc}")
            continue
        except _sexp.SexpError as exc:
            errors.append(f"{p.name}: does not parse — {exc}")
            continue
        defined: list[str] = []
        for s in _sexp.children(root, "sem"):
            name = str(_sexp.field(s, "insn", str(p)))
            where = f"{p.name} [{name}]"
            if name in defined:
                errors.append(f"{where}: defined twice")
            defined.append(name)
            for e in _sexp.children(s, "effect"):
                try:
                    for sub in e[1:]:
                        check_expr(sub, where, None)
                        check_division(sub, where)
                except SemError as exc:
                    errors.append(str(exc))
        for s in _sexp.children(root, "sem"):
            effs = _sexp.children(s, "effect")
            if effs:
                sname = str(_sexp.field(s, "insn", str(p)))
                base_reads[sname] = operands_read(effs[0][1])
                expansions.pop(sname, None)
        for x in _sexp.children(root, "expand"):
            xname = str(_sexp.field(x, "insn", str(p)))
            where = f"{p.name} [{xname}]"
            if xname in defined:
                errors.append(f"{where}: defined twice")
            defined.append(xname)
            try:
                _, base, bound = check_expand(x, where, None)
                base_reads.pop(xname, None)
                expansions.pop(xname, None)
                if base is not None:
                    expansions[xname] = (where, base, bound)
            except SemError as exc:
                errors.append(str(exc))
        refined = {str(_sexp.field(r, "insn", str(p))) for r in _sexp.children(root, "refines")}
        files.append((p, defined, refined))

    seen: dict[str, Path] = {}
    for p, defined, refined in files:
        names = set(defined)
        for r in sorted(refined - names):
            errors.append(f"{p.name}: declares (refines \"{r}\") but defines no semantics for "
                          f"'{r}' — a declaration with no override is a lie about what this file does")
        for r in sorted(refined & names):
            if r not in seen:
                errors.append(f"{p.name}: declares (refines \"{r}\") but no earlier fragment in "
                              f"this composition defines '{r}' — refining nothing")
        for name in defined:
            if name in seen and name not in refined:
                errors.append(f"{p.name} [{name}]: SILENT REDEFINITION — '{name}' is already "
                              f"defined in {seen[name].name}, and this file declares no "
                              f"(refines (insn \"{name}\")). An extension that changes a base behaviour "
                              f"must declare the refinement point (MODEL-COMPOSE.6)")
        for name in defined:
            seen[name] = p

    # an expansion's base must be defined in the composition, and it must bind EXACTLY the
    # operands the base rule reads — an unbound one would read a field the compressed word does
    # not have, an extra one binds nothing (P4-SYSTEM.12 slice b)
    for where, base, bound in expansions.values():
        if base not in base_reads:
            errors.append(f"{where}: expands into {base!r}, which no fragment of this composition defines")
            continue
        missing, extra = sorted(base_reads[base] - bound), sorted(bound - base_reads[base])
        if missing or extra:
            errors.append(f"{where}: binds {sorted(bound)}, but {base}'s rule reads "
                          f"{sorted(base_reads[base])}" + (f" — unbound: {missing}" if missing else "")
                          + (f" — binds nothing: {extra}" if extra else ""))
    for e in errors:
        print(f"  {e}")
    if errors:
        print("\n  REJECTED — the semantics do not compose.")
        return 1
    for p, _, refined in files:
        if refined:
            print(f"  {p.name} declares refinement point(s): {', '.join(sorted(refined))}")
    print("\n  the semantics compose — every override is declared.")
    return 0


# P4-SYSTEM.11 slice (a): the division operators' DOMAIN. A zero divisor is outside it — the
# language states arithmetic, and what division by zero YIELDS is an ISA's choice (RISC-V a value,
# other ISAs a trap) — so a division may appear only where its divisor is known nonzero: the
# else-branch of an (if (eq D (lit 0)) … …), or the then-branch of an (if (ne D (lit 0)) … …),
# with D the division's OWN divisor, structurally. A guard on another expression guards nothing.
DIVISIONS = {"div", "divu", "rem", "remu"}


def _canon(f):
    if isinstance(f, list):
        return tuple(_canon(x) for x in f)
    return f if isinstance(f, int) else str(f)


def check_division(effect, where: str) -> None:
    """Refuse a division no zero-divisor guard covers (the language's domain rule)."""
    def zero_test(cond):
        if isinstance(cond, list) and len(cond) == 3 and str(cond[0]) in ("eq", "ne"):
            for d, z in ((cond[1], cond[2]), (cond[2], cond[1])):
                if isinstance(z, list) and len(z) == 2 and str(z[0]) == "lit" and z[1] == 0:
                    # the branch where D is nonzero: else (2) under eq, then (1) under ne
                    return _canon(d), (2 if str(cond[0]) == "eq" else 1)
        return None

    def walk(f, guarded: frozenset) -> None:
        if not isinstance(f, list) or not f:
            return
        op, args = str(f[0]), f[1:]
        if op in DIVISIONS and len(args) == 2 and _canon(args[1]) not in guarded:
            raise SemError(f"{where}: ({op} … {_show(args[1])}) is reached where its divisor may be "
                           f"zero — a zero divisor is outside the operator's domain; state what the "
                           f"ISA makes it yield with (if (eq {_show(args[1])} (lit 0)) <that> ({op} …))")
        if op == "if" and len(args) == 3:
            walk(args[0], guarded)
            z = zero_test(args[0])
            for i in (1, 2):
                walk(args[i], guarded | {z[0]} if z and z[1] == i else guarded)
            return
        for a in args:
            walk(a, guarded)

    walk(effect, frozenset())


def _show(f) -> str:
    if isinstance(f, list):
        return "(" + " ".join(_show(x) for x in f) + ")"
    return str(f)


def operands_read(effect) -> set[str]:
    """The operand names a rule reads — every (reg X), (freg X), (imm X), (field X), (written X) with X a
    name. An expansion must bind exactly these (P4-SYSTEM.12 slice b)."""
    out: set[str] = set()
    def walk(f):
        if not isinstance(f, list) or not f:
            return
        op, args = str(f[0]), f[1:]
        if op in ("reg", "freg", "imm", "field", "written") and len(args) == 1 and isinstance(args[0], str):
            out.add(str(args[0]))
        for a in args:
            walk(a)
    walk(effect)
    return out


_QUOTED = re.compile(r"(?:^|(?<=[\s(\[—:;,]))'((?:[^']|'(?=[A-Za-z]))+?)'(?![A-Za-z])")


def check_mapping(form, where: str, condition: bool = False) -> None:
    """Mappings read raw fields, never register contents or architectural effects.

    Nested forms matter too: the schema's head constraint judges only the outer value.
    """
    allowed = {"field", "imm", "lit", "add", "or", "shl", "zext", "sext", "bits", "trunc"}
    if condition:
        allowed |= {"eq", "ne", "and"}
    if isinstance(form, list):
        if str(form[0]) not in allowed:
            raise SemError(f"{where}: ({form[0]} …) is not a raw-field mapping expression")
        for arg in form[1:]:
            check_mapping(arg, where, condition)


def check_expand(x, where: str, fields: set[str] | None) -> tuple[str, str | None, set[str]]:
    """One (expand …) in a fragment's own terms: (insn, base or None, the bound names).

    - every binding's value, and the reserved condition, is a well-formed expression over THIS
      instruction's fields (`fields`; None in compose mode, where arity alone is judged);
    - a binding names an operand once;
    - with a base (`to`): no own effect, and the source QUOTES a sentence naming the base — the
      chapter's own "expands into" sentence (CITATION-QUOTES judges that the quote is there);
    - without one: an own effect, checked over the fields and the bound names.
    """
    name = str(_sexp.field(x, "insn", where))
    to = _sexp.children(x, "to")
    base = str(to[0][1]) if to else None
    bound: list[str] = []
    for o in _sexp.children(x, "operand"):
        n = str(_sexp.field(o, "name", where))
        if n in bound:
            raise SemError(f"{where}: binds operand {n!r} twice")
        bound.append(n)
        value = _sexp.field(o, "value", where)
        check_expr(value, where, fields)
        check_mapping(value, where)
    for r in _sexp.children(x, "reserved"):
        check_expr(r[1], where, fields)
        check_mapping(r[1], where, condition=True)
    effects = _sexp.children(x, "effect")
    source = str(_sexp.field(x, "source", where))
    if base is not None:
        if effects:
            raise SemError(f"{where}: expands into {base} AND carries its own effect — one or the other")
        phrases = _QUOTED.findall(source)
        if not any(re.search(rf"\bexpands\s+(?:into|to)\s+{re.escape(base)}\b", q, re.I)
                   for q in phrases):
            raise SemError(f"{where}: expands into {base}, but no quoted sentence in its source names "
                           f"{base} — the expansion must be the chapter's own, quoted")
    else:
        if not effects:
            raise SemError(f"{where}: neither expands into a base instruction nor carries its own effect")
        own = (fields | set(bound)) if fields is not None else None
        for e in effects:
            for sub in e[1:]:
                check_expr(sub, where, own)
                check_division(sub, where)
                reads = operands_read(sub)
                if reads != set(bound):
                    raise SemError(f"{where}: own rule reads {sorted(reads)}, but binds {sorted(bound)}")
    return name, base, set(bound)


def check_pair(enc_path: Path, sem_path: Path) -> int:
    """The per-fragment verdict: well-formed, complete, cited — for instructions AND pseudos.

    A `(pseudo …)` is not an encoding, so it is neither demanded nor counted in the
    coverage denominator — but a sem entry NAMING one is checked against the pseudo's own
    operand row (Zicntr's counter reads, P4-SYSTEM.2 slice b). A sem entry naming no
    instruction of this fragment is legal exactly when the file declares it in
    `(refines …)`: a refinement overrides ANOTHER fragment's rule, so its operand binding
    is not this fragment's to state — it is checked against the language alone, and the
    compose mode decides whether the override itself is honest. Both refines lies are
    refused here too: one naming nothing this file defines, and one naming an instruction
    of THIS fragment (refining yourself is not a refinement).
    """
    load_language()
    enc = _sexp.read_file(enc_path)[0]
    errors: list[str] = []
    try:
        _schema_validate_sem_file(sem_path)
    except SemError as exc:
        # a file the schema layer refuses is a REJECTION (rc=1), as in the compose mode
        print(f"  {sem_path.name}: {exc}")
        print("  REJECTED — the definition is not yet something an engine could consume.")
        return 1
    sem = _sexp.read_file(sem_path)[0]

    operands: dict[str, set[str]] = {}
    for i in _sexp.children(enc, "insn"):
        name = str(_sexp.field(i, "name"))
        ops = {str(o) for o in _sexp.children(i, "operands")[0][1:]}
        # a split store immediate is written as one operand in the semantics
        if "imm12hi" in ops:
            ops = (ops - {"imm12hi", "imm12lo"}) | {"imm12"}
        if "bimm12hi" in ops:
            ops = (ops - {"bimm12hi", "bimm12lo"}) | {"bimm12"}
        operands[name] = ops | {"shamt"} if ("shamtd" in ops or "shamtw" in ops) else ops
    pseudo_operands: dict[str, set[str]] = {}
    for i in _sexp.children(enc, "pseudo"):
        name = str(_sexp.field(i, "name"))
        pseudo_operands[name] = {str(o) for o in _sexp.children(i, "operands")[0][1:]}

    refines = {str(_sexp.field(r, "insn", str(sem_path)))
               for r in _sexp.children(sem, "refines")}
    defined_here = {str(_sexp.field(s, "insn", str(sem_path)))
                    for s in _sexp.children(sem, "sem")}

    covered: set[str] = set()
    pseudo_checked: set[str] = set()
    for s in _sexp.children(sem, "sem"):
        name = str(_sexp.field(s, "insn", str(sem_path)))
        where = f"{sem_path.name} [{name}]"
        if name in operands:
            allowed: set[str] | None = operands[name]
            if name in covered:
                errors.append(f"{where}: defined twice")
            covered.add(name)
        elif name in pseudo_operands:
            allowed = pseudo_operands[name]
            if name in pseudo_checked:
                errors.append(f"{where}: defined twice")
            pseudo_checked.add(name)
        elif name in refines:
            allowed = None                      # the override's binding is not this fragment's
        else:
            errors.append(f"{where}: no instruction of that name in {enc_path.name}")
            continue
        if not _sexp.children(s, "source"):
            errors.append(f"{where}: cites no specification locator. A semantic rule with no "
                          f"source is a rule nobody can check against the document it came from")
        effects = _sexp.children(s, "effect")
        if not effects:
            errors.append(f"{where}: has no (effect …)")
        for e in effects:
            try:
                for sub in e[1:]:
                    check_expr(sub, where, allowed)
                    check_division(sub, where)
                    if allowed is not None:
                        check_fp(sub, where, allowed)
            except SemError as exc:
                errors.append(str(exc))

    for x in _sexp.children(sem, "expand"):
        xname = str(_sexp.field(x, "insn", str(sem_path)))
        where = f"{sem_path.name} [{xname}]"
        if xname not in operands:
            errors.append(f"{where}: an expansion for no instruction of {enc_path.name}")
            continue
        if xname in covered:
            errors.append(f"{where}: defined twice (a rule and an expansion, or two expansions)")
        try:
            check_expand(x, where, operands[xname])
            covered.add(xname)
        except SemError as exc:
            errors.append(str(exc))
    for r in sorted(refines - defined_here):
        errors.append(f"{sem_path.name}: declares (refines \"{r}\") but defines no semantics "
                      f"for it — a declaration with no override is a lie about what this file does")
    for r in sorted(refines & set(operands)):
        errors.append(f"{sem_path.name}: declares (refines \"{r}\") but '{r}' is THIS "
                      f"fragment's instruction — refining yourself is not a refinement")

    missing = sorted(set(operands) - covered)
    if missing:
        errors.append(f"{len(missing)} declared instruction(s) have NO semantics: "
                      f"{', '.join(missing[:12])}{' …' if len(missing) > 12 else ''}")

    for e in errors:
        print(f"  {e}")
    suffix = (f" (+ {len(pseudo_checked)} pseudo-instruction(s))"
              if pseudo_checked else "")
    print(f"\n  {len(covered)} of {len(operands)} declared instruction(s) have checked "
          f"semantics{suffix}")
    if errors:
        print("  REJECTED — the definition is not yet something an engine could consume.")
        return 1
    print("  ⚠️ Well-formed, complete and cited. NOT verified correct — that is what a differential")
    print("  experiment against a reference model is for.")
    return 0


def main(argv: list[str]) -> int:
    if len(argv) == 2 and argv[1] == "--self-test":
        return _selftest()
    if len(argv) >= 3 and argv[1] == "--compose":
        return compose([Path(a) for a in argv[2:]])
    if len(argv) != 3:
        print("usage: check_semantics.py <fragment.sexp> <semantics.sexp>\n"
              "       check_semantics.py --compose <base.sem> <ext.sem>…   (composition order)\n"
              "       check_semantics.py --self-test", file=sys.stderr)
        return 2
    try:
        load_language()
    except SemError as exc:
        print(f"REFUSED: {exc}", file=sys.stderr)
        return 2
    enc_path, sem_path = Path(argv[1]), Path(argv[2])
    try:
        return check_pair(enc_path, sem_path)
    except _sexp.SexpError as exc:
        print(f"REFUSED: {exc}", file=sys.stderr)
        return 2


# --------------------------------------------------------------------------- self-test

def _selftest() -> int:
    passed = failed = 0

    def arm(label: str, fn) -> None:
        nonlocal passed, failed
        try:
            fn()
        except AssertionError as exc:
            print(f"  FAIL  {label}: {exc}"); failed += 1
        except Exception as exc:                       # noqa: BLE001 — an arm must not abort
            print(f"  FAIL  {label}: unexpected {type(exc).__name__}: {exc}"); failed += 1
        else:
            print(f"  ok    {label}"); passed += 1

    root = Path("target/doctrine-selftest")
    root.mkdir(parents=True, exist_ok=True)
    tmp = Path(__import__("tempfile").mkdtemp(dir=root))

    def sem_file(name, insns, refines=()):
        """insns: {name: effect-sexp-string}; refines: iterable of insn-name strings."""
        body = "".join(
            f'(sem (insn {i}) (source "SRC §1 — why") (effect {fx}))\n'
            for i, fx in insns.items())
        refs = "".join(f'(refines (insn "{r}"))\n' for r in refines)
        p = tmp / name
        p.write_text(f'(semantics (fragment "riscv/t") (xlen 64)\n{refs}{body})')
        return p

    NOP = "(nop)"
    SET = "(set (reg rd) (add (reg rs1) (reg rs2)))"

    def composes(files, needle):
        import io, contextlib
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            rc = compose(files)
        assert rc == 0, f"rc={rc}: {buf.getvalue()}"
        assert needle in buf.getvalue(), f"no {needle!r} in:\n{buf.getvalue()}"
        return buf.getvalue()

    def refuses(files, needle):
        import io, contextlib
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            rc = compose(files)
        assert rc == 1, f"expected rc=1 got {rc}: {buf.getvalue()}"
        assert needle in buf.getvalue(), f"no {needle!r} in:\n{buf.getvalue()}"

    base = sem_file("base.sem.sexp", {"add": SET, "ecall": NOP})
    arm("GREEN one file composes, nothing overridden",
        lambda: composes([base], "the semantics compose"))

    ext = sem_file("ext.sem.sexp", {"mul": SET}, refines=("ecall",))
    # redefine ecall AND declare it
    ext.write_text('(semantics (fragment "riscv/t-ext") (xlen 64)\n'
                   '(refines (insn "ecall"))\n'
                   '(sem (insn mul) (source "SRC §2 — why") (effect ' + SET + '))\n'
                   '(sem (insn ecall) (source "SRC §3 — why") (effect ' + NOP + '))\n)')
    arm("GREEN a declared refinement is accepted, and reported",
        lambda: composes([base, ext], "declares refinement point(s): ecall"))

    silent = sem_file("silent.sem.sexp", {"add": NOP})
    arm("RED   the acceptance's shape: a silent override is refused by name",
        lambda: refuses([base, silent], "SILENT REDEFINITION"))

    lie_override = sem_file("lie1.sem.sexp", {"mul": SET}, refines=("ecall",))
    arm("RED   a declaration with no override behind it",
        lambda: refuses([base, lie_override], "defines no semantics for"))

    lie_nothing = sem_file("lie2.sem.sexp", {"mul": SET}, refines=("mul",))
    arm("RED   refining nothing — no earlier file defines it",
        lambda: refuses([base, lie_nothing], "no earlier fragment in"))

    dup = sem_file("dup.sem.sexp", {"add": SET, "sub": NOP})
    dup.write_text('(semantics (fragment "riscv/t") (xlen 64)\n'
                   f'(sem (insn add) (source "S §1") (effect {NOP}))\n'
                   f'(sem (insn add) (source "S §1") (effect {NOP}))\n)')
    arm("RED   a name defined twice in one file",
        lambda: refuses([dup], "defined twice"))

    bad = sem_file("bad.sem.sexp", {"add": "(set (reg rd))"})
    arm("RED   a wrong arity inside a known head — the schema states heads, the walk states arity",
        lambda: refuses([bad], "takes 2 argument(s)"))

    schema_bad = tmp / "schemabad.sem.sexp"
    schema_bad.write_text('(semantics (fragment "riscv/t") (xlen 64) (gizmo "x"))')
    arm("RED   a construct the schema layer refuses, by name",
        lambda: refuses([schema_bad], 'undeclared field "gizmo"'))

    # ---- pair mode: pseudos, refinements, and the new operators (P4-SYSTEM.2 slice b) ----
    frag_p = tmp / "t-pair.sexp"
    frag_p.write_text(
        '(fragment (id "riscv/t-pair") (kind isa-extension)\n'
        '  (insn (name csrrs) (fixed (14 12 0x2)) (operands rd rs1 csr))\n'
        '  (pseudo (name rdcycle) (of "t::csrrs") (fixed (14 12 0x2)) (operands rd)))\n')

    def pair(sem_text, frag=frag_p):
        p = tmp / "pair.sem.sexp"
        p.write_text(f'(semantics (fragment "riscv/t-pair") (xlen 64)\n{sem_text})')
        import io, contextlib
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            rc = check_pair(frag, p)
        return rc, buf.getvalue()

    def pair_ok(sem_text, needle, frag=frag_p):
        rc, out = pair(sem_text, frag)
        assert rc == 0, f"rc={rc}: {out}"
        assert needle in out, f"no {needle!r} in:\n{out}"

    def pair_bad(sem_text, needle, frag=frag_p):
        rc, out = pair(sem_text, frag)
        assert rc == 1, f"expected rc=1 got {rc}: {out}"
        assert needle in out, f"no {needle!r} in:\n{out}"

    arm("GREEN the slice-b operators check with their declared arities",
        lambda: pair_ok(
            '(sem (insn csrrs) (source "S §1 — why")\n'
            '  (effect (if (eq (field rs1) (lit 0))\n'
            '              (set (reg rd) (csr-read (field csr)))\n'
            '              (seq (set (reg rd) (csr-read (field csr)))\n'
            '                   (csr-write (field csr) (or (csr-read (field csr)) (reg rs1)))))))\n'
            '(sem (insn rdcycle) (source "S §2 — why")\n'
            '  (effect (set (reg rd) (csr-read (lit 3072)))))\n'
            '(refines (insn "ecall"))\n'
            '(sem (insn ecall) (source "S §3 — why")\n'
            '  (effect (if (eq (mode) (lit 3)) (trap-deliver (lit 11) (lit 0))\n'
            '                              (trap-deliver (lit 8) (inst)))))',
            "1 of 1 declared instruction(s) have checked semantics (+ 1 pseudo-instruction(s))"))
    arm("RED   a pseudo's sem naming an operand the pseudo does not have",
        lambda: pair_bad(
            '(sem (insn csrrs) (source "S §1") (effect (nop)))\n'
            '(sem (insn rdcycle) (source "S §2") (effect (set (reg rs1) (lit 0))))',
            "is not an operand this instruction has"))
    arm("RED   a foreign name without a refines declaration",
        lambda: pair_bad(
            '(sem (insn csrrs) (source "S §1") (effect (nop)))\n'
            '(sem (insn ecall) (source "S §3") (effect (nop)))',
            "no instruction of that name"))
    arm("RED   a refines declaration naming nothing the file defines",
        lambda: pair_bad(
            '(refines (insn "ebreak"))\n'
            '(sem (insn csrrs) (source "S §1") (effect (nop)))',
            "defines no semantics"))
    arm("RED   a refines declaration naming THIS fragment's own instruction",
        lambda: pair_bad(
            '(refines (insn "csrrs"))\n'
            '(sem (insn csrrs) (source "S §1") (effect (nop)))',
            "refining yourself is not a refinement"))
    arm("RED   a new-operator arity violation is the walk's refusal, by name",
        lambda: pair_bad(
            '(sem (insn csrrs) (source "S §1") (effect (csr-write (field csr))))',
            "(csr-write …) takes 2 argument(s)"))
    arm("RED   an unknown operator is still refused, new vocabulary notwithstanding",
        lambda: pair_bad(
            '(sem (insn csrrs) (source "S §1") (effect (seq (csr-dance (field csr) (lit 1)))))',
            'undeclared operator "csr-dance"'))

    # ---- the A-extension operators (P4-SYSTEM.4 slice b) ----------------------------------
    frag_a = tmp / "t-pair-a.sexp"
    frag_a.write_text(
        '(fragment (id "riscv/t-pair-a") (kind isa-extension)\n'
        '  (insn (name lr.w) (fixed (24 20 0x0) (14 12 0x2) (6 2 0xb) (1 0 0x3)) (operands rd rs1 aq rl))\n'
        '  (insn (name sc.w) (fixed (14 12 0x2) (6 2 0xb) (1 0 0x3)) (operands rd rs1 rs2 aq rl))\n'
        '  (insn (name amoadd.w) (fixed (31 29 0x0) (28 27 0x0) (14 12 0x2) (6 2 0xb) (1 0 0x3)) (operands rd rs1 rs2 aq rl)))\n')
    arm("GREEN the A-extension operators check with their declared arities",
        lambda: pair_ok(
            '(sem (insn lr.w) (source "S §1 — why")\n'
            '  (effect (set (reg rd) (sext 64 (load-reserved (lit 32) (lit 1) (reg rs1))))))\n'
            '(sem (insn sc.w) (source "S §2 — why")\n'
            '  (effect (set (reg rd) (store-conditional (lit 32) (reg rs1) (trunc 32 (reg rs2))))))\n'
            '(sem (insn amoadd.w) (source "S §3 — why")\n'
            '  (effect (set (reg rd) (sext 64 (amo (lit 0) (lit 32) (reg rs1) (trunc 32 (reg rs2)))))))',
            "3 of 3 declared instruction(s) have checked semantics",
            frag=frag_a))
    arm("RED   an A-operator arity violation is the walk's refusal, by name",
        lambda: pair_bad(
            '(sem (insn lr.w) (source "S §1") (effect (set (reg rd) (load-reserved (lit 32) (reg rs1)))))\n'
            '(sem (insn sc.w) (source "S §2") (effect (nop)))\n'
            '(sem (insn amoadd.w) (source "S §3") (effect (nop)))',
            "(load-reserved …) takes 3 argument(s)",
            frag=frag_a))

    # ---- the floating-point block (P4-SYSTEM.7 slice c3) ------------------------------------
    frag_f = tmp / "t-f.sexp"
    frag_f.write_text(
        '(fragment (id "riscv/t-pair") (kind isa-extension)\n'
        '  (insn (name fadd.s) (fixed (6 2 0x14)) (operands rd rs1 rs2 rm))\n'
        '  (insn (name fcvt.w.s) (fixed (6 2 0x15)) (operands rd rs1 rm))\n'
        '  (insn (name fmv.x.w) (fixed (6 2 0x16)) (operands rd rs1)))\n')
    FADD = ('(sem (insn fadd.s) (source "S §1 — why") (effect (set (freg rd) (fbox 32 '
            '(fadd 32 (rounding (field rm)) (funbox 32 (freg rs1)) (funbox 32 (freg rs2)))))))\n')
    FCVT = ('(sem (insn fcvt.w.s) (source "S §2 — why") (effect (set (reg rd) (sext 64 '
            '(f2i 32 32 1 (rounding (field rm)) (funbox 32 (freg rs1)))))))\n')
    FMV = ('(sem (insn fmv.x.w) (source "S §3 — why") '
           '(effect (set (reg rd) (sext 64 (bits 31 0 (freg rs1))))))\n')
    arm("GREEN the floating-point operators check, register files and rm resolved",
        lambda: pair_ok(FADD + FCVT + FMV, "3 of 3 declared instruction(s) have checked semantics",
                        frag=frag_f))
    arm("RED   an rm-carrying encoding whose rule never resolves rm",
        lambda: pair_bad(FADD.replace("(rounding (field rm))", "(lit 0)") + FCVT + FMV,
                         "never resolves it through (rounding (field rm))", frag=frag_f))
    arm("RED   (rounding …) of a computed value",
        lambda: pair_bad(FADD + FCVT.replace("(rounding (field rm))", "(rounding (lit 7))") + FMV,
                         "resolves the instruction's own (field rm)", frag=frag_f))
    arm("RED   a format outside 32/64",
        lambda: pair_bad(FADD.replace("(fbox 32", "(fbox 16") + FCVT + FMV,
                         "takes its format as a literal 32 or 64", frag=frag_f))
    arm("RED   a conversion's signedness outside 0/1",
        lambda: pair_bad(FADD + FCVT.replace("(f2i 32 32 1", "(f2i 32 32 2") + FMV,
                         "takes its signedness as a literal 0 or 1", frag=frag_f))
    arm("RED   one operand read from both register files",
        lambda: pair_bad(FADD + FCVT + FMV.replace("(bits 31 0 (freg rs1))",
                                                   "(add (reg rs1) (freg rs1))"),
                         "read as BOTH (reg …) and (freg …)", frag=frag_f))

    # ---- the format conversion (P4-SYSTEM.7 slice d2) ------------------------------------
    frag_d = tmp / "t-d.sexp"
    frag_d.write_text(
        '(fragment (id "riscv/t-pair") (kind isa-extension)\n'
        '  (insn (name fcvt.s.d) (fixed (6 2 0x14)) (operands rd rs1 rm)))\n')
    FCVTSD = ('(sem (insn fcvt.s.d) (source "S §1 — why") (effect (set (freg rd) (fbox 32 '
              '(f2f 32 64 (rounding (field rm)) (freg rs1))))))\n')
    arm("GREEN the format conversion checks with distinct literal formats",
        lambda: pair_ok(FCVTSD, "1 of 1 declared instruction(s) have checked semantics",
                        frag=frag_d))
    arm("RED   a format conversion to its own format",
        lambda: pair_bad(FCVTSD.replace("(f2f 32 64", "(f2f 64 64"),
                         "converts a format to itself", frag=frag_d))
    arm("RED   a format conversion's source format outside 32/64",
        lambda: pair_bad(FCVTSD.replace("(f2f 32 64", "(f2f 32 16"),
                         "takes its source format as a literal 32 or 64", frag=frag_d))

    # ---- the division operators' domain (P4-SYSTEM.11 slice a) -----------------------------
    frag_m = tmp / "t-m.sexp"
    frag_m.write_text(
        '(fragment (id "riscv/t-pair") (kind isa-extension)\n'
        '  (insn (name div) (fixed (14 12 0x4)) (operands rd rs1 rs2)))\n')
    DIV = ('(sem (insn div) (source "S §1 — why") (effect (if (eq (reg rs2) (lit 0)) '
           '(set (reg rd) (lit -1)) (set (reg rd) (div (reg rs1) (reg rs2))))))\n')
    arm("GREEN a division in the else-branch of its own divisor's zero test checks",
        lambda: pair_ok(DIV, "1 of 1 declared instruction(s) have checked semantics", frag=frag_m))
    arm("GREEN a division in the then-branch of a (ne D (lit 0)) test checks",
        lambda: pair_ok(DIV.replace("(if (eq (reg rs2) (lit 0)) (set (reg rd) (lit -1)) "
                                    "(set (reg rd) (div (reg rs1) (reg rs2))))",
                                    "(if (ne (lit 0) (reg rs2)) (set (reg rd) (div (reg rs1) (reg rs2))) "
                                    "(set (reg rd) (lit -1)))"),
                        "1 of 1 declared instruction(s) have checked semantics", frag=frag_m))
    arm("RED   an unguarded division is refused, naming its divisor",
        lambda: pair_bad('(sem (insn div) (source "S §1 — why") (effect (set (reg rd) '
                         '(div (reg rs1) (reg rs2)))))\n',
                         "(div … (reg rs2)) is reached where its divisor may be zero", frag=frag_m))
    arm("RED   a guard on ANOTHER expression guards nothing",
        lambda: pair_bad(DIV.replace("(eq (reg rs2) (lit 0))", "(eq (reg rs1) (lit 0))"),
                         "is reached where its divisor may be zero", frag=frag_m))
    arm("RED   a division in the zero branch itself is refused",
        lambda: pair_bad(DIV.replace("(set (reg rd) (lit -1)) (set (reg rd) (div (reg rs1) (reg rs2)))",
                                     "(set (reg rd) (rem (reg rs1) (reg rs2))) (set (reg rd) (lit 0))"),
                         "(rem … (reg rs2)) is reached where its divisor may be zero", frag=frag_m))
    arm("RED   a word-form guard must test the divisor the division uses",
        lambda: pair_bad(DIV.replace("(div (reg rs1) (reg rs2))",
                                     "(div (trunc 32 (reg rs1)) (trunc 32 (reg rs2)))"),
                         "(div … (trunc 32 (reg rs2))) is reached where its divisor may be zero",
                         frag=frag_m))

    # ---- expansions (P4-SYSTEM.12 slice b) -------------------------------------------------
    frag_c = tmp / "t-c.sexp"
    frag_c.write_text(
        '(fragment (id "riscv/t-pair") (kind isa-extension)\n'
        '  (insn (name c.mv) (fixed (1 0 0x2) (15 13 0x4)) (operands rd_n0 c_rs2_n0)))\n')
    MV = ("(expand (insn c.mv) (to add) (operand (name rd) (value (field rd_n0))) "
          "(operand (name rs1) (value (lit 0))) (operand (name rs2) (value (field c_rs2_n0))) "
          "(source \"S §1 — 'C.MV expands into add rd, x0, rs2'\"))\n")
    arm("GREEN an expansion quoting the sentence that names its base checks",
        lambda: pair_ok(MV, "1 of 1 declared instruction(s) have checked semantics", frag=frag_c))
    arm("RED   an expansion whose quoted sentence does not name its base",
        lambda: pair_bad(MV.replace("(to add)", "(to sub)"), "no quoted sentence in its source names sub",
                         frag=frag_c))
    arm("RED   an expansion with neither a base nor its own effect",
        lambda: pair_bad(MV.replace("(to add) ", ""), "neither expands into a base instruction", frag=frag_c))
    arm("RED   a binding over a field the instruction does not have",
        lambda: pair_bad(MV.replace("(value (field c_rs2_n0))", "(value (field rs2_p))"),
                         "'rs2_p' is not an operand this instruction has", frag=frag_c))
    ADD = "(set (reg rd) (add (reg rs1) (reg rs2)))"
    cbase = sem_file("cbase.sem.sexp", {"add": ADD})

    def cfile(name, body):
        q = tmp / name
        q.write_text(f'(semantics (fragment "riscv/t-c") (xlen 64)\n{body})')
        return q
    arm("GREEN an expansion binding exactly its base rule's operands composes",
        lambda: composes([cbase, cfile("c-ok.sem.sexp", MV)], "the semantics compose"))
    arm("RED   an expansion leaving one of its base rule's operands unbound",
        lambda: refuses([cbase, cfile("c-unbound.sem.sexp", MV.replace(
            "(operand (name rs1) (value (lit 0))) ", ""))], "unbound: ['rs1']"))
    arm("RED   an expansion into a base the composition does not define",
        lambda: refuses([cfile("c-orphan.sem.sexp", MV)], "which no fragment of this composition defines"))
    arm("RED   duplicate operand bindings are refused",
        lambda: pair_bad(MV.replace('(operand (name rs1)', '(operand (name rd)'),
                         "binds operand 'rd' twice", frag=frag_c))
    arm("RED   an expansion with both a base and its own rule",
        lambda: pair_bad(MV.replace('(to add)', '(to add) (effect (nop))'),
                         "AND carries its own effect", frag=frag_c))
    arm("RED   a base mentioned outside an expansion sentence is insufficient",
        lambda: pair_bad(MV.replace('C.MV expands into add rd, x0, rs2', 'add is an instruction'),
                         "no quoted sentence in its source names add", frag=frag_c))
    arm("RED   a nested register read is not a raw-field mapping",
        lambda: pair_bad(MV.replace('(value (field c_rs2_n0))',
                                   '(value (add (reg c_rs2_n0) (lit 0)))'),
                         "not a raw-field mapping expression", frag=frag_c))
    arm("RED   an expansion binding a name the base never reads",
        lambda: refuses([cbase, cfile("c-extra.sem.sexp", MV.replace('(to add)',
            '(to add) (operand (name unused) (value (lit 0)))'))], "binds nothing: ['unused']"))
    OWN = MV.replace('(to add) ', '').replace('(source ', f'(effect {ADD}) (source ')
    arm("GREEN an own-rule expansion reads exactly its bindings",
        lambda: pair_ok(OWN, "have checked semantics", frag=frag_c))
    arm("RED   an own-rule expansion leaves an operand unbound",
        lambda: pair_bad(OWN.replace('(operand (name rs1) (value (lit 0))) ', ''),
                         "'rs1' is not an operand this instruction has", frag=frag_c))

    import shutil
    shutil.rmtree(tmp)
    print(f"check_semantics --self-test: {passed} pass / {failed} fail")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))

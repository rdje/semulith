#!/usr/bin/env python3
"""Compile the tracked engine against a temporary C composition and run extent/width probes.

The probe is finite engine evidence, not a profile acceptance result. All generated inputs,
Cargo outputs and temporary workspaces stay under target/p4-system-12. --engine-revision
replaces only the evaluator with a committed predecessor for the RED control.
"""
from __future__ import annotations

import argparse
from pathlib import Path
import shutil
import subprocess
import tempfile
import tomllib

import gen_definition as G
import artifact_cargo

REPO = Path(__file__).resolve().parent.parent


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    control = parser.add_mutually_exclusive_group()
    control.add_argument('--engine-revision')
    control.add_argument('--mutation', choices=['erase-expansion-widths', 'word-parcel-read', 'short-ilen'])
    parser.add_argument('--data-root', type=Path, default=REPO,
                        help='where definitions/ and the unit\'s encoding and state are read (default: the repository); '
                             'DEF-GEN\'s self-test passes its frozen copy, scripts/fixtures/def-gen (XTASK.13); the engine '
                             'compiled is always the tracked one')
    args = parser.parse_args()
    data = args.data_root if args.data_root.is_absolute() else REPO / args.data_root
    parent = REPO / 'target/p4-system-12'
    parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='c-engine-', dir=parent) as td:
        root = Path(td)
        unit = root / 'profiles/rv64gc-lab-v0'
        unit.mkdir(parents=True)
        shutil.copytree(data / 'definitions', root / 'definitions')
        encoding = (data / 'profiles/rv64gc-lab-v0/encoding.sexp').read_text()
        slot = '(slot (id c) (requires "riscv/c"))'
        if slot in encoding:
            encoding = encoding.replace(slot, '(extensions "riscv/c")')
        elif '(extensions "riscv/c")' not in encoding:
            raise RuntimeError('the unit declares neither the C slot nor the C composition')
        (unit / 'encoding.sexp').write_text(encoding)
        src = root / 'src'
        shutil.copytree(REPO / 'crates/semulith-core/src', src)
        inputs = G.load_inputs(unit / 'encoding.sexp', data / 'profiles/rv64gc-lab-v0/state.sexp')
        (src / 'definition_rv64gc.rs').write_text(G.emit(inputs, G.sha256(REPO / 'scripts/gen_definition.py')))
        if args.engine_revision:
            (src / 'exec_rv64gc.rs').write_bytes(subprocess.check_output([
                'git', 'show', f'{args.engine_revision}:crates/semulith-core/src/exec_rv64gc.rs'], cwd=REPO))
        if args.mutation:
            engine = src / 'exec_rv64gc.rs'
            text = engine.read_text()
            changes = {
                'erase-expansion-widths': [('(binding.name, value, width)', '(binding.name, value, 64)')],
                'word-parcel-read': [
                    ('Request::FetchParcel { addr: pa }', 'Request::Fetch { addr: pa }'),
                    ('Ok(Response::FetchParcel(parcel)) => Ok(parcel)',
                     'Ok(Response::Fetch(parcel)) => Ok(parcel as u16)'),
                ],
                'short-ilen': [('if lo & 3 != 3 {', 'if lo & 3 != 3 || lo & 0x1f == 0x1f {')],
            }
            for old, new in changes[args.mutation]:
                if text.count(old) != 1:
                    raise RuntimeError(f'mutation seam must match once: {old}')
                text = text.replace(old, new)
            engine.write_text(text)
        with (src / 'lib.rs').open('a') as lib:
            lib.write('\n#[cfg(test)] mod c_engine;\n')
        shutil.copyfile(REPO / 'scripts/probes/c_engine.rs', src / 'c_engine.rs')
        needs = tomllib.loads((REPO / 'crates/semulith-core/Cargo.toml').read_text())['dependencies']
        assert isinstance(needs['rustc_apfloat'], str), 'probe must follow the core dependency declaration'
        needs = ''.join(f'{name} = "{what}"\n' if isinstance(what, str) else f'{name} = {{ path = "{REPO / "crates/semulith-core" / what["path"]}" }}\n' for name, what in needs.items())
        (root / 'Cargo.toml').write_text('[package]\nname = "c-engine-probe"\nversion = "0.0.0"\nedition = "2021"\n'
                                      '[workspace]\n[dependencies]\n' + needs)
        capture = artifact_cargo.capture('scripts/probe_c_engine.py', root / 'Cargo.toml')
        run = capture.result
        print(run.stdout)
        if run.returncode:
            print(run.stderr)
            print('C engine probe: FAIL')
            return 1
        print(artifact_cargo.describe(capture))
        print('C engine probe: exact parcel and expansion execution checks passed')
        return 0


if __name__ == '__main__':
    raise SystemExit(main())

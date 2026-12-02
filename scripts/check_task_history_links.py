#!/usr/bin/env python3
"""Check incoming historical links and forbid live includes of sealed narratives.

Git enumerates project-owned Markdown for this gate only, with the pages the
generation steps write, which are not tracked (`index_corpus.py`, GEN-UNTRACK.12 a);
one that is absent is refused by name. The archive reader itself remains
independent of Git. Archived cross-links are checked as well.

  check_task_history_links.py              judge the links
  check_task_history_links.py --documents  print the live documents judged; judge nothing
"""
from __future__ import annotations

from pathlib import Path
import re
import sys
from urllib.parse import unquote

import index_corpus
import task_history_archive as history
import qualification_history_archive as qualifications


def check_links(root, sources, row, originals):
    checked = 0
    for name, data in sources.items():
        text = data.decode('utf-8')
        links = [(value, False) for value in re.findall(r'\]\(([^)\s]+)\)', text)]
        links += [(value.split(':', 1)[0], True)
                  for value in re.findall(r'\{\{#include\s+([^}\s]+)', text)]
        for value, include in links:
            value = unquote(value.strip('<>'))
            path, _, anchor = value.partition('#')
            if not path or '://' in path or path.startswith('mailto:'):
                continue
            candidates = (root / path, root / Path(name).parent / path)
            for candidate in candidates:
                try:
                    logical = candidate.resolve().relative_to(root).as_posix()
                except ValueError:
                    continue
                if logical not in originals:
                    continue
                history.require(not include, f'sealed narrative used as live include: {name}')
                history.require(not anchor or anchor in row['anchors'].get(logical, []),
                                f'unretained history link anchor: {name} -> {logical}#{anchor}')
                checked += 1
                break
    return checked


def documents(root):
    """The live Markdown judged: Git's index and the generated pages, less vendor/."""
    return [name for name in index_corpus.files(['*.md'], root) if not name.startswith('vendor/')]


def main(argv=None):
    root = Path(__file__).resolve().parent.parent
    argv = sys.argv[1:] if argv is None else argv
    if argv == ['--documents']:
        try:
            print('\n'.join(documents(root)))
        except (index_corpus.Absent, index_corpus.Refused) as exc:
            print(f'TASK-HISTORY-LINKS: REFUSED — {exc}', file=sys.stderr)
            return 1
        return 0
    if argv:
        print(__doc__, file=sys.stderr)
        return 2
    try:
        row, _, originals = history.load_terminal(root)
        # Legacy probe fixtures have only the original P4 terminal. The real
        # gate separately requires the qualification terminal unconditionally.
        if (root / qualifications.INDEX).exists():
            capture, members = qualifications.load_terminal(root)
            row = dict(row, anchors=dict(row['anchors']))
            row['anchors'].update({entry['original_path']: entry['anchors']
                                   for entry in capture['members']
                                   if entry['original_path'] in qualifications.RETIRED})
            originals.update({name: members[name] for name in qualifications.RETIRED})
        live = documents(root)
        sources = {name: (root / name).read_bytes() for name in live}
        sources.update(originals)
        count = check_links(root, sources, row, originals)
        print(f'TASK-HISTORY-LINKS: ok ({count} historical links in {len(live)} live documents, '
              'no live narrative includes)')
    except (history.ArchiveRefused, index_corpus.Absent, index_corpus.Refused, OSError, UnicodeError) as exc:
        print(f'TASK-HISTORY-LINKS: REFUSED — {exc}', file=sys.stderr)
        return 1
    return 0


if __name__ == '__main__':
    raise SystemExit(main())

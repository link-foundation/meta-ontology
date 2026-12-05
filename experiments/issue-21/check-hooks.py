#!/usr/bin/env python3
"""Run the generic .pre-commit-config.yaml checks without its hook driver.

Install pre-commit-hooks==5.0.0 into the active Python environment first.
JavaScript and Rust checks are run separately using their configured commands.
"""

import importlib
from pathlib import Path
import subprocess

changed = subprocess.check_output(
    ['git', 'diff', '--name-only', '-z', '--diff-filter=ACMR', 'HEAD'],
).decode().split('\0')
untracked = subprocess.check_output(
    ['git', 'ls-files', '-z', '--others', '--exclude-standard'],
).decode().split('\0')
files = sorted({name for name in [*changed, *untracked] if name and Path(name).is_file()})
text = [name for name in files if b'\0' not in Path(name).read_bytes()]
checks = [
    ('trailing_whitespace_fixer', text),
    ('end_of_file_fixer', text),
    ('check_yaml', [name for name in files if name.endswith(('.yaml', '.yml'))
                    and not name.startswith('deploy/helm/meta-ontology/templates/')]),
    ('check_added_large_files', ['--enforce-all', *files]),
    ('check_merge_conflict', text),
    ('check_toml', [name for name in files if name.endswith('.toml')]),
    ('debug_statement_hook', [name for name in files if name.endswith('.py')]),
]
status = 0
for module, args in checks:
    result = importlib.import_module(f'pre_commit_hooks.{module}').main(args)
    print(f'{module}: {"FAIL" if result else "PASS"}', flush=True)
    status |= result
raise SystemExit(status)

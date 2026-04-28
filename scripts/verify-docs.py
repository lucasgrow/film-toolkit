#!/usr/bin/env python3
"""Verify that docs were updated if code that affects them changed."""
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).parent.parent

RULES = [
    ("crates/filmkit-core/src/schema/", "docs/src/schema.md"),
    ("crates/filmkit/src/cli.rs", "docs/src/cli-reference.md"),
    ("crates/filmkit-core/src/kinetic/", "docs/src/kinetic-captions.md"),
    ("crates/filmkit-core/src/template/", "docs/src/templates.md"),
    ("crates/filmkit-core/src/edit/", "docs/src/editing.md"),
    ("crates/filmkit/src/commands/edit.rs", "docs/src/editing.md"),
    ("crates/filmkit-ffmpeg/", "docs/src/render-pipeline.md"),
    ("crates/filmkit-core/src/events.rs", "docs/src/errors.md"),
    ("crates/filmkit-core/src/errors.rs", "docs/src/errors.md"),
    ("templates/", "docs/src/templates.md"),
    ("crates/filmkit-core/src/kinetic/presets/", "docs/src/kinetic-captions.md"),
]

staged = subprocess.check_output(
    ["git", "diff", "--cached", "--name-only"], cwd=ROOT
).decode().splitlines()

violations = []
for pattern, required_doc in RULES:
    touched = any(f.startswith(pattern) for f in staged)
    if touched and required_doc not in staged:
        violations.append(f"  {pattern}* changed → {required_doc} must be in commit")

if violations:
    print("DOCS STALE:")
    print("\n".join(violations))
    print("\nUpdate the docs and re-stage, or pass --no-verify if truly doc-neutral (and justify in commit).")
    sys.exit(1)

print("OK: docs in sync")
sys.exit(0)

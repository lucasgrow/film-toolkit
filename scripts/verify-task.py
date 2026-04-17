#!/usr/bin/env python3
"""Verify preconditions for a task: inputs exist, repo builds clean."""
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).parent.parent
if "--task" not in sys.argv:
    print("Usage: verify-task.py --task <id>")
    sys.exit(1)
task_id = sys.argv[sys.argv.index("--task") + 1]
queue = json.loads((ROOT / "docs/task_queue.json").read_text())
try:
    task = next(t for t in queue["tasks"] if t["id"] == task_id)
except StopIteration:
    print(f"BLOCKED: unknown task id {task_id}")
    sys.exit(1)

# 1. Check deps completed
progress = json.loads((ROOT / "docs/progress.json").read_text())
completed_ids = [queue["tasks"][i]["id"] for i in range(progress["index"])]
missing = [d for d in task["depends_on"] if d not in completed_ids]
if missing:
    print(f"BLOCKED: depends on incomplete tasks: {missing}")
    sys.exit(1)

# 2. Check inputs exist
missing_inputs = [p for p in task["inputs"] if not (ROOT / p).exists()]
if missing_inputs:
    print(f"BLOCKED: missing inputs: {missing_inputs}")
    sys.exit(1)

# 3. Check repo builds clean at HEAD (skip for Phase 1 scaffold tasks)
if task["phase"] >= 2:
    r = subprocess.run(["cargo", "build", "--workspace"], cwd=ROOT, capture_output=True)
    if r.returncode != 0:
        print(f"BLOCKED: repo does not build at HEAD:\n{r.stderr.decode()}")
        sys.exit(1)

print("READY")

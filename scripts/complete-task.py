#!/usr/bin/env python3
"""Finalize a task: run quality gates, update progress, commit."""
import json
import subprocess
import sys
from pathlib import Path
from datetime import datetime, timezone

ROOT = Path(__file__).parent.parent
if "--task" not in sys.argv:
    print("Usage: complete-task.py --task <id>")
    sys.exit(1)
task_id = sys.argv[sys.argv.index("--task") + 1]
queue = json.loads((ROOT / "docs/task_queue.json").read_text())
progress = json.loads((ROOT / "docs/progress.json").read_text())

if progress["index"] >= progress["total"]:
    print("All tasks already complete.")
    sys.exit(0)

task = queue["tasks"][progress["index"]]
if task["id"] != task_id:
    print(f"FAIL: expected {task['id']}, got {task_id}")
    sys.exit(1)

def run(cmd):
    r = subprocess.run(cmd, cwd=ROOT)
    if r.returncode != 0:
        print(f"FAIL: {' '.join(cmd)}")
        sys.exit(1)

run(["cargo", "fmt", "--check"])
run(["cargo", "clippy", "--workspace", "--all-targets", "--", "-D", "warnings"])
run(["cargo", "test", "--workspace"])
run(["python3", "scripts/verify-docs.py", "--task", task_id])

status = subprocess.check_output(["git", "diff", "--cached", "--name-only"], cwd=ROOT).decode().splitlines()
missing = [o for o in task["outputs"] if o not in status]
if missing:
    print(f"FAIL: outputs not staged: {missing}")
    sys.exit(1)

commit_msg = f"{task['id']}: {task['title']}"
run(["git", "commit", "-m", commit_msg])

new_index = progress["index"] + 1
new_progress = {
    "index": new_index,
    "total": progress["total"],
    "current_task_id": queue["tasks"][new_index]["id"] if new_index < progress["total"] else None,
    "last_completed": task_id,
    "last_completed_at": datetime.now(timezone.utc).isoformat(),
    "last_commit_sha": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT).decode().strip(),
}
(ROOT / "docs/progress.json").write_text(json.dumps(new_progress, indent=2) + "\n")
run(["git", "add", "docs/progress.json"])
run(["git", "commit", "--amend", "--no-edit"])

print(f"COMPLETE: {task_id} ({new_progress['index']}/{new_progress['total']})")

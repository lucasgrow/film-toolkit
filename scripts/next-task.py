#!/usr/bin/env python3
"""Print the next task to execute, or DONE if all complete."""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).parent.parent
progress = json.loads((ROOT / "docs/progress.json").read_text())
queue = json.loads((ROOT / "docs/task_queue.json").read_text())

if progress["index"] >= progress["total"]:
    print("DONE")
    sys.exit(0)

task = queue["tasks"][progress["index"]]
print(json.dumps({
    "id": task["id"],
    "title": task["title"],
    "phase": task["phase"],
    "prd_section": f"## Task {progress['index']+1}: {task['title']}",
    "inputs": task["inputs"],
    "outputs": task["outputs"],
    "docs_to_update": task["docs_to_update"],
}, indent=2))

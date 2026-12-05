"""Keep PRs from overriding the registry version selected by release automation."""

import json
import os
import subprocess
from pathlib import Path

manifest = "js/package.json"
base = os.environ.get("GITHUB_BASE_REF", "main")
old = subprocess.check_output(["git", "show", f"origin/{base}:{manifest}"], text=True)
new = Path(manifest).read_text(encoding="utf-8")
if json.loads(old)["version"] != json.loads(new)["version"]:
    raise SystemExit("Use a changelog fragment to change the npm release version.")

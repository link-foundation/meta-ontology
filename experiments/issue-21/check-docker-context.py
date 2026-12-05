#!/usr/bin/env python3
"""Validate Cargo targets in Docker's real filtered context without compiling."""

import json
from pathlib import Path
import subprocess
import tempfile

root = Path(__file__).resolve().parents[2]
listing = subprocess.check_output(
    ["docker", "buildx", "build", "--call=targets", str(root)], text=True,
)
available = {line.split()[0] for line in listing.splitlines() if line.strip()}
required = {"rust", "js", "rust-service", "js-service"}
if required - available:
    raise SystemExit("Missing service build targets: " + ", ".join(sorted(required - available)))

dockerfile = (root / "Dockerfile").read_text()
native_stage = dockerfile[dockerfile.index("FROM "):].split("\nFROM ", 1)[0]
copies = [line for line in native_stage.splitlines() if line.startswith("COPY ")]
if not copies:
    raise SystemExit("No native-build COPY instructions found")

with tempfile.TemporaryDirectory(prefix="meta-ontology-context-") as temporary:
    directory = Path(temporary)
    probe = directory / "Dockerfile"
    probe.write_text("FROM scratch\nWORKDIR /work\n" + "\n".join(copies) + "\n")
    exported = directory / "context"
    subprocess.run(
        ["docker", "buildx", "build", "--file", str(probe),
         "--output", f"type=local,dest={exported}", str(root)],
        check=True,
    )
    metadata = subprocess.check_output(
        ["cargo", "metadata", "--offline", "--locked", "--no-deps",
         "--format-version", "1", "--manifest-path", str(exported / "work/Cargo.toml")],
        text=True,
    )
    targets = [target for package in json.loads(metadata)["packages"]
               for target in package["targets"] if "test" not in target["kind"]]
    missing = [target["src_path"] for target in targets if not Path(target["src_path"]).is_file()]
    if missing:
        raise SystemExit("Missing Cargo sources in Docker context:\n" + "\n".join(missing))
    print(f"Docker context contains all {len(targets)} non-test Cargo targets")

"""Fail when a selected job fails, is cancelled, or never runs."""

import json
import os

jobs = json.loads(os.environ["JOBS"])
event = os.environ["EVENT"]
main = os.environ["REF"] == "refs/heads/main"
mode = os.environ["MODE"]
draft = event == "pull_request" and os.environ.get("DRAFT") == "true"
changes = jobs.get("detect-changes", {}).get("outputs", {})
required = set()

if event != "workflow_dispatch":
    required.add("detect-changes")
if event == "pull_request":
    required.add("version-check")
    if changes.get("any-code-changed") == "true":
        required.add("changelog")
else:
    required.add("dependency-audit")

if event != "pull_request" or changes.get("runtime-changed") == "true":
    required.update(("lint", "test", "kernel-parity"))
    if not draft:
        required.update(("installed-package", "build"))
if changes.get("docs-changed") == "true":
    required.add("lint")
if event != "pull_request" or changes.get("words-changed") == "true":
    required.add("ontology-coverage")
if event != "pull_request" or not draft and any(
    changes.get(key) == "true" for key in ("rust-changed", "tooling-changed")
):
    required.add("coverage")

if event == "push":
    required.update(("auto-release", "pages-artifact", "deploy-docs", "crates-preflight", "npm-preflight"))
if event == "workflow_dispatch":
    if mode in {"instant", "bootstrap", "bootstrap-npm", "npm"} and not main:
        raise SystemExit("::error::Run this publishing mode on the main branch.")
    required.update({
        "instant": ("manual-release", "pages-artifact", "deploy-docs", "crates-preflight", "npm-preflight"),
        "bootstrap": ("bootstrap-release", "crates-preflight"),
        "bootstrap-npm": ("npm-preflight", "publish-js"),
        "npm": ("npm-preflight", "publish-js"),
        "changelog-pr": ("changelog-pr",),
    }.get(mode, ()))

if any(
    jobs.get(name, {}).get("outputs", {}).get("released-version")
    for name in ("auto-release", "manual-release")
):
    required.update(("release-javascript", "publish-js"))

failures = []
for name in sorted(jobs.keys() | required):
    result = jobs.get(name, {}).get("result", "missing")
    if result == "success" or (result == "skipped" and name not in required):
        continue
    failures.append(f"{name} concluded {result}")
for failure in failures:
    print(f"::error::{failure}")
if failures:
    raise SystemExit(1)
if draft:
    print("::notice::Draft validation selected. Mark the pull request ready for full validation.")
print("All expected jobs passed.")

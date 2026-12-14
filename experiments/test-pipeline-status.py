"""Feed representative GitHub job results to the real aggregate gate."""

import json
import os
from pathlib import Path
import subprocess
import sys
import unittest

SCRIPT = Path(__file__).resolve().parents[1] / "scripts/check-pipeline-status.py"
PR_JOBS = (
    "detect-changes changelog version-check lint ontology-coverage test "
    "kernel-parity installed-package coverage build"
).split()
RELEASE_JOBS = (
    "dependency-audit auto-release manual-release bootstrap-release changelog-pr "
    "crates-preflight npm-preflight publish-js release-javascript pages-artifact deploy-docs"
).split()


class PipelineStatus(unittest.TestCase):
    def run_gate(self, jobs, event="pull_request", ref="refs/pull/31/merge", mode="", draft="false"):
        return subprocess.run(
            [sys.executable, SCRIPT],
            env={**os.environ, "JOBS": json.dumps(jobs), "EVENT": event,
                 "REF": ref, "MODE": mode, "DRAFT": draft},
            capture_output=True,
            text=True,
            check=False,
            timeout=5,
        )

    def test_docs_only_pr_allows_runtime_skips(self):
        jobs = {name: {"result": "skipped"} for name in PR_JOBS + RELEASE_JOBS}
        for name in ("detect-changes", "version-check", "lint"):
            jobs[name]["result"] = "success"
        jobs["detect-changes"]["outputs"] = {"docs-changed": "true"}
        self.assertEqual(self.run_gate(jobs).returncode, 0)
        jobs["detect-changes"]["outputs"]["runtime-changed"] = "true"
        failed = self.run_gate(jobs)
        self.assertEqual(failed.returncode, 1)
        self.assertIn("kernel-parity concluded skipped", failed.stdout)

    def test_failure_is_reported_even_if_job_was_optional(self):
        jobs = {name: {"result": "success"} for name in PR_JOBS}
        jobs["coverage"]["result"] = "failure"
        failed = self.run_gate(jobs)
        self.assertEqual(failed.returncode, 1)
        self.assertIn("coverage concluded failure", failed.stdout)

    def test_draft_runs_runtime_checks_without_heavy_jobs(self):
        jobs = {name: {"result": "success"} for name in PR_JOBS}
        jobs["detect-changes"]["outputs"] = {"runtime-changed": "true", "rust-changed": "true"}
        for name in ("installed-package", "coverage", "build"):
            jobs[name]["result"] = "skipped"
        self.assertEqual(self.run_gate(jobs, draft="true").returncode, 0)
        self.assertEqual(self.run_gate(jobs).returncode, 1)

    def test_publish_is_required_for_a_created_release(self):
        jobs = {name: {"result": "success"} for name in PR_JOBS + RELEASE_JOBS}
        jobs["auto-release"]["outputs"] = {"released-version": "0.19.1"}
        jobs["publish-js"]["result"] = "skipped"
        failed = self.run_gate(jobs, event="push", ref="refs/heads/main")
        self.assertEqual(failed.returncode, 1)
        self.assertIn("publish-js concluded skipped", failed.stdout)

    def test_publish_dispatch_requires_main(self):
        failed = self.run_gate({}, event="workflow_dispatch", mode="npm")
        self.assertEqual(failed.returncode, 1)
        self.assertIn("main branch", failed.stderr)


if __name__ == "__main__":
    unittest.main()

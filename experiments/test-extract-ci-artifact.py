"""Check the named artifact layout without contacting GitHub."""

from pathlib import Path
import stat
import subprocess
import sys
from tempfile import TemporaryDirectory
import unittest
import zipfile

SCRIPT = Path(__file__).resolve().parents[1] / "scripts" / "extract-ci-artifact.py"


class ExtractArtifactTest(unittest.TestCase):
    def setUp(self):
        temp = TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.raw = self.root / "raw"
        self.raw.mkdir()
        self.dest = self.root / "output"

    def extract(self, *names):
        with zipfile.ZipFile(self.raw / "artifact.zip", "w") as archive:
            for name in names:
                archive.writestr(name, "content")
        return subprocess.run(
            [sys.executable, SCRIPT, self.raw, self.dest], capture_output=True, timeout=5
        )

    def test_extracts_named_archive_and_nested_files(self):
        result = self.extract("index.html", "assets/script.js")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual((self.dest / "assets/script.js").read_text(), "content")

    def test_rejects_traversal_and_case_collisions_before_writing(self):
        for names in [("index.html", "../escape"), ("index.html", "INDEX.html")]:
            with self.subTest(names=names):
                self.assertNotEqual(self.extract(*names).returncode, 0)
                self.assertFalse(self.dest.exists())

    def test_rejects_symlink_members(self):
        member = zipfile.ZipInfo("destination")
        member.create_system = 3
        member.external_attr = (stat.S_IFLNK | 0o777) << 16
        self.assertNotEqual(self.extract(member).returncode, 0)
        self.assertFalse(self.dest.exists())


if __name__ == "__main__":
    unittest.main()

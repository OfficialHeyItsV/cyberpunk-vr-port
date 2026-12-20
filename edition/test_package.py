"""Packaging tests use only a temporary fake payload."""
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
import zipfile

import package


class Packaging(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.tree = self.root / "core"
        self.tree.mkdir()
        self.payload = self.tree / "test.lua"
        self.payload.write_bytes(b"-- test")
        self.manifest = {"core/test.lua": package.sha(self.payload)}
        self.target = self.root / "test.zip"

    def test_clean(self):
        self.assertEqual(set(package.core_manifest(self.root, self.manifest)), {"test.lua"})
        package.write_zip(self.tree, self.target)
        with zipfile.ZipFile(self.target) as z:
            self.assertEqual(z.read("test.lua"), b"-- test")
            self.assertIsNone(z.testzip())

    def test_extra(self):
        (self.tree / "local.txt").write_bytes(b"note")
        with self.assertRaises(SystemExit):
            package.core_manifest(self.root, self.manifest)

    def test_digest(self):
        self.payload.write_bytes(b"changed")
        with self.assertRaises(SystemExit):
            package.require(self.payload, self.manifest["core/test.lua"])

    def test_no_overwrite(self):
        self.target.write_bytes(b"keep")
        with self.assertRaises(FileExistsError):
            package.write_zip(self.tree, self.target)
        self.assertEqual(self.target.read_bytes(), b"keep")

    def test_rejected_path(self):
        self.payload.write_bytes(b"C:" + bytes([92]) + b"Users" + bytes([92]) + b"testuser" + bytes([92]) + b"private")
        with self.assertRaises(SystemExit):
            package.write_zip(self.tree, self.target)
        self.assertFalse(self.target.exists())

    def test_validation_failure(self):
        with patch.object(zipfile.ZipFile, "testzip", return_value="test.lua"):
            with self.assertRaises(SystemExit):
                package.write_zip(self.tree, self.target)
        self.assertEqual(list(self.root.iterdir()), [self.tree])

    def test_io_failure(self):
        with patch.object(zipfile.ZipFile, "write", side_effect=OSError("fixture")):
            with self.assertRaises(OSError):
                package.write_zip(self.tree, self.target)
        self.assertEqual(list(self.root.iterdir()), [self.tree])


if __name__ == "__main__":
    unittest.main()

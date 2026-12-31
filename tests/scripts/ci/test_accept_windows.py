import hashlib
import json
from pathlib import Path
import runpy
import tempfile
import unittest
import zipfile

accept = runpy.run_path("scripts/ci/accept-windows.py")["accept"]
lock = json.loads(Path("vendor/ENGINE.lock").read_text())
tag = "v1.2.3-beta.0"
name = "Ossia_1.2.3-beta.0_x64-setup.exe"
env = dict(GITHUB_SHA="a"*40, GITHUB_REF_NAME=tag, BINDING="b"*64, DOCS_HASH="c"*64)
receipt = dict(sha=env["GITHUB_SHA"], tag=tag, binding=env["BINDING"], docs=env["DOCS_HASH"],
               engines=[lock["targets"]["mingw-x86_64"]["engineBuildId"]])
exe = b"MZ" + bytes(58) + (64).to_bytes(4, "little") + b"PE\0\0"
sums = f"{hashlib.sha256(exe).hexdigest()}  {name}\r\n"


class WindowsCandidate(unittest.TestCase):
    def verify(self, changes=None, inputs=env, valid=False):
        files = {name: exe, "SHA256SUMS": sums, "request.json": json.dumps(receipt)}
        with tempfile.TemporaryDirectory() as folder:
            archive = Path(folder) / "candidates.zip"
            dest = Path(folder) / "verified/windows"
            with zipfile.ZipFile(archive, "w") as bundle:
                for key, value in (files | (changes or {})).items():
                    if value is not None:
                        bundle.writestr(key, value)
            if valid:
                accept(archive, dest, inputs, lock)
                self.assertEqual(sorted(p.name for p in dest.iterdir()), [name, "SHA256SUMS"])
                self.assertEqual((dest / name).read_bytes(), exe)
                self.assertEqual((dest / "SHA256SUMS").read_text(), sums.replace("\r", ""))
            else:
                with self.assertRaises(ValueError):
                    accept(archive, dest, inputs, lock)
                self.assertFalse(dest.exists())

    def test_controller_and_tag(self):
        self.verify(valid=True)
        self.verify(inputs=dict(env, GITHUB_REF_NAME="main", CANDIDATE_TAG=tag), valid=True)

    def test_identity(self):
        for field in receipt:
            self.verify({"request.json": json.dumps(receipt | {field: "other"})})

    def test_archive(self):
        for changes in ({name: None}, {name: exe + b"change"}, {name: b"MZ"},
                        {"../extra": b"bad"}, {"request.json": " " * 4097},
                        {"SHA256SUMS": sums + sums}, {"SHA256SUMS": None}):
            self.verify(changes)


if __name__ == "__main__":
    unittest.main()

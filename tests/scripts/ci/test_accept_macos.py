from contextlib import redirect_stdout
import hashlib
from io import StringIO
import json
from pathlib import Path
import runpy
import tempfile
import unittest
import zipfile

controller = runpy.run_path("scripts/ci/accept-macos.py")
accept = controller["accept"]
stage = runpy.run_path("scripts/ci/hosted-candidate.py")["stage"]
arches = ["arm64", "x86_64"]
lock = {"targets": {"darwin-" + a: {"engineBuildId": a} for a in arches}}
env = {"GITHUB_SHA": "abc", "GITHUB_REF_NAME": "v1.2.3", "BINDING": "request", "DOCS_HASH": "docs"}


class CandidateTest(unittest.TestCase):
    def check(self, selected, corrupt=None, **changes):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            archive = root / "test.zip"
            with zipfile.ZipFile(archive, "w") as z:
                receipt = dict(sha="abc", tag="v1.2.3", binding="request", docs="docs", engines=arches)
                z.writestr("request.json", json.dumps({**receipt, **changes}))
                for arch in selected:
                    cpu = "aarch64" if arch == "arm64" else arch
                    sums = ""
                    for ext in ["app.zip", "dmg"]:
                        name = f"ossia_1.2.3_{cpu}-apple-darwin.{ext}"
                        data = name.encode()
                        sums += f"{hashlib.sha256(data).hexdigest()}  {name}\n"
                        z.writestr(arch + "/" + name, b"bad" if corrupt == arch else data)
                    z.writestr(arch + "/SHA256SUMS", sums)
            return accept(archive, root / "output", env, lock)

    def test_independent_fallback(self):
        self.assertEqual(self.check(arches), arches)
        self.assertEqual(self.check([]), [])
        for arch in arches:
            self.assertEqual(self.check([arch]), [arch])
            with redirect_stdout(StringIO()) as output:
                accepted = self.check(arches, corrupt=arch)
            self.assertEqual(accepted, [other for other in arches if other != arch])
            self.assertEqual(output.getvalue(), f"::warning::Rejected {arch} candidate\n")

    def test_combine_verified_pairs_and_reject_duplicate_architecture(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            incoming = root / "incoming"
            docs = root / "vendor/docs/lilypond/fixture"
            docs.mkdir(parents=True)
            (root / "vendor/ENGINE.lock").write_text(json.dumps(dict(lock, version="fixture")))
            (docs / "manifest.json").write_text(json.dumps({"contentHash": "docs"}))
            for arch in arches:
                folder = root / "artifacts" / ("macos-" + arch)
                folder.mkdir(parents=True)
                cpu = "aarch64" if arch == "arm64" else arch
                sums = ""
                for suffix in ["app.zip", "dmg"]:
                    name = f"ossia_1.2.3_{cpu}-apple-darwin.{suffix}"
                    (folder / name).write_bytes(name.encode())
                    sums += f"{hashlib.sha256(name.encode()).hexdigest()}  {name}\n"
                (folder / "SHA256SUMS").write_text(sums)
                dest = incoming / arch
                dest.mkdir(parents=True)
                stage(dict(env, GITHUB_REF_NAME="main", CANDIDATE_TAG="v1.2.3",
                           TARGET="darwin-" + arch), root, dest)
            combine = controller["accept_all"]
            self.assertEqual(combine(incoming, root / "accepted", env, lock), arches)
            with self.assertRaises(ValueError):
                combine(incoming, root / "stale", dict(env, DOCS_HASH="stale"), lock)
            (incoming / "candidates.zip").write_bytes((incoming / "arm64/candidates.zip").read_bytes())
            with self.assertRaisesRegex(ValueError, "Duplicate"):
                combine(incoming, root / "duplicates", env, lock)

    def test_reject_wrong_request(self):
        for key in ["sha", "tag", "binding", "docs", "engines"]:
            with self.assertRaises(ValueError):
                self.check(arches, **{key: "other"})


if __name__ == "__main__":
    unittest.main()

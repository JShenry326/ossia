"""Verify a private Windows package before handing it to the tag workflow."""

import hashlib
import json
import os
from pathlib import Path
import re
import stat
import tempfile
import zipfile


def accept(archive, destination, env, lock):
    tag = env.get("CANDIDATE_TAG") or env["GITHUB_REF_NAME"]
    if not re.fullmatch(r"v[0-9]+\.[0-9]+\.[0-9]+(-beta\.[0-9]+)?", tag):
        raise ValueError("Invalid version")
    expected = {
        "sha": env["GITHUB_SHA"],
        "tag": tag,
        "binding": env["BINDING"],
        "docs": env["DOCS_HASH"],
        "engines": [lock["targets"]["mingw-x86_64"]["engineBuildId"]],
    }
    name = f"Ossia_{tag[1:]}_x64-setup.exe"
    limits = {"request.json": 4096, "SHA256SUMS": 1024, name: 512 * 1024 * 1024}
    with zipfile.ZipFile(archive) as bundle:
        if sorted(bundle.namelist()) != sorted(limits):
            raise ValueError("Unexpected candidate set")
        for entry in bundle.infolist():
            if (stat.S_IFMT(entry.external_attr >> 16) not in (0, stat.S_IFREG)
                    or not 0 < entry.file_size <= limits[entry.filename]):
                raise ValueError("Invalid archive entry")
        if json.loads(bundle.read("request.json")) != expected:
            raise ValueError("Candidate metadata mismatch")
        destination.parent.mkdir(exist_ok=True, parents=True)
        with tempfile.TemporaryDirectory(dir=destination.parent) as staging:
            installer = Path(staging) / name
            digest = hashlib.sha256()
            with bundle.open(name) as src, installer.open("xb") as out:
                while data := src.read(1024 * 1024):
                    digest.update(data)
                    out.write(data)
            with installer.open("rb") as exe:
                if exe.read(2) != b"MZ":
                    raise ValueError("Missing executable header")
                exe.seek(60)
                exe.seek(int.from_bytes(exe.read(4), "little"))
                if exe.read(4) != b"PE\0\0":
                    raise ValueError("Missing PE header")
            checksum = f"{digest.hexdigest()}  {name}"
            if bundle.read("SHA256SUMS").decode().splitlines() != [checksum]:
                raise ValueError("Checksum mismatch")
            destination.mkdir()
            installer.rename(destination / name)
            (destination / "SHA256SUMS").write_text(checksum + "\n")


if __name__ == "__main__":
    root = Path(os.environ["RUNNER_TEMP"])
    accept(root / "candidates.zip", root / "verified/windows", os.environ,
           json.loads(Path("vendor/ENGINE.lock").read_text()))

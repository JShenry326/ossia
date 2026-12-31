"""Return one hosted installer set using the private worker's receipt format."""

import json
import os
from pathlib import Path
import runpy
import zipfile


def stage(env, root, output):
    target = env["TARGET"]
    windows = target == "mingw-x86_64"
    arch = "windows" if windows else target.removeprefix("darwin-")
    folder = "windows-x86_64" if windows else f"macos-{arch}"
    source = root / "artifacts" / folder
    lock = json.loads((root / "vendor/ENGINE.lock").read_text())
    docs = root / "vendor/docs/lilypond" / lock["version"] / "manifest.json"
    engines = [target] if windows else ["darwin-arm64", "darwin-x86_64"]
    receipt = {
        "sha": env["GITHUB_SHA"],
        "tag": env["CANDIDATE_TAG"],
        "binding": env["BINDING"],
        "docs": json.loads(docs.read_text())["contentHash"],
        "engines": [lock["targets"][key]["engineBuildId"] for key in engines],
    }
    archive = output / "candidates.zip"
    prefix = "" if windows else arch + "/"
    with zipfile.ZipFile(archive, "x") as bundle:
        bundle.writestr("request.json", json.dumps(receipt))
        for item in source.iterdir():
            if item.name == "SHA256SUMS" or item.name.endswith((".exe", ".app.zip", ".dmg")):
                bundle.write(item, prefix + item.name)
    platform = "windows" if windows else "macos"
    accept = runpy.run_path(str(Path(__file__).with_name(f"accept-{platform}.py")))["accept"]
    destination = output / "verified"
    if windows:
        accept(archive, destination / "windows", env, lock)
    elif accept(archive, destination, env, lock) != [arch]:
        raise ValueError("Missing verified macOS pair")


if __name__ == "__main__":
    stage(os.environ, Path.cwd(), Path(os.environ["RUNNER_TEMP"]))

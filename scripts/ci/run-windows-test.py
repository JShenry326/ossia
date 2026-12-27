"""Cargo target runner for the Windows workspace test step."""

import re
import subprocess
import sys
from pathlib import Path

executable, *args = sys.argv[1:]
# Only the audio export tests can run concurrently in this job.
threads = 4 if re.fullmatch(r"audio-[0-9a-f]+", Path(executable).stem) else 1
if threads > 1:
    print(f"Running audio export tests with {threads} threads", flush=True)
sys.exit(subprocess.call([executable, *args, f"--test-threads={threads}"]))

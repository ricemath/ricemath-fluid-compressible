import subprocess
import sys
from pathlib import Path
ROOT = Path(".")
target = str(ROOT)
subprocess.run(["cargo", "--offline", "--quiet", "metadata", "--no-deps"], check=True, cwd=ROOT)
subprocess.run(["cargo", "build", "--target-dir", target, "--manifest-path", target], check=True)
subprocess.run([sys.executable, "-c", "x", target], check=True)

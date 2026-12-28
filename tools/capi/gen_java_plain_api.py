"""Write tests/data/java_plain_api.txt: the public static signatures of the plain Java binding.

The rows come from the file as it was before the measured overloads were added (git revision given
as the first argument, default b8ee4c98^). The Java compatibility test compares them with the
current binding. Standard library only.
"""

import re
import subprocess
import sys
from pathlib import Path

REV = sys.argv[1] if len(sys.argv) > 1 else "b8ee4c98^"
PATH = "java/src/main/java/com/ricemath/fluidcompressible/FluidCompressible.java"
text = subprocess.run(
    ["git", "show", f"{REV}:{PATH}"], check=True, capture_output=True, text=True
).stdout
rows = []
for m in re.finditer(
    (
        "public static "
        "(double|float|int|long|boolean|String|void|FluidCompressible"
        "Exception\\.Kind) (\\w+)\\(([^)]*)\\)"
    ),
    text,
):
    params = ",".join(p.strip().rsplit(" ", 1)[0] for p in m.group(3).split(",") if p.strip())
    rows.append(f"{m.group(1).rsplit('.', 1)[-1]} {m.group(2)}({params})")
Path("tests/data/java_plain_api.txt").write_text("".join(r + "\n" for r in sorted(rows)))

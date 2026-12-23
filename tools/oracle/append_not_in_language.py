"""One-off: add the new _u and _propagate names to each 'Not in this language:' line."""
import sys

BASES = [
    "fanno_mach_from_friction_parameter",
    "fanno_mach_from_total_pressure_ratio",
    "fanno_mach_from_temperature_ratio",
    "fanno_mach_from_pressure_ratio",
    "isentropic_mach_from_temperature_ratio",
]
for path in sys.argv[1:]:
    lines = open(path, encoding="utf-8").read().split("\n")
    for i, line in enumerate(lines):
        if line.startswith("Not in this language:"):
            for b in BASES:
                for suf in ("_u", "_propagate"):
                    if b + suf not in line:
                        line += ", " + b + suf
            lines[i] = line
    open(path, "w", encoding="utf-8").write("\n".join(lines))

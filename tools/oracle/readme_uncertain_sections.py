"""One-off: add README.md sections for the _u and _propagate forms of the 5 inverse functions."""
import re

FUNCS = [
    ("fanno_mach_from_friction_parameter", True, "the friction parameter"),
    ("fanno_mach_from_total_pressure_ratio", True, "the total pressure ratio"),
    ("fanno_mach_from_temperature_ratio", False, "the temperature ratio"),
    ("fanno_mach_from_pressure_ratio", False, "the pressure ratio"),
    ("isentropic_mach_from_temperature_ratio", False, "the temperature ratio"),
]
NOTE = (
    "**Uncertain form:** The value has the same bits as the plain result. The result has the warning "
    "`near_limit` when `gamma` or the {what} plus or minus 2 standard deviations leaves its range. "
    "A corner gives the result with the warning; a jump or a point without a finite slope gives the output "
    "as unavailable with a reason. See docs/uncertainty-scope.md."
)


def sections(name, branch, what):
    reg_arg = "    regime: Regime,\n" if branch else ""
    reg_vals = "[`Regime`]" if branch else ""
    u = (
        f"### `{name}_u`\n\n**In plain words:** Gives the same Mach number as [{name}](#{name}) "
        "and also the standard deviation that the standard deviations of the inputs cause. "
        f"Use it when gamma or {what} is a measured number.\n\n**Call:**\n\n```rust\n"
        f"pub fn {name}_u<T: Float>(\n    gamma: Measured<T>,\n    value: Measured<T>,\n{reg_arg}"
        ") -> Result<Uncertain<T>, UncertainError>\n```\n\n" + NOTE.format(what=what) + "\n\n"
    )
    p = (
        f"### `{name}_propagate`\n\n**In plain words:** Gives the same Mach number as [{name}](#{name}) "
        "from arrays of values and standard deviations, with an optional correlation matrix, "
        "and also the full gradient. Use it when inputs are linked.\n\n**Call:**\n\n```rust\n"
        f"pub fn {name}_propagate<T: Float>(\n    values: [T; 2],\n    std_devs: [T; 2],\n"
        f"    correlation: Option<&[[T; 2]; 2]>,\n{reg_arg}"
        ") -> Result<Propagated<T, 2>, UncertainError>\n```\n\n" + NOTE.format(what=what) + "\n\n"
    )
    return u + p


text = open("README.md", encoding="utf-8").read()
for name, branch, what in FUNCS:
    m = re.search(r"^### `%s`\n" % name, text, re.M)
    nxt = re.compile(r"^### ", re.M).search(text, m.end())
    pos = nxt.start() if nxt else len(text)
    text = text[:pos] + sections(name, branch, what) + text[pos:]
open("README.md", "w", encoding="utf-8").write(text)

"""Generate measured scalar forms and fixed-seed Monte Carlo tests; --check verifies them."""

import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEAD = "// Written by tools/gen_uncertain_rest.py from tools/uncertain_rest.tsv. Do not edit.\n"
CRATE = "ricemath_fluid_compressible"


def signature(module: str, name: str) -> tuple[list[str], int, str]:
    """Read the generic plain function signature, including tuple and struct outputs."""
    text = (ROOT / f"src/{module}.rs").read_text()
    match = re.search(
        r"\npub fn " + name + r"<T: Float>\((.*?)\) -> Result<(.*?), Error> \{",
        text,
        re.DOTALL,
    )
    if not match:
        msg = f"{module}::{name}: signature not found"
        raise SystemExit(msg)
    params = [p.strip().split(":")[0] for p in match[1].split(",") if p.strip()]
    result = match[2]
    fields = {
        "IsothermalFlow<T>": ["mass_flux", "outlet_pressure"],
        "AdiabaticFlow<T>": [
            "mass_flux",
            "mach1",
            "mach2",
            "temperature2",
            "outlet_pressure",
        ],
    }.get(result, [])
    count = len(fields) or (result.count("T") if result.startswith("(") else 1)
    extract = (
        ", ".join(f"r.{f}" for f in fields)
        if fields
        else ", ".join(f"r.{i}" for i in range(count))
        if count > 1
        else "r"
    )
    return params, count, extract


TEST_HEAD = """//! Fixed-seed Monte Carlo checks for the measured forms.
use ricemath_fluid_compressible as fluid;
use fluid::Float;
use fluid::uncertain::Measured;
struct Random(u64);
impl Random {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        f64::from(u32::try_from((z ^ (z >> 31)) >> 32).unwrap()) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (1.0 - self.unit(), self.unit());
        libm::sqrt(-2.0 * libm::log(a)) * libm::cos(core::f64::consts::TAU * b)
    }
}
fn m(v: f64, s: f64) -> Measured<f64> { Measured::new(v, s).unwrap() }
fn m32(v: f64, s: f64) -> Measured<f32> {
    Measured::new(f32::from_f64(v), f32::from_f64(s)).unwrap()
}
fn check<const N: usize, const M: usize>(
    name: &str, x: [f64; N], u: [f64; N],
    f: impl Fn(&[f64; N]) -> [f64; M], got: [(f64, f64); M],
) {
    let mut random = Random(20_261_226);
    let centre = f(&x);
    let (mut sum, mut square) = ([0.0; M], [0.0; M]);
    let n = 4000.0;
    for _ in 0..4000 {
        let mut y = x;
        for (a, s) in y.iter_mut().zip(&u) { *a += s * random.normal(); }
        for (j, v) in f(&y).iter().enumerate() {
            let d = v - centre[j]; sum[j] += d; square[j] += d * d;
        }
    }
    for j in 0..M {
        let spread = libm::sqrt((square[j] - sum[j] * sum[j] / n) / (n - 1.0));
        assert_eq!(got[j].0.to_bits(), centre[j].to_bits(), "{name}: value {j}");
        assert!(
            (got[j].1 - spread).abs() <= 0.05 * spread + 1e-300,
            "{name}: result {j}: {} and {spread}", got[j].1,
        );
    }
}
"""


def grouped(match: re.Match[str]) -> str:
    """Group the integral and fractional parts of long Rust literals."""
    text = match[0]
    integer, dot, fraction = text.partition(".")
    fraction = "_".join(fraction[i : i + 3] for i in range(0, len(fraction), 3))
    return f"{int(integer):_}" + dot + fraction


def analytic(name: str, params: list[str], names: str) -> str | None:
    """Use the crate's analytic propagation for the short product and quotient rules."""
    gradients = {
        "compression_power": "[molar_flow, work_per_mol]",
        "compression_power_mass": (
            "[mass_flow / molar_mass, -work_per_mol * mass_flow / (molar_mass * "
            "molar_mass), work_per_mol / molar_mass]"
        ),
        "specific_impulse": (
            "[characteristic_velocity / (196133.0 / 20000.0), thrust_coefficient / "
            "(196133.0 / 20000.0)]"
        ),
        "volumetric_flow_at_reference": (
            "[gas_constant * reference_temperature / reference_pressure, mass_flow * "
            "reference_temperature / reference_pressure, -mass_flow * gas_constant * "
            "reference_temperature / (reference_pressure * reference_pressure), "
            "mass_flow * gas_constant / reference_pressure]"
        ),
    }
    if name not in gradients:
        return None
    limits = ["Some((0.0, true))"] * len(params)
    if name == "specific_impulse":
        limits[0] = "None"
    if name == "volumetric_flow_at_reference":
        limits[0] = "Some((0.0, false))"
    return f"""
    let inputs = [{", ".join(params)}];
    let [{", ".join(params)}] = inputs.map(|m| m.value().to_f64());
    Ok(crate::uncertain::finish(plain_result[0], {gradients[name]},
        inputs.map(|m| m.value()), inputs.map(|m| m.std_dev()), None,
        [{names}], [{", ".join(limits)}])?.output)
"""


def main() -> int:
    """Render wrappers and tests from their reproducible input examples."""
    source = [
        HEAD,
        """//! Measured forms with checked numerical slopes for independent inputs.
use crate::Float;
use crate::numeric_slope::std_devs;
use crate::uncertain::{Measured, Uncertain, UncertainError};
""",
    ]
    tests = [HEAD, TEST_HEAD]
    number = 0
    for line in (ROOT / "tools/uncertain_rest.tsv").read_text().splitlines():
        if not line.strip() or line.startswith("#"):
            continue
        path, values, deviations = line.split("\t")
        module, name = path.split("::")
        params, count, extract = signature(module, name)
        values, deviations = values.split(";"), deviations.split(";")
        if len(params) != len(values) or len(values) != len(deviations):
            msg = f"{path}: argument count mismatch"
            raise SystemExit(msg)
        n = len(params)
        args = ", ".join(f"{p}: Measured<T>" for p in params)
        plain = ", ".join(f"{p}.value()" for p in params)
        deref = ", ".join(f"*{p}" for p in params)
        value = ", ".join(f"{p}.value().to_f64()" for p in params)
        sd = ", ".join(f"{p}.std_dev().to_f64()" for p in params)
        names = ", ".join(f'"{p}"' for p in params)
        example = ", ".join(
            f"m({v}, {d})" for v, d in zip(values, deviations, strict=True)
        )
        out = "Uncertain<T>" if count == 1 else f"[Uncertain<T>; {count}]"
        finish = (
            "let [d] = spread; Ok(Uncertain { value: plain_result[0], "
            "std_dev: T::from_f64(d), warning })"
            if count == 1
            else "let mut out = plain_result.map(|value| Uncertain { "
            "value, std_dev: T::ZERO, warning }); "
            "for (o, d) in out.iter_mut().zip(spread) { o.std_dev = T::from_f64(d); } Ok(out)"
        )
        propagation = analytic(name, params, names)
        if propagation is None:
            propagation = f"""
    let (spread, warning) = std_devs(
        |[{", ".join(params)}]: &[f64; {n}]| crate::{path}({deref}).ok().map(|r| [{extract}]),
        &[{names}], &[{value}], &[{sd}],
    )?;
    {finish}
"""
        source.append(f"""
/// [`{name}`](crate::{path}) for independent measured inputs.
///
/// Units, ranges and the order of returned real fields follow the plain function.
/// Discrete fields are omitted. Product rules use analytic derivatives; other
/// slopes are checked central differences.
/// Precision: plain value in caller precision, slopes in f64 with one rounding.
///
/// # Errors
/// Errors of the plain function, or no single finite slope at the input.
///
/// # Example
/// ```
/// use {CRATE}::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = {CRATE}::uncertain_rest::{name}_u({example}).unwrap();
/// assert!({"r" if count == 1 else "r[0]"}.std_dev >= 0.0);
/// ```
///
/// # References
///
/// - Kind: definition. Derivation or definition: `docs/methods/uncertain-rest.md#{name}_u`.
pub fn {name}_u<T: Float>({args}) -> Result<{out}, UncertainError> {{
    let plain_result = {{ let r = crate::{path}({plain})?; [{extract}] }};
{propagation}}}
""")
        got = (
            "[(output.value, output.std_dev)]"
            if count == 1
            else "output.map(|r| (r.value, r.std_dev))"
        )
        tests.append(f"""
#[test]
fn {name}_u_agrees_with_monte_carlo() {{
    use {CRATE}::{module}::{name} as plain;
    use {CRATE}::uncertain_rest::{name}_u as measured;
    let x = [{", ".join(values)}];
    let u = [{", ".join(deviations)}];
    let [{", ".join(params)}] = core::array::from_fn(|i| m(x[i], u[i]));
    let output = measured({", ".join(params)}).unwrap();
    let f = |[{", ".join(params)}]: &[f64; {n}]| {{ let r = plain({deref}).unwrap(); [{extract}] }};
    check("{name}", x, u, f, {got});
    let [{", ".join(params)}] = core::array::from_fn(|i| m32(x[i], u[i]));
    let output = measured({", ".join(params)}).unwrap();
    let expected = {{ let r = plain({plain}).unwrap(); [{extract}] }};
    for (got, expected) in {"[output]" if count == 1 else "output"}.into_iter().zip(expected) {{
        assert_eq!(got.value.to_bits(), expected.to_bits());
        assert!(got.std_dev.is_finite() && got.std_dev >= 0.0);
    }}
}}
""")
        aliases = {p: f"a{i}" for i, p in enumerate(params)}
        tests[-1] = re.sub(
            r"\b(" + "|".join(params) + r")\b",
            lambda m, aliases=aliases: aliases[m[0]],
            tests[-1],
        )
        number += 1
    tests.append("""
fn pipeline_input<T: Copy>(x: &[T; 12]) -> fluid::pipeline::PipelineInput<T> {
    let [sg, t_avg, length, diameter, p1, p2, z_avg, efficiency, viscosity, t_std, p_std, _] = *x;
    fluid::pipeline::PipelineInput {
        sg, t_avg, length, diameter, p1, p2, z_avg, efficiency, viscosity, t_std, p_std
    }
}
""")
    pipeline_tests = []
    for name in (
        "pipeline_inlet_pressure",
        "pipeline_outlet_pressure",
        "pipeline_length",
        "pipeline_diameter",
    ):
        body = f"""
#[test]
fn {name}_u_agrees_with_monte_carlo() {{
    use fluid::pipeline::PipelineFormula;
    let x = [0.6, 300.0, 1000.0, 0.3, 500000.0, 400000.0, 0.9, 0.9, 0.00001, 288.7, 101325.0, 2.0];
    let u = x.map(|v| v * 0.001);
    for formula in [
        PipelineFormula::Weymouth, PipelineFormula::PanhandleA, PipelineFormula::PanhandleB,
        PipelineFormula::SpitzglassHigh, PipelineFormula::Oliphant, PipelineFormula::Fritzsche,
        PipelineFormula::Muller, PipelineFormula::Igt,
    ] {{
        let input = pipeline_input(&core::array::from_fn(|i| m(x[i], u[i])));
        let r = fluid::pipeline::{name}_u(formula, &input, m(x[11], u[11])).unwrap();
        let f = |x: &[f64; 12]| [
            fluid::pipeline::{name}(formula, &pipeline_input(x), x[11]).unwrap()
        ];
        check("{name}", x, u, f, [(r.value, r.std_dev)]);
        let input32 = pipeline_input(&core::array::from_fn(|i| m32(x[i], u[i])));
        let plain32 = pipeline_input(&x.map(f32::from_f64));
        let r32 = fluid::pipeline::{name}_u(formula, &input32, m32(2.0, 0.002)).unwrap();
        let expected = fluid::pipeline::{name}(formula, &plain32, 2.0_f32).unwrap();
        assert_eq!(r32.value.to_bits(), expected.to_bits());
        assert!(r32.std_dev.is_finite() && r32.std_dev >= 0.0);
    }}
}}
"""
        pipeline_tests.append(body)
    tests.extend(pipeline_tests)
    stale = []
    for path, chunks in (
        ("src/generated/uncertain_rest.rs", source),
        ("tests/uncertain_rest.rs", tests),
    ):
        body = "".join(chunks)
        if path.startswith("tests/"):
            body = body.replace(CRATE + "::", "fluid::")
        final = subprocess.run(
            ["/usr/bin/env", "rustfmt", "--edition", "2024", "--emit", "stdout"],
            input=re.sub(r"\b(\d{5,})(\.\d*)?|\b(\d+)\.(\d{5,})", grouped, body),
            capture_output=True,
            text=True,
            check=True,
        ).stdout
        file = ROOT / path
        if file.exists() and file.read_text() == final:
            continue
        stale.append(path)
        if "--check" not in sys.argv:
            file.write_text(final)
    print(
        f"{number} forms; "
        + (", ".join(stale) or "no file")
        + (" stale" if "--check" in sys.argv else " written")
    )
    return int(bool(stale) and "--check" in sys.argv)


if __name__ == "__main__":
    raise SystemExit(main())

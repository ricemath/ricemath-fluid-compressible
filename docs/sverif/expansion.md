# Expansion candidates after release 0.1

This is a proposal inventory, not an amendment to PLAN.md or a release commitment.
The release contract remains the 50 functions in src/lib.rs and the 11 implemented
specs. The four draft specs below describe new contracts, not implemented APIs.
All sketches use `T: Float`, `Result<_, Error>`, gamma first where applicable,
caller precision for general algorithms, no allocation, and radians for angles.

Evidence read: PLAN.md (Scope, adjustments 1 and 3, Later, C1–C11 and validation
routes), PROVENANCE.md, docs/sverif/dod.md (D1, D3–D7), src/lib.rs re-exports,
and the existing spec files cited below. Local repository material is licensed
MIT OR Apache-2.0. Formula proposals are mathematical deductions from those
contracts; no upstream implementation is copied or claimed as checked.

SKIPPED: pinned upstream documentation (mpmath 1.3.0, sympy 1.14.0, numpy 2.3.5,
scipy 1.16.3), NACA Report 1135 text/tables, and upstream module/adjacent-module
names and docstrings: no permitted repository copies were available. This session
forbids network access, so no download was attempted. In particular, `fluids` is
named by PLAN.md but has no permitted code-reading entry or pinned version in
PROVENANCE.md. Its reported MIT licence is not a completed source licence check;
no specific upstream function inventory or upstream parity claim follows here.
Only repository-grounded candidates can be scoped without that research.

Source key R means the cited repository contract, MIT OR Apache-2.0, read directly.
N means the plan-named NACA Report 1135, as published, public domain according to
PROVENANCE.md; text unread, locator missing, coverage not independently checked.
V means planned independent oracle use of mpmath 1.3.0 and sympy 1.14.0 for O/S,
numpy 2.3.5 and scipy 1.16.3 for X, all BSD-3-Clause per PROVENANCE.md; no new
licence audit or upstream documentation reading is claimed. No external datasets
are proposed. Any later printed table or empirical coefficient dataset needs its
own recorded source terms and owner check before use.

O means a fresh mpmath 70-digit definition/root solve, X an independent numpy
float64 formula/scipy brentq solve, and P properties, as defined in PLAN.md.
All candidates require O, X and P; P composition alone is not an oracle.
Independent routes must never call Rust or bindings to generate expected values.
For new formulas, a separate authorized oracle/fixture row must precede core work:
write independent formulas and mirror, measure conditioning/tolerance policy,
generate both precisions and MANIFEST, then freeze fixtures for function rows.
No fixture value is entered manually. Existing row restrictions are not waived.

Size is counted in medium (m) rows, each within 40 minutes of model writing plus
separate test work. `core 1–2` means one Rust function, its spec/tests and separately
scoped oracle/fixture work; larger algorithms explicitly need a sizing pass.
`+B` for each new function means C 1, wasm 1, Go pure 1, Go cgo 1, ctypes 1,
and pyo3 1–2 additional m rows (6–7 total); pyo3 includes surface setup if absent,
which D5 of the done bar currently defers. These are budgets, not task-service
statuses. Every surface needs f32/f64, errors, examples and independent replay.
Additional present bindings need a separate coverage decision before release;
no candidate is advertised as meeting the done bar from a Rust-only change.
New module declarations, root exports and inventory/report changes require a
separate integration row; a function row cannot edit those shared files.
For C3/C4 the supplied inlet fixes the connected physical branch; preserving it
adds no ambiguous inverse choice under C5. New pyo3 dependencies/setup need owner
approval before that binding row starts; core dependencies remain libm only.

| Id / kind / owner | Name and Rust signature sketch | User reason and its source | Source / licence | Oracle route | Size (m rows) | Needs; exclusion reason and whether it holds |
|---|---|---|---|---|---|---|
| C1 Convenience / FLUID-3 | `normal_shock_mach_from_pitot_ratio<T: Float>(gamma: T, ratio: T) -> Result<T, Error>` | A user with measured p02/p1 can recover supersonic Mach directly; source: spec/normal_shock.yaml lists this forward ratio but its inverse spec omits it. | R: normal_shock and normal_shock_inverse specs; N; V | O root of independent pitot formula; X brentq; P round trip and monotonicity | core 1–2 +B | Existing solver; derive stable log residual and inverse conditioning; no new dependency or checker. |
| C2 Convenience / FLUID-3 | `oblique_shock_pressure_ratio<T: Float>(gamma: T, mach: T, beta: T) -> Result<T, Error>` | Users calculating oblique-shock loads avoid manually converting to normal Mach; source: spec/oblique_shock.yaml and spec/normal_shock.yaml. | R: those two specs; N; V | O normal-component conservation; X direct pressure formula; P normal limit and weak-wave limit | core 1–2 +B | Reuse domain conventions and normal-shock relation; account for rounding at the Mach angle; no new tool. |
| C3 Convenience / FLUID-3 | `fanno_downstream_mach<T: Float>(gamma: T, mach: T, friction_parameter: T) -> Result<T, Error>` | Users with inlet Mach and 4fL/D obtain outlet Mach without subtracting sonic-distance parameters and choosing a branch; source: spec/fanno.yaml and spec/fanno_inverse.yaml. | R: those specs and PLAN.md C2; N; V | O independent length integral/root; X direct Fanno difference solve; P zero length, composition and choking | core 1–2 +B | Infer branch from inlet, reject passage through choking, stabilize subtraction; no new tool. This is dimensionless Fanno flow, not the deferred dimensional pipe model. |
| C4 Convenience / FLUID-3 | `rayleigh_downstream_mach_from_total_temperature_ratio<T: Float>(gamma: T, mach: T, ratio: T) -> Result<T, Error>` | Users specifying heat addition through T02/T01 avoid computing a star-state target; source: spec/rayleigh.yaml and spec/rayleigh_inverse.yaml. | R: those specs; N; V | O conservation/root at imposed stagnation-temperature change; X direct target solve; P identity, composition and choking | core 1–2 +B | Heating only (ratio >= 1), branch from inlet; preserve identity before products; no new tool. |
| C5 Convenience / FLUID-3 | `isentropic_mass_flux_parameter<T: Float>(gamma: T, mach: T) -> Result<T, Error>` | Nozzle users want dimensionless mass flux directly rather than reciprocal A/A*; source: spec/isentropic.yaml and PLAN.md mass-flux route S. | R: isentropic spec and PLAN.md; N; V | O mass/energy expression; X direct power form; P sonic maximum and reciprocal-area normalization | core 1–2 +B | Decide normalization G sqrt(R T0/gamma)/p0 versus G/G* before writing a spec; no units package. |
| C6 Convenience / FLUID-3 | `isentropic_pressure_ratio_batch<T: Float>(gamma: T, mach: &[T], out: &mut [Result<T, Error>]) -> Result<(), Error>` | Parameter sweeps avoid caller boilerplate while retaining per-input errors; source: repeated scalar use of spec/isentropic.yaml (proposed use, not measured demand). | R: isentropic spec; V | O/X independently generated vector points; P scalar equivalence and length mismatch | core 1–2 +B, ABI design separately sized | Decide slice mismatch, alias and partial-write semantics; C/wasm need pointer/length contracts, pyo3 setup; no allocation or SIMD promise. |
| S1 Sibling / FLUID-3 | `rayleigh_mach_from_temperature_ratio<T: Float>(gamma: T, ratio: T, side: RayleighTemperatureBranch) -> Result<T, Error>` | Users with static temperatures need both roots; source: PLAN.md adjustment 3 and spec/rayleigh.yaml. | R: those contracts; N; V | O roots split at 1/sqrt(gamma); X separate brackets; P double-root meeting | core 2 +B; shared enum row separate | Excluded because the maximum is not sonic: reason still holds; Regime is insufficient, so approve a new branch type first. |
| S2 Sibling / FLUID-3 | `pipe_isothermal_mass_flow<T: Float>(r_specific: T, temperature: T, diameter: T, length: T, darcy_factor: T, inlet_pressure: T, outlet_pressure: T) -> Result<T, Error>` | Pipe users need mass rate from dimensional boundary data; source: PLAN.md adjustment 1 and Later. | R: PLAN.md scope; N coverage unverified; V | O independent momentum integral/root; X separate formula; P pressure direction, dimensions and choking | research 1; core 2–4 then split +B | Deferred for supplied friction factor and independent validation: reason still holds; SI units, absolute pressure, model and critical boundary require research. No friction-crate dependency authorized. |
| S3 Sibling / FLUID-3 | `pipe_adiabatic_outlet_pressure<T: Float>(gamma: T, inlet_mach: T, inlet_pressure: T, darcy_factor: T, length_over_diameter: T) -> Result<T, Error>` | Users want dimensional pressure loss with inlet Mach supplied; source: PLAN.md adjustment 1 and existing Fanno contracts. | R: PLAN.md and fanno specs; N; V | O conservation/Fanno integral; X independent pressure ratios; P zero length and choking | research 1; core 2–3 then split +B | Same pipe exclusion still holds; fix constant-area/constant-factor assumptions and Darcy convention; C3 is a prerequisite, no new dependency. |
| S4 Sibling / FLUID-3 | `conical_shock_cone_angle<T: Float>(gamma: T, mach: T, beta: T) -> Result<T, Error>` | Axisymmetric cone users need a model beyond planar oblique shocks; source: PLAN.md Later, Taylor-Maccoll topic. | R: PLAN.md; N coverage unverified; V | O independent high-precision ODE/event solve; X separately approved ODE route; P zero-strength and conservation limits | research 2; core >=4, split before authoring +B | Explicit later scope remains; new allocation-free ODE/event solver, error control and permitted reference reading needed; no current solver reuse claim. |
| S5 Sibling / FLUID-3 | `oblique_shock_reflected_wave_angle<T: Float>(gamma: T, mach: T, incident_beta: T, branch: ShockBranch) -> Result<T, Error>` | Wall-reflection calculations need a second shock satisfying wall direction; source: PLAN.md Later, shock polars/reflected shocks. | R: PLAN.md and oblique specs; N coverage unverified; V | O independent two-shock conservation; X nested angle solves; P wall alignment and detachment | research 1; core 2–3 then split +B | Later exclusion still holds; define regular-reflection geometry and reject Mach reflection; shock-polar sampler can follow with caller buffers. |
| A1 Adjacent / thermodynamics catalog crate, row id unavailable | `speed_of_sound_from_state<T: Float>(state: GasState<T>) -> Result<T, Error>` | Real-gas users need sound speed and a state model before trusting Mach; source: PLAN.md Later, real gas/variable gamma. | R: PLAN.md; new EOS/data sources unselected | O independent thermodynamic derivative; X alternate EOS evaluation; P ideal-gas limit | research/ownership 2; core >=4, split after EOS selection; owning-crate bindings separate | Real-gas exclusion still holds; owner must identify catalog crate and EOS/data licence; FLUID-3 may consume values as inputs without a dependency. |
| A2 Adjacent / ricemath-fluid-friction, catalog row id unavailable | `darcy_friction_factor<T: Float>(reynolds: T, relative_roughness: T) -> Result<T, Error>` | Pipe users need a supplied friction factor before S2/S3; source: PLAN.md adjustment 1 names this crate. | R: PLAN.md; correlation source and licence unselected | O independent correlation root; X brentq; P correlation residual and limiting behavior | research 1; core 1–2 in owning crate; its bindings separately sized | Outside FLUID-3; select correlation, laminar/transition policy and roughness data terms; no cross-crate dependency authorized. |
| A3 Adjacent / units catalog crate, row id unavailable | `mach_from_velocity<T: Float>(velocity: Velocity<T>, sound_speed: Velocity<T>) -> Result<T, Error>` | Users with dimensional speeds want checked units before supplying Mach; source: PLAN.md Later, unit types. | R: PLAN.md; units source/API unselected | O independent division after conversion; X conversion calculation; P unit invariance | ownership/API 1; core 1–2 after quantity API selection; owning-crate bindings separate | Unit-types exclusion still holds; identify catalog owner and interoperability policy; no unit-type or new-dependency change in FLUID-3. |

S1–S5 are repository-listed sibling topics, not a verified inventory of `fluids`.
A1–A3 give ownership recommendations, not invented catalog identifiers. No catalog
repository was read; unknown row ids need an owner mapping. Non-function exclusions
(calculator pages, language surfaces, platform matrix and NACA table comparisons)
are not expansion candidates; they remain documentation/validation/binding work.

Draft validation contracts use the existing spec keys and `status: proposed` under
this folder only. Proposed test paths and fixture selectors name future work,
not tests or fixture rows that exist today. Each native test must finish within
one minute. Proposed implementation tasks must retain current ADRs, libm-only,
no_std and fixture provenance rules and make no Petri-net or task-plan changes.
Documentation checks for this row: given these files, count 8–20 table candidates
and 3–8 proposed YAML specs; when their keys, links and routes are inspected, all
required fields exist and every draft appears below. Given the diff, only this
folder is in product scope; the separately required worker note records progress.
Given the checkout, the required gate must exit zero and end with GATE GREEN.
Validation environment: the requested checkout-local TMPDIR fails the existing
MATLAB package test, which requires archive output outside the checkout. An
external task-specific temporary directory passes that test. Wine also needs a
writable server directory in this sandbox; its default is read-only. An attempted
XDG_RUNTIME_DIR override did not redirect it. The cache stays checkout-local.
Validation result: document structure, counts, scalar syntax, ranking and diff
scope checks pass. Three gate attempts did not reach GATE GREEN: the first stops
at MATLAB packaging; external scratch fixes that, but both subsequent attempts
stop at the XLL Wine harness because its server directory is read-only. Rust,
no_std, C, wasm, Go, Perl, MATLAB and Excel checks passed before that stop.
The XLL harness and checks after it still need a supported runtime. No gate or
implementation file was changed to bypass these failures. These are document checks, not numerical validation of proposed APIs.

Ranked list (best use-to-size first; decisions before implementation):

1. C1 — [normal_shock_pitot_inverse](proposed/normal_shock_pitot_inverse.yaml): approve supersonic-only naming and the sonic threshold/overflow policy.
2. C2 — [oblique_pressure_ratio](proposed/oblique_pressure_ratio.yaml): approve beta-input API and a caller-precision Mach-angle endpoint policy.
3. C3 — [fanno_downstream](proposed/fanno_downstream.yaml): approve 4fL/D input, choking equality and branch preservation semantics.
4. C4 — [rayleigh_heating](proposed/rayleigh_heating.yaml): approve heating-only T02/T01 input and the rounded sonic-target policy.
5. C5 — mass-flux parameter: choose the exact normalization and units documentation.
6. S3 — adiabatic outlet pressure: approve constant-area Fanno assumptions, SI pressure and Darcy factor input after C3.
7. S2 — isothermal mass flow: choose the momentum model and critical-flow boundary after permitted source reading.
8. S1 — Rayleigh static-temperature inverse: approve branch names around 1/sqrt(gamma), not Regime.
9. A2 — friction-factor supplier: identify the catalog row and licensed correlation in ricemath-fluid-friction.
10. S5 — regular reflection: fix geometry, branch selection and the detachment failure contract.
11. C6 — batch pressure ratio: settle per-element errors and binding buffer contracts before estimating ABI work.
12. S4 — conical shocks: authorize reference/ODE research, then split solver, validation and API tasks.
13. A3 — unit-aware Mach conversion: identify the units catalog owner and compatible quantity types.
14. A1 — real-gas sound speed: identify the thermodynamics catalog owner, EOS, data terms and derivative validation.

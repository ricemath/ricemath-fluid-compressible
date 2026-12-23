Plan: add _u/_propagate for rayleigh and prandtl_meyer first (forward-mode D type), then oblique/conical as time allows; follow src/uncertain_shock.rs pattern. 13:39:52
- 2026-12-23T19:41:08Z launcher: no commit for 61 s; 91 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/nuget.yml, CHANGELOG.md, csharp/README.md, csharp/replay/RiceMath.FluidCompressible.Replay.csproj, csharp/src/RiceMath.FluidCompressible.csproj, csharp/tests/Program.cs, docs/worker-notes/demand-fda4cae69a574c4ab76185ca27b012c7.md, tools/gate.sh.
13:41:31 wrote src/uncertain_flow.rs (rayleigh+PM); next build, tests
13:43:22 PM+Rayleigh done+tested; next: oblique/conical (if time), pendingGo, csharp Program.cs, docs, gate
13:45:00 pages ok; next gate run (background), then oblique if time
13:47:34 oblique 4 funcs done; conical remaining; gate to run
- 2026-12-23T19:49:23Z launcher: no commit for 60 s; 586 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/nuget.yml, CHANGELOG.md, README.md, csharp/README.md, csharp/replay/RiceMath.FluidCompressible.Replay.csproj, csharp/src/RiceMath.FluidCompressible.csproj, csharp/tests/Program.cs, docs/ada.md, docs/c-api.md, docs/excel.md, docs/matlab.md.

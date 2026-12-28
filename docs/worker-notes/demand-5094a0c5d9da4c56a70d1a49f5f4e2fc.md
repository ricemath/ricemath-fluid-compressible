# COMPRESSIBLE-NUGET-PACKAGE-IS-BUILT

Continue from 7123719. Review findings: gate-prerequisites.mjs treated as out of scope (revert if the packet checker still rejects it), user_pages test fails on csharp/README.md, pack.sh misses the linux-x64 native library in the nupkg.

Plan: read csproj, pack.sh, nuget.yml, gate.sh, user_pages test and gate-prerequisites.mjs. Fix the package native layout and the README wording that the page test rejects. Keep existing gate lines. Run the page test and pack.sh, not the full gate.

The gate packs `target/csharp/native/runtimes/<rid>/native` with no NativeDir property. The changed csproj glob `$(NativeDir)/*/native/*` does not match that path, so the nupkg lacks the linux-x64 library. Next: restore NativeStage for that layout and add a NativeDir item for pack.sh's `<rid>/native/<file>` layout. Keep the prerequisites test, because the packet allows that file and the old publish assertions cannot pass on the build-only workflow.

NativeStage pack puts the file at runtimes/linux-x64/native/. The first NativeDir pattern doubled the native folder; RecursiveDir already ends in native/, and the corrected package has runtimes/linux-x64/native and runtimes/win-arm64/native. Next: build the C library and run the gate pack check, pack.sh, the user-page test, and the prerequisites test.

Gate package check passed. bash csharp/pack.sh replayed 6653 f64 rows and printed ALL C# TESTS PASSED. The same replay from target/nuget passed. cargo test --test user_pages_true_today passed 4. node --test .github/workflows/gate-prerequisites.mjs passed 98, including the build-only nuget test. check_pages, check_user_text, check_workflow_lines and check_action_pins passed. Full tools/gate.sh was not run. The prerequisites file stays changed because the packet allows it and the old publish assertions cannot pass on the build-only workflow.
- 2026-12-28T05:21:13Z launcher: no commit for 69 s; 106 s elapsed. Files changed so far: docs/worker-notes/demand-5094a0c5d9da4c56a70d1a49f5f4e2fc.md.
- 2026-12-28T05:22:16Z launcher: no commit for 60 s; 169 s elapsed. Files changed so far: docs/worker-notes/demand-5094a0c5d9da4c56a70d1a49f5f4e2fc.md.
- 2026-12-28T05:23:19Z launcher: no commit for 60 s; 232 s elapsed. Files changed so far: docs/worker-notes/demand-5094a0c5d9da4c56a70d1a49f5f4e2fc.md.
- 2026-12-28T05:24:21Z launcher: no commit for 60 s; 293 s elapsed. Files changed so far: docs/worker-notes/demand-5094a0c5d9da4c56a70d1a49f5f4e2fc.md.
- 2026-12-28T05:26:55Z launcher: no commit for 60 s; 448 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, csharp/src/RiceMath.FluidCompressible.csproj, docs/worker-notes/demand-5094a0c5d9da4c56a70d1a49f5f4e2fc.md.
- 2026-12-28T05:29:30Z launcher: no commit for 61 s; 603 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, csharp/src/RiceMath.FluidCompressible.csproj, docs/worker-notes/demand-5094a0c5d9da4c56a70d1a49f5f4e2fc.md.
- 2026-12-28T05:30:33Z launcher: no commit for 60 s; 666 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, csharp/src/RiceMath.FluidCompressible.csproj, docs/worker-notes/demand-5094a0c5d9da4c56a70d1a49f5f4e2fc.md.

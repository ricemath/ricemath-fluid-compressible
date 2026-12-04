Continue the existing CI gate implementation and preserve its acceptance criteria.
Read PLAN.md and the repository rules before changing the gate.
Resolve the retained XLL clang-tidy finding within the authorized gate/workflow paths.
Run prerequisite regression tests and the complete project gate; record the results.
Prerequisite regression tests: 50 passed. Investigating the XLL cross-target clang-tidy invocation and retained include-cleaner finding.
Reproduced the retained failure: only corecrt.h is unused in each XLL translation unit. Removed those two redundant includes under the instruction to make source changes needed to resolve retained findings; kept lint checks intact.
The default stable toolchain lacks the required embedded target, so the full gate correctly failed in prerequisites. Checking the already-installed pinned CI toolchain before rerunning; no prerequisite bypass.
Focused XLL clang-tidy now passes without disabling a lint. Full gate is running with the existing CI-pinned RUSTUP_TOOLCHAIN=1.100.1, which has all three required targets installed.
Full gate passed prerequisites, workflow pin checks, fixture/spec/doc checks, Rust formatting/clippy, C lint, JavaScript lint, Python lint, and shell syntax; proceeding through runtime checks.
Full gate passed Rust workspace tests, no-default-features tests, rustdoc, embedded-target build, and native C smoke/header/example checks; continuing binding checks.
Gate reached Go staticcheck after passing wasm replay (13,262 rows). Staticcheck tried to write outside the sandbox; rerunning with XDG_CACHE_HOME in target/gate-cache, preserving all gate checks.
Full gate rerun uses the CI Rust toolchain and a writable cache path; no source changes beyond the two redundant XLL includes.
Go staticcheck and golangci-lint passed with writable XDG cache; full gate continues through runtime and cross-build checks.
Go race tests and benchmarks passed; cross builds are running. The only code delta remains removal of unused corecrt.h includes.
All Go cross builds passed. Perl syntax and perlcritic passed; formatting and runtime checks are underway.
Perl: 683 tests passed. MATLAB lint/MEX/Octave passed; replay: 13,262 rows, zero differences. Gate is checking Excel and XLL.
Full gate passed Excel and the XLL cross build, clang-tidy, and cppcheck. Wine could not create runtime state under read-only /run/user/1000; rerunning with writable XDG_RUNTIME_DIR as well.
Final gate rerun uses writable XDG cache and runtime directories, with the existing CI-pinned Rust toolchain; no checks bypassed.
Final rerun has passed Rust, C, wasm, Go, and Perl lint; remaining binding runtime and XLL checks are running.
Final rerun again passed Perl 683 tests, Octave replay with zero differences, and Excel Node tests; awaiting XLL lint and Wine harness.
All code checks pass, including the retained XLL clang-tidy failure. Wine still chooses read-only /run/user/1000/wine despite XDG_RUNTIME_DIR and TMPDIR overrides; checking directory metadata without changing shared runtime state.
Finished: removed only two unused corecrt.h includes; focused XLL clang-tidy passes, prerequisite tests 50/50 pass, and full gate passes every step through XLL clang-tidy/cppcheck. Final Wine harness cannot run because wineserver needs a new directory under read-only /run/user/1000/wine; no shared runtime state was changed. Full gate must be rerun where that directory is writable, using installed CI Rust 1.100.1 and writable caches.

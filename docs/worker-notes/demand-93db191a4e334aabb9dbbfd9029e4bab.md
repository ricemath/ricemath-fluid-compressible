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

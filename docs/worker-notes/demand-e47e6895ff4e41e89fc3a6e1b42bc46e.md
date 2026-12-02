Review the existing Go inverse port and reduce added lines to the enforced 400-line budget.
Preserve numerical methods, fixture replays, error checks, and solver coverage.
Run focused Go tests and the declared project gate after refactoring.
The six Go files total 543 lines; shared test tables and branch solving can remove duplication while retaining all cases.
Shared fixture and round-trip tables now cover both float types; solver cases are table-driven and refinement tracks paired endpoints.
All fixture replays pass. Removed duplicated invalid-input checks because replay already checks error types and names; tightening remaining shared code to the hard budget.
Focused race tests pass with all requested Rust property ports retained and 1,886 fixture rows replayed. Running the project gate.
The gate reached Go lint; staticcheck failed because its default cache is read-only. Rerunning with writable temporary caches.
Complete: focused race tests and the full project gate pass (GATE GREEN); all requested property ports and 1,886 fixture rows remain covered.

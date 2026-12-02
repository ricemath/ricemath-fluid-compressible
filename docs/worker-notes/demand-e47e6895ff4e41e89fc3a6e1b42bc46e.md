Implement the Go scalar solver and eight Fanno/isentropic inverses within the six assigned Go files.
Write tests first, replay both fixture precisions, and port the Rust behavior tests.
Preserve Rust validation order, arithmetic order, errors, and branch behavior.
Run focused Go tests and the declared project gate; record any limits here.
- 2026-12-02T19:36:50Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-e47e6895ff4e41e89fc3a6e1b42bc46e.md.
Read the named Rust implementations and tests; wrote table-driven replay, behavior, validation-order, and solver tests before implementation.
Implemented the safeguarded Illinois solver and eight inverses, preserving the two distinct area-overflow policies and Rust validation order.

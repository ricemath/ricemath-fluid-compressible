Implement the assigned XLL UDF rows and fixture replay within the named XLL files.
Read the plan, ABI and existing harness before writing replay checks first.
Validate with the focused XLL harness and the declared tools/gate.sh command.
Keep fixture generators and core APIs unchanged; record results for launcher handoff.
Wrote replay first: typed UDF dispatch, bit/error checks, END validation, per-UDF successful-row checks and independent C-header coverage; next prove failure before adding exports.
Focused pre-implementation build is running with the new replay checks; all required cross-build and Wine tools are installed. Gate source extraction needed a temporary script rather than process substitution.

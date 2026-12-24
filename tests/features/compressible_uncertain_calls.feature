Feature: Uncertain C calls of the compressible library
  The tests of this project are Rust tests and a C99 program, not pytest-bdd steps.
  Each scenario names the test that proves it: capi/tests/uncertain_calls.rs (driver) and
  capi/tests/uncertain_calls/main.c (C99 program).

  Scenario: Cover every in-scope C function
    Given the 50 plain functions of ricemath_fluid_compressible.h
    When the tests compare both headers and the compiled exports
    Then each has _u, _f32_u, _propagate and _f32_propagate in plain argument order with the error detail last
    # Rust tests: every_plain_function_has_its_uncertain_forms, compiled_exports_match_the_header

  Scenario: Replay the uncertainty reference
    Given tests/data/uncertain_reference.tsv
    When the C99 program runs the rows through the measured and propagation forms in both precisions
    Then values have the bits of the plain calls and deviations and gradients agree with the reference
    # C99: replay(); Rust test: c99_reference_edges_and_threads

  Scenario: Propagate linked and exact inputs
    Given independent, correlated, partly exact and entirely exact inputs
    When _propagate runs with a correlation matrix, NULL or an output gradient buffer, or NULL
    Then the variance is the full sum, NULL means identity, exact inputs keep their derivatives
    # C99: linked()

  Scenario: Warn at input limits
    Given a nominal input whose two-deviation interval leaves its range
    When either call form runs
    Then the status is 0 and a near_limit note names the input
    # C99: limits()

  Scenario: Preserve full gradients at corners
    Given seams within two deviations of their branch-deciding quantities
    When the call runs
    Then the core library rules apply unchanged: tests/uncertain_part4.rs and tests/uncertain_shock.rs
    # The C calls forward the core result without change; C99 replay covers the values.

  Scenario: Isolate jumps in multiple outputs
    Given a seam whose step exceeds the threshold
    When a call has more than one output
    Then only affected outputs are unavailable
    # Every C call has one output; the multi-output forms are not in the plain C API.

  Scenario: Reject invalid calls atomically
    Given a NULL pointer, a bad std_dev, an out-of-range value, a bad correlation or an unavailable output
    When the C99 program calls the entry points
    Then each call reports its error, names std_dev for bad deviations and keeps every output byte
    # C99: errors()

  Scenario: Verify concurrent calls and change guardrails
    Given four threads
    When the reference and the error cases run together
    Then results agree and tools/gate.sh ends with GATE GREEN
    # C99: worker() in main(); the gate

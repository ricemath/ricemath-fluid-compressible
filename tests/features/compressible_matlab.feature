Feature: MATLAB measured inputs, uncertainty results and binding errors
  The tests of this project are Octave, MATLAB and Rust programs, not pytest-bdd steps.
  Each scenario names the test that proves it: matlab/tests/test_measured.m, tests/matlab_page.rs, tools/gate.sh.

  Scenario: Plain MATLAB calls remain unchanged
    Given the existing MATLAB API and plain numeric inputs
    When every in-scope function runs through MEX
    Then signatures, hints, return types, result bits and errors remain unchanged
    # Octave: matlab/tests/test_measured.m first test, matlab/tests/test_part1.m; Rust: tests/plain_api_unchanged.rs

  Scenario: MATLAB measured results match the reference
    Given tests/data/uncertain_reference.tsv and mixed numeric and scalar struct inputs
    When the existing MATLAB names run through MEX
    Then value matches the plain result bit for bit and std_dev and gradient agree with the reference
    # Octave: matlab/tests/test_measured.m reference test

  Scenario: MATLAB rejects invalid inputs
    Given a nonscalar struct array, a bad deviation, an invalid nominal value or a core error
    When MATLAB evaluates the call
    Then it raises an error identifying the reason and names std_dev for invalid deviations
    # Octave: matlab/tests/test_measured.m invalid-input tests

  Scenario: MATLAB reports input limits
    Given a valid nominal input whose two-deviation interval leaves its range
    When MATLAB evaluates the call
    Then it returns the full result and warns with ricemath:fluidcompressible:near_limit
    # Octave: matlab/tests/test_measured.m near_limit tests

  Scenario: MATLAB handles corners without mixing slopes
    Given seams within two deviations of their branch quantities and a small output step
    When MATLAB evaluates the call
    Then near_limit is emitted and the nominal bits are kept
    # Octave: matlab/tests/test_measured.m; the arithmetic is in the C library (capi/tests/uncertain_calls)

  Scenario: MATLAB handles jumps
    Given a seam with a large output step
    When MATLAB evaluates the outputs
    Then the affected output is NaN with its reason in unavailable and a call with no output raises an error
    # Octave: matlab/tests/test_measured.m unavailable tests

  Scenario: MATLAB page explains optional uncertainty
    Given docs/matlab.md
    When its section order is checked
    Then plain usage comes first and a later Measured inputs section pairs plain and measured calls
    # Rust: tests/matlab_page.rs

  Scenario: All present bindings pass the final gate
    Given the combined head and all present language directories
    When the binding reference suites and tools/gate.sh run offline
    Then the gate exits 0 with GATE GREEN
    # tools/gate.sh

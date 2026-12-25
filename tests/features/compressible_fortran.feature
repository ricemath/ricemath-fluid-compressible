Feature: Fortran measured generics and uncertainty notes
  The tests of this project are Fortran and Rust programs, not pytest-bdd steps.
  Each scenario names the test that proves it: fortran/test/measured.f90 (run by `fpm test` in
  tools/gate.sh and by tests/fortran_measured.rs).

  Scenario: Plain Fortran calls remain compatible
    Given the original Fortran example and the test programs calls.f90, errors.f90 and replay.f90
    When they are compiled and run unchanged through the same procedure names
    Then the specific procedures remain and plain results, output, types and errors are unchanged
    # Fortran: fortran/test/calls.f90, errors.f90, replay.f90; quickstart output diff in tools/gate.sh

  Scenario: Fortran matches uncertainty references
    Given tests/data/uncertain_reference.tsv
    When each generic receives measured inputs in plain-call order
    Then value, standard deviation and gradient agree with the table and nominal bits match plain calls
    # Fortran: measured.f90 table()

  Scenario: Fortran propagates correlated inputs
    Given omitted and explicit correlation matrices and exact inputs
    When the generic calls _propagate
    Then the variance is the full double sum, omission is the identity and exact inputs add nothing
    # Fortran: measured.f90 plain_and_exact(), correlation_and_variance()

  Scenario: Fortran distinguishes warnings from errors
    Given negative, infinite or NaN deviations, out-of-range nominal inputs and a near-limit input
    When the generic runs
    Then deviation errors name std_dev, nominal errors keep the core reason and near limits succeed with a note
    # Fortran: measured.f90 errors_and_notes()

  Scenario: Fortran handles corners
    Given seams within two deviations of their branch quantities
    When propagation compares the step s with each side combination
    Then the C _propagate functions give near_limit or the enlarged deviation, and Fortran returns them unchanged
    # C99: capi/tests/uncertain_calls/main.c; Fortran passes the output through

  Scenario: Fortran reports jumps
    Given a seam with s greater than 0.01 u and no available output
    When Fortran returns the results
    Then the call reports rm_unavailable
    # Fortran: measured.f90 errors_and_notes() (area ratio at ratio 1)

  Scenario: Fortran documentation and gate pass
    Given the updated fortran/README.md section Measured inputs and uncertainty notes
    When tools/check_pages.py and tools/gate.sh run
    Then plain use comes first, both calls are shown, and the gate ends with GATE GREEN
    # tools/gate.sh

  Scenario: Fortran respects standing guardrails
    Given the Fortran changes
    When the new tests run
    Then each finishes in under one minute and no board, log or Petri change is introduced
    # tests/fortran_measured.rs

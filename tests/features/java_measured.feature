Feature: Java measured inputs, uncertainty results and binding errors
  The tests of this project are Java and Rust programs, not pytest-bdd steps.
  Each scenario names the test that proves it: java/src/test/java/com/ricemath/fluidcompressible/MeasuredTest.java.

  Scenario: Measured inputs preserve values and exactness
    Given a finite nonnegative standard deviation
    When a caller constructs Measured(value, stdDev)
    Then the record preserves both arguments and Measured.exact(value) returns the same value with zero standard deviation
    # Java: MeasuredTest.preserved

  Scenario: Invalid standard deviations are rejected
    Given a negative, infinite or NaN standard deviation
    When a caller constructs Measured
    Then the binding exception identifies std_dev and the kind BAD_STD_DEV
    # Java: MeasuredTest.invalid

  Scenario: Available results expose the complete gradient
    Given an available uncertainty result
    When the caller reads its value, stdDev and gradient
    Then the result exposes all three without losing precision or changing gradient order
    # Java: MeasuredTest.complete

  Scenario: Unavailable outputs retain their reason
    Given an unavailable output with a reason
    When the caller tests isAvailable() and attempts to read the output
    Then isAvailable() returns false and the binding exception reports the reason and output
    # Java: MeasuredTest.unavailable

  Scenario: Limit warnings remain visible
    Given a native near_limit note naming an input
    When the binding decodes the result
    Then warnings() and toString() expose the warning and input and System.Logger emits one WARNING for the call
    # Java: MeasuredTest.warnings

  Scenario: Measured binding checks respect owner guardrails
    Given the changed binding and its importers
    When MeasuredTest and BindingTest run
    Then each finishes in under one minute, with no whole-board read and no Petri net change
    # Java: MeasuredTest.main (timing check); BindingTest unchanged

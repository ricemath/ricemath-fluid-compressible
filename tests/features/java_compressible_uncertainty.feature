Feature: Java measured overloads and Propagate methods for the in-scope compressible functions
  The tests of this project are Java and Rust programs, not pytest-bdd steps.
  Each scenario names the test that proves it: java/src/test/java/com/ricemath/fluidcompressible/UncertainTest.java.
  The methods are written by tools/capi/gen_java_uncertain.py from the C header.

  Scenario: Every scoped method supports measured inputs
    Given all Java methods marked in scope with a C _propagate function
    When their measured overloads and array-based Propagate methods run
    Then every method accepts inputs in plain-call order, calls its C _propagate function and returns nominal values bit-identical to the plain call
    # Java: UncertainTest.everyMethod, UncertainTest.replay

  Scenario: Java results match the uncertainty reference
    Given tests/data/uncertain_reference.tsv
    When the Java overloads and Propagate methods replay the in-scope rows
    Then each value, stdDev and gradient agrees with the reference at relative 1e-9 plus 1e-13
    # Java: UncertainTest.replay

  Scenario: Correlations and exact inputs preserve uncertainty semantics
    Given independent, correlated, partly exact and entirely exact inputs
    When propagation runs
    Then the variance is the sum of g[i] g[j] u[i] u[j] r[i][j], a missing matrix is the identity and exact inputs give zero stdDev
    # Java: UncertainTest.semantics

  Scenario: Native failures identify their cause
    Given an out-of-range nominal input, a bad matrix, a bad length or a bad standard deviation
    When the Java method runs
    Then the binding exception names the kind, the input and the reason
    # Java: UncertainTest.failures

  Scenario: Input limits warn without losing results
    Given a valid nominal input whose two-standard-deviation interval leaves its range
    When the measured call runs
    Then the complete result is returned with near_limit naming the input in warnings() and toString(), and one WARNING is logged
    # Java: UncertainTest.limits (the log record: MeasuredTest.warnings)

  Scenario: Corners use the complete conservative gradient
    Given a seam near the nominal inputs
    When propagation runs
    Then the native result is returned unchanged with its near_limit note
    # Java: UncertainTest.seams; the native rules are proved by tests/uncertain_part4.rs and tests/uncertain.rs

  Scenario: Jumps isolate unavailable outputs
    Given an output that has no correct standard deviation
    When a single-output call runs
    Then the binding raises an exception of kind UNAVAILABLE
    # Java: UncertainTest.seams

  Scenario: Propagation checks respect owner guardrails
    Given the changed Java methods and their importers
    When UncertainTest, MeasuredTest and BindingTest run
    Then each finishes in under one minute, with no whole-board read and no Petri net change
    # Java: UncertainTest.main (timing check)

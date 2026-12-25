Feature: Plain Java calls stay compatible after the measured overloads
  The tests of this project are Java and Rust programs, not pytest-bdd steps.
  Each scenario names the test that proves it: java/src/test/java/com/ricemath/fluidcompressible/CompatibilityTest.java.
  tests/data/java_plain_api.txt is written by tools/capi/gen_java_plain_api.py from the binding before the change.

  Scenario: Plain double and float calls remain compatible
    Given existing plain Java calls with double and float arguments
    When the compatibility test compiles and runs them without casts
    Then overload resolution is unambiguous and the returned bits and types match the plain binding
    # Java: CompatibilityTest.plainCalls

  Scenario: Plain calls retain their original behavior and cost
    Given the pre-change plain signatures and valid and invalid plain inputs
    When the test compares signatures and runs the plain path
    Then signatures, return types and error messages are unchanged and the plain loop stays within a loose time bound
    # Java: CompatibilityTest.signaturesAndErrors

  Scenario: Documentation introduces plain calls first
    Given java/README.md
    When the documentation check runs
    Then the first example has no uncertainty terms, a later section shows plain and measured calls side by side and states that plain calls do not change
    # Java: CompatibilityTest.documentation

  Scenario: Generated content and pages meet repository requirements
    Given the completed changes
    When tools/check_pages.py and the generators run
    Then the page checks pass and the change stays within the permitted paths and limits
    # Gate: tools/check_pages.py and tools/gate.sh

  Scenario: Java regression checks respect owner guardrails
    Given the completed binding
    When the compatibility, reference, edge-case and importer tests run
    Then they pass, each takes under one minute, and none reads the whole board or changes the Petri net
    # Java: CompatibilityTest.main, UncertainTest.main

  Scenario: Repository gate passes
    Given the completed head
    When tools/gate.sh runs offline
    Then it exits 0 and its last line is GATE GREEN
    # Gate: tools/gate.sh

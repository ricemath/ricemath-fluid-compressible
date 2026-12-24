Feature: Perl measured inputs, uncertainty results and binding errors
  The tests of this project are Perl and Rust programs, not pytest-bdd steps.
  Each scenario names the test that proves it: perl/t/05-measured.t, tests/perl_page.rs, tools/gate.sh.

  Scenario: Plain Perl calls remain unchanged
    Given the existing Perl API and plain numeric inputs
    When every in-scope function runs
    Then signatures, hints, return types, result bits and errors remain unchanged
    # Perl: perl/t/05-measured.t block 1, perl/t/01-smoke.t; Rust: tests/plain_api_unchanged.rs

  Scenario: Perl measured results match the reference
    Given tests/data/uncertain_reference.tsv and mixed numeric and measured inputs
    When the existing Perl names run
    Then value matches the plain result bit for bit and std_dev and gradient agree with the reference
    # Perl: perl/t/05-measured.t block 2

  Scenario: Perl rejects invalid inputs
    Given a RiceMath Uncertain object, a bad deviation, an invalid nominal value or a core error
    When Perl evaluates the call
    Then the error names the reason, names std_dev for deviations and explains correlation loss
    # Perl: perl/t/05-measured.t block 3

  Scenario: Perl reports input limits
    Given a valid nominal input whose two-deviation interval leaves its range
    When Perl evaluates the call
    Then it returns the full result and carp emits near_limit naming the input
    # Perl: perl/t/05-measured.t block 4

  Scenario: Perl handles corners without mixing slopes
    Given seams within two deviations of their branch quantities and a small output step
    When Perl evaluates the call
    Then near_limit is emitted and the nominal bits are kept
    # Perl: perl/t/05-measured.t blocks 4 and 5; the arithmetic is in the C library (capi/tests/uncertain_calls)

  Scenario: Perl handles jumps
    Given a seam with a large output step
    When Perl evaluates the outputs
    Then the affected output is undef with its reason and a call with no output raises an error
    # Perl: perl/t/05-measured.t block 5

  Scenario: Perl page explains optional uncertainty
    Given docs/perl.md
    When its section order is checked
    Then plain usage comes first and a later Measured inputs section pairs plain and measured calls
    # Rust: tests/perl_page.rs

  Scenario: Perl change passes repository checks
    Given the Perl changes
    When the tests and tools/gate.sh run offline
    Then the gate exits 0 with GATE GREEN
    # tools/gate.sh

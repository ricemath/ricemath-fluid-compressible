Feature: Release and document the optional C uncertainty API
  The tests of this project are Rust tests and a C99 program, not pytest-bdd steps.
  Each scenario names the test that proves it: capi/tests/uncertain_release.rs and capi/tests/uncertain_smoke.c.

  Scenario: Ship the optional header
    Given the staged archive include folder from .github/workflows/c-release.yml
    When a plain-only consumer and a measured consumer are compiled and linked against the library
    Then both build and run; the plain header needs no uncertainty type
    # Rust test: ship_the_optional_header

  Scenario: Keep the plain C introduction unchanged
    Given docs/c-api.md
    When its sections are listed
    Then the plain sections come first and the uncertainty section is later, plain call before measured call
    # Rust test: keep_the_plain_c_introduction_first

  Scenario: Demonstrate reading successful output notes
    Given the header and the documented example
    When the example runs with valid, near_limit and failing inputs
    Then it reads note after status 0, names the input and separates warnings, unavailable and errors
    # Rust tests: demonstrate_reading_successful_output_notes, c_page_examples every_c_example_prints_what_the_page_shows

  Scenario: Document linked-input propagation last
    Given the exported _propagate declarations
    When the last subsection is read
    Then it describes array order, row-major shapes, NULL options, exact inputs and the trailing detail
    # Rust test: document_linked_input_propagation_last

  Scenario: Verify the final offline release gate
    Given the completed head
    When tools/gate.sh runs offline
    Then it exits 0 and its last line is GATE GREEN

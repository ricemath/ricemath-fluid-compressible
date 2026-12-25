Feature: Same-name uncertainty calls in the Python and R user pages
  The tests of this project are plain pytest functions, not pytest-bdd steps; each scenario names the
  test that proves it in tests/test_bdd_compressible_uncertain_docs.py.

  Scenario: Plain examples precede uncertainty examples
    Given the Python and R user pages
    When their examples and section order are checked
    Then the first plain call has no uncertainty text and a later section shows plain and uncertain calls under one name and says plain calls do not change
    # test_plain_examples_precede_uncertainty_examples

  Scenario: Examples and binding coverage agree
    Given the documented calls and the function inventory in docs/uncertainty-scope.md
    When the examples run offline and the binding coverage is checked
    Then the examples print the expected nominal and deviation and every in-scope binding function has a plain and a propagate form
    # test_examples_and_binding_coverage_agree

  Scenario: Generated pages meet repository standards
    Given the updated pages and the repository generators
    When r/tools/generate.py and tools/check_pages.py run
    Then check_pages passes and a repeat generation leaves r/README.md unchanged
    # test_generated_pages_meet_repository_standards

  Scenario: Combined changes respect owner guardrails
    Given the combined changes
    When the scope checks run
    Then the added lines, new functions and new files stay within the aggregate limits and the Petri net is unchanged
    # test_combined_changes_respect_owner_guardrails

  Scenario: Complete repository gate passes
    Given the completed head
    When tools/gate.sh is run offline by an external acceptance check
    Then it exits 0 and its last line is GATE GREEN; this test only checks that the script ends in that line and does not call itself
    # test_complete_repository_gate_passes

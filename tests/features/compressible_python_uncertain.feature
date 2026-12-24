Feature: Uncertain inputs in the Python scalar functions
  The tests of this project are plain pytest functions, not pytest-bdd steps; each scenario names the
  test that proves it in tests/test_bdd_compressible_python_uncertain.py.

  Scenario: Plain Python calls remain unchanged
    Given plain numeric arguments
    When each in-scope function runs
    Then signature, errors and result bits are unchanged and pyrmathuncertain is not imported
    # test_plain_python_calls_remain_unchanged

  Scenario: Python propagates measured inputs
    Given mixed plain and measured inputs
    When the Python function runs
    Then the nominal has the plain bits and the deviation agrees with tests/data/uncertain_reference.tsv
    # test_python_propagates_measured_inputs, test_mixed_and_exact_inputs

  Scenario: Python preserves correlations across calls
    Given a covariance accessor and a shared uncertain input used in two calls
    When the caller subtracts the results
    Then the deviation follows the combined derivative and identical calls cancel exactly
    # test_python_preserves_correlations_across_calls

  Scenario: Python rejects invalid uncertainty inputs
    Given a bad std_dev, an out-of-range nominal or an uncertain batch element
    When the Python function runs
    Then std_dev is named, the binding error class is raised and a batch raises TypeError
    # test_python_rejects_invalid_uncertainty_inputs

  Scenario: Python warns near limits and corners
    Given an input whose two-deviation interval leaves its range
    When the Python function runs
    Then NearLimitWarning, a UserWarning, names the input and the result is returned
    # test_python_warns_near_limits_and_corners

  Scenario: Python preserves complete corner gradients
    Given a seam within two deviations
    When the Python function runs
    Then the result agrees with the C propagate call
    # test_python_preserves_complete_corner_gradients

  Scenario: Python reports jump outputs
    Given an output with no correct deviation
    When the Python function runs
    Then the binding error is raised (every function has one output, so no field is None)
    # test_python_reports_jump_outputs

  Scenario: Python preserves API and execution guardrails
    Given the stubs and the changes
    When the overloads are checked
    Then the plain signature precedes the uncertain overload
    # test_python_preserves_api_and_execution_guardrails

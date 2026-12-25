Feature: Uncertain inputs in the R scalar functions
  The tests of this project are not pytest-bdd steps; each scenario names the testthat test that
  proves it in r/tests/testthat/test-uncertain.R (run by tools/gate.sh).

  Scenario: Plain R calls remain unchanged
    Given plain numeric arguments
    When each in-scope R function runs
    Then signature, errors and result bits are unchanged and DESCRIPTION has no Imports entry
    # test_that("Plain R calls remain unchanged")

  Scenario: R propagates measured inputs
    Given mixed plain numbers and S3 uncertain objects
    When the R function runs
    Then the nominal has the plain bits and the deviation agrees with tests/data/uncertain_reference.tsv
    # test_that("R propagates measured inputs")

  Scenario: R preserves correlations across calls
    Given a covariance accessor and a shared uncertain input used in two calls
    When the caller subtracts the results
    Then the deviation follows the combined derivative and identical calls cancel exactly
    # test_that("R preserves correlations across calls")

  Scenario: R rejects invalid uncertainty inputs
    Given a bad std_dev, an out-of-range nominal or an uncertain batch element
    When the R function runs
    Then std_dev is named, ricemath_error is signalled and a batch gives ricemath_type_error
    # test_that("R rejects invalid uncertainty inputs")

  Scenario: R warns near limits and corners
    Given an input whose two-deviation interval leaves its range
    When the R function runs
    Then a near_limit warning with a class naming the input is raised and the result is returned
    # test_that("R warns near limits and corners")

  Scenario: R preserves complete corner gradients
    Given a seam within two deviations
    When the R function runs
    Then the result is finite, zero uncertainty gives zero, and C supplies the gradient
    # test_that("R preserves complete corner gradients")

  Scenario: R reports jump outputs
    Given a seam step above 0.01 times the largest side deviation
    When the R function runs
    Then a single unavailable output raises the binding error with kind_name unavailable
    # test_that("R reports jump outputs")

  Scenario: R preserves execution guardrails
    Given the completed R changes
    When the tests run
    Then they finish in under one minute and the Petri net is unchanged
    # test_that("R preserves execution guardrails")

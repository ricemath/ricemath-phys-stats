Feature: Uncertain scalar inputs in the R bindings
  Scenario: Plain R compatibility
    Given baseline plain calls for every in-scope R function
    When valid and invalid plain numbers are supplied
    Then signatures, errors, return types and result bits stay unchanged and no Imports entry appears

  Scenario: Mixed R scalar propagation
    Given offline S3 uncertain objects mixed with plain inputs in every supported position
    When the original function names run
    Then the nominal bits equal the plain result and the deviation follows the reference gradient

  Scenario: R correlation survives composition
    Given linked S3 inputs with covariance access and the same uncertain input used in two calls
    When the two results are subtracted with S3 operators
    Then the difference has the combined derivative's deviation and identical calls cancel exactly

  Scenario: R invalid inputs and failures
    Given a negative, infinite or NaN std_dev, an invalid nominal input or an uncertain batch element
    When the R binding runs
    Then it raises an error naming std_dev or the input and a type error for batch elements

  Scenario: R near-limit warnings
    Given an in-range nominal whose two-standard-deviation interval leaves its range
    When the R function runs
    Then a classed near_limit warning names the input and the complete result is returned

  Scenario: R correlated corners
    Given seams within two standard deviations
    When propagation runs
    Then the C near_limit note is used and the complete result is returned

  Scenario: R jump availability
    Given a seam with a jump
    When the R function runs
    Then affected fields are NA with printed reasons and a wholly unavailable output raises an error

  Scenario: R regression guardrails
    Given the R changes
    When the affected tests run
    Then they pass quickly and read no whole board

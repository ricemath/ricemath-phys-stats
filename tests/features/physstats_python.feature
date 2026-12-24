Feature: Uncertain scalar inputs in the Python bindings
  Scenario: Plain Python compatibility
    Given baseline plain calls for every in-scope Python function
    When the bindings run with valid and invalid plain numbers
    Then signatures, errors and result bits stay unchanged and pyrmathuncertain is not imported

  Scenario: Mixed scalar propagation
    Given offline objects with nominal and std_dev mixed with plain arguments
    When the existing function names are called
    Then the nominal bits equal the plain result and the std_dev follows the reference gradient

  Scenario: Python correlation survives composition
    Given the same uncertain input used in two calls and linked inputs with a covariance function
    When the caller subtracts the two results
    Then the difference has the combined derivative's standard deviation

  Scenario: Python invalid inputs and failures
    Given negative, infinite or NaN std_dev, out-of-range nominals and uncertain batch elements
    When each invalid call runs
    Then the binding raises an error naming std_dev or the input

  Scenario: Python near-limit warnings
    Given an in-range nominal whose two-standard-deviation interval leaves its range
    When propagation runs
    Then NearLimitWarning is emitted naming the input and the full result is returned

  Scenario: Correlated corner propagation
    Given seams within two standard deviations
    When propagation runs
    Then the C entry point result is used with its near_limit note

  Scenario: Python jump availability
    Given an output lost at a jump
    When the result is assembled
    Then the field is None with its reason in unavailable

  Scenario: Python interface and guardrails
    Given the Python type stubs
    When the overloads are checked
    Then the plain signature comes first and the uncertain overload follows

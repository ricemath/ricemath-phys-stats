Feature: Java binding of C uncertainty propagation
  Scenario: Replay uncertainty references
    Given every in-scope Java method and tests/data/uncertain_reference.tsv
    When the same-name Measured overloads and applicable Propagate methods run
    Then every scoped method is covered, nominal values have the plain result bits, and values, stdDev and gradients agree with the reference table

  Scenario: Propagate correlated and exact inputs
    Given independent inputs, correlated inputs and mixtures of measured and exact inputs
    When Propagate runs with omitted or supplied correlations
    Then variance equals the sum of g[i] g[j] u[i] u[j] r[i][j] using identity by default, exact inputs contribute zero and all-exact inputs give zero stdDev

  Scenario: Warn near an input limit
    Given an in-range nominal input whose two-standard-deviation interval leaves its range
    When the measured overload runs
    Then it returns the full result, warnings() and toString() identify near_limit and the input, and exactly one System.Logger WARNING is emitted

  Scenario: Translate native propagation errors
    Given an out-of-range nominal input or another C propagation error
    When the Java method runs
    Then the binding exception has the corresponding error kind and identifies the reason and affected input or output

  Scenario: Preserve full gradients at corners
    Given an applicable seam within two standard deviations of its branch quantity
    When propagation runs
    Then the result has near_limit and the gradient uses the complete maximizing side, including correlated inputs and the zero-uncertainty case

  Scenario: Expose jumps without misleading uncertainty
    Given an applicable nearby seam whose runtime step exceeds 0.01 times the largest side uncertainty
    When propagation runs
    Then the affected output is unavailable with its reason, unaffected outputs remain usable, and a single-output call or a call with no available outputs raises the binding exception

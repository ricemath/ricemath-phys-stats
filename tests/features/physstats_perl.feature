Feature: Perl measured inputs
  Plain calls stay the same; records with std_dev give value, std_dev and gradient.

  Scenario: Plain Perl compatibility
    Given baseline plain calls for every in-scope Perl function
    When the same calls run
    Then signatures, errors, return types and result bits remain unchanged

  Scenario: Perl reference agreement
    Given tests/data/uncertain_reference.tsv and mixed plain and measured inputs
    When each supported function runs under its existing name
    Then value, std_dev and gradient agree with the reference

  Scenario: Perl invalid inputs
    Given a RiceMath Uncertain object or an invalid deviation
    When the function runs
    Then the error identifies the reason

  Scenario: Perl input limits
    Given a valid input whose two-standard-deviation interval leaves its range
    When the function runs
    Then carp emits near_limit naming the input

  Scenario: Perl corners
    Given seams within two standard deviations
    When the step is small
    Then carp emits near_limit and the result is complete

  Scenario: Perl jumps
    Given a seam with a large step
    When the calculation runs
    Then only affected outputs are undef with reasons in unavailable

  Scenario: Perl documentation
    Given docs/perl.md
    When its examples and structure are checked
    Then plain calls come first and the uncertainty section pairs both calls

  Scenario: Perl verification
    Given the Perl changes
    When the tests and tools/gate.sh run offline
    Then the checks pass

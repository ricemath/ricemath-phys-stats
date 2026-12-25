Feature: COBOL uncertainty coverage
  Each C function with a _u or _propagate form has a -U entry in cobol/, or a reason on the list.

  Scenario: Header and cobol/ agree
    Given the C header in capi/include and the copybooks in cobol/
    When the coverage test runs
    Then each function with an uncertainty form has a -U entry or is in the reasoned exception list

  Scenario: A removed form is found
    Given a header and a cobol/ tree where one -U form is removed
    When the coverage test runs
    Then it fails and names the function

  Scenario: The exception list has reasons
    Given the exception list in the test
    When it is read
    Then each entry has a reason and no reason is "not written yet"

  Scenario: The gate runs the test
    Given tools/gate.sh
    When it runs
    Then it runs the coverage test and the page generator check

  Scenario: The page and the changelog
    Given docs/cobol.md and CHANGELOG.md
    When they are read
    Then each function has a plain-call and an uncertainty example, and the changelog has a line

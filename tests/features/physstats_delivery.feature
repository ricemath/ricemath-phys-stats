Feature: Delivery of the uncertain-input documentation for the Python and R bindings
  Scenario: Plain-first documentation
    Given the user pages for each existing binding
    When the examples and section order are checked
    Then the first plain example contains no mention of uncertainty and a later section shows both calls side by side with the same name and argument order and states that plain calls do not change

  Scenario: Executable examples
    Given the documented examples and offline test objects
    When the examples execute in each existing language
    Then the plain and uncertain nominal results have identical bits and the uncertain result agrees with the reference deviation

  Scenario: Complete binding coverage
    Given docs/uncertainty-scope.md and the existing language directories
    When binding coverage and affected importer tests are checked
    Then every in-scope function is covered, the tests pass and no absent language directory has been created

  Scenario: Generated files and page standards
    Given the final changes
    When repository generators and tools/check_pages.py where present run
    Then generated outputs are current, the page checks pass and the changes stay within the allowed paths

  Scenario: Final offline gate
    Given the completed head
    When tools/gate.sh runs offline
    Then it exits 0 and its last line is exactly GATE GREEN

  Scenario: Delivery guardrails
    Given the completed changes
    When the new tests and the change set are checked
    Then each new test takes under one minute, no whole-board read occurs and the Petri net is unchanged

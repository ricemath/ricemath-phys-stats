Feature: Java plain-call compatibility
  Scenario: Compile and run plain numeric calls
    Given existing plain Java calls with double and float arguments for each scoped method
    When the compatibility fixture compiles and runs without casts
    Then overload resolution is unambiguous and the results have the same bits as before

  Scenario: Preserve the plain Java contract
    Given the previous plain Java API and representative invalid inputs
    When the compatibility checks compare the updated binding with the original API and run the invalid calls
    Then signatures, type information, return types and error messages are unchanged and the plain path performs no uncertainty work

  Scenario: Present plain calls before uncertainty
    Given java/README.md and any affected user pages
    When documentation checks inspect the examples and run tools/check_pages.py
    Then the first plain example contains no uncertainty discussion, a later section shows equivalent plain and measured calls side by side and the README states that plain calls do not change

  Scenario: Verify Java regression coverage
    Given the completed Java changes and their importing code
    When the offline test suite runs
    Then affected importer tests, plain-call compatibility tests and uncertainty reference replay pass

  Scenario: Verify the final repository gate
    Given the completed head
    When tools/gate.sh runs offline
    Then it exits 0 and its last line is exactly GATE GREEN

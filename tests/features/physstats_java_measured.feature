Feature: Java measured values and uncertainty result types
  Scenario: Construct measured and exact inputs
    Given a finite nonnegative standard deviation
    When a caller constructs Measured or uses Measured.exact(x)
    Then the record preserves the supplied value and standard deviation and exact(x) supplies zero standard deviation

  Scenario: Reject invalid standard deviations
    Given a negative, infinite or NaN standard deviation
    When a caller constructs Measured
    Then the binding exception identifies std_dev and the corresponding error kind

  Scenario: Inspect an available result
    Given an available uncertainty result with a gradient and a near_limit warning
    When a caller reads the result and formats it with toString()
    Then the value, stdDev, gradient and warnings are accessible and the formatted result includes the warning and input name

  Scenario: Read an unavailable output
    Given an unavailable output with a reason
    When a caller checks isAvailable() and attempts to read the output
    Then isAvailable() returns false and the binding exception identifies the output and reason

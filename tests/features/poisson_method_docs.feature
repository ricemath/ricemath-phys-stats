Feature: Poisson method text in the language pages
  Scenario: Language pages carry the Method text of docs/pages/functions.md
    Given each language page that documents poisson_cdf
    When its poisson_cdf Method text is read
    Then it matches docs/pages/functions.md and does not name the incomplete gamma function

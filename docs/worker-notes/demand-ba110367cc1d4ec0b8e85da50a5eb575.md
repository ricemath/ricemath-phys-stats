# Worker notes demand-ba110367
- Plan: restore 0.1.2 section in CHANGELOG.md, add other-package dates, drop duplicate Unreleased entries, merge Unreleased headings.
- Check tests/lint_standard.rs and tools/ for CHANGELOG/version compare; run only those tests.
- CHANGELOG: added 0.1.2 section, dates; removed functions.md pages entry from Unreleased. Next: check tests comparing CHANGELOG, run readme test.
- Focused test cargo test --test readme_for_users: 7 passed. Committing. Full gate not run (budget).

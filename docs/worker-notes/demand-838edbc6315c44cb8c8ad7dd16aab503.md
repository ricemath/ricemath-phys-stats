I will correct the Python post-check findings within the named package and test files.
I will preserve the public API and verify typing, lint, focused tests, and the project gate.
No plan, fixture, dependency, or deployment changes are needed.
The initial checks reproduced all typing findings and identified one refurb suggestion. I am adding observable metadata checks and preserving the table-generated API.
Focused tests passed (487). Metadata assertions make the reported unused fields observable. The installed ruff treats explicit ALL as overriding configured exemptions; the exact gate command may fail on its required test layout.
Pyright, vulture, refurb, and ruff with the declared configuration pass. The explicit --select ALL command re-enables INP001, S101, and COM812 despite their existing configuration exemptions. The full gate is running.

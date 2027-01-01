I will inspect the existing Python number-form implementation and the post-check finding.
I will preserve the packet scope and existing public names, and fix only remaining defects.
I will run focused Python, generator, and lint checks; the factory will run the whole gate.

Focused checks started: the generator and Ruff pass; Python tests and Refurb are running.
Python suite passed: 1271 passed, 3 installed-wheel tests skipped. Refurb passed directly; consolidated duplicate generator formatting commands without changing generated output.
The formatter consolidation tripped Ruff S603 because the executable arguments became dynamic; restored the base generator to preserve fixed-command validation and identical output. No source defect reproduced.
Restored the existing implementation from its snapshot after confirming the task base predates the generator. Cargo fmt and workspace Clippy passed; rerunning generator and lint checks on the restored file.

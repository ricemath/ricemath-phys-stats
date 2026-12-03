Document the existing C ABI and add a small compiled example.
Add static/shared output comparisons to the declared gate.
Capture real program output and prove a changed documented number fails.
Keep changes within the six task files plus these required worker notes.
Read ABI/header and gate; empty CodeGraph index required direct reads. Added example comparison step first.
New comparison failed on the missing example, as intended. Built the example after creating target/capi; captured real output in docs/c-api.md.
Negative check: changed normal_sf output from 0.00134989803163009 to 0.00134989803163008; the new gate step failed with diff exit 1. Restored the document; static/shared comparison passes. Record this try in the launcher commit message.
Full gate passed Rust lint, C lint, Python and shell lint; workspace tests now running. Example has 42 lines and focused comparison completes under one second.
Complete: tools/gate.sh exited 0 with last line GATE GREEN, including C lint, doc_examples, no_std tests/target build, 1729 C smoke checks, and static/shared documentation output comparisons. Reviewed base diff: root documents gain only requested C library additions. Launcher owns commits; negative-check details above are ready for its commit message.

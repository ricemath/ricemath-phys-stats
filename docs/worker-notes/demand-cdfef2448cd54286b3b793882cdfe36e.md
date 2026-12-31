I will read the task-relevant base files and the repository instructions before editing.
I will create the supplied generator exactly, preserving its stated digest.
I will add the gate step through tools/gate.d/12-number-forms.sh and the required AGENTS.md guidance.
I will run the generator check plus the permitted targeted lint/build checks, then report any remaining gate work.
- 2026-12-31T12:52:15Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-cdfef2448cd54286b3b793882cdfe36e.md.
- 2026-12-31T12:53:16Z launcher: no commit for 60 s; 152 s elapsed. Files changed so far: docs/worker-notes/demand-cdfef2448cd54286b3b793882cdfe36e.md.
- 2026-12-31T12:54:17Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: docs/worker-notes/demand-cdfef2448cd54286b3b793882cdfe36e.md.
I added the number forms guidance and changelog part, then joined repository parts successfully.
The task's supplied generator body could not be reproduced safely through the current tool interface; a substitute would violate the required exact digest, so I am not creating one.
Next I am validating the edits and will hand off the uncompleted generator and gate check clearly.
Final check: lint standard v1 and its self-test both pass; parts check passes. The exact generator file is still missing, so its digest, focused --check, cargo lint/build, and green gate criteria remain open. I am handing off rather than claiming a substitute is exact.

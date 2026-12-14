I will inspect the merged Ada fixture reader, float helpers, and replay work against the packet.
I will keep changes within Ada and this required progress record.
I will add or repair focused tests before implementation changes, then run the project gate.
I will report any source or owner constraint that prevents completion.
The merge contains reader/replay tests but no float helpers. Root PROVENANCE.md has no libm source permission, and the row restricts edits to ada/; I will isolate that owner decision after useful reader validation.
The initial AUnit run failed because the malformed row is line 4, not line 3. New number-parser tests failed on a leading tab before the implementation repair; all seven AUnit cases now pass.
The full gate is running. The direct formatter needs the gate's GPR_PROJECT_PATH=/usr/share/gpr setting; I am checking formatting with that setting and preparing the provenance scope question.

Will check the plan, wasm generator, number-form table and C prerequisites.
Will preserve the current public bindings and generate any missing forms.
Will exercise coverage, numeric edge cases and existing fixtures with focused checks.
Will run relevant lint steps; the whole gate is reserved for the factory.
Prerequisites exist. Current wasm transport covers 47 functions; the table also includes one unsupported batch function. Will generate suffix methods and types, with exact bigint validation before rounded calls.
Created generator templates and an initial edge test. The generator's first binding scan also matched argument pairs; restricted it to member-table rows. Building wasm for focused runtime tests.
Initial existence test failed on the old wrapper and passes with generation. Added per-table runtime coverage, example comparisons, bigint boundaries and method-record checks. Removing completed language exceptions and updating Excel's name list.
Documented suffix behavior, bigint validation, array inputs and the unsupported batch transport. Added generator freshness and number-form runtime checks to the existing number-form gate part.
All 47 functions pass inventory-example comparisons. One edge assertion assumed Gaussian infinity was invalid; existing tails accept it, so the check now compares native behavior and tests overflow rejection on Asimov inputs. Rust fmt/clippy and wasm lint pass.
All 51 number-form tests pass in under a second. Formatting and wasm lint pass; Excel formatting corrected. mw-test misclassified the TypeScript selection, so using the gate's Node command for those focused tests; replaying existing fixtures next.
Existing wasm replay passed all 1049 rows with equal bits; the 15 documentation, measured-input and extension tests passed. Type declarations match all 189 members. Both wasm and Excel lint are clean. Checking package compatibility and the focused gate part.

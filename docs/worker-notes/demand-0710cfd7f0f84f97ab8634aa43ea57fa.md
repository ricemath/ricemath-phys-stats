I will inspect the independent verification findings and their existing proofs.
I will repair retained findings within the packet scope and preserve generator ownership.
I will run focused checks only; the factory owns the full gate run.
The latest recheck retains D7.2 and D1.8 only; paper files are absent. The prior CLs change uses 64 eps although the reported fixture maximum is 32 eps. Next I will add a failing regression and derive that comparison from generated rows.
Added a row-specific reference assertion and a regression that injects a 32-epsilon CLs error. The existing 64-epsilon comparison should accept this bad result, demonstrating the retained gap before repair. Focused tests are running through mw-test.
mw-test fails before compilation by appending unrelated Python files to Cargo (both file and command invocations). Running the equivalent focused Cargo command directly. Local scipy introspection supplies the public method list; no external source is needed for that portion.
The CLs injected-error regression failed as intended under the old comparison; the one-sided convention regression also failed before the spec repair. Replaced direct-value literals at CLs, counting, normal, Poisson and tiny Asimov sites with actual generated row bounds; both precisions now receive the same rounded inputs where compared.

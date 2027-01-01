I will resolve the retained C number-form integration findings, starting with Java header coverage.
I will preserve the implemented C ABI and its acceptance criteria.
I will run focused tests and lint steps; the factory owns the whole gate run.
The retained Java test treats rm_ratio inputs as ordinary Java inputs; other bindings already defer the new forms. mw-test does not support this Java test, so I am using the gate's direct javac/java commands.
Java BindingTest now passes: 97 C signatures, 532 f64 and 517 f32 fixture rows. C number-form coverage, 258 generated examples/edge cases and seven replay checks also pass; next are lint and documentation checks.
Workspace Clippy with warnings denied and workspace rustdoc with warnings denied both pass. Generator checks and all required lint commands pass. I am checking the exact bundled-jar Java invocation used at the retained gate failure.

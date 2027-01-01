Continue the existing JavaScript number-form implementation and resolve the retained cross-binding review failure.
Read repository rules and inspect the export-name verification before changing its expectations.
Run focused cross-binding and number-form tests plus applicable lint steps; the full gate is reserved for factory checks.
The declarations and runtime exports already agree; the retained Rust test still expects 47 declarations rather than 188 after adding three forms per plain function. Reproducing that failure before updating the stale assertion.
Reproduced the exact retained failure (188 versus 47). Updated only the stale expected declaration count and explanatory test comment; exact runtime/declaration name equality remains enforced. mw-test cannot dispatch this Rust test (it passes Python paths to cargo), so using the project's focused cargo and Node commands directly.

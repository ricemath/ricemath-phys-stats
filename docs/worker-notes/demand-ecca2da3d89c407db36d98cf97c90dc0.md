Continue the existing JavaScript number-form implementation and resolve the retained cross-binding review failure.
Read repository rules and inspect the export-name verification before changing its expectations.
Run focused cross-binding and number-form tests plus applicable lint steps; the full gate is reserved for factory checks.
The declarations and runtime exports already agree; the retained Rust test still expects 47 declarations rather than 188 after adding three forms per plain function. Reproducing that failure before updating the stale assertion.

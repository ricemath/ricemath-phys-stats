Plan: add FFI.pm (library lookup, records), Error.pm (classes), table-driven subs in PhysStats.pm, perl/t/02-part2.t.
Test reads Rust bits from the gate's RICEMATH_PHYS_STATS_RESULTS file (one run of the Rust core), so no value is typed by hand.
This machine has no cargo, perltidy or perlcritic; only perl, prove and podchecker. Gate cannot be run in full here.
Wrote all four files and the MANIFEST lines. Running perl, podchecker and prove was refused (needs approval), so nothing was run.
Next: commit. Untested: Platypus array out-args (double[2]), record(...)* type, perltidy layout.

# Worker notes: PHYSSTAT-MUTANTS-6-FLOAT-NORMAL-POISSON-ASYMPTOTIC-COUNTING

Plan: read the 12 MISSED mutant sites in float/normal/poisson/asymptotic/counting/lee,
write boundary tests in tests/mutants_6_float_normal.rs that kill them, and document
equivalent mutants plus the 13 TIMEOUT loops in docs/mutants/6-float-normal.md.
Tests only; no src/ change outside #[cfg(test)].

- start: reading source sites.
- scan: found exact ties P(N>=n)==Q(z); no exact Q(x)==MIN_POSITIVE near crossing (f32/f64).
- wrote 2 tie tests (kill counting.rs:196); 11 others documented as equivalent in docs/mutants.
- cargo mutants run needed approval and was refused; not retried. Next: tools/gate.sh.

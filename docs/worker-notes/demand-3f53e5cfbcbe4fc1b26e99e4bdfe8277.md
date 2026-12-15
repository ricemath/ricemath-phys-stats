Implement the scalar batch API within the authorized scope.
Read the plan and provenance, then choose fixed-arithmetic candidates.
Write failing lane-equivalence and length tests before implementing kernels.
Update required specifications and user pages, then run the project gate.
Tests first: batch imports failed as expected. Added one scalar batch function with shape errors and bounded stack chunks; now checking lane equivalence.
Focused tests pass in both float types. Added batch spec and report replay using existing oracle rows; checking lint and documentation coverage next.

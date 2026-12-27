I will inspect the release notice tooling and package paths named by the task.
I will compare the current tree with the specified compiled crate licenses and copy rules.
I will make the smallest in-scope fixes and focused verification, since the full gate exceeds this run's budget.
I will record each attempt and any blockers here as the work proceeds.
The NOTICE check passes, but the wheel test cannot collect standalone because the gate's C library and installed wheel are absent. I will run npm packaging independently and then build a local wheel if maturin is available.

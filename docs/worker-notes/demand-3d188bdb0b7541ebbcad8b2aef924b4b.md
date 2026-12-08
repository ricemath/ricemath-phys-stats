# Worker notes: PHYSSTAT-README-FOR-RUST-USERS, revision 2

Plan: the review says tools/gate.sh exits 1, with findings in tests/readme_for_users.rs
(the "{document} does not exist" check). I run the gate, find the failing step, fix it
in tests/readme_for_users.rs or README.md only, and rerun the gate until GATE GREEN.

- start: run tools/gate.sh to see the failure.
- gate failed at `cargo fmt --check` on tests/readme_for_users.rs (two long assert! lines). Ran rustfmt on that file; next: rerun gate.

start: plan onoff_z_bi/p_bi in src/onoff.rs, new src/fc_gauss.rs, oracle, docs. Read AGENTS.md first.
- 2026-12-25T01:01:01Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-71f89c21c0c3471abbbbded451d152e7.md.
onoff_z_bi/p_bi written in src/onoff.rs (uses crate beta_cdf: exists, accurate saddle-point form). next: fc_gauss.rs, lib.rs, oracle, tests, docs
- 2026-12-25T01:03:32Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: docs/worker-notes/demand-71f89c21c0c3471abbbbded451d152e7.md, src/fc_gauss.rs, src/lib.rs, src/onoff.rs, tests/data/z_bi_fc_gauss.tsv, tools/oracle/gen_z_bi_fc_gauss.py.
- 2026-12-25T01:05:34Z launcher: no commit for 60 s; 363 s elapsed. Files changed so far: docs/worker-notes/demand-71f89c21c0c3471abbbbded451d152e7.md, src/fc_gauss.rs, src/lib.rs, src/onoff.rs, tests/data/z_bi_fc_gauss.tsv, tools/oracle/gen_z_bi_fc_gauss.py.
oracle+tests written; running cargo test z_bi_fc_gauss

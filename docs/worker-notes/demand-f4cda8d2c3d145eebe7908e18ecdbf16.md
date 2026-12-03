Ran tools/gate.sh on the head after the launcher merge of origin/dev-001: GATE GREEN (971 pytest passed, Rust and Perl steps pass or skip for missing tools).
No source change was needed; the failure in the earlier fact is not reproducible here.
Skipped here (tools missing): perlcritic, perltidy, prove (FFI::Platypus).

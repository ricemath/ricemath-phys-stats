Plan: extend cobol/generate.py to write a generated copybook of -U entries (one per in-scope function, calling the C _propagate with arrays by reference), plus an example program and the user-page text.
Why: the task asks for COBOL -U calls, note access and an example; copybooks are generated, never hand-edited.
- Read AGENTS.md, cobol/generate.py, capi/include/ricemath_phys_stats_uncertain.h (rm_phys_stats_*_propagate, note_text).
- Done: generator writes RMPHYS-UNCERTAIN(-DATA).cpy; cobol/example/uncertain.cob; README section + expected output; gate step; tests/cobol_uncertain.rs (3 pass); check_pages ok.
- Not done: full tools/gate.sh (long, not run here); other bindings' reference table check (Ada/Fortran not touched); CHANGELOG line.

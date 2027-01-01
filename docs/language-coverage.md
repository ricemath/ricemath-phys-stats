# Language coverage

Each language folder of ricemath-phys-stats should have the same functions as the C header. A few
functions are not in a language yet, or cannot be in it. The list of functions that are not written yet is
in `tools/language_gaps/LANGUAGE.txt`, one file per language. The table below lists the functions that
a language cannot have, with the reason. A check in the gate reads the header, the language folders, this table and that list. The table is
also records number forms assigned to separate language tasks.

| language | function | reason |
| --- | --- | --- |
| wasm | rm_physstats_*_ratio | the forms of this language come with its own task |
| wasm | rm_physstats_*_i64 | the forms of this language come with its own task |
| python | rm_physstats_*_ratio | the forms of this language come with its own task |
| python | rm_physstats_*_i64 | the forms of this language come with its own task |
| go | rm_physstats_*_ratio | the forms of this language come with its own task |
| go | rm_physstats_*_i64 | the forms of this language come with its own task |
| ada | rm_physstats_*_ratio | the forms of this language come with its own task |
| ada | rm_physstats_*_i64 | the forms of this language come with its own task |
| r | rm_physstats_*_ratio | the forms of this language come with its own task |
| r | rm_physstats_*_i64 | the forms of this language come with its own task |
| java | rm_physstats_*_ratio | the forms of this language come with its own task |
| java | rm_physstats_*_i64 | the forms of this language come with its own task |
| csharp | rm_physstats_*_ratio | the forms of this language come with its own task |
| csharp | rm_physstats_*_i64 | the forms of this language come with its own task |
| fortran | rm_physstats_*_ratio | the forms of this language come with its own task |
| fortran | rm_physstats_*_i64 | the forms of this language come with its own task |
| cobol | rm_physstats_*_ratio | the forms of this language come with its own task |
| cobol | rm_physstats_*_i64 | the forms of this language come with its own task |
| perl | rm_physstats_*_ratio | the forms of this language come with its own task |
| perl | rm_physstats_*_i64 | the forms of this language come with its own task |
| matlab | rm_physstats_*_ratio | the forms of this language come with its own task |
| matlab | rm_physstats_*_i64 | the forms of this language come with its own task |
| excel | rm_physstats_*_ratio | the forms of this language come with its own task |
| excel | rm_physstats_*_i64 | the forms of this language come with its own task |
| excel-xll | rm_physstats_*_ratio | the forms of this language come with its own task |
| excel-xll | rm_physstats_*_i64 | the forms of this language come with its own task |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.

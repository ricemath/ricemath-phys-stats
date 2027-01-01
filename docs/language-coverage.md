# Language coverage

Each language folder of ricemath-phys-stats should have the same functions as the C header. A few
functions are not in a language yet, or cannot be in it. The list of functions that are not written yet is
in `tools/language_gaps/LANGUAGE.txt`, one file per language. The table below lists the functions that
<<<<<<< HEAD
a language cannot have, with the reason. A check in the gate reads the header, the language folders, this table and that list. The table is
also records number forms assigned to separate language tasks.

| language | function | reason |
| --- | --- | --- |
| wasm | *_ratio | the forms of this language come with its own task |
| wasm | *_i64 | the forms of this language come with its own task |
| go | *_ratio | the forms of this language come with its own task |
| go | *_i64 | the forms of this language come with its own task |
| ada | *_ratio | the forms of this language come with its own task |
| ada | *_i64 | the forms of this language come with its own task |
| r | *_ratio | the forms of this language come with its own task |
| r | *_i64 | the forms of this language come with its own task |
| java | *_ratio | the forms of this language come with its own task |
| java | *_i64 | the forms of this language come with its own task |
| csharp | *_ratio | the forms of this language come with its own task |
| csharp | *_i64 | the forms of this language come with its own task |
| fortran | *_ratio | the forms of this language come with its own task |
| fortran | *_i64 | the forms of this language come with its own task |
| cobol | *_ratio | the forms of this language come with its own task |
| cobol | *_i64 | the forms of this language come with its own task |
| perl | *_ratio | the forms of this language come with its own task |
| perl | *_i64 | the forms of this language come with its own task |
| matlab | *_ratio | the forms of this language come with its own task |
| matlab | *_i64 | the forms of this language come with its own task |
| excel | *_ratio | the forms of this language come with its own task |
| excel | *_i64 | the forms of this language come with its own task |
| excel-xll | *_ratio | the forms of this language come with its own task |
| excel-xll | *_i64 | the forms of this language come with its own task |
=======
a language cannot have, with the reason. A check in the gate reads the header, the language folders, this table and that list. The table records technical limits of each binding. It
also records functions whose Ada names differ from the C names.

| language | function | reason |
| --- | --- | --- |
| ada | cls_expected_limits_propagate | the name is Uncertain.Cls_Expected_Limits (with R and per-band gradients) |
| ada | cls_expected_limits_u | the name is Uncertain.Cls_Expected_Limits (Measured inputs) |
| ada | cls_upper_limit_propagate | the name is Uncertain.Cls_Upper_Limit (with R and Gradient) |
| ada | cls_upper_limit_u | the name is Uncertain.Cls_Upper_Limit (Measured inputs) |
| excel-xll | cash | The XLL accepts scalar double inputs only; this C function requires arrays of counts and model means. |
| excel-xll | cstat | The XLL accepts scalar double inputs only; this C function requires arrays of counts and model means. |
| excel-xll | cstat_expected | The XLL accepts scalar double inputs only; this C function requires an array of model means. |
| excel-xll | wstat | The XLL accepts scalar double inputs only; this C function requires arrays of on/off counts and signal means. |
>>>>>>> a83627301f5ca6ddfb012859377582acc1219192

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.

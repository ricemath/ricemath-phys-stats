# Language coverage

Each language folder of ricemath-phys-stats should have the same functions as the C header. A few
functions are not in a language yet, or cannot be in it. The list of functions that are not written yet is
in `tools/language_gaps/LANGUAGE.txt`, one file per language. The table below lists the functions that
a language cannot have, with the reason. A check in the gate reads the header, the language folders, this table and that list. The table records technical limits of each binding.

| language | function | reason |
| --- | --- | --- |
| excel-xll | cash | The XLL accepts scalar double inputs only; this C function requires arrays of counts and model means. |
| excel-xll | cstat | The XLL accepts scalar double inputs only; this C function requires arrays of counts and model means. |
| excel-xll | cstat_expected | The XLL accepts scalar double inputs only; this C function requires an array of model means. |
| excel-xll | wstat | The XLL accepts scalar double inputs only; this C function requires arrays of on/off counts and signal means. |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.

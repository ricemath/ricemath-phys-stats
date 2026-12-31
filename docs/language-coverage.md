# Language coverage

Each language folder of ricemath-phys-stats should have the same functions as the C header. A few
functions are not in a language yet, or cannot be in it. The list of functions that are not written yet is
in `tools/language_gaps/LANGUAGE.txt`, one file per language. The table below lists the functions that
a language cannot have, with the reason. A check in the gate reads the header, the language folders, this table and that list. The table is
also records functions whose Ada names differ from the C names.

| language | function | reason |
| --- | --- | --- |
| ada | cls_expected_limits_propagate | the name is Uncertain.Cls_Expected_Limits (with R and per-band gradients) |
| ada | cls_expected_limits_u | the name is Uncertain.Cls_Expected_Limits (Measured inputs) |
| ada | cls_upper_limit_propagate | the name is Uncertain.Cls_Upper_Limit (with R and Gradient) |
| ada | cls_upper_limit_u | the name is Uncertain.Cls_Upper_Limit (Measured inputs) |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.

# Open verification findings after the independent recheck

Date: 2027-01-01. Assigned base: 3d220d415325f464791a279f2531e7af3237b5a3.
Grade: B. The final independent-recheck section of report.md is authoritative;
older SKIPPED/no entries remain as history, not as current results.

| Finding | Grade | Remaining observable work |
|---|---|---|
| F1 / D1.8, paper comparisons | B | Compare the remaining Cowan CLs, expected-limit and Asimov formulas; establish the Gross-Vitells one-sided crossing normalization; compare the Read, Li-Ma, Loader and Garwood formulas against permitted source texts. There are no statistical paper PDFs in this checkout. Runtime inventory and convention-presence tests pass, but prove neither paper agreement nor normalization. |
| F1 / D7.2, universal tolerance claim | B | Establish reference budgets or propagated error bounds for composite residuals, sums, inverse round trips and approximation checks. The repaired direct-value sites pass their actual row bounds (CLs k=16); the injected-error, NaN and zero-scale rejection tests pass. These repairs do not close the audit's explicitly unproved universal statement. |
| F4 / D2.1, D4.1, D5.15, sampling | B | Supply the requested normal draws, 1000-point normal property run, and 100 fresh points per function for the binding statement, or obtain an explicit owner decision about those criteria. Current replay requires at least three cases per function/type and the binding test exercised 422 calls, not 100 points per function. Keep the existing Go tolerance decision. |
| F4 / D4.2, round-trip conditioning | B | Establish a conditioning-aware inverse bound for the full requested interval, including near z=-8, where probability rounding loses information. The smaller tested interval and fresh replay pass. |
| F4 / D6.1, prose audit | B | Check each original public item's units, range, citation and f32 statement directly. The automated doc-section, float-choice, citation and example checks pass; section presence alone does not prove all prose requirements. |

Source availability is an offline limit. No source is described as forbidden merely because it is
missing. Follow repository provenance and licence rules before reading any newly supplied source;
never substitute a prohibited implementation or paid standard.

F2 is closed for the tested edge/error behavior; F3 is closed for the tested binding behavior.
Evidence rerun: 109 focused Rust tests, 48 no_std SVERIF tests, 108 doctests, seven C replay tests,
2805 C smoke checks, 1049 wasm fixture rows and three Python replay tests. Independent regeneration also reproduces all 532/517 fixture data rows exactly; only the
package-version header differs. No executed suite failed or ignored tests. The full gate (D7.6 and task criterion 3) is reserved for the factory;
this session makes no current GATE GREEN claim. Its pending execution is not a numerical finding.

# Exact numbers in the new functions (Rust)

An exact number (an integer, a fraction of two integers, a number that a standard defines, a
mathematical constant) is never written as rounded decimal text. `tools/check_exact_numbers.py`
keeps this rule in the gate.

## Files of the scope

`tools/exact_scope.txt` lists the files that `PHYSSTAT-FRACTION-INTERVALS-AND-CASH-RS` added to `src/`:

- `src/fraction.rs`
- `src/cash.rs`
- `src/beta.rs`

This note (`docs/expansion/fraction-intervals-and-cash-rs.md`) names no other new file. No file that
was in the library before those tasks got new functions, so none is named here. No function that was in
the library before is changed: each of its `f32` and `f64` results keeps its bits.

## Changed literals

None. The check found one decimal literal that is not exact in binary in the code of the three files,
and no formula number is written as rounded decimal text. The files use `T::from_f64` only for
integer-valued and binary-exact numbers, so no fraction had to replace a rounded decimal and no result
changed in the last bit. No test tolerance changed. No fixture changed.

## Marks

| File and line | Literal | Mark | Reason |
| --- | --- | --- | --- |
| `src/beta.rs:94` | `1e-30` | `// exact-ok:` | A guard against a zero denominator in the continued fraction (the floor of the ratio form). It is a limit of the algorithm, not a number of a formula or of a paper. |

## Results that changed in the last bit

None.

## Oracle

`tools/oracle/gen_fraction_cash.py` writes its decimal numbers (`"0.3"`, `"0.975"`) as text for
`mpmath`. They are inputs that a test chooses (a level, a rate, a model value), not exact numbers of a
formula. The formulas of the generator hold no rounded decimal. Nothing changed there, so the fixtures
were not made again.

## The check

- Reads the code of each file of the scope (no comments, strings or character literals), up to a
  line that is `#[cfg(test)]`. A path of the list that does not exist stops the check.
- A decimal literal passes when its text is exact in binary or a power of ten `1eN` with N of 0 or more,
  or when it has a mark `// cited: <source>`, `// exact-ok: <reason>`, or lies between
  `// cited-begin: <source>` and `// cited-end`, or `// exact-ok-begin: <reason>` and `// exact-ok-end`.
- A mark with no text after the colon stops the check.
- `python3 -I tools/check_exact_numbers.py --self-test` runs in the gate before the check, which runs
  before the cargo steps.

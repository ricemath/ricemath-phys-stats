# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and scipy (the oracle environment of the
ricemath projects; no package is installed for this repository). The gate does not run them; it checks
their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The only Python text of the oracle: each function once, generic over an arithmetic (mpmath at 60 digits = route O; numpy float32 or float64 scalars with one rounding per operation = the float model that measures `k`); route S (an independent mpmath calculation: incomplete gamma functions, quadrature, sorted sums, other root finders); route X (scipy.stats, numpy float64). |
| `gen_fixtures.py` | The cases, the input error rows, the scales, the tolerance factors and the decision margins. Writes `cases.tsv`, `cases_f32.tsv` and `MANIFEST`. It stops when routes O and S differ or when the float model fails where route O has a value. |

Run from the repository root (about 90 seconds):

```
nice -n 10 <python with mpmath, numpy, scipy> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate fails until
the generator is run again. Function rows do not run it and do not edit this directory.

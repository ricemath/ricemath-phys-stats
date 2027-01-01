# Excel XLL add-in

See [the XLL guide](../docs/excel-xll.md) for building, installation, domains and the full function table.
The harness in `tests/harness.c` checks registration, exported calls, errors and generated fixture replays.

| Excel formula | Result |
| --- | --- |
| `PHYSSTATS.FC_GAUSS_ACCEPTANCE(m, cl)` | Two cells: lower and upper accepted observations, in standard deviations |
| `PHYSSTATS.FC_GAUSS_INTERVAL(x, cl)` | Two cells: lower and upper nonnegative means, in standard deviations |
| `PHYSSTATS.FC_GAUSS_INTERVAL_SIGMA(x, sigma, cl)` | Two cells: lower and upper means, in observation units |
| `PHYSSTATS.VERSION()` | C library version as text |

The input conversion accepts scalar double arguments only. `cash`, `cstat`,
`cstat_expected` and `wstat` require arrays of counts or model means, which this
conversion cannot pass. See [language coverage](../docs/language-coverage.md).

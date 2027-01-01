# C library

See [the C API page](../docs/c-api.md) for build and calling instructions.

## Number types

Use the plain name for `double`, `_f32` for `float`, `_ratio` for `rm_ratio`
inputs, and `_i64` for `int64_t` inputs. An `int32_t` fits in `_i64` without loss.
C silently converts integers to `double`, including integers above 2^53. The
`_i64` form checks this conversion and returns an error instead of rounding an
integer. The ratio form normalizes signed denominators, rejects zero denominators,
and also rejects an integral ratio that cannot be represented exactly in `double`.
Other ratios round once to `double` before the existing numerical calculation.

All current ratio forms in [the shared index](../docs/number-forms.tsv) have rounded
results, so `_ratio` and `_i64` keep the plain output type. The `rm_ratio` input
struct has two `int64_t` fields, `num` and `den`. It is passed by value. Counts,
method selectors, output arrays, return codes and optional error details retain
their existing meaning. A float outside the finite `f32` range becomes an infinity
in C; the existing domain checks apply. For example, `z_from_p_f32` rejects
such a p-value. Normal tails retain their defined limits at infinity. Failed calls
preserve output storage.

```c
#include <stdio.h>
#include "ricemath_physstats.h"
int main(void) {
    float single = 0;
    double ratio = 0, integer = 0;
    rm_ratio zero = {0, 1};
    int32_t a = rm_physstats_normal_sf_f32(0.0f, &single, NULL);
    int32_t b = rm_physstats_normal_sf_ratio(zero, &ratio, NULL);
    int32_t c = rm_physstats_normal_sf_i64(INT64_C(0), &integer, NULL);
    printf("%d %.1f\n%d %.1f\n%d %.1f\n", a, (double)single, b, ratio, c, integer);
    return 0;
}
```

```text
0 0.5
0 0.5
0 0.5
```

`cash`, `cstat`, `cstat_expected` and `wstat` keep their existing `_f32` forms.
They have no `_ratio` or `_i64` form: converting their input lists needs
caller-supplied workspace that the present C binding does not provide. The library
allocates no storage. `onoff_profile_b_batch` has no plain C binding, so it has no
C number forms. [The generated coverage table](../docs/c-number-forms.tsv) checks these
exceptions against the shared index. Error-kind and version utilities have no real
parameters and need no number forms.

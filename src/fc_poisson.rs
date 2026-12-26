//! Feldman-Cousins intervals for the signal mean `mu` of a Poisson count with a known
//! background `b`: the acceptance interval of `n` for one `mu`, and the confidence interval of
//! `mu` for an observed `n` on a grid of `mu` values.
//!
//! Design point P12 (`PLAN.md`). For the mean `m = mu + b`, the counts are ranked by the
//! likelihood ratio `R(n) = P(n; m) / P(n; max(n, b))` (the best physical signal is
//! `max(0, n - b)`), and the acceptance interval holds the counts of the highest rank until
//! their probability is at least `cl`. `R` has one maximum (at `floor(m)` or `floor(m) + 1`)
//! and the interval grows from it. The confidence interval of `n` is the set of grid values
//! `mu_k = k * step` whose acceptance interval holds `n`.
//!
//! Inputs, checked first in this order (helpers of `crate::error`): `fc_acceptance`:
//! `check_mean("mu", ..)`, `check_mean("b", ..)`, `check_mean("mu", mu + b)`,
//! `check_level("cl", ..)`. `fc_interval`: `check_count("n", ..)`, `check_mean("b", ..)`,
//! `check_level("cl", ..)`, `check_positive("step", ..)`, `check_nonneg("mu_max", ..)`, then
//! `mu_max / step <= MAX_COUNT` (else `crate::error::invalid("step", ..)`).
//!
//! Method (the fixtures were checked with this method; `p(k, m)` is the crate-internal
//! `crate::poisson::pmf`, which has no input checks):
//!
//! 1. `fc_acceptance`: when `m <= 0`, `[0, 0]`. Else `k0 = count_floor(m)`: the largest
//!    count `k <= MAX_MEAN` with `T::from_u32(k) <= m`, by bisection over the counts (no
//!    float-to-integer cast). `R(k) = p(k, m) / p(k, max(T::from_u32(k), b))`. Start at
//!    `k0` when `R(k0) >= R(k0 + 1)`, else at `k0 + 1`; `n1 = n2 = start`, `sum = p(start, m)`.
//!    While `sum < cl`: the left candidate `n1 - 1` (only when `n1 > 0`) and the right
//!    candidate `n2 + 1`; take the left one when it exists and `R(n1 - 1) >= R(n2 + 1)`, else
//!    the right one; add its `p(., m)` to `sum`. The result is `[n1, n2]`.
//! 2. `fc_interval`: for `k = 0, 1, 2, ...` while `mu_k = T::from_u32(k) * step <= mu_max`:
//!    test `n1 <= n <= n2` with `[n1, n2] = fc_acceptance(mu_k, b, cl)`. `k_lo` is the first
//!    and `k_hi` the last `k` that holds `n`. No `k` holds `n`, or `k_hi` is the last grid
//!    point (the upper end is not reached below `mu_max`): `Error::NoValue`. The result is
//!    `[T::from_u32(k_lo) * step, T::from_u32(k_hi) * step]`.
//!
//! Fixture rows: `tests/fixtures/cases.tsv` and `cases_f32.tsv`. `args` = `mu, b, cl` or
//! `n, b, cl, step, mu_max`. Result vectors `[n1, n2]` (the test converts the counts with
//! `T::from_u32`) and `[mu_lo, mu_hi]`. A row has an exact bound, or a bound of one count or
//! one grid step where the oracle found a decision closer than its margin (the fixture
//! header).

use crate::error::{
    Error, MAX_COUNT, MAX_MEAN, check_count, check_level, check_mean, check_nonneg, check_positive,
    invalid, no_value,
};
use crate::float::Float;
use crate::poisson::pmf;

/// The largest count `k <= MAX_MEAN` with `T::from_u32(k) <= mean` (bisection; `mean > 0`).
fn count_floor<T: Float>(mean: T) -> u32 {
    let mut lo = 0_u32;
    let mut hi = MAX_MEAN;
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if T::from_u32(mid) <= mean {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    if T::from_u32(hi) <= mean { hi } else { lo }
}

/// `R(k) = P(k; mean) / P(k; max(k, b))`.
fn rank<T: Float>(k: u32, mean: T, b: T) -> T {
    let best = T::from_u32(k).max(b);
    pmf(k, mean) / pmf(k, best)
}

/// The acceptance interval, after the input checks. The growth follows the module doc.
fn accept<T: Float>(mu: T, b: T, cl: T) -> [u32; 2] {
    let mean = mu + b;
    if mean <= T::ZERO {
        return [0, 0];
    }
    let k0 = count_floor(mean);
    let above = k0 + 1;
    let start = if rank(k0, mean, b) >= rank(above, mean, b) {
        k0
    } else {
        above
    };
    let mut left = start;
    let mut right = start;
    let mut sum = pmf(start, mean);
    while sum < cl {
        if right == u32::MAX {
            break;
        }
        let next = right + 1;
        let take_left = left > 0 && rank(left - 1, mean, b) >= rank(next, mean, b);
        if take_left {
            left -= 1;
            sum = sum + pmf(left, mean);
        } else {
            right = next;
            sum = sum + pmf(right, mean);
        }
    }
    [left, right]
}

/// Tells you which counts the method accepts when the true signal is `mu`. You need it to build the
/// acceptance band, one signal value at a time.
///
/// The Feldman-Cousins acceptance interval `[n_low, n_high]` of a Poisson count for the
/// signal mean `mu` with known background `b`, at confidence level `cl`.
///
/// Counts are ranked by `R(n) = P(n; mu + b) / P(n; max(n, b))`. The interval starts at the
/// highest rank, `floor(mu + b)` or the next count, and adds the neighboring count of higher
/// rank until the probability of the interval is at least `cl`. A tie takes the lower count.
///
/// `mu` and `b` are finite and at least 0, `mu + b` is at most [`MAX_MEAN`],
/// and `cl` is finite and in `(0, 1)`.
///
/// # Usage
///
/// Construct the accepted observed counts for a proposed signal mean;
/// use [`fc_interval`] to invert this construction for an observation.
/// `mu` and `b` are finite expected event counts, both nonnegative, with
/// `mu + b <= 10^7`; `cl` is a finite fractional confidence level in `(0, 1)`.
/// Returns inclusive integer count endpoints, not bounds on the signal mean.
/// Near ranking ties, `f32` decisions can differ by one count; prefer `f64`
/// when those endpoint decisions matter.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"mu"` when `mu` or `mu + b` is not a Poisson mean; `"b"` when
/// `b` is not a Poisson mean; `"cl"` when `cl` is nonfinite or outside `(0, 1)`. The first input that
/// fails is the name in the error.
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::fc_acceptance;
/// assert_eq!(fc_acceptance(0.0_f64, 0.0, 0.9), Ok([0, 0]));
/// assert_eq!(fc_acceptance(4.0_f64, 0.0, 0.9).unwrap(), [1, 8]);
/// ```
///
/// # How it fits
///
/// [`fc_interval`] calls this function for each signal value of a grid. Compare with
/// [`crate::central_interval`], which has no background. To read more, see [confidence
/// interval](https://en.wikipedia.org/wiki/Confidence_interval).
///
/// # See also
///
/// [`fc_interval`] inverts acceptance intervals on a signal grid;
/// [`crate::central_interval`] gives a classical central interval without background.
///
/// # References
///
/// Method: `docs/methods/fc_poisson.md#fc_acceptance`.
/// Source: Feldman and Cousins (1998): no locator yet; not read.
/// Status: a gap; its source or derivation is not complete.
pub fn fc_acceptance<T: Float>(mu: T, b: T, cl: T) -> Result<[u32; 2], Error> {
    check_mean("mu", mu)?;
    check_mean("b", b)?;
    check_mean("mu", mu + b)?;
    check_level("cl", cl)?;
    Ok(accept(mu, b, cl))
}

/// Gives you the range of signal values that fit your count `n` over a background `b`. You need it
/// to report a signal with a proper range.
///
/// The Feldman-Cousins confidence interval `[mu_lo, mu_hi]` of the signal mean for an
/// observed count `n` and known background `b`, on the grid `k * step`.
///
/// A grid value is inside when [`fc_acceptance`] of that value holds `n`. The result is the
/// first and the last such value. The scan stops at `mu_max`.
///
/// `n` is at most [`MAX_COUNT`]. `b` is a Poisson mean. `cl` is finite and
/// in `(0, 1)`. `step` is finite and above 0. `mu_max` is finite and at least 0, and
/// `mu_max / step` is at most [`MAX_COUNT`].
///
/// # Usage
///
/// Infer signal-mean bounds from an observed count using Feldman-Cousins ordering;
/// use [`fc_acceptance`] for accepted counts at a single proposed mean.
/// `n` is an observed count up to `10^6`; `b` is a finite expected background
/// count in `[0, 10^7]`; `cl` is finite and in `(0, 1)`.
/// `step > 0` and `mu_max >= 0` are finite expected signal counts, with
/// `mu_max / step <= 10^6`; every scanned mean plus `b` must be at most `10^7`.
/// Results are grid endpoints in expected counts: choose a fine enough step and
/// extend `mu_max` past the interval. Near ties, `f32` can shift a grid endpoint.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"n"`, `"b"`, `"cl"`, `"step"` or `"mu_max"`, the first input
/// that fails its rule. `"step"` also when `mu_max / step` is above `10^6`. A grid value
/// or its sum with `b` outside `[0, 10^7]` reports `"mu"`.
/// [`Error::NoValue`] when no grid value holds `n`, or when the last grid value still holds
/// `n` (the upper end is not below `mu_max`).
///
/// # Examples
///
/// ```
/// use ricemath_phys_stats::fc_interval;
/// let [lo, up] = fc_interval(0, 0.0_f64, 0.9, 0.01, 10.005).unwrap();
/// assert_eq!(lo.to_bits(), 0);
/// // 243 steps of 0.01; the absolute error stays within 16 machine epsilons times the value.
/// assert!((up - 2.43).abs() <= 16.0 * f64::EPSILON * 2.43);
/// ```
///
/// # How it fits
///
/// This function calls [`fc_acceptance`] at each grid value. The CLs choice for the same task is
/// [`crate::cls_upper_limit`]. With no background, use [`crate::central_interval`]. To read more,
/// see [confidence interval](https://en.wikipedia.org/wiki/Confidence_interval).
///
/// # See also
///
/// [`fc_acceptance`] gives accepted counts for a proposed mean;
/// [`crate::central_interval`] gives a central interval without background;
/// [`crate::cls_upper_limit`] gives a CLs upper signal bound.
///
/// # References
///
/// Method: `docs/methods/fc_poisson.md#fc_interval`.
/// Source: Feldman and Cousins (1998): no locator yet; not read.
/// Status: a gap; its source or derivation is not complete.
pub fn fc_interval<T: Float>(n: u32, b: T, cl: T, step: T, mu_max: T) -> Result<[T; 2], Error> {
    check_count("n", n)?;
    check_mean("b", b)?;
    check_level("cl", cl)?;
    check_positive("step", step)?;
    check_nonneg("mu_max", mu_max)?;
    if mu_max / step > T::from_u32(MAX_COUNT) {
        return Err(invalid("step", "mu_max / step must be at most 1e6"));
    }
    let mut k = 0_u32;
    let mut last = 0_u32;
    let mut saw_grid = false;
    let mut k_lo = 0_u32;
    let mut k_hi = 0_u32;
    let mut found = false;
    loop {
        let mu_k = T::from_u32(k) * step;
        if mu_k > mu_max {
            break;
        }
        last = k;
        saw_grid = true;
        let [n_lo, n_hi] = fc_acceptance(mu_k, b, cl)?;
        if n_lo <= n && n <= n_hi {
            if !found {
                k_lo = k;
                found = true;
            }
            k_hi = k;
        }
        if k == u32::MAX {
            break;
        }
        k += 1;
    }
    if !saw_grid || !found || k_hi == last {
        return Err(no_value("the upper end is not below mu_max"));
    }
    Ok([T::from_u32(k_lo) * step, T::from_u32(k_hi) * step])
}

include!("fc_poisson_u.rs");

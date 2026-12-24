package physstats

import "math"

// This file holds the uncertainty forms of ClsValues, ClsUpperLimit and
// ClsExpectedLimits. The counts are exact. ClsExpectedLimits has a seam: the
// background quantile count k is a step function of b. When b plus or minus
// two standard deviations changes k, the step of the limit across the seam
// and the deviation of each side are calculated at run time; the largest
// deviation u decides. A step of at most 0.01 u is a corner (near_limit for b,
// gradient scaled by (u+s)/u); a larger step makes that band unavailable.

const clsMaxCount = 1_000_000

var clsBNames = []string{"b", "cl"}

func clsPmf(n uint32, mu float64) float64 {
	p, err := PoissonPmf(n, mu)
	if err != nil {
		return 0
	}
	return p
}

// clsAll returns the three-or-more outputs of one call, or an error when
// every output is lost.
func clsAll[T Float](fs []Field[T]) ([]Field[T], error) {
	if err := lostEvery(fs...); err != nil {
		return nil, err
	}
	return fs, nil
}

// ClsValuesU returns ClsValues as [CLs+b, CLb, CLs] with their standard
// deviations. n is exact. The slopes use dCDF(n; m)/dm = -P(n; m).
func ClsValuesU[T Float](n uint32, s, b Measured[T]) ([3]Field[T], error) {
	return ClsValuesPropagate(n, []T{s.Value, b.Value}, []T{s.StdDev, b.StdDev}, nil)
}

// ClsValuesPropagate is the slice form of ClsValuesU, in the order [s, b].
func ClsValuesPropagate[T Float](n uint32, value, stdDev []T, corr [][]float64) ([3]Field[T], error) {
	names := []string{"s", "b"}
	u, err := checkShape(names, value, stdDev, corr)
	if err != nil {
		return [3]Field[T]{}, err
	}
	v, err := ClsValues(n, value[0], value[1])
	if err != nil {
		return [3]Field[T]{}, err
	}
	sf, bf := float64(value[0]), float64(value[1])
	p1, p0 := clsPmf(n, sf+bf), clsPmf(n, bf)
	cb, csb := clsCdf(n, bf), clsCdf(n, sf+bf)
	w := nearLimit("s", sf, u[0], 0, countingTop)
	if w == nil {
		w = nearLimit("b", bf, u[1], 0, countingTop)
	}
	grads := [3][]float64{
		{-p1, -p1},
		{0, -p0},
		{-p1 / cb, -p1/cb + csb*p0/(cb*cb)},
	}
	var out [3]Field[T]
	for i := range out {
		if out[i], err = Propagate(v[i], names, grads[i], u, corr, w); err != nil {
			return [3]Field[T]{}, err
		}
	}
	if _, err := clsAll(out[:]); err != nil {
		return [3]Field[T]{}, err
	}
	return out, nil
}

// clsUpperSlopes returns [d/db, d/dcl] of the upper limit s of count events,
// by the implicit derivative of CDF(n; s+b) - (1-cl) CDF(n; b) = 0.
func clsUpperSlopes(count uint32, bf, cl, s float64) []float64 {
	p1 := clsPmf(count, s+bf)
	p0 := clsPmf(count, bf)
	return []float64{-1 + (1-cl)*p0/p1, clsCdf(count, bf) / p1}
}

// ClsUpperLimitU returns ClsUpperLimit with its standard deviation. n is
// exact; b and cl are measured. The slopes are implicit, never a derivative
// of the root loop.
func ClsUpperLimitU[T Float](n uint32, b, cl Measured[T]) (Field[T], error) {
	return ClsUpperLimitPropagate(n, []T{b.Value, cl.Value}, []T{b.StdDev, cl.StdDev}, nil)
}

// ClsUpperLimitPropagate is the slice form of ClsUpperLimitU, in the order [b, cl].
func ClsUpperLimitPropagate[T Float](n uint32, value, stdDev []T, corr [][]float64) (Field[T], error) {
	u, err := checkShape(clsBNames, value, stdDev, corr)
	if err != nil {
		return Field[T]{}, err
	}
	v, err := ClsUpperLimit(n, value[0], value[1])
	if err != nil {
		return Field[T]{}, err
	}
	bf, cf := float64(value[0]), float64(value[1])
	w := nearLimit("b", bf, u[0], 0, countingTop)
	if w == nil {
		w = nearLimit("cl", cf, u[1], 0, 1)
	}
	return Propagate(v, clsBNames, clsUpperSlopes(n, bf, cf, float64(v)), u, corr, w)
}

// clsQuantileCount returns the smallest n with CDF(n; b) >= q.
func clsQuantileCount(b, q float64) (uint32, bool) {
	n := uint32(0)
	for clsCdf(n, b) < q {
		if n >= clsMaxCount {
			return 0, false
		}
		n++
	}
	return n, true
}

// clsSeamAt bisects for the seam in b between b0 (count k0) and other, and
// returns the largest b that still has count k0.
func clsSeamAt(k0 uint32, q, b0, other float64) float64 {
	near, far := b0, other
	for range 50 {
		mid := near + (far-near)/2
		if k, ok := clsQuantileCount(mid, q); ok && k == k0 {
			near = mid
		} else {
			far = mid
		}
	}
	return near
}

// ClsExpectedLimitsU returns ClsExpectedLimits as five fields with their
// standard deviations. b and cl are measured. When every band is lost the
// call returns an error.
func ClsExpectedLimitsU[T Float](b, cl Measured[T]) ([5]Field[T], error) {
	return ClsExpectedLimitsPropagate([]T{b.Value, cl.Value}, []T{b.StdDev, cl.StdDev}, nil)
}

// ClsExpectedLimitsPropagate is the slice form of ClsExpectedLimitsU, in the
// order [b, cl]. Each gradient is [ds/db, ds/dcl] at the quantile count of
// the nominal b, also for an exact input. A band at a jump has NaN and Err.
func ClsExpectedLimitsPropagate[T Float](value, stdDev []T, corr [][]float64) ([5]Field[T], error) {
	u, err := checkShape(clsBNames, value, stdDev, corr)
	if err != nil {
		return [5]Field[T]{}, err
	}
	v, err := ClsExpectedLimits(value[0], value[1])
	if err != nil {
		return [5]Field[T]{}, err
	}
	bf, cf := float64(value[0]), float64(value[1])
	alpha := 1 - cf
	qs := [5]float64{normalSf64(2), normalSf64(1), 0.5, normalSf64(-1), normalSf64(-2)}
	rng := clsNearLimit(bf, cf, u)
	probes := [2]float64{bf - 2*u[0], bf + 2*u[0]}
	var out [5]Field[T]
	for i, q := range qs {
		k0, _ := clsQuantileCount(bf, q)
		s0, err := clsUpperAt(k0, bf, alpha)
		if err != nil {
			return [5]Field[T]{}, err
		}
		g0 := clsUpperSlopes(k0, bf, cf, s0)
		bestSd, bestG := StdDevOf(g0, u, corr), g0
		bestSd, bestG, step, seam, err := clsSeamProbe(k0, bf, cf, alpha, q, probes, u, corr, bestSd, bestG)
		if err != nil {
			return [5]Field[T]{}, err
		}
		switch {
		case seam && step > SeamStepLimit*bestSd:
			out[i] = unavailable(v[i], "the quantile count changes within 2 std_dev of b and the limit jumps")
		case seam:
			scale := 1.0
			if bestSd > 0 {
				scale = (bestSd + step) / bestSd
			}
			g := []float64{bestG[0] * scale, bestG[1] * scale}
			w := &Warning{Kind: NearLimit, Input: "b"}
			if out[i], err = Propagate(v[i], clsBNames, g, u, corr, w); err != nil {
				return [5]Field[T]{}, err
			}
		default:
			if out[i], err = Propagate(v[i], clsBNames, g0, u, corr, rng); err != nil {
				return [5]Field[T]{}, err
			}
		}
	}
	if _, err := clsAll(out[:]); err != nil {
		return [5]Field[T]{}, err
	}
	return out, nil
}

// clsSeamProbe probes the quantile count at b +- 2 std_dev. It returns the
// largest-deviation gradient, the largest output step and whether a seam lies
// in range.
func clsSeamProbe(k0 uint32, bf, cf, alpha, q float64, probes [2]float64, u []float64, corr [][]float64, bestSd float64, bestG []float64) (gotSd float64, gotG []float64, step float64, seam bool, gotErr error) {
	step, seam = 0.0, false
	if u[0] <= 0 {
		return bestSd, bestG, step, seam, nil
	}
	for _, pb := range probes {
		if !(pb > 0 && pb <= countingTop) {
			continue
		}
		k1, ok := clsQuantileCount(pb, q)
		if !ok || k1 == k0 {
			continue
		}
		seam = true
		s1, err := clsUpperAt(k1, bf, alpha)
		if err != nil {
			return 0, nil, 0, false, err
		}
		g1 := clsUpperSlopes(k1, bf, cf, s1)
		if sd1 := StdDevOf(g1, u, corr); sd1 > bestSd {
			bestSd, bestG = sd1, g1
		}
		edge := clsSeamAt(k0, q, bf, pb)
		a, err := clsUpperAt(k0, edge, alpha)
		if err != nil {
			return 0, nil, 0, false, err
		}
		c, err := clsUpperAt(k1, edge, alpha)
		if err != nil {
			return 0, nil, 0, false, err
		}
		step = math.Max(step, math.Abs(a-c))
	}
	return bestSd, bestG, step, seam, nil
}

// clsNearLimit returns the near_limit warning of b or cl, or nil.
func clsNearLimit(bf, cf float64, u []float64) *Warning {
	if w := nearLimit("b", bf, u[0], 0, countingTop); w != nil {
		return w
	}
	return nearLimit("cl", cf, u[1], 0, 1)
}

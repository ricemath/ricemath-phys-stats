package physstats

import "math"

// This file holds the uncertainty forms of GrossVitellsPGlobal and
// TrialsFactor. Both have no formula seam. The slope for q is infinite at
// q = 0 (a square root): an exact q gives deviation 0 there, a q with a
// positive deviation gives an unavailable output.

var leeNames = []string{"q", "n_ref", "q_ref"}

// leeSlopes returns the slopes of the global p-value G, or of T = G/p_local,
// for [q, n_ref, q_ref], in float64.
func leeSlopes(trials bool, q, n, qr float64) []float64 {
	e := math.Exp(-(q - qr) * 0.5)
	z := math.Sqrt(q)
	dp := -normalPdf(z) / (2 * z)
	p := normalSf(z)
	gv := p + n*e
	dg := []float64{dp - 0.5*n*e, e, 0.5 * n * e}
	if trials {
		return []float64{dg[0]/p - gv*dp/(p*p), dg[1] / p, dg[2] / p}
	}
	return dg
}

func leePropagate[T Float](trials bool, value, stdDev []T, corr [][]float64) (Field[T], error) {
	u, err := checkShape(leeNames, value, stdDev, corr)
	if err != nil {
		return Field[T]{}, err
	}
	plain := GrossVitellsPGlobal[T]
	if trials {
		plain = TrialsFactor[T]
	}
	v, err := plain(value[0], value[1], value[2])
	if err != nil {
		return Field[T]{}, err
	}
	var w *Warning
	for i, n := range leeNames {
		if w = nearLimit(n, float64(value[i]), u[i], 0, math.Inf(1)); w != nil {
			break
		}
	}
	g := leeSlopes(trials, float64(value[0]), float64(value[1]), float64(value[2]))
	return Propagate(v, leeNames, g, u, corr, w)
}

// GrossVitellsPGlobalU returns GrossVitellsPGlobal with its standard
// deviation. Each input has the range [0, inf); a nominal value within two
// standard deviations of 0 warns near_limit for that input.
func GrossVitellsPGlobalU[T Float](q, nRef, qRef Measured[T]) (Field[T], error) {
	return GrossVitellsPGlobalPropagate([]T{q.Value, nRef.Value, qRef.Value}, []T{q.StdDev, nRef.StdDev, qRef.StdDev}, nil)
}

// GrossVitellsPGlobalPropagate is the slice form of GrossVitellsPGlobalU, in
// the order [q, n_ref, q_ref].
func GrossVitellsPGlobalPropagate[T Float](value, stdDev []T, corr [][]float64) (Field[T], error) {
	return leePropagate(false, value, stdDev, corr)
}

// TrialsFactorU returns TrialsFactor with its standard deviation, with the
// inputs, ranges and warnings of GrossVitellsPGlobalU.
func TrialsFactorU[T Float](q, nRef, qRef Measured[T]) (Field[T], error) {
	return TrialsFactorPropagate([]T{q.Value, nRef.Value, qRef.Value}, []T{q.StdDev, nRef.StdDev, qRef.StdDev}, nil)
}

// TrialsFactorPropagate is the slice form of TrialsFactorU, in the order
// [q, n_ref, q_ref].
func TrialsFactorPropagate[T Float](value, stdDev []T, corr [][]float64) (Field[T], error) {
	return leePropagate(true, value, stdDev, corr)
}

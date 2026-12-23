package physstats

import "math"

// This file holds the uncertainty form of FcInterval. The ends of the
// interval are steps on the grid mu = k*step, so their slope is zero almost
// everywhere and a jump near it. The call evaluates the plain function at
// each input plus or minus two standard deviations. An end that moves there
// is unavailable (NaN and Err); an end that does not move has deviation 0.
// When every end is lost the call returns an error.

// FcIntervalU returns FcInterval as [lower, upper] with their standard
// deviations. n is exact; b, cl, step and muMax are measured.
func FcIntervalU[T Float](n uint32, b, cl, step, muMax Measured[T]) ([2]Field[T], error) {
	return FcIntervalPropagate(n,
		[]T{b.Value, cl.Value, step.Value, muMax.Value},
		[]T{b.StdDev, cl.StdDev, step.StdDev, muMax.StdDev}, nil)
}

// FcIntervalPropagate is the slice form of FcIntervalU, in the order
// [b, cl, step, mu_max]. The correlation matrix is checked but does not change
// the decision about a jump.
func FcIntervalPropagate[T Float](n uint32, value, stdDev []T, corr [][]float64) ([2]Field[T], error) {
	names := []string{"b", "cl", "step", "mu_max"}
	u, err := checkShape(names, value, stdDev, corr)
	if err != nil {
		return [2]Field[T]{}, err
	}
	v, err := FcInterval(n, value[0], value[1], value[2], value[3])
	if err != nil {
		return [2]Field[T]{}, err
	}
	x := make([]float64, len(value))
	for i, e := range value {
		x[i] = float64(e)
	}
	w := nearLimit("b", x[0], u[0], 0, countingTop)
	if w == nil {
		w = nearLimit("cl", x[1], u[1], 0, 1)
	}
	if w == nil {
		w = nearLimit("step", x[2], u[2], 0, math.Inf(1))
	}
	if w == nil {
		w = nearLimit("mu_max", x[3], u[3], 0, math.Inf(1))
	}
	var moved [2]bool
	for i, ui := range u {
		if ui <= 0 {
			continue
		}
		for _, sign := range [2]float64{-2, 2} {
			y := append([]float64(nil), x...)
			y[i] += sign * ui
			if q, err := FcInterval(n, T(y[0]), T(y[1]), T(y[2]), T(y[3])); err == nil {
				moved[0] = moved[0] || q[0] != v[0]
				moved[1] = moved[1] || q[1] != v[1]
			}
		}
	}
	var out [2]Field[T]
	for i := range out {
		if moved[i] {
			out[i] = unavailable(v[i], "the interval end jumps within 2 std_dev of an input")
			continue
		}
		out[i] = Field[T]{Uncertain: Uncertain[T]{Value: v[i], Warning: w}, Gradient: make([]T, len(value))}
	}
	if err := lostEvery(out[0], out[1]); err != nil {
		return [2]Field[T]{}, err
	}
	return out, nil
}

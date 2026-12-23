package physstats

import "math"

// This file holds the uncertainty forms of the plain functions that have no
// formula seam: NormalSf, NormalCdf and SidakPGlobal. The U form takes one
// Measured per numeric input in the order of the plain call. The Propagate
// form takes slices (value, stdDev) in the same order and an optional
// correlation matrix (nil is the identity); its Field holds the full gradient.

// checkShape checks the length of the slices and of the correlation matrix,
// then the standard deviations and the matrix, as the Rust forms do before
// the plain call.
func checkShape[T Float](names []string, value, stdDev []T, corr [][]float64) ([]float64, error) {
	n := len(names)
	if len(value) != n || len(stdDev) != n {
		return nil, &UncertainError{Kind: ErrUnavailable, Reason: "value and std_dev must have one entry per input"}
	}
	if err := CheckStdDevs(names, stdDev); err != nil {
		return nil, err
	}
	if corr != nil {
		if err := CheckCorrelation(corr, n); err != nil {
			return nil, err
		}
	}
	u := make([]float64, n)
	for i, s := range stdDev {
		u[i] = float64(s)
	}
	return u, nil
}

// nearLimit returns the near_limit warning when value plus or minus two
// standard deviations leaves [lo, hi) (hi is not a hard limit here: the plain
// call has already accepted the value).
func nearLimit(input string, value, stdDev, lo, hi float64) *Warning {
	if value-2*stdDev < lo || value+2*stdDev >= hi {
		return &Warning{Kind: NearLimit, Input: input}
	}
	return nil
}

func normalPdf(z float64) float64 { return math.Exp(-0.5*z*z) / math.Sqrt(2*math.Pi) }

func normalTail[T Float](value, stdDev []T, corr [][]float64, plain func(T) (T, error), slope float64) (Field[T], error) {
	u, err := checkShape([]string{"z"}, value, stdDev, corr)
	if err != nil {
		return Field[T]{}, err
	}
	v, err := plain(value[0])
	if err != nil {
		return Field[T]{}, err
	}
	return Propagate(v, []string{"z"}, []float64{slope * normalPdf(float64(value[0]))}, u, corr, nil)
}

// NormalSfU returns NormalSf with the standard deviation phi(z) * sd(z). It
// returns the error of NormalSf when z is NaN. z has no range limit, so there
// is no warning.
func NormalSfU[T Float](z Measured[T]) (Field[T], error) {
	return NormalSfPropagate([]T{z.Value}, []T{z.StdDev}, nil)
}

// NormalSfPropagate is the slice form of NormalSfU; the gradient is -phi(z).
// corr is nil or a 1 by 1 correlation matrix.
func NormalSfPropagate[T Float](value, stdDev []T, corr [][]float64) (Field[T], error) {
	return normalTail(value, stdDev, corr, NormalSf[T], -1)
}

// NormalCdfU returns NormalCdf with the standard deviation phi(z) * sd(z).
func NormalCdfU[T Float](z Measured[T]) (Field[T], error) {
	return NormalCdfPropagate([]T{z.Value}, []T{z.StdDev}, nil)
}

// NormalCdfPropagate is the slice form of NormalCdfU; the gradient is +phi(z).
func NormalCdfPropagate[T Float](value, stdDev []T, corr [][]float64) (Field[T], error) {
	return normalTail(value, stdDev, corr, NormalCdf[T], 1)
}

// SidakPGlobalU returns SidakPGlobal with its standard deviation. A nominal
// value within two standard deviations of a limit gives a near_limit warning
// for that input.
func SidakPGlobalU[T Float](pLocal, trials Measured[T]) (Field[T], error) {
	return SidakPGlobalPropagate([]T{pLocal.Value, trials.Value}, []T{pLocal.StdDev, trials.StdDev}, nil)
}

// SidakPGlobalPropagate is the slice form of SidakPGlobalU, in the order
// [p_local, trials]. The gradient is [N (1-p)^(N-1), -ln(1-p) (1-p)^N].
func SidakPGlobalPropagate[T Float](value, stdDev []T, corr [][]float64) (Field[T], error) {
	names := []string{"p_local", "trials"}
	u, err := checkShape(names, value, stdDev, corr)
	if err != nil {
		return Field[T]{}, err
	}
	v, err := SidakPGlobal(value[0], value[1])
	if err != nil {
		return Field[T]{}, err
	}
	pf, nf := float64(value[0]), float64(value[1])
	w := nearLimit("p_local", pf, u[0], 0, 1)
	if w == nil {
		w = nearLimit("trials", nf, u[1], 1, math.Inf(1))
	}
	l := math.Log1p(-pf)
	var g []float64
	if pf >= 1 {
		g = []float64{0, 0}
		if nf <= 1 {
			g[0] = 1
		}
	} else {
		g = []float64{nf * math.Exp((nf-1)*l), -l * math.Exp(nf*l)}
	}
	return Propagate(v, names, g, u, corr, w)
}

package physstats

// This file holds the uncertainty forms of the Poisson functions, the
// confidence limits and ZFromP. None has a formula seam. The U form takes one
// Measured for the real input in the order of the plain call; the count n
// stays a plain uint32. The Propagate form takes slices and an optional
// correlation matrix. A result with no finite slope is an error that
// errors.Is(err, ErrUnavailable) reads, as in the Rust module.

const (
	noFiniteSlope = "the slope is not finite"
	oneEntry      = "value and std_dev must have one entry per input"
)

// singleResult turns a Field with an unavailable output into an error, for a
// function with one output.
func singleResult[T Float](f Field[T], err error) (Field[T], error) {
	if err != nil {
		return Field[T]{}, err
	}
	if f.Err != nil {
		return Field[T]{}, &UncertainError{Kind: ErrUnavailable, Reason: noFiniteSlope}
	}
	return f, nil
}

func pmf64(n uint32, mu float64) float64 { return float64(poissonPmf[float64](n, mu)) }

// muPropagate is the shared part of the Poisson forms: value, then the slope.
func muPropagate[T Float](v T, value, stdDev []T, corr [][]float64, g float64) (Field[T], error) {
	u, err := checkShape([]string{"mu"}, value, stdDev, corr)
	if err != nil {
		return Field[T]{}, err
	}
	top := 1e7 * (1 + 2.220446049250313e-16)
	w := nearLimit("mu", float64(value[0]), u[0], 0, top)
	return singleResult(Propagate(v, []string{"mu"}, []float64{g}, u, corr, w))
}

// PoissonPmfU returns PoissonPmf with its standard deviation for a measured mu.
func PoissonPmfU[T Float](n uint32, mu Measured[T]) (Field[T], error) {
	return PoissonPmfPropagate(n, []T{mu.Value}, []T{mu.StdDev}, nil)
}

// PoissonPmfPropagate is the slice form of PoissonPmfU. The gradient is
// P(n-1; mu) - P(n; mu).
func PoissonPmfPropagate[T Float](n uint32, value, stdDev []T, corr [][]float64) (Field[T], error) {
	if len(value) != 1 {
		return Field[T]{}, &UncertainError{Kind: ErrUnavailable, Reason: oneEntry}
	}
	v, err := PoissonPmf(n, value[0])
	if err != nil {
		return Field[T]{}, err
	}
	m := float64(value[0])
	g := -pmf64(n, m)
	if n > 0 {
		g += pmf64(n-1, m)
	}
	return muPropagate(v, value, stdDev, corr, g)
}

// PoissonCdfU returns PoissonCdf with its standard deviation for a measured mu.
func PoissonCdfU[T Float](n uint32, mu Measured[T]) (Field[T], error) {
	return PoissonCdfPropagate(n, []T{mu.Value}, []T{mu.StdDev}, nil)
}

// PoissonCdfPropagate is the slice form of PoissonCdfU. The gradient is -P(n; mu).
func PoissonCdfPropagate[T Float](n uint32, value, stdDev []T, corr [][]float64) (Field[T], error) {
	if len(value) != 1 {
		return Field[T]{}, &UncertainError{Kind: ErrUnavailable, Reason: oneEntry}
	}
	v, err := PoissonCdf(n, value[0])
	if err != nil {
		return Field[T]{}, err
	}
	return muPropagate(v, value, stdDev, corr, -pmf64(n, float64(value[0])))
}

// PoissonSfU returns PoissonSf with its standard deviation for a measured mu.
func PoissonSfU[T Float](n uint32, mu Measured[T]) (Field[T], error) {
	return PoissonSfPropagate(n, []T{mu.Value}, []T{mu.StdDev}, nil)
}

// PoissonSfPropagate is the slice form of PoissonSfU. The gradient is
// P(n-1; mu), and 0 for n = 0.
func PoissonSfPropagate[T Float](n uint32, value, stdDev []T, corr [][]float64) (Field[T], error) {
	if len(value) != 1 {
		return Field[T]{}, &UncertainError{Kind: ErrUnavailable, Reason: oneEntry}
	}
	v, err := PoissonSf(n, value[0])
	if err != nil {
		return Field[T]{}, err
	}
	g := 0.0
	if n > 0 {
		g = pmf64(n-1, float64(value[0]))
	}
	return muPropagate(v, value, stdDev, corr, g)
}

// clPropagate is the shared part of the limit forms: it checks the shape and
// the standard deviation of cl, and builds the near_limit warning.
func clPropagate[T Float](value, stdDev []T, corr [][]float64) ([]float64, *Warning, error) {
	if len(value) != 1 {
		return nil, nil, &UncertainError{Kind: ErrUnavailable, Reason: oneEntry}
	}
	u, err := checkShape([]string{"cl"}, value, stdDev, corr)
	if err != nil {
		return nil, nil, err
	}
	return u, nearLimit("cl", float64(value[0]), u[0], 0, 1), nil
}

// UpperLimitU returns UpperLimit with its standard deviation for a measured cl.
func UpperLimitU[T Float](n uint32, cl Measured[T]) (Field[T], error) {
	return UpperLimitPropagate(n, []T{cl.Value}, []T{cl.StdDev}, nil)
}

// UpperLimitPropagate is the slice form of UpperLimitU. The gradient is the
// implicit slope 1 / P(n; mu_up).
func UpperLimitPropagate[T Float](n uint32, value, stdDev []T, corr [][]float64) (Field[T], error) {
	if len(value) != 1 {
		return Field[T]{}, &UncertainError{Kind: ErrUnavailable, Reason: oneEntry}
	}
	v, err := UpperLimit(n, value[0])
	if err != nil {
		return Field[T]{}, err
	}
	u, w, err := clPropagate(value, stdDev, corr)
	if err != nil {
		return Field[T]{}, err
	}
	g := 1 / pmf64(n, float64(v))
	return singleResult(Propagate(v, []string{"cl"}, []float64{g}, u, corr, w))
}

// LowerLimitU returns LowerLimit with its standard deviation for a measured cl.
func LowerLimitU[T Float](n uint32, cl Measured[T]) (Field[T], error) {
	return LowerLimitPropagate(n, []T{cl.Value}, []T{cl.StdDev}, nil)
}

// LowerLimitPropagate is the slice form of LowerLimitU. The gradient is the
// implicit slope -1 / P(n-1; mu_lo), and 0 for n = 0.
func LowerLimitPropagate[T Float](n uint32, value, stdDev []T, corr [][]float64) (Field[T], error) {
	if len(value) != 1 {
		return Field[T]{}, &UncertainError{Kind: ErrUnavailable, Reason: oneEntry}
	}
	v, err := LowerLimit(n, value[0])
	if err != nil {
		return Field[T]{}, err
	}
	u, w, err := clPropagate(value, stdDev, corr)
	if err != nil {
		return Field[T]{}, err
	}
	g := 0.0
	if n > 0 {
		g = -1 / pmf64(n-1, float64(v))
	}
	return singleResult(Propagate(v, []string{"cl"}, []float64{g}, u, corr, w))
}

// CentralIntervalU returns CentralInterval, [lower, upper], each end a Field.
// An end with no finite slope has Err set and the other end is normal; both
// ends unavailable is an error.
func CentralIntervalU[T Float](n uint32, cl Measured[T]) ([2]Field[T], error) {
	return CentralIntervalPropagate(n, []T{cl.Value}, []T{cl.StdDev}, nil)
}

// CentralIntervalPropagate is the slice form of CentralIntervalU. The
// gradients are -1 / (2 P(n-1; mu_lo)) and 1 / (2 P(n; mu_up)).
func CentralIntervalPropagate[T Float](n uint32, value, stdDev []T, corr [][]float64) ([2]Field[T], error) {
	var out [2]Field[T]
	if len(value) != 1 {
		return out, &UncertainError{Kind: ErrUnavailable, Reason: oneEntry}
	}
	iv, err := CentralInterval(n, value[0])
	if err != nil {
		return out, err
	}
	u, w, err := clPropagate(value, stdDev, corr)
	if err != nil {
		return out, err
	}
	gLo := 0.0
	if n > 0 {
		gLo = -0.5 / pmf64(n-1, float64(iv[0]))
	}
	gUp := 0.5 / pmf64(n, float64(iv[1]))
	bad := 0
	for i, g := range []float64{gLo, gUp} {
		f, err := Propagate(iv[i], []string{"cl"}, []float64{g}, u, corr, w)
		if err != nil {
			return out, err
		}
		if f.Err != nil {
			bad++
		}
		out[i] = f
	}
	if bad == 2 {
		return [2]Field[T]{}, &UncertainError{Kind: ErrUnavailable, Reason: noFiniteSlope}
	}
	return out, nil
}

// ZFromPU returns ZFromP with its standard deviation for a measured p.
func ZFromPU[T Float](p Measured[T]) (Field[T], error) {
	return ZFromPPropagate([]T{p.Value}, []T{p.StdDev}, nil)
}

// ZFromPPropagate is the slice form of ZFromPU. The gradient is -1 / phi(z).
func ZFromPPropagate[T Float](value, stdDev []T, corr [][]float64) (Field[T], error) {
	if len(value) != 1 {
		return Field[T]{}, &UncertainError{Kind: ErrUnavailable, Reason: oneEntry}
	}
	u, err := checkShape([]string{"p"}, value, stdDev, corr)
	if err != nil {
		return Field[T]{}, err
	}
	z, err := ZFromP(value[0])
	if err != nil {
		return Field[T]{}, err
	}
	w := nearLimit("p", float64(value[0]), u[0], float64(normalMin[T]()), 1)
	g := -1 / normalPdf(float64(z))
	return singleResult(Propagate(z, []string{"p"}, []float64{g}, u, corr, w))
}

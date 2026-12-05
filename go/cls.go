package physstats

// ClsValues returns [CLs+b, CLb, CLs], where CLs+b=P(N<=n;s+b),
// CLb=P(N<=n;b), and CLs=CLs+b/CLb, all dimensionless.
// InvalidInputError checks count n<=1e6, finite signal s>=0, background b
// in [0,1e7], then s+b<=1e7 (named s), in that order. Means are in events.
// NoValueError reports a background CDF below the smallest positive normal value.
func ClsValues[T Float](n uint32, s, b T) ([3]T, error) {
	if err := checkCount("n", n); err != nil {
		return [3]T{}, err
	}
	if err := checkNonneg("s", s); err != nil {
		return [3]T{}, err
	}
	if err := checkMean("b", b); err != nil {
		return [3]T{}, err
	}
	if err := checkMean("s", s+b); err != nil {
		return [3]T{}, err
	}
	clsb := clsCdf(n, s+b)
	clb, err := clsBackgroundCdf(n, b)
	if err != nil {
		return [3]T{}, err
	}
	return [3]T{clsb, clb, clsb / clb}, nil
}

// ClsUpperLimit solves P(N<=n;s+b)/P(N<=n;b)=1-cl for signal s, in events.
// InvalidInputError checks n<=1e6, finite b in [0,1e7], then finite cl in (0,1).
// NoValueError reports background CDF underflow, a NaN root probe, or no finite bracket.
func ClsUpperLimit[T Float](n uint32, b, cl T) (T, error) {
	if err := checkCount("n", n); err != nil {
		return 0, err
	}
	if err := checkMean("b", b); err != nil {
		return 0, err
	}
	if err := checkLevel("cl", cl); err != nil {
		return 0, err
	}
	return clsUpperAt(n, b, 1-cl)
}

// ClsExpectedLimits returns signal limits in events at background Poisson
// quantile counts for Phi(-2), Phi(-1), 0.5, Phi(1), Phi(2), in that order.
// Each count is the smallest n with P(N<=n;b)>=q; each limit solves CLs=1-cl.
// InvalidInputError checks finite b>0, b<=1e7, then finite cl in (0,1).
// NoValueError reports a quantile count above 1e6 or a failed limit root search.
func ClsExpectedLimits[T Float](b, cl T) ([5]T, error) {
	if err := checkPositive("b", b); err != nil {
		return [5]T{}, err
	}
	if err := checkMean("b", b); err != nil {
		return [5]T{}, err
	}
	if err := checkLevel("cl", cl); err != nil {
		return [5]T{}, err
	}
	alpha := 1 - cl
	// Phi(z)=Q(-z); these finite constants need no public input checks.
	quantiles := [5]T{normalSf(T(2)), normalSf(T(1)), 0.5, normalSf(T(-1)), normalSf(T(-2))}
	var limits [5]T
	for i, q := range quantiles {
		n := uint32(0)
		for clsCdf(n, b) < q {
			if n >= 1_000_000 {
				return [5]T{}, &NoValueError{Reason: "the background quantile count exceeds MAX_COUNT"}
			}
			n++
		}
		limit, err := clsUpperAt(n, b, alpha)
		if err != nil {
			return [5]T{}, err
		}
		limits[i] = limit
	}
	return limits, nil
}

// clsCdf evaluates the seed Poisson tails without public mean bounds: root
// probes may exceed the input domain while searching for a finite upper bracket.
func clsCdf[T Float](n uint32, mu T) T {
	if mu <= 0 {
		return 1
	}
	if T(n) < mu {
		return poissonLower(n, mu)
	}
	return 1 - poissonUpper(n+1, mu)
}

func clsBackgroundCdf[T Float](n uint32, b T) (T, error) {
	clb := clsCdf(n, b)
	if clb < normalMin[T]() {
		return 0, &NoValueError{Reason: "the background CDF is below the smallest positive normal value"}
	}
	return clb, nil
}

func clsUpperAt[T Float](n uint32, b, alpha T) (T, error) {
	clb, err := clsBackgroundCdf(n, b)
	if err != nil {
		return 0, err
	}
	return rootDecreasing(func(s T) (T, error) { return clsCdf(n, s+b)/clb - alpha, nil }, T(0), T(n)+1)
}

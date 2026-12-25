package physstats

const fractionMaxPrior = 1_000_000

func checkFraction(k, n uint32) error {
	if err := checkCount("n", n); err != nil {
		return err
	}
	if n == 0 {
		return &InvalidInputError{Name: "n", Reason: "must be at least 1"}
	}
	return checkBound("k", k > n, "must be at most n")
}

func checkPrior[T Float](name string, v T) error {
	if err := checkPositive(name, v); err != nil {
		return err
	}
	return checkBound(name, v > T(fractionMaxPrior), "must be at most 1e6")
}

func orderInterval[T Float](low, high T) [2]T {
	lo := fmin(fmax(low, 0), 1)
	hi := fmin(fmax(high, 0), 1)
	if lo <= hi {
		return [2]T{lo, hi}
	}
	return [2]T{hi, hi}
}

// FractionIntervalBayes returns [low,high], the central credible interval of
// the fraction after k successes in n trials with a Beta(priorA,priorB) prior.
// All values are dimensionless. InvalidInputError checks n in [1,1e6], k <= n,
// cl in (0,1), then priorA and priorB in (0,1e6]; NoValueError reports a bound
// below the smallest normal number.
func FractionIntervalBayes[T Float](k, n uint32, cl, priorA, priorB T) ([2]T, error) {
	if err := firstError(checkFraction(k, n), checkLevel("cl", cl), checkPrior("prior_a", priorA), checkPrior("prior_b", priorB)); err != nil {
		return [2]T{}, err
	}
	alpha := 1 - cl
	a := T(k) + priorA
	b := T(n-k) + priorB
	low, err := betaQuantileUnchecked(alpha/2, a, b)
	if err != nil {
		return [2]T{}, err
	}
	high, err := betaQuantileUnchecked(1-alpha/2, a, b)
	if err != nil {
		return [2]T{}, err
	}
	return orderInterval(low, high), nil
}

// FractionMedianBayes returns the median of the Beta(k+priorA, n-k+priorB)
// posterior of the fraction. The result is dimensionless. Errors as for
// FractionIntervalBayes without cl.
func FractionMedianBayes[T Float](k, n uint32, priorA, priorB T) (T, error) {
	if err := firstError(checkFraction(k, n), checkPrior("prior_a", priorA), checkPrior("prior_b", priorB)); err != nil {
		return 0, err
	}
	return betaQuantileUnchecked(T(1)/T(2), T(k)+priorA, T(n-k)+priorB)
}

// FractionIntervalExact returns the [low,high] interval of Clopper and Pearson
// for k successes in n trials at the central level cl. Values are dimensionless.
// InvalidInputError checks n in [1,1e6], k <= n, then cl in (0,1).
func FractionIntervalExact[T Float](k, n uint32, cl T) ([2]T, error) {
	if err := firstError(checkFraction(k, n), checkLevel("cl", cl)); err != nil {
		return [2]T{}, err
	}
	half := (1 - cl) / 2
	xn, xk := T(n), T(k)
	var low, high T
	var err error
	switch {
	case k == 0:
		low = 0
	case k == n:
		low = exp(ln(half) / xn)
	default:
		if low, err = betaQuantileUnchecked(half, xk, xn-xk+1); err != nil {
			return [2]T{}, err
		}
	}
	switch {
	case k == n:
		high = 1
	case k == 0:
		high = -expM1(ln(half) / xn)
	default:
		if high, err = betaQuantileUnchecked(1-half, xk+1, xn-xk); err != nil {
			return [2]T{}, err
		}
	}
	return orderInterval(low, high), nil
}

// FractionIntervalWilson returns the [low,high] score interval of Wilson for
// k successes in n trials at the central level cl. Values are dimensionless.
// InvalidInputError checks n in [1,1e6], k <= n, then cl in (0,1).
func FractionIntervalWilson[T Float](k, n uint32, cl T) ([2]T, error) {
	if err := firstError(checkFraction(k, n), checkLevel("cl", cl)); err != nil {
		return [2]T{}, err
	}
	z, err := ZFromP((1 - cl) / 2)
	if err != nil {
		return [2]T{}, err
	}
	z2 := z * z
	xn, xk := T(n), T(k)
	disc := T(xk*(xn-xk))/xn + z2/4
	den := xn + z2
	high := T(1)
	if k != n {
		high = ((xk + z2/2) + T(z*sqrt(disc))) / den
	}
	low := T(0)
	if k != 0 {
		low = T(xk*xk) / T(T(xn*den)*high)
	}
	return orderInterval(low, high), nil
}

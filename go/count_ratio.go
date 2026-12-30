package physstats

import "math"

// RatioMethod selects the interval of the binomial fraction a/(a+b) that
// CountRatioInterval and HardnessRatioInterval use.
type RatioMethod[T Float] struct {
	// Kind is RatioExact, RatioWilson or RatioBayes.
	Kind RatioKind
	// PriorA and PriorB are the Beta prior of RatioBayes, in (0,1e6].
	PriorA, PriorB T
}

// RatioKind names the method of a RatioMethod.
type RatioKind int

// The methods of RatioMethod.
const (
	// RatioExact uses FractionIntervalExact.
	RatioExact RatioKind = iota
	// RatioWilson uses FractionIntervalWilson.
	RatioWilson
	// RatioBayes uses FractionIntervalBayes.
	RatioBayes
)

func ratioFractionLimits[T Float](a, b uint32, cl T, method RatioMethod[T]) ([2]T, error) {
	if err := firstError(checkCount("a", a), checkCount("b", b)); err != nil {
		return [2]T{}, err
	}
	if a == 0 && b == 0 {
		return [2]T{}, &InvalidInputError{Name: "a", Reason: "a and b must not both be 0"}
	}
	if err := checkLevel("cl", cl); err != nil {
		return [2]T{}, err
	}
	n := a + b
	switch method.Kind {
	case RatioWilson:
		return FractionIntervalWilson(a, n, cl)
	case RatioBayes:
		return FractionIntervalBayes(a, n, cl, method.PriorA, method.PriorB)
	case RatioExact:
		return FractionIntervalExact(a, n, cl)
	default:
		return FractionIntervalExact(a, n, cl)
	}
}

func ratioOf[T Float](p, scale T) (T, bool) {
	if p >= 1 {
		return 0, false
	}
	return p / (1 - p) * scale, true
}

// CountRatioInterval returns the limits low and high of the ratio
// r=(a/exposureA)/(b/exposureB) of the rates of two Poisson counts. hasHigh is
// false when the upper limit does not exist (b=0 with Exact and Wilson). The
// background is not subtracted. InvalidInputError checks the exposures above 0
// and finite, a and b in [0,1e6] and not both 0, cl in (0,1), then the prior.
func CountRatioInterval[T Float](a, b uint32, exposureA, exposureB, cl T, method RatioMethod[T]) (low, high T, hasHigh bool, err error) {
	err = firstError(checkPositive("exposure_a", exposureA), checkPositive("exposure_b", exposureB))
	if err != nil {
		return 0, 0, false, err
	}
	p, err := ratioFractionLimits(a, b, cl, method)
	if err != nil {
		return 0, 0, false, err
	}
	scale := exposureB / exposureA
	if !(scale > 0 && !math.IsInf(float64(scale), 0)) {
		return 0, 0, false, &InvalidInputError{Name: "exposure_b", Reason: "ratio of the exposures out of range"}
	}
	low, _ = ratioOf(p[0], scale)
	high, hasHigh = ratioOf(p[1], scale)
	if math.IsInf(float64(low), 0) || (hasHigh && math.IsInf(float64(high), 0)) {
		return 0, 0, false, &InvalidInputError{Name: "exposure_b", Reason: "ratio of the exposures out of range"}
	}
	return low, high, hasHigh, nil
}

// HardnessRatioInterval returns [low,high] of (Rh-Rs)/(Rh+Rs), the hardness
// ratio of the rates of a hard and a soft count, inside [-1,1]. A rate ratio
// with no upper limit gives the upper limit 1. Errors as for CountRatioInterval.
func HardnessRatioInterval[T Float](hard, soft uint32, exposureHard, exposureSoft, cl T, method RatioMethod[T]) ([2]T, error) {
	if err := firstError(checkPositive("exposure_hard", exposureHard), checkPositive("exposure_soft", exposureSoft)); err != nil {
		return [2]T{}, err
	}
	low, high, hasHigh, err := CountRatioInterval(hard, soft, exposureHard, exposureSoft, cl, method)
	if err != nil {
		return [2]T{}, err
	}
	hi := T(1)
	if hasHigh {
		hi = (high - 1) / (high + 1)
	}
	return [2]T{fmax((low-1)/(low+1), -1), fmin(hi, 1)}, nil
}

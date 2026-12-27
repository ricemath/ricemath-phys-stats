package physstats

import "math"

const fcGaussSteps = 400

func pBiUnchecked[T Float](nOn, nOff uint32, tau T) (T, error) {
	if nOn == 0 {
		return 1, nil
	}
	rho := 1 / (1 + tau)
	return BetaCdf(rho, T(nOn), T(nOff+1))
}

// OnoffPBi returns the exact binomial p-value of nOn counts in the source
// region and nOff in the background region, I_rho(nOn, 1+nOff) with
// rho=1/(1+tau). tau is the dimensionless exposure ratio of the off region to
// the on region. nOn=0 gives 1. InvalidInputError checks n_on, n_off <= MaxCount,
// then finite tau > 0, in that order.
func OnoffPBi[T Float](nOn, nOff uint32, tau T) (T, error) {
	if err := firstError(checkCount("n_on", nOn), checkCount("n_off", nOff), checkPositive("tau", tau)); err != nil {
		return 0, err
	}
	return pBiUnchecked(nOn, nOff, tau)
}

// OnoffZBi returns the significance Z=sqrt(2)*erfinv(1-2p) of OnoffPBi from
// the smaller tail, in Gaussian standard deviations. The checks are those of
// OnoffPBi. NoValueError reports nOn=0 (an infinite negative Z) or a tail below
// the smallest normal number.
func OnoffZBi[T Float](nOn, nOff uint32, tau T) (T, error) {
	if err := firstError(checkCount("n_on", nOn), checkCount("n_off", nOff), checkPositive("tau", tau)); err != nil {
		return 0, err
	}
	if nOn == 0 {
		return 0, &NoValueError{Reason: "n_on = 0 gives p = 1 and an infinite negative Z"}
	}
	p, err := pBiUnchecked(nOn, nOff, tau)
	if err != nil {
		return 0, err
	}
	tail, negate := p, false
	if p > 0.5 {
		tail, err = BetaCdf(tau/(1+tau), T(nOff+1), T(nOn))
		if err != nil {
			return 0, err
		}
		negate = true
	}
	if tail < normalMin[T]() {
		return 0, &NoValueError{Reason: "the smaller tail is below the smallest normal number"}
	}
	z, err := ZFromP(tail)
	if err != nil {
		return 0, &NoValueError{Reason: "no significance for this tail"}
	}
	if negate {
		return -z, nil
	}
	return z, nil
}

func fcGaussHalfWidth[T Float](cl T) (T, error) {
	z, err := ZFromP((1 - cl) * 0.5)
	if err != nil {
		return 0, &NoValueError{Reason: "the level is too close to 1 for the type"}
	}
	return z, nil
}

func fcGaussX1Below[T Float](m, cl T) (T, error) {
	target := 1 - cl
	tails := func(x1 T) T {
		x2m := sqrt(T(m*m) - T(T(2*x1)*m))
		return normalSf(x2m) + normalSf(m-x1)
	}
	hi, lo := T(0), T(-1)
	for tails(lo) > target {
		hi = lo
		lo *= 2
		if !isFinite(lo) {
			return 0, &NoValueError{Reason: "the acceptance interval has no lower end"}
		}
	}
	for range fcGaussSteps {
		mid := lo + T((hi-lo)*0.5)
		if mid <= lo || mid >= hi {
			break
		}
		if tails(mid) > target {
			hi = mid
		} else {
			lo = mid
		}
	}
	return lo + T((hi-lo)*0.5), nil
}

func fcGaussAccept[T Float](m, cl, d T) ([2]T, error) {
	if m >= d {
		return [2]T{m - d, m + d}, nil
	}
	if m <= 0 {
		if cl >= 0.5 {
			z, err := ZFromP(1 - cl)
			return [2]T{T(math.Inf(-1)), z}, err
		}
		z, err := ZFromP(0.5 - cl)
		return [2]T{-z, 0}, err
	}
	x1, err := fcGaussX1Below(m, cl)
	if err != nil {
		return [2]T{}, err
	}
	return [2]T{x1, m + sqrt(T(m*m)-T(T(2*x1)*m))}, nil
}

// FcGaussAcceptance returns the Feldman-Cousins acceptance interval
// [x1, x2] of a measurement x ~ N(m, 1) at confidence level cl, with the
// true mean m >= 0, in units of the standard deviation. The lower end is
// -Inf when m=0 and cl >= 0.5. InvalidInputError checks finite m >= 0, then
// cl in (0,1). NoValueError reports a level too close to 1 for the type.
func FcGaussAcceptance[T Float](m, cl T) ([2]T, error) {
	if err := checkFinite("m", m); err != nil {
		return [2]T{}, err
	}
	if m < 0 {
		return [2]T{}, &InvalidInputError{Name: "m", Reason: "must be at least 0"}
	}
	if err := checkLevel("cl", cl); err != nil {
		return [2]T{}, err
	}
	d, err := fcGaussHalfWidth(cl)
	if err != nil {
		return [2]T{}, err
	}
	return fcGaussAccept(m, cl, d)
}

// FcGaussInterval returns the Feldman-Cousins confidence interval [lo, hi]
// of a mean m >= 0 for one measurement x ~ N(m, 1), at level cl, in units
// of the standard deviation. InvalidInputError checks finite x, then cl in
// (0,1). NoValueError reports an x in no acceptance interval or a level too
// close to 1 for the type.
func FcGaussInterval[T Float](x, cl T) ([2]T, error) {
	if err := firstError(checkFinite("x", x), checkLevel("cl", cl)); err != nil {
		return [2]T{}, err
	}
	d, err := fcGaussHalfWidth(cl)
	if err != nil {
		return [2]T{}, err
	}
	var mHi T
	if x >= 0 {
		mHi = x + d
	} else {
		a0, err0 := fcGaussAccept(0, cl, d)
		if err0 != nil {
			return [2]T{}, err0
		}
		if a0[0] > x {
			return [2]T{}, &NoValueError{Reason: "x lies in no acceptance interval"}
		}
		lo, hi := T(0), d
		for range fcGaussSteps {
			mid := lo + T((hi-lo)*0.5)
			if mid <= lo || mid >= hi {
				break
			}
			x1, err1 := fcGaussX1Below(mid, cl)
			if err1 != nil {
				return [2]T{}, err1
			}
			if x1 < x {
				lo = mid
			} else {
				hi = mid
			}
		}
		mHi = lo + T((hi-lo)*0.5)
	}
	a0, err := fcGaussAccept(0, cl, d)
	if err != nil {
		return [2]T{}, err
	}
	var mLo T
	switch {
	case x <= a0[1]:
		mLo = 0
	case x >= 2*d:
		mLo = x - d
	default:
		lo, hi := T(0), d
		for range fcGaussSteps {
			mid := lo + T((hi-lo)*0.5)
			if mid <= lo || mid >= hi {
				break
			}
			a, err := fcGaussAccept(mid, cl, d)
			if err != nil {
				return [2]T{}, err
			}
			if a[1] < x {
				lo = mid
			} else {
				hi = mid
			}
		}
		mLo = lo + T((hi-lo)*0.5)
	}
	return [2]T{mLo, mHi}, nil
}

// FcGaussIntervalSigma is FcGaussInterval for a standard deviation sigma:
// x and the result are in the unit of x, sigma > 0 is in the same unit.
// InvalidInputError checks finite x, finite sigma > 0, then cl in (0,1).
// NoValueError also reports a scaled end that is not finite.
func FcGaussIntervalSigma[T Float](x, sigma, cl T) ([2]T, error) {
	if err := firstError(checkFinite("x", x), checkPositive("sigma", sigma)); err != nil {
		return [2]T{}, err
	}
	r, err := FcGaussInterval(x/sigma, cl)
	if err != nil {
		return [2]T{}, err
	}
	lo, hi := T(r[0]*sigma), T(r[1]*sigma)
	if !isFinite(lo) || !isFinite(hi) {
		return [2]T{}, &NoValueError{Reason: "the scaled interval is not finite"}
	}
	return [2]T{lo, hi}, nil
}

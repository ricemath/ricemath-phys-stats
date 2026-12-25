package physstats

import "math"

const (
	betaMaxShape = 2_000_000
	betaMaxTerms = 100_000
)

func betaCheckShape[T Float](name string, v T) error {
	if err := checkFinite(name, v); err != nil {
		return err
	}
	if v <= 0 {
		return &InvalidInputError{Name: name, Reason: "must be above 0"}
	}
	return checkBound(name, v > T(betaMaxShape), "must be at most 2e6")
}

// stirlingRemainder returns ln Gamma(z) - (z-1/2) ln z + z - ln sqrt(2 pi) for z > 0.
func stirlingRemainder[T Float](z T) T {
	if z < 15 {
		ls := T(1) / T(2) * ln(T(2*math.Pi))
		return T(T(lnGamma(z)-T((z-T(1)/T(2))*ln(z)))+z) - ls
	}
	s0 := T(1) / T(12)
	s1 := T(1) / T(360)
	s2 := T(1) / T(1260)
	s3 := T(1) / T(1680)
	s4 := T(1) / T(1188)
	z2 := z * z
	return (s0 - (s1-(s2-(s3-s4/z2)/z2)/z2)/z2) / z
}

// betaBd0 returns u ln(u/mu) + mu - u without cancellation near u = mu.
func betaBd0[T Float](u, mu T) T {
	d := u - mu
	sum := u + mu
	if abs(d) < sum/10 {
		v := d / sum
		s := d * v
		ej := T(2*u) * v
		v2 := v * v
		for j := 1; j <= 1000; j++ {
			ej = ej * v2
			t := ej / T(2*j+1)
			s = s + t
			if abs(t) <= abs(s)*epsilon[T]() {
				break
			}
		}
		return s
	}
	return T(u*ln(u/mu)+mu) - u
}

func betaDensityFactor[T Float](x, y, a, b T) T {
	ab := a + b
	lead := sqrt(T(a*b) / T(T(2*math.Pi)*ab))
	corr := (stirlingRemainder(ab) - stirlingRemainder(a)) - stirlingRemainder(b)
	dev := betaBd0(a, ab*x) + betaBd0(b, ab*y)
	return lead * exp(corr-dev)
}

func betaFractionTail[T Float](x, a, b T) (T, error) {
	tiny := T(1e-30) // exact-ok: guard against a zero denominator, not a formula number
	f, c, dd := tiny, tiny, T(0)
	for j := uint32(1); j <= betaMaxTerms; j++ {
		var num T
		if j == 1 {
			num = 1
		} else {
			i := j - 1
			xm := T(i / 2)
			if i%2 == 1 {
				den := T(a+2*xm) * T(a+2*xm+1)
				num = -T(T(a+xm)*T(a+b+xm)*x) / den
			} else {
				den := T(a+2*xm-1) * T(a+2*xm)
				num = T(T(xm*(b-xm))*x) / den
			}
		}
		dd = 1 + T(num*dd)
		if abs(dd) < tiny {
			dd = tiny
		}
		c = 1 + num/c
		if abs(c) < tiny {
			c = tiny
		}
		dd = 1 / dd
		delta := c * dd
		f = f * delta
		if !isFinite(f) {
			return 0, &NoValueError{Reason: "the continued fraction is not finite"}
		}
		if abs(delta-1) <= epsilon[T]() {
			return f, nil
		}
	}
	return 0, &NoValueError{Reason: "the continued fraction did not converge"}
}

func betaDirect[T Float](x, y, a, b T) (T, error) {
	tail, err := betaFractionTail(x, a, b)
	if err != nil {
		return 0, err
	}
	return (betaDensityFactor(x, y, a, b) / a) * tail, nil
}

func betaCdfUnchecked[T Float](x, a, b T) (T, error) {
	if x <= 0 {
		return 0, nil
	}
	if x >= 1 {
		return 1, nil
	}
	y := 1 - x
	var v T
	var err error
	if x <= (a+1)/(a+b+2) {
		v, err = betaDirect(x, y, a, b)
	} else {
		v, err = betaDirect(y, x, b, a)
		v = 1 - v
	}
	if err != nil {
		return 0, err
	}
	return fmin(fmax(v, 0), 1), nil
}

// BetaCdf returns the regularized incomplete beta function I_x(a,b), the
// probability that a beta variable is at most x. All values are dimensionless.
// InvalidInputError checks x finite in [0,1], then a and b finite in (0,2e6];
// NoValueError reports a continued fraction that does not converge.
func BetaCdf[T Float](x, a, b T) (T, error) {
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	if x < 0 || x > 1 {
		return 0, &InvalidInputError{Name: "x", Reason: "must be in [0, 1]"}
	}
	if err := firstError(betaCheckShape("a", a), betaCheckShape("b", b)); err != nil {
		return 0, err
	}
	return betaCdfUnchecked(x, a, b)
}

// BetaQuantile returns the smallest x with BetaCdf(x,a,b) >= p, by bisection.
// InvalidInputError checks p in (0,1), then a and b finite in (0,2e6];
// NoValueError reports a result below the smallest normal number.
func BetaQuantile[T Float](p, a, b T) (T, error) {
	if err := checkLevel("p", p); err != nil {
		return 0, err
	}
	if err := firstError(betaCheckShape("a", a), betaCheckShape("b", b)); err != nil {
		return 0, err
	}
	return betaQuantileUnchecked(p, a, b)
}

func betaQuantileUnchecked[T Float](p, a, b T) (T, error) {
	lo, hi := normalMin[T](), T(1)
	v, err := betaCdfUnchecked(lo, a, b)
	if err != nil {
		return 0, err
	}
	if v >= p {
		return 0, &NoValueError{Reason: "the quantile is below the smallest normal number"}
	}
	for {
		mid := lo + T((hi-lo)*(T(1)/T(2)))
		if mid <= lo || mid >= hi {
			return hi, nil
		}
		v, err = betaCdfUnchecked(mid, a, b)
		if err != nil {
			return 0, err
		}
		if v >= p {
			hi = mid
		} else {
			lo = mid
		}
	}
}

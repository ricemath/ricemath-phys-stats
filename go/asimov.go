package physstats

// AsimovDiscoveryZ returns the median discovery significance sqrt(2*b*h(s/b)),
// h(x)=(1+x)*ln(1+x)-x, in Gaussian standard deviations. Inputs are expected
// event counts. InvalidInputError names the first invalid input: s must be finite
// and nonnegative, then b finite and positive. NoValueError reports an overflowing
// s/b or a nonfinite significance.
func AsimovDiscoveryZ[T Float](s, b T) (T, error) {
	if err := checkNonneg("s", s); err != nil {
		return 0, err
	}
	if err := checkPositive("b", b); err != nil {
		return 0, err
	}
	x, err := finiteOr(s/b, "s / b is not finite")
	if err != nil {
		return 0, err
	}
	return finiteOr(sqrt(2*(b*asimovH(x))), "the significance is not finite")
}

// AsimovDiscoveryZUnc returns sqrt(2*((s+b)*ln(1+A)-C*ln(1+B))) in Gaussian
// standard deviations, with D=b*b+(s+b)*sigmaB*sigmaB, A=s*b/D,
// B=sigmaB*sigmaB*s/(b*(b+sigmaB*sigmaB)), C=b*b/(sigmaB*sigmaB).
// Inputs are event counts; sigmaB is the absolute background uncertainty.
// InvalidInputError checks s>=0, b>0, sigmaB>=0 in that order, all finite,
// naming the last input "sigma_b". Zero or underflowed squared uncertainty gives
// AsimovDiscoveryZ bit for bit. NoValueError reports a nonfinite result or s/b.
func AsimovDiscoveryZUnc[T Float](s, b, sigmaB T) (T, error) {
	if err := checkNonneg("s", s); err != nil {
		return 0, err
	}
	if err := checkPositive("b", b); err != nil {
		return 0, err
	}
	if err := checkNonneg("sigma_b", sigmaB); err != nil {
		return 0, err
	}
	s2 := sigmaB * sigmaB
	if s2 <= 0 {
		return AsimovDiscoveryZ(s, b)
	}
	sb := s + b
	d := T(b*b) + T(sb*s2)
	a := (s * b) / d
	c := b + s2
	bb := (s2 * s) / (b * c)
	cc := (b * b) / s2
	var q2 T
	if s <= 0.5*b {
		hh := s * b
		lead := (hh * hh) / (d * c)
		q2 = (lead + T(sb*asimovG(a))) - T(cc*asimovG(bb))
	} else {
		q2 = T(sb*ln1p(a)) - T(cc*ln1p(bb))
	}
	return finiteOr(sqrt(2*fmax(q2, 0)), "the significance is not finite")
}

// AsimovExclusionZ returns sqrt(-2*b*g(s/b)), g(x)=ln(1+x)-x, in Gaussian
// standard deviations. Inputs are expected event counts. InvalidInputError
// checks finite s>=0, then finite b>0. NoValueError reports an overflowing s/b
// or a nonfinite significance.
func AsimovExclusionZ[T Float](s, b T) (T, error) {
	if err := checkNonneg("s", s); err != nil {
		return 0, err
	}
	if err := checkPositive("b", b); err != nil {
		return 0, err
	}
	x, err := finiteOr(s/b, "s / b is not finite")
	if err != nil {
		return 0, err
	}
	return finiteOr(sqrt(-(2 * (b * asimovG(x)))), "the significance is not finite")
}

func asimovG[T Float](x T) T {
	if abs(x) > 0.5 {
		return ln1p(x) - x
	}
	q := -x
	pw := q * q
	sum := -(pw / 2)
	for k := uint16(3); k <= 200; k++ {
		pw *= q
		term := pw / T(k)
		sum -= term
		if abs(term) <= abs(sum)*epsilon[T]() {
			break
		}
	}
	return sum
}

func asimovH[T Float](x T) T {
	if x <= -1 {
		return 1
	}
	if abs(x) <= 0.5 {
		return T(x*x) + T((1+x)*asimovG(x))
	}
	return T((1+x)*ln1p(x)) - x
}

func finiteOr[T Float](v T, reason string) (T, error) {
	if !isFinite(v) {
		return 0, &NoValueError{Reason: reason}
	}
	return v, nil
}

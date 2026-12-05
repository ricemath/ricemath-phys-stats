package physstats

// AsimovDiscoveryZ returns sqrt(2*b*((1+s/b)*ln(1+s/b)-s/b)) in Gaussian
// standard deviations. InvalidInputError requires finite counts s>=0 then b>0; NoValueError reports nonfinite computations.
func AsimovDiscoveryZ[T Float](s, b T) (T, error) { return asimovKnown(s, b, asimovH[T]) }

// AsimovDiscoveryZUnc returns sqrt(2*((s+b)*ln(1+A)-C*ln(1+B))) in Gaussian
// standard deviations; D=b*b+(s+b)*sigmaB*sigmaB, A=s*b/D, B=sigmaB*sigmaB*s/(b*(b+sigmaB*sigmaB)), C=b*b/(sigmaB*sigmaB).
// InvalidInputError checks finite s>=0, b>0, absolute sigma_b>=0 in order; NoValueError reports nonfinite results.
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
		lead := ((s * b) * (s * b)) / (d * c)
		q2 = (lead + T(sb*asimovG(a))) - T(cc*asimovG(bb))
	} else {
		q2 = T(sb*ln1p(a)) - T(cc*ln1p(bb))
	}
	return finiteOr(sqrt(2*fmax(q2, 0)), "the significance is not finite")
}

// AsimovExclusionZ returns sqrt(-2*b*(ln(1+s/b)-s/b)) in Gaussian standard
// deviations. InvalidInputError requires finite counts s>=0 then b>0; NoValueError reports nonfinite computations.
func AsimovExclusionZ[T Float](s, b T) (T, error) {
	return asimovKnown(s, b, func(x T) T { return -asimovG(x) })
}

func asimovKnown[T Float](s, b T, kernel func(T) T) (T, error) {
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
	return finiteOr(sqrt(2*(b*kernel(x))), "the significance is not finite")
}

func asimovG[T Float](x T) T {
	if abs(x) > 0.5 {
		return ln1p(x) - x
	}
	q, pw, sum := -x, x*x, -(x * x / 2)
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

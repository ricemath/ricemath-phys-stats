package physstats

// LiMaZ returns sign(nOn-alpha*nOff)*sqrt(2*(eOn*h(xOn)+eOff*h(xOff))),
// in Gaussian standard deviations, where h(x)=(1+x)*ln(1+x)-x,
// N=nOn+nOff, d=nOn-alpha*nOff, eOn=alpha*N/(1+alpha), eOff=N/(1+alpha),
// xOn=d/(alpha*N), xOff=-d/N. Both counts zero return zero.
// InvalidInputError checks n_on, n_off <= MaxCount then finite alpha > 0;
// NoValueError reports a nonfinite significance. alpha scales off counts to on counts.
func LiMaZ[T Float](nOn, nOff uint32, alpha T) (T, error) {
	if err := checkCount("n_on", nOn); err != nil {
		return 0, err
	}
	if err := checkCount("n_off", nOff); err != nil {
		return 0, err
	}
	if err := checkPositive("alpha", alpha); err != nil {
		return 0, err
	}
	if nOn+nOff == 0 {
		return 0, nil
	}
	xon, xoff := T(nOn), T(nOff)
	nn := xon + xoff
	d := xon - T(alpha*xoff)
	oneAlpha := 1 + alpha
	eOn, eOff := (alpha*nn)/oneAlpha, nn/oneAlpha
	relOn, relOff := d/(alpha*nn), -d/nn
	term := T(eOn*onoffH(relOn)) + T(eOff*onoffH(relOff))
	z, err := finiteOr(sqrt(2*term), "the result is not finite")
	if err != nil {
		return 0, err
	}
	if d < 0 {
		return -z, nil
	}
	return z, nil
}

// OnoffProfileB returns the profiled background b in expected on-region counts,
// the nonnegative root of (1+tau)*b*b+((1+tau)*s-N)*b-nOff*s=0,
// N=nOn+nOff, for means s+b and tau*b. tau=1/alpha is dimensionless.
// InvalidInputError checks n_on, n_off <= MaxCount, finite tau > 0, then
// finite s >= 0 in order. NoValueError reports a nonfinite background.
func OnoffProfileB[T Float](nOn, nOff uint32, tau, s T) (T, error) {
	if err := checkCount("n_on", nOn); err != nil {
		return 0, err
	}
	if err := checkCount("n_off", nOff); err != nil {
		return 0, err
	}
	if err := checkPositive("tau", tau); err != nil {
		return 0, err
	}
	if err := checkNonneg("s", s); err != nil {
		return 0, err
	}
	xoff := T(nOff)
	nn := T(nOn) + xoff
	u := 1 + tau
	bq := T(u*s) - nn
	disc := T(bq*bq) + T(((4*u)*xoff)*s)
	r := sqrt(disc)
	if bq <= 0 {
		return finiteOr((r-bq)/(2*u), "the result is not finite")
	}
	return finiteOr(((2*xoff)*s)/(bq+r), "the result is not finite")
}

// OnoffQ returns the dimensionless profile likelihood statistic
// 2*(eOn*h((nOn-eOn)/eOn)+eOff*h((nOff-eOff)/eOff)), where
// eOn=s+b, eOff=tau*b, b=OnoffProfileB and h(x)=(1+x)*ln(1+x)-x.
// A zero count contributes its expected count instead. InvalidInputError checks
// n_on, n_off <= MaxCount, finite tau > 0, then finite s >= 0 in order.
// NoValueError reports nonfinite results or nonpositive means for positive counts.
func OnoffQ[T Float](nOn, nOff uint32, tau, s T) (T, error) {
	b, err := OnoffProfileB(nOn, nOff, tau, s)
	if err != nil {
		return 0, err
	}
	onTerm, err := onoffTerm(nOn, s+b)
	if err != nil {
		return 0, err
	}
	offTerm, err := onoffTerm(nOff, tau*b)
	if err != nil {
		return 0, err
	}
	return finiteOr(2*(onTerm+offTerm), "the result is not finite")
}

func onoffG[T Float](x T) T {
	if abs(x) <= 0.5 {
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
	return ln1p(x) - x
}

func onoffH[T Float](x T) T {
	if x <= -1 {
		return 1
	}
	if abs(x) <= 0.5 {
		return T(x*x) + T((1+x)*onoffG(x))
	}
	return T((1+x)*ln1p(x)) - x
}

func onoffTerm[T Float](n uint32, e T) (T, error) {
	if n == 0 {
		return e, nil
	}
	if e <= 0 {
		return 0, &NoValueError{Reason: "the expected count is not positive"}
	}
	return e * onoffH((T(n)-e)/e), nil
}

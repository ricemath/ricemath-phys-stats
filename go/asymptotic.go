package physstats

// PValueFromQ returns [Q(sqrt(q)),sqrt(q)]; q and p are dimensionless, z is in standard deviations.
// InvalidInputError names q if nonfinite or negative. Tails may underflow to 0.
func PValueFromQ[T Float](q T) ([2]T, error) {
	if err := checkNonneg("q", q); err != nil {
		return [2]T{}, err
	}
	z := sqrt(q)
	return [2]T{normalSf(z), z}, nil
}

// PValueQTilde returns [Q(z),z], z=sqrt(q) for q<=m*m, else (q+m*m)/(2*m), m=muOverSigma.
// Inputs and p are dimensionless; z is in standard deviations. InvalidInputError checks
// finite q>=0 then finite mu_over_sigma>0; NoValueError reports nonfinite z.
func PValueQTilde[T Float](q, muOverSigma T) ([2]T, error) {
	if err := checkNonneg("q", q); err != nil {
		return [2]T{}, err
	}
	if err := checkPositive("mu_over_sigma", muOverSigma); err != nil {
		return [2]T{}, err
	}
	r := muOverSigma * muOverSigma
	var z T
	if q <= r {
		z = sqrt(q)
	} else {
		z = (q + r) / (2 * muOverSigma)
	}
	if !isFinite(z) {
		return [2]T{}, &NoValueError{Reason: "the boundary-adjusted significance is not finite"}
	}
	return [2]T{normalSf(z), z}, nil
}

// ClsFromQ returns Q(sqrt(q))/Phi(sqrt(qAsimov)-sqrt(q)), a dimensionless CLs ratio.
// InvalidInputError checks finite nonnegative q then q_asimov. NoValueError reports
// a denominator below the smallest normal value of T or a nonfinite ratio.
func ClsFromQ[T Float](q, qAsimov T) (T, error) {
	if err := checkNonneg("q", q); err != nil {
		return 0, err
	}
	if err := checkNonneg("q_asimov", qAsimov); err != nil {
		return 0, err
	}
	a := sqrt(q)
	numerator := normalSf(a)
	denominator := normalSf(a - sqrt(qAsimov))
	if denominator < normalMin[T]() {
		return 0, &NoValueError{Reason: "the CLs denominator is below the smallest normal value"}
	}
	return finiteOr(numerator/denominator, "the CLs ratio is not finite")
}

// ExpectedClsLimit returns sigma*(Phi^-1(1-(1-cl)*Phi(nSigma))+nSigma), in sigma units.
// cl is dimensionless; nSigma is in standard deviations. InvalidInputError checks finite
// sigma>0, cl in (0,1), then n_sigma; NoValueError reports p outside the normal range
// or a nonfinite limit.
func ExpectedClsLimit[T Float](sigma, cl, nSigma T) (T, error) {
	if err := checkPositive("sigma", sigma); err != nil {
		return 0, err
	}
	if err := checkLevel("cl", cl); err != nil {
		return 0, err
	}
	if err := checkFinite("n_sigma", nSigma); err != nil {
		return 0, err
	}
	alpha := 1 - cl
	cdf := normalSf(-nSigma)
	p := alpha * cdf
	if p < normalMin[T]() || p >= 1 {
		return 0, &NoValueError{Reason: "the expected-limit p-value is outside the normal range"}
	}
	z, err := ZFromP(p)
	if err != nil {
		return 0, err
	}
	return finiteOr(sigma*(z+nSigma), "the expected limit is not finite")
}

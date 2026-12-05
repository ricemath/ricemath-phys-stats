package physstats

// PValueFromQ returns [p,z] with z=sqrt(q) and p=Q(z) for a half-chi-square
// statistic. q and p are dimensionless; z is in standard deviations.
// InvalidInputError names q if it is nonfinite or negative; tails may underflow to 0.
func PValueFromQ[T Float](q T) ([2]T, error) {
	if err := checkNonneg("q", q); err != nil {
		return [2]T{}, err
	}
	z := sqrt(q)
	return [2]T{normalSf(z), z}, nil
}

// PValueQTilde returns [Q(z),z] for the boundary-adjusted statistic, with
// z=sqrt(q) when q<=m*m and z=(q+m*m)/(2*m) otherwise, m=muOverSigma.
// Inputs and p are dimensionless; z is in standard deviations.
// InvalidInputError checks finite q>=0 then finite mu_over_sigma>0 in order;
// NoValueError reports a nonfinite significance. Tails may underflow to 0.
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

// ClsFromQ returns Q(sqrt(q))/Phi(sqrt(qAsimov)-sqrt(q)), a dimensionless
// asymptotic CLs ratio. InvalidInputError checks finite nonnegative q then
// q_asimov in order. NoValueError reports a denominator below the smallest
// normal value of T or a nonfinite ratio.
func ClsFromQ[T Float](q, qAsimov T) (T, error) {
	if err := checkNonneg("q", q); err != nil {
		return 0, err
	}
	if err := checkNonneg("q_asimov", qAsimov); err != nil {
		return 0, err
	}
	a := sqrt(q)
	numerator := normalSf(a)
	denominator, err := NormalCdf(sqrt(qAsimov) - a)
	if err != nil {
		return 0, err
	}
	if denominator < normalMin[T]() {
		return 0, &NoValueError{Reason: "the CLs denominator is below the smallest normal value"}
	}
	return finiteOr(numerator/denominator, "the CLs ratio is not finite")
}

// ExpectedClsLimit returns sigma*(Phi^-1(1-(1-cl)*Phi(nSigma))+nSigma),
// an expected CLs upper limit with the units of sigma. cl is a dimensionless
// confidence level; nSigma is a Gaussian band in standard deviations.
// InvalidInputError checks finite sigma>0, finite cl in (0,1), then finite
// n_sigma in order. NoValueError reports a p-value outside the normal range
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
	cdf, err := NormalCdf(nSigma)
	if err != nil {
		return 0, err
	}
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

package physstats

func cashH[T Float](x T) T { return asimovH(x) }

func cashCheckLengths[T Float](counts []uint32, model []T) error {
	if len(counts) == 0 {
		return &InvalidInputError{Name: "counts", Reason: "must have at least 1 element"}
	}
	return checkBound("model", len(counts) != len(model), "must have the length of counts")
}

func cashTerm[T Float](n uint32, m T) (T, error) {
	if n == 0 {
		return 2 * m, nil
	}
	if m <= 0 {
		return 0, &NoValueError{Reason: "the model is 0 in a bin with a positive count"}
	}
	return 2 * T(m*cashH((T(n)-m)/m)), nil
}

// Cash returns 2*sum(m-n*ln(m)), the Cash statistic of binned Poisson counts
// against expected counts; it is dimensionless. InvalidInputError checks that
// counts is not empty, that model has the same length, then each count <= 1e6
// and each model value in [0,1e7]; NoValueError reports a zero model in a bin
// with a positive count, or a nonfinite sum.
func Cash[T Float](counts []uint32, model []T) (T, error) {
	if err := cashCheckLengths(counts, model); err != nil {
		return 0, err
	}
	var sum T
	for i, n := range counts {
		m := model[i]
		if err := firstError(checkCount("counts", n), checkMean("model", m)); err != nil {
			return 0, err
		}
		switch {
		case n == 0:
			sum = sum + m
		case m <= 0:
			return 0, &NoValueError{Reason: "the model is 0 in a bin with a positive count"}
		default:
			sum = sum + (m - T(T(n)*ln(m)))
		}
	}
	return finiteOr(2*sum, "the result is not finite")
}

// Cstat returns 2*sum(m-n+n*ln(n/m)), the C statistic of binned Poisson
// counts; it is zero when the model equals the counts. Errors as for Cash.
func Cstat[T Float](counts []uint32, model []T) (T, error) {
	if err := cashCheckLengths(counts, model); err != nil {
		return 0, err
	}
	var sum T
	for i, n := range counts {
		m := model[i]
		if err := firstError(checkCount("counts", n), checkMean("model", m)); err != nil {
			return 0, err
		}
		if n == 0 && m <= 0 {
			continue
		}
		term, err := cashTerm(n, m)
		if err != nil {
			return 0, err
		}
		sum = sum + term
	}
	return finiteOr(sum, "the result is not finite")
}

// CstatExpected returns [mean,variance] of Cstat when the counts follow the
// model. InvalidInputError checks that model is not empty and each value is
// finite in (0,900000]; NoValueError reports a nonfinite result.
func CstatExpected[T Float](model []T) ([2]T, error) {
	if len(model) == 0 {
		return [2]T{}, &InvalidInputError{Name: "model", Reason: "must have at least 1 element"}
	}
	var meanSum, varSum T
	for _, m := range model {
		if err := firstError(checkPositive("model", m), checkBound("model", m > 900_000, "must be at most 900000")); err != nil {
			return [2]T{}, err
		}
		width := 12 * sqrt(m)
		lo := m - width
		hi := (m + width) + 40
		var mean T
		for n := uint32(0); T(n) <= hi && n <= 1_000_000; n++ {
			if T(n) >= lo {
				term, err := cashTerm(n, m)
				if err != nil {
					return [2]T{}, err
				}
				mean = mean + T(poissonPmf(n, m)*term)
			}
		}
		var variance T
		for n := uint32(0); T(n) <= hi && n <= 1_000_000; n++ {
			if T(n) >= lo {
				term, err := cashTerm(n, m)
				if err != nil {
					return [2]T{}, err
				}
				dev := term - mean
				variance = variance + T(poissonPmf(n, m)*T(dev*dev))
			}
		}
		meanSum = meanSum + mean
		varSum = varSum + variance
	}
	mean, err := finiteOr(meanSum, "the result is not finite")
	if err != nil {
		return [2]T{}, err
	}
	variance, err := finiteOr(varSum, "the result is not finite")
	if err != nil {
		return [2]T{}, err
	}
	return [2]T{mean, variance}, nil
}

// Wstat returns the sum of OnoffQ over the bins: the W statistic of on and off
// counts with the off-to-on ratio tau and the signal model in on-region counts.
// InvalidInputError checks that onCounts is not empty, that offCounts and
// modelSignal have its length, then OnoffQ inputs; NoValueError as for OnoffQ.
func Wstat[T Float](onCounts, offCounts []uint32, tau T, modelSignal []T) (T, error) {
	if len(onCounts) == 0 {
		return 0, &InvalidInputError{Name: "on_counts", Reason: "must have at least 1 element"}
	}
	if len(offCounts) != len(onCounts) {
		return 0, &InvalidInputError{Name: "off_counts", Reason: "must have the length of on_counts"}
	}
	if len(modelSignal) != len(onCounts) {
		return 0, &InvalidInputError{Name: "model_signal", Reason: "must have the length of on_counts"}
	}
	var sum T
	for i, nOn := range onCounts {
		q, err := OnoffQ(nOn, offCounts[i], tau, modelSignal[i])
		if err != nil {
			return 0, err
		}
		sum = sum + q
	}
	return finiteOr(sum, "the result is not finite")
}

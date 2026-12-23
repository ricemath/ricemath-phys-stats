package physstats

import "math"

// This file holds the uncertainty forms of PValueFromQ, PValueQTilde,
// ClsFromQ and ExpectedClsLimit. PValueQTilde has a corner at q = mu_over_sigma^2:
// the value is continuous there, and within two standard deviations of the
// corner the side with the larger propagated deviation gives the gradient and
// the call warns near_limit for q. A function with two outputs returns an
// error when it loses every output; a lost output has NaN and Err.

func normalCdf64(z float64) float64 { return 0.5 * math.Erfc(-z*math.Sqrt2/2) }
func normalSf64(z float64) float64  { return 0.5 * math.Erfc(z*math.Sqrt2/2) }

// pickSide returns the gradient of the side with the larger deviation. A side
// that is not finite is never mixed in: the own side stays.
func pickSide(own, other, u []float64, r [][]float64) []float64 {
	for _, g := range [][]float64{own, other} {
		for _, v := range g {
			if math.IsNaN(v) || math.IsInf(v, 0) {
				return own
			}
		}
	}
	if StdDevOf(other, u, r) > StdDevOf(own, u, r) {
		return other
	}
	return own
}

func pairFields[T Float](names []string, v [2]T, gp, gz, u []float64, corr [][]float64, w *Warning) ([2]Field[T], error) {
	fp, err := Propagate(v[0], names, gp, u, corr, w)
	if err != nil {
		return [2]Field[T]{}, err
	}
	fz, err := Propagate(v[1], names, gz, u, corr, w)
	if err != nil {
		return [2]Field[T]{}, err
	}
	if err := lostEvery(fp, fz); err != nil {
		return [2]Field[T]{}, err
	}
	return [2]Field[T]{fp, fz}, nil
}

// PValueFromQU returns PValueFromQ as [p, z] with their standard deviations.
// The slopes are dz/dq = 1/(2 sqrt(q)) and dp/dq = -phi(z) dz/dq. At q = 0 the
// slope is infinite: with a positive deviation both outputs are unavailable
// and the call returns an error.
func PValueFromQU[T Float](q Measured[T]) ([2]Field[T], error) {
	return PValueFromQPropagate([]T{q.Value}, []T{q.StdDev}, nil)
}

// PValueFromQPropagate is the slice form of PValueFromQU, with the slice [q].
func PValueFromQPropagate[T Float](value, stdDev []T, corr [][]float64) ([2]Field[T], error) {
	names := []string{"q"}
	u, err := checkShape(names, value, stdDev, corr)
	if err != nil {
		return [2]Field[T]{}, err
	}
	v, err := PValueFromQ(value[0])
	if err != nil {
		return [2]Field[T]{}, err
	}
	qf := float64(value[0])
	dz, dp := math.Inf(1), math.Inf(-1)
	if qf != 0 {
		dz = 0.5 / math.Sqrt(qf)
		dp = -normalPdf(float64(v[1])) * dz
	}
	w := nearLimit("q", qf, u[0], 0, math.Inf(1))
	return pairFields(names, v, []float64{dp}, []float64{dz}, u, corr, w)
}

// PValueQTildeU returns PValueQTilde as [p, z] with their standard deviations.
func PValueQTildeU[T Float](q, muOverSigma Measured[T]) ([2]Field[T], error) {
	return PValueQTildePropagate([]T{q.Value, muOverSigma.Value}, []T{q.StdDev, muOverSigma.StdDev}, nil)
}

// PValueQTildePropagate is the slice form of PValueQTildeU, in the order
// [q, mu_over_sigma].
func PValueQTildePropagate[T Float](value, stdDev []T, corr [][]float64) ([2]Field[T], error) {
	names := []string{"q", "mu_over_sigma"}
	u, err := checkShape(names, value, stdDev, corr)
	if err != nil {
		return [2]Field[T]{}, err
	}
	v, err := PValueQTilde(value[0], value[1])
	if err != nil {
		return [2]Field[T]{}, err
	}
	qf, mf := float64(value[0]), float64(value[1])
	rr := mf * mf
	// Side A: z = sqrt(q). Side B: z = (q + m^2)/(2m). The join has no step.
	za := math.Sqrt(qf)
	zb := (qf + rr) / (2 * mf)
	da := math.Inf(1)
	if qf != 0 {
		da = 0.5 / za
	}
	gza := []float64{da, 0}
	gzb := []float64{0.5 / mf, 0.5 - qf/(2*rr)}
	gpa := []float64{-normalPdf(za) * gza[0], -normalPdf(za) * gza[1]}
	gpb := []float64{-normalPdf(zb) * gzb[0], -normalPdf(zb) * gzb[1]}
	aOwn := qf <= rr
	sdSeam := StdDevOf([]float64{1, -2 * mf}, u, corr)
	nearSeam := sdSeam > 0 && math.Abs(qf-rr) <= 2*sdSeam
	var gz, gp []float64
	switch {
	case nearSeam && aOwn:
		gz, gp = pickSide(gza, gzb, u, corr), pickSide(gpa, gpb, u, corr)
	case nearSeam:
		gz, gp = pickSide(gzb, gza, u, corr), pickSide(gpb, gpa, u, corr)
	case aOwn:
		gz, gp = gza, gpa
	default:
		gz, gp = gzb, gpb
	}
	var w *Warning
	if nearSeam {
		w = &Warning{Kind: NearLimit, Input: "q"}
	}
	if w == nil {
		w = nearLimit("q", qf, u[0], 0, math.Inf(1))
	}
	if w == nil {
		w = nearLimit("mu_over_sigma", mf, u[1], 0, math.Inf(1))
	}
	return pairFields(names, v, gp, gz, u, corr, w)
}

// ClsFromQU returns ClsFromQ with its standard deviation. Each square root
// ends at 0, where the slope is infinite: the result is then unavailable when
// that input has a positive deviation.
func ClsFromQU[T Float](q, qAsimov Measured[T]) (Field[T], error) {
	return ClsFromQPropagate([]T{q.Value, qAsimov.Value}, []T{q.StdDev, qAsimov.StdDev}, nil)
}

// ClsFromQPropagate is the slice form of ClsFromQU, in the order [q, q_asimov].
func ClsFromQPropagate[T Float](value, stdDev []T, corr [][]float64) (Field[T], error) {
	names := []string{"q", "q_asimov"}
	u, err := checkShape(names, value, stdDev, corr)
	if err != nil {
		return Field[T]{}, err
	}
	c, err := ClsFromQ(value[0], value[1])
	if err != nil {
		return Field[T]{}, err
	}
	qf, qaf := float64(value[0]), float64(value[1])
	a, b := math.Sqrt(qf), math.Sqrt(qaf)
	n, d := normalSf64(a), normalCdf64(b-a)
	pa, pd := normalPdf(a), normalPdf(b-a)
	gq := math.Inf(1)
	if a != 0 {
		gq = (-pa/d + n*pd/(d*d)) / (2 * a)
	}
	gqa := math.Inf(-1)
	if b != 0 {
		gqa = -n * pd / (2 * b * d * d)
	}
	w := nearLimit("q", qf, u[0], 0, math.Inf(1))
	if w == nil {
		w = nearLimit("q_asimov", qaf, u[1], 0, math.Inf(1))
	}
	return Propagate(c, names, []float64{gq, gqa}, u, corr, w)
}

// ExpectedClsLimitU returns ExpectedClsLimit with its standard deviation. The
// inverse is smooth at p = 1/2, so there is no seam.
func ExpectedClsLimitU[T Float](sigma, cl, nSigma Measured[T]) (Field[T], error) {
	return ExpectedClsLimitPropagate([]T{sigma.Value, cl.Value, nSigma.Value}, []T{sigma.StdDev, cl.StdDev, nSigma.StdDev}, nil)
}

// ExpectedClsLimitPropagate is the slice form of ExpectedClsLimitU, in the
// order [sigma, cl, n_sigma].
func ExpectedClsLimitPropagate[T Float](value, stdDev []T, corr [][]float64) (Field[T], error) {
	names := []string{"sigma", "cl", "n_sigma"}
	u, err := checkShape(names, value, stdDev, corr)
	if err != nil {
		return Field[T]{}, err
	}
	res, err := ExpectedClsLimit(value[0], value[1], value[2])
	if err != nil {
		return Field[T]{}, err
	}
	sf, cf, nf := float64(value[0]), float64(value[1]), float64(value[2])
	p := (1 - cf) * normalCdf64(nf)
	zp, err := ZFromP(p)
	if err != nil {
		return Field[T]{}, err
	}
	pz := normalPdf(zp)
	g := []float64{zp + nf, sf * normalCdf64(nf) / pz, sf * (1 - (1-cf)*normalPdf(nf)/pz)}
	w := nearLimit("sigma", sf, u[0], 0, math.Inf(1))
	if w == nil {
		w = nearLimit("cl", cf, u[1], 0, 1)
	}
	return Propagate(res, names, g, u, corr, w)
}

package physstats

import (
	"errors"
	"math"
)

// This file holds the uncertainty forms of DiscoveryPValue, LrDiscoveryZ,
// LiMaZ, OnoffProfileB and OnoffQ. The counts are exact; the other inputs are
// measured. DiscoveryPValue has two outputs: when every output is unavailable
// the call returns an error, otherwise an unavailable output has NaN and Err.

const countingTop = 1e7

// lostEvery returns an unavailable error when every field has Err set. The
// error carries the reason of the first field.
func lostEvery[T Float](fs ...Field[T]) error {
	for _, f := range fs {
		if f.Err == nil {
			return nil
		}
	}
	reason := noSlope
	var ue *UnavailableError
	if len(fs) > 0 && asUnavailable(fs[0].Err, &ue) {
		reason = ue.Reason
	}
	return &UncertainError{Kind: ErrUnavailable, Reason: reason}
}

func asUnavailable(err error, target **UnavailableError) bool {
	return errors.As(err, target)
}

// DiscoveryPValueU returns DiscoveryPValue as [p, z] with their standard
// deviations. n is exact. The slope of p is P(n-1; b) and that of z is
// -P(n-1; b)/phi(z). b within two standard deviations of 0 or 1e7 warns
// near_limit.
func DiscoveryPValueU[T Float](n uint32, b Measured[T]) ([2]Field[T], error) {
	return DiscoveryPValuePropagate(n, []T{b.Value}, []T{b.StdDev}, nil)
}

// DiscoveryPValuePropagate is the slice form of DiscoveryPValueU, with the
// slice [b]. Each gradient is [d/db].
func DiscoveryPValuePropagate[T Float](n uint32, value, stdDev []T, corr [][]float64) ([2]Field[T], error) {
	names := []string{"b"}
	u, err := checkShape(names, value, stdDev, corr)
	if err != nil {
		return [2]Field[T]{}, err
	}
	v, err := DiscoveryPValue(n, value[0])
	if err != nil {
		return [2]Field[T]{}, err
	}
	bf := float64(value[0])
	gp := 0.0
	if n > 0 {
		p, perr := PoissonPmf(n-1, bf)
		if perr != nil {
			p = 0
		}
		gp = p
	}
	phi := normalPdf(float64(v[1]))
	w := nearLimit("b", bf, u[0], 0, countingTop)
	fp, err := Propagate(v[0], names, []float64{gp}, u, corr, w)
	if err != nil {
		return [2]Field[T]{}, err
	}
	fz, err := Propagate(v[1], names, []float64{-gp / phi}, u, corr, w)
	if err != nil {
		return [2]Field[T]{}, err
	}
	if err := lostEvery(fp, fz); err != nil {
		return [2]Field[T]{}, err
	}
	return [2]Field[T]{fp, fz}, nil
}

// LrDiscoveryZU returns LrDiscoveryZ with its standard deviation. n is exact.
// The slope is -|n-b|/(b|z|); it is -1/sqrt(b) at z = 0 and -1/sqrt(2b) for
// n = 0. Value and slope are continuous at n = b, so there is no seam.
func LrDiscoveryZU[T Float](n uint32, b Measured[T]) (Field[T], error) {
	return LrDiscoveryZPropagate(n, []T{b.Value}, []T{b.StdDev}, nil)
}

// LrDiscoveryZPropagate is the slice form of LrDiscoveryZU, with the slice [b].
func LrDiscoveryZPropagate[T Float](n uint32, value, stdDev []T, corr [][]float64) (Field[T], error) {
	names := []string{"b"}
	u, err := checkShape(names, value, stdDev, corr)
	if err != nil {
		return Field[T]{}, err
	}
	z, err := LrDiscoveryZ(n, value[0])
	if err != nil {
		return Field[T]{}, err
	}
	bf, zf := float64(value[0]), float64(z)
	var g float64
	switch {
	case n == 0:
		g = -1 / math.Sqrt(2*bf)
	case zf == 0:
		g = -1 / math.Sqrt(bf)
	default:
		g = -math.Abs(float64(n)-bf) / (bf * math.Abs(zf))
	}
	return Propagate(z, names, []float64{g}, u, corr, nearLimit("b", bf, u[0], 0, countingTop))
}

// LiMaZU returns LiMaZ with its standard deviation. The counts are exact and
// alpha is measured; alpha within two standard deviations of 0 warns
// near_limit.
func LiMaZU[T Float](nOn, nOff uint32, alpha Measured[T]) (Field[T], error) {
	return LiMaZPropagate(nOn, nOff, []T{alpha.Value}, []T{alpha.StdDev}, nil)
}

// LiMaZPropagate is the slice form of LiMaZU, with the slice [alpha].
func LiMaZPropagate[T Float](nOn, nOff uint32, value, stdDev []T, corr [][]float64) (Field[T], error) {
	names := []string{"alpha"}
	u, err := checkShape(names, value, stdDev, corr)
	if err != nil {
		return Field[T]{}, err
	}
	z, err := LiMaZ(nOn, nOff, value[0])
	if err != nil {
		return Field[T]{}, err
	}
	a := float64(value[0])
	cOn, cOff := float64(nOn), float64(nOff)
	zf := float64(z)
	var g float64
	switch {
	case nOn == 0 && nOff == 0:
		g = 0
	case math.Abs(zf) < 0x1p-1022:
		g = -math.Sqrt((cOn+cOff)/a) / (1 + a)
	default:
		g = -math.Abs(cOn-a*cOff) / (a * (1 + a) * math.Abs(zf))
	}
	return Propagate(z, names, []float64{g}, u, corr, nearLimit("alpha", a, u[0], 0, math.Inf(1)))
}

// onoffBSlopes returns [db/dtau, db/ds] of the profiled background. sideA
// picks the root side of the seam (1+tau)s = N for nOff = 0: side A is
// b = N/(1+tau)-s, side B is b = 0.
func onoffBSlopes(nOn, nOff uint32, tau, s, b float64, sideA bool) []float64 {
	nn := float64(nOn) + float64(nOff)
	u := 1 + tau
	if nOff == 0 {
		if sideA && nn > 0 {
			return []float64{-nn / (u * u), -1}
		}
		return []float64{0, 0}
	}
	fb := 2*u*b + u*s - nn
	return []float64{-(b*b + s*b) / fb, (float64(nOff) - u*b) / fb}
}

func onoffTermSlope(n uint32, e float64) float64 {
	if n == 0 {
		return 1
	}
	return 1 - float64(n)/e
}

// onoffGradient returns [d/dtau, d/ds] of OnoffProfileB (q false) or OnoffQ
// (q true) and whether a seam is near. At the seam for nOff = 0 the value is
// continuous (a corner): the side with the larger deviation gives the
// gradient.
func onoffGradient(q bool, nOn, nOff uint32, tau, s float64, u []float64, r [][]float64) ([]float64, bool) {
	bf, berr := OnoffProfileB(nOn, nOff, tau, s)
	if berr != nil {
		bf = 0
	}
	grad := func(sideA bool) []float64 {
		bs := onoffBSlopes(nOn, nOff, tau, s, bf, sideA)
		if !q {
			return bs
		}
		d1 := onoffTermSlope(nOn, s+bf)
		d2 := onoffTermSlope(nOff, tau*bf)
		return []float64{
			2 * (d1*bs[0] + d2*(bf+tau*bs[0])),
			2 * (d1*(1+bs[1]) + d2*tau*bs[1]),
		}
	}
	if nOff != 0 {
		return grad(true), false
	}
	bq := (1+tau)*s - (float64(nOn) + float64(nOff))
	sq := StdDevOf([]float64{s, 1 + tau}, u, r)
	ga, gb := grad(true), grad(false)
	if sq == 0 || math.Abs(bq) > 2*sq {
		if bq <= 0 {
			return ga, false
		}
		return gb, false
	}
	if StdDevOf(ga, u, r) >= StdDevOf(gb, u, r) {
		return ga, true
	}
	return gb, true
}

func onoffPropagate[T Float](q bool, nOn, nOff uint32, value, stdDev []T, corr [][]float64) (Field[T], error) {
	names := []string{"tau", "s"}
	u, err := checkShape(names, value, stdDev, corr)
	if err != nil {
		return Field[T]{}, err
	}
	plain := OnoffProfileB[T]
	if q {
		plain = OnoffQ[T]
	}
	v, err := plain(nOn, nOff, value[0], value[1])
	if err != nil {
		return Field[T]{}, err
	}
	x := []float64{float64(value[0]), float64(value[1])}
	g, seam := onoffGradient(q, nOn, nOff, x[0], x[1], u, corr)
	w := nearLimit("tau", x[0], u[0], 0, math.Inf(1))
	if w == nil {
		w = nearLimit("s", x[1], u[1], 0, math.Inf(1))
	}
	if seam && w == nil {
		w = &Warning{Kind: NearLimit, Input: "s"}
	}
	return Propagate(v, names, g, u, corr, w)
}

// OnoffProfileBU returns OnoffProfileB with its standard deviation. The counts
// are exact; tau and s are measured. With nOff = 0 the root is
// max(N/(1+tau)-s, 0): a corner where (1+tau)s = N. Within two standard
// deviations of it the result warns near_limit and the side with the larger
// deviation gives the gradient.
func OnoffProfileBU[T Float](nOn, nOff uint32, tau, s Measured[T]) (Field[T], error) {
	return OnoffProfileBPropagate(nOn, nOff, []T{tau.Value, s.Value}, []T{tau.StdDev, s.StdDev}, nil)
}

// OnoffProfileBPropagate is the slice form of OnoffProfileBU, in the order [tau, s].
func OnoffProfileBPropagate[T Float](nOn, nOff uint32, value, stdDev []T, corr [][]float64) (Field[T], error) {
	return onoffPropagate(false, nOn, nOff, value, stdDev, corr)
}

// OnoffQU returns OnoffQ with its standard deviation. The seam of
// OnoffProfileBU is a corner here too.
func OnoffQU[T Float](nOn, nOff uint32, tau, s Measured[T]) (Field[T], error) {
	return OnoffQPropagate(nOn, nOff, []T{tau.Value, s.Value}, []T{tau.StdDev, s.StdDev}, nil)
}

// OnoffQPropagate is the slice form of OnoffQU, in the order [tau, s].
func OnoffQPropagate[T Float](nOn, nOff uint32, value, stdDev []T, corr [][]float64) (Field[T], error) {
	return onoffPropagate(true, nOn, nOff, value, stdDev, corr)
}

package physstats

import "math"

// This file holds the uncertainty forms of the Asimov significance functions.
// The U form takes one Measured per numeric input in the order of the plain
// call. The Propagate form takes slices in the same order and an optional
// correlation matrix (nil is the identity). None of these functions has a
// formula seam; a nominal value near the edge of its range warns near_limit.

const noSlope = "the slope is not finite"

// dual is a value with its partial derivatives, in float64. It gives the exact
// derivative of AsimovDiscoveryZUnc on the branch the plain call uses.
type dual struct {
	v float64
	d [3]float64
}

func dualVar(v float64, i int) dual {
	var d [3]float64
	d[i] = 1
	return dual{v, d}
}

func (a dual) scaled(k float64) (r [3]float64) {
	for i := range r {
		r[i] = k * a.d[i]
	}
	return
}

func (a dual) add(o dual) dual {
	r := dual{v: a.v + o.v}
	for i := range r.d {
		r.d[i] = a.d[i] + o.d[i]
	}
	return r
}

func (a dual) sub(o dual) dual {
	r := dual{v: a.v - o.v}
	for i := range r.d {
		r.d[i] = a.d[i] - o.d[i]
	}
	return r
}

func (a dual) mul(o dual) dual {
	r := dual{v: a.v * o.v}
	for i := range r.d {
		r.d[i] = a.d[i]*o.v + a.v*o.d[i]
	}
	return r
}

func (a dual) div(o dual) dual {
	r := dual{v: a.v / o.v}
	for i := range r.d {
		r.d[i] = (a.d[i]*o.v - a.v*o.d[i]) / (o.v * o.v)
	}
	return r
}

// g is ln(1+x)-x with slope -x/(1+x).
func (a dual) g() dual { return dual{asimovG(a.v), a.scaled(-a.v / (1 + a.v))} }

func (a dual) ln1p() dual { return dual{math.Log1p(a.v), a.scaled(1 / (1 + a.v))} }

func asimovDiscoverySlopes(s, b, z float64) []float64 {
	if s == 0 || z == 0 {
		return []float64{1 / math.Sqrt(b), 0}
	}
	x := s / b
	return []float64{math.Log1p(x) / z, asimovG(x) / z}
}

func asimovExclusionSlopes(s, b, z float64) []float64 {
	if s == 0 || z == 0 {
		return []float64{1 / math.Sqrt(b), 0}
	}
	x := s / b
	return []float64{x / (1 + x) / z, (-asimovG(x) - x*x/(1+x)) / z}
}

func asimovPair[T Float](plain func(s, b T) (T, error), slopes func(s, b, z float64) []float64, value, stdDev []T, corr [][]float64) (Field[T], error) {
	names := []string{"s", "b"}
	u, err := checkShape(names, value, stdDev, corr)
	if err != nil {
		return Field[T]{}, err
	}
	z, err := plain(value[0], value[1])
	if err != nil {
		return Field[T]{}, err
	}
	sf, bf := float64(value[0]), float64(value[1])
	w := nearLimit("s", sf, u[0], 0, math.Inf(1))
	if w == nil {
		w = nearLimit("b", bf, u[1], 0, math.Inf(1))
	}
	return Propagate(z, names, slopes(sf, bf, float64(z)), u, corr, w)
}

// AsimovDiscoveryZU returns AsimovDiscoveryZ with its standard deviation. The
// slopes are ln(1+s/b)/Z and g(s/b)/Z.
func AsimovDiscoveryZU[T Float](s, b Measured[T]) (Field[T], error) {
	return AsimovDiscoveryZPropagate([]T{s.Value, b.Value}, []T{s.StdDev, b.StdDev}, nil)
}

// AsimovDiscoveryZPropagate is the slice form of AsimovDiscoveryZU, in the
// order [s, b].
func AsimovDiscoveryZPropagate[T Float](value, stdDev []T, corr [][]float64) (Field[T], error) {
	return asimovPair(AsimovDiscoveryZ[T], asimovDiscoverySlopes, value, stdDev, corr)
}

// AsimovExclusionZU returns AsimovExclusionZ with its standard deviation.
func AsimovExclusionZU[T Float](s, b Measured[T]) (Field[T], error) {
	return AsimovExclusionZPropagate([]T{s.Value, b.Value}, []T{s.StdDev, b.StdDev}, nil)
}

// AsimovExclusionZPropagate is the slice form of AsimovExclusionZU, in the
// order [s, b].
func AsimovExclusionZPropagate[T Float](value, stdDev []T, corr [][]float64) (Field[T], error) {
	return asimovPair(AsimovExclusionZ[T], asimovExclusionSlopes, value, stdDev, corr)
}

// AsimovDiscoveryZUncU returns AsimovDiscoveryZUnc with its standard
// deviation, with sigmaB as a third measured input.
func AsimovDiscoveryZUncU[T Float](s, b, sigmaB Measured[T]) (Field[T], error) {
	return AsimovDiscoveryZUncPropagate([]T{s.Value, b.Value, sigmaB.Value}, []T{s.StdDev, b.StdDev, sigmaB.StdDev}, nil)
}

// AsimovDiscoveryZUncPropagate is the slice form of AsimovDiscoveryZUncU, in
// the order [s, b, sigma_b].
func AsimovDiscoveryZUncPropagate[T Float](value, stdDev []T, corr [][]float64) (Field[T], error) {
	names := []string{"s", "b", "sigma_b"}
	u, err := checkShape(names, value, stdDev, corr)
	if err != nil {
		return Field[T]{}, err
	}
	z, err := AsimovDiscoveryZUnc(value[0], value[1], value[2])
	if err != nil {
		return Field[T]{}, err
	}
	sf, bf, gf := float64(value[0]), float64(value[1]), float64(value[2])
	var w *Warning
	for i, n := range names {
		if w = nearLimit(n, float64(value[i]), u[i], 0, math.Inf(1)); w != nil {
			break
		}
	}
	var grad []float64
	s2f := gf * gf
	switch {
	case s2f <= 0:
		zz, err := AsimovDiscoveryZ(sf, bf)
		if err != nil {
			return Field[T]{}, err
		}
		a := asimovDiscoverySlopes(sf, bf, zz)
		grad = []float64{a[0], a[1], 0}
	case sf == 0 || float64(z) == 0:
		grad = []float64{1 / math.Sqrt(bf+s2f), 0, 0}
	default:
		var err error
		if grad, err = asimovUncGradDual(sf, bf, gf); err != nil {
			return Field[T]{}, err
		}
	}
	return Propagate(z, names, grad, u, corr, w)
}

// asimovUncGradDual returns the gradient of the general case by dual numbers.
func asimovUncGradDual(sf, bf, gf float64) ([]float64, error) {
	ds, db, dg := dualVar(sf, 0), dualVar(bf, 1), dualVar(gf, 2)
	s2 := dg.mul(dg)
	sb := ds.add(db)
	d := db.mul(db).add(sb.mul(s2))
	a := ds.mul(db).div(d)
	c := db.add(s2)
	bb := s2.mul(ds).div(db.mul(c))
	cc := db.mul(db).div(s2)
	var q2 dual
	if sf <= 0.5*bf {
		hh := ds.mul(db)
		lead := hh.mul(hh).div(d.mul(c))
		q2 = lead.add(sb.mul(a.g())).sub(cc.mul(bb.g()))
	} else {
		q2 = sb.mul(a.ln1p()).sub(cc.mul(bb.ln1p()))
	}
	if q2.v <= 0 {
		return nil, &UncertainError{Kind: ErrUnavailable, Reason: noSlope}
	}
	zf := math.Sqrt(2 * q2.v)
	return []float64{q2.d[0] / zf, q2.d[1] / zf, q2.d[2] / zf}, nil
}

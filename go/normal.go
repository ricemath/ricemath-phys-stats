package physstats

import "math"

// NormalSf returns Q(z) = erfc(z/sqrt(2))/2, the one-sided upper-tail
// probability for dimensionless z in standard deviations. Infinities give 0 or 1.
// InvalidInputError names z when it is NaN.
func NormalSf[T Float](z T) (T, error) {
	if isNaN(z) {
		return 0, &InvalidInputError{Name: "z", Reason: "must not be NaN"}
	}
	return normalSf(z), nil
}

// NormalCdf returns Phi(z) = erfc(-z/sqrt(2))/2, the lower-tail probability
// for dimensionless z in standard deviations. Infinities give 0 or 1.
// InvalidInputError names z when it is NaN.
func NormalCdf[T Float](z T) (T, error) {
	if isNaN(z) {
		return 0, &InvalidInputError{Name: "z", Reason: "must not be NaN"}
	}
	return T(0.5) * erfc(-z*T(1/math.Sqrt2)), nil
}

// ZFromP returns Z = Phi^-1(1-p), a one-sided significance in standard
// deviations, by Newton iteration on ln(Q). Dimensionless p must be finite,
// at least the smallest normal value of T, and below 1; otherwise
// InvalidInputError names p. Values above 0.5 give negative significance.
func ZFromP[T Float](p T) (T, error) {
	if err := checkPositive("p", p); err != nil {
		return 0, err
	}
	if p < normalMin[T]() || p >= 1 {
		return 0, &InvalidInputError{Name: "p", Reason: "must be at least the smallest normal value and below 1"}
	}
	r, negate := p, p > 0.5
	if negate {
		r = 1 - p
	}
	if r >= 0.5 {
		return 0, nil
	}
	lr := ln(r)
	c := 1 / sqrt(T(2*math.Pi))
	z := sqrt(-(2 * lr))
	for range 100 {
		q := normalSf(z)
		phi := exp(-((z * z) * 0.5)) * c
		next := z + T(((ln(q)-lr)*q)/phi)
		if next < z {
			z = next
		} else {
			break
		}
	}
	if negate {
		return -z, nil
	}
	return z, nil
}

func normalSf[T Float](z T) T { return T(0.5) * erfc(z*T(1/math.Sqrt2)) }

func normalMin[T Float]() T {
	if is32[T]() {
		return T(0x1p-126)
	}
	return fromF64[T](0x1p-1022)
}

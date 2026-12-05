package physstats

import "math"

// Abs and floor are exact, and sqrt is correctly rounded (also after float32
// conversion), matching libm bits. The transcendental wrappers use Go math
// algorithms rather than libm; float32 calls are evaluated in float64 and rounded
// back. Agreement with Rust is checked within the unchanged fixture tolerances.
func is32[T Float]() bool { return T(1)+T(0x1p-24) == T(1) }

func epsilon[T Float]() T {
	if is32[T]() {
		return T(0x1p-23)
	}
	return T(0x1p-52)
}

func fromF64[T Float](v float64) T { return T(v) }
func abs[T Float](x T) T           { return T(math.Abs(float64(x))) }
func floor[T Float](x T) T         { return T(math.Floor(float64(x))) }
func sqrt[T Float](x T) T          { return T(math.Sqrt(float64(x))) }
func exp[T Float](x T) T           { return T(math.Exp(float64(x))) }
func expM1[T Float](x T) T         { return T(math.Expm1(float64(x))) }
func ln[T Float](x T) T            { return T(math.Log(float64(x))) }
func ln1p[T Float](x T) T          { return T(math.Log1p(float64(x))) }
func erfc[T Float](x T) T          { return T(math.Erfc(float64(x))) }
func lnGamma[T Float](x T) T {
	value, _ := math.Lgamma(float64(x))
	return T(value)
}
func isNaN[T Float](x T) bool    { return math.IsNaN(float64(x)) }
func isFinite[T Float](x T) bool { return !isNaN(x) && !math.IsInf(float64(x), 0) }

// These comparisons deliberately return the second operand for unordered inputs
// and ties, including signed zeros, as the Rust Float methods do.
func fmin[T Float](x, y T) T {
	if x < y {
		return x
	}
	return y
}

func fmax[T Float](x, y T) T {
	if x > y {
		return x
	}
	return y
}

func checkFinite[T Float](name string, v T) error {
	if !isFinite(v) {
		return &InvalidInputError{Name: name, Reason: "must be finite"}
	}
	return nil
}

func checkNonneg[T Float](name string, v T) error {
	if err := checkFinite(name, v); err != nil {
		return err
	}
	if v < 0 {
		return &InvalidInputError{Name: name, Reason: "must be at least 0"}
	}
	return nil
}

func checkPositive[T Float](name string, v T) error {
	if err := checkFinite(name, v); err != nil {
		return err
	}
	if v <= 0 {
		return &InvalidInputError{Name: name, Reason: "must be above 0"}
	}
	return nil
}

func checkMean[T Float](name string, v T) error {
	if err := checkNonneg(name, v); err != nil {
		return err
	}
	if v > T(10_000_000) {
		return &InvalidInputError{Name: name, Reason: "must be at most 1e7"}
	}
	return nil
}

func checkCount(name string, n uint32) error {
	if n > 1_000_000 {
		return &InvalidInputError{Name: name, Reason: "must be at most 1e6"}
	}
	return nil
}

func checkLevel[T Float](name string, v T) error {
	if err := checkFinite(name, v); err != nil {
		return err
	}
	if v <= 0 || v >= 1 {
		return &InvalidInputError{Name: name, Reason: "must be above 0 and below 1"}
	}
	return nil
}

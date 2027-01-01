package physstats

import (
	"errors"
	"fmt"
	"math"
)

// Measured is a value with a standard deviation in the same unit as the value.
type Measured[T Float] struct{ Value, StdDev T }

// NewMeasured returns a measured number. It returns an UncertainError that
// names std_dev when stdDev is negative, infinite or NaN. The value is not
// checked here; the function that receives it checks its range.
func NewMeasured[T Float](value, stdDev T) (Measured[T], error) {
	if !isFinite(stdDev) || stdDev < 0 {
		return Measured[T]{}, &UncertainError{Kind: ErrBadStdDev}
	}
	return Measured[T]{Value: value, StdDev: stdDev}, nil
}

// Exact returns a number with standard deviation 0.
func Exact[T Float](value T) Measured[T] { return Measured[T]{Value: value} }

// WarningKind is the kind of a Warning.
type WarningKind string

// NearLimit marks an input whose value plus or minus two standard deviations
// leaves its range, or that is near a seam of the function.
const NearLimit WarningKind = "near_limit"

// Warning names the input that caused it.
type Warning struct {
	Kind  WarningKind
	Input string
}

// String returns "near_limit: input".
func (w Warning) String() string { return string(w.Kind) + ": " + w.Input }

// Uncertain is a result with a standard deviation and an optional warning.
type Uncertain[T Float] struct {
	Value, StdDev T
	Warning       *Warning
}

// Field is one output of a propagation with its full gradient, in the order of
// the inputs. When Err is not nil the uncertainty is unavailable: Value is
// kept, StdDev is NaN and Gradient is nil.
type Field[T Float] struct {
	Uncertain[T]
	Gradient []T
	Err      error
}

// Sentinel errors of uncertain calls.
var (
	ErrBadStdDev      = errors.New("std_dev is negative, infinite or NaN")
	ErrBadCorrelation = errors.New("invalid correlation matrix")
	ErrUnavailable    = errors.New("unavailable")
)

// UncertainError is the error of a call with uncertain inputs.
type UncertainError struct {
	Kind   error  // one of the sentinel errors
	Input  string // the input, empty when not known
	Reason string
}

func (e *UncertainError) Error() string {
	s := e.Kind.Error()
	if e.Input != "" {
		s += " (input " + e.Input + ")"
	}
	if e.Reason != "" {
		s += ": " + e.Reason
	}
	return s
}

// Unwrap returns the sentinel error.
func (e *UncertainError) Unwrap() error { return e.Kind }

// UnavailableError is the Err of a Field that has no valid uncertainty.
type UnavailableError struct{ Reason string }

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// Unwrap returns ErrUnavailable.
func (e *UnavailableError) Unwrap() error { return ErrUnavailable }

func (f Field[T]) String() string {
	if f.Err != nil {
		return fmt.Sprintf("%v (%v)", f.Value, f.Err)
	}
	s := fmt.Sprintf("%v +/- %v", f.Value, f.StdDev)
	if f.Warning != nil {
		s += " (warning: " + f.Warning.String() + ")"
	}
	return s
}

// CheckStdDevs checks every standard deviation and names the first bad input.
func CheckStdDevs[T Float](names []string, stdDevs []T) error {
	for i, s := range stdDevs {
		if !isFinite(s) || s < 0 {
			name := ""
			if i < len(names) {
				name = names[i]
			}
			return &UncertainError{Kind: ErrBadStdDev, Input: name}
		}
	}
	return nil
}

const corrTol = 1e-9

func corrAt(m [][]float64, i, j int) float64 {
	if i < len(m) && j < len(m[i]) {
		return m[i][j]
	}
	return math.NaN()
}

// CheckCorrelation checks a correlation matrix of size n: square, symmetric,
// 1 on the diagonal and positive semidefinite.
func CheckCorrelation(r [][]float64, n int) error {
	bad := func(reason string) error {
		return &UncertainError{Kind: ErrBadCorrelation, Reason: reason}
	}
	if len(r) != n {
		return bad("must be square with one row per input")
	}
	for i := 0; i < n; i++ {
		if len(r[i]) != n {
			return bad("must be square with one row per input")
		}
		d := corrAt(r, i, i)
		if math.IsNaN(d) || math.IsInf(d, 0) || math.Abs(d-1) > corrTol {
			return bad("must have 1 on the diagonal")
		}
		for j := 0; j < i; j++ {
			a, b := r[i][j], r[j][i]
			if math.IsNaN(a) || math.IsNaN(b) || math.IsInf(a, 0) || math.IsInf(b, 0) || math.Abs(a-b) > corrTol {
				return bad("must be symmetric")
			}
		}
	}
	return checkPSD(r, n)
}

// checkPSD runs a Cholesky pass that accepts positive semidefinite matrices.
func checkPSD(r [][]float64, n int) error {
	bad := func(reason string) error {
		return &UncertainError{Kind: ErrBadCorrelation, Reason: reason}
	}
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	for j := 0; j < n; j++ {
		d := r[j][j]
		for k := 0; k < j; k++ {
			d -= l[j][k] * l[j][k]
		}
		if d < -corrTol {
			return bad("must be positive semidefinite")
		}
		root := 0.0
		if d > corrTol {
			root = math.Sqrt(d)
		}
		l[j][j] = root
		for i := j + 1; i < n; i++ {
			s := r[i][j]
			for k := 0; k < j; k++ {
				s -= l[i][k] * l[j][k]
			}
			if root > 0 {
				l[i][j] = s / root
			} else if math.Abs(s) > corrTol {
				return bad("must be positive semidefinite")
			}
		}
	}
	return nil
}

// StdDevOf returns sqrt(sum over i,j of g[i] g[j] u[i] u[j] r[i][j]). A nil r
// is the identity. A negative variance gives 0.
func StdDevOf(g, u []float64, r [][]float64) float64 {
	scale := 0.0
	for i := range g {
		term := g[i] * u[i]
		if math.Abs(term) > scale {
			scale = math.Abs(term)
		}
	}
	variance := covarianceSum(g, u, r, 1.0)
	if math.IsNaN(variance) || math.IsInf(variance, 0) {
		return scaledStdDev(g, u, r, scale)
	}
	if variance > 0 {
		return math.Sqrt(variance)
	}
	return 0
}

func scaledStdDev(g, u []float64, r [][]float64, scale float64) float64 {
	if math.IsInf(scale, 0) || scale == 0 {
		return math.Inf(1)
	}
	variance := covarianceSum(g, u, r, scale)
	return scale * math.Sqrt(math.Max(variance, 0))
}

func covarianceSum(g, u []float64, r [][]float64, scale float64) float64 {
	variance := 0.0
	for i := range g {
		a := (g[i] * u[i]) / scale
		for j := range g {
			b := (g[j] * u[j]) / scale
			c := 0.0
			switch {
			case r != nil:
				c = r[i][j]
			case i == j:
				c = 1
			}
			if a != 0 && b != 0 && c != 0 {
				variance += a * b * c
			}
		}
	}
	return variance
}

func unavailable[T Float](value T, reason string) Field[T] {
	return Field[T]{
		Uncertain: Uncertain[T]{Value: value, StdDev: T(math.NaN())},
		Err:       &UnavailableError{Reason: reason},
	}
}

// Propagate returns the value with the standard deviation from the gradient g
// (the partial derivative of every input, also of an exact input), the input
// standard deviations u and the optional correlation matrix r (identity when
// nil). It returns an error for a bad standard deviation or matrix. A slope
// that is not finite, for an input with u > 0, or a result that is not finite,
// gives a Field with Err set and StdDev NaN. The slope of an input with u = 0
// is not used.
func Propagate[T Float](value T, names []string, g, u []float64, r [][]float64, warning *Warning) (Field[T], error) {
	if len(g) != len(u) {
		return Field[T]{}, &UncertainError{Kind: ErrUnavailable, Reason: "gradient and std_dev lengths differ"}
	}
	if err := CheckStdDevs(names, u); err != nil {
		return Field[T]{}, err
	}
	if r != nil {
		if err := CheckCorrelation(r, len(u)); err != nil {
			return Field[T]{}, err
		}
	}
	used := make([]float64, len(g))
	for i, s := range g {
		switch {
		case u[i] == 0:
			used[i] = 0
		case math.IsNaN(s) || math.IsInf(s, 0):
			return unavailable(value, "no finite slope"), nil
		default:
			used[i] = s
		}
	}
	sd := T(StdDevOf(used, u, r))
	if !isFinite(sd) {
		return unavailable(value, "standard deviation is not finite"), nil
	}
	grad := make([]T, len(g))
	for i, s := range g {
		grad[i] = T(s)
	}
	return Field[T]{Uncertain: Uncertain[T]{Value: value, StdDev: sd, Warning: warning}, Gradient: grad}, nil
}

// CheckRange checks a bounded input against [lo, hi). A nominal value outside
// the range, or NaN, returns the error of the plain call (InvalidInputError).
// A valid nominal value whose interval of two standard deviations leaves the
// range returns a near_limit Warning that names the input and a nil error.
func CheckRange(input string, value, stdDev, lo, hi float64) (*Warning, error) {
	if math.IsNaN(value) || value < lo || value >= hi {
		return nil, &InvalidInputError{Name: input, Reason: "outside the valid range"}
	}
	if value-2*stdDev < lo || value+2*stdDev >= hi {
		return &Warning{Kind: NearLimit, Input: input}, nil
	}
	return nil, nil
}

// widestSide returns the side with the largest propagated deviation, using
// complete gradients. A side with a slope that is not finite for an input with
// u > 0 is skipped. It returns -1 when no side is usable.
func widestSide(sides [][]float64, u []float64, r [][]float64) (side int, sd float64, gotErr error) {
	best, bestU := -1, -1.0
	for i, g := range sides {
		if len(g) != len(u) {
			return -1, 0, &UncertainError{Kind: ErrUnavailable, Reason: "gradient and std_dev lengths differ"}
		}
		finite := true
		used := make([]float64, len(g))
		for k, v := range g {
			if u[k] == 0 {
				continue
			}
			if math.IsNaN(v) || math.IsInf(v, 0) {
				finite = false
			}
			used[k] = v
		}
		if !finite {
			continue
		}
		if s := StdDevOf(used, u, r); s > bestU {
			best, bestU = i, s
		}
	}
	return best, bestU, nil
}

// SeamStepLimit is the largest runtime output step, as a fraction of the
// largest propagated standard deviation, that seam handling accepts.
const SeamStepLimit = 0.01

// ResolveSeam handles an output near a seam. sides holds the complete gradient
// of every side combination; step is the runtime output step s across the
// seam. The largest propagated deviation u over the sides decides. When
// s <= 0.01 u the result warns near_limit for input, reports u+s and scales
// the winning gradient by (u+s)/u, so the gradient and the standard deviation
// agree. When u is exactly 0 the gradient stays and the deviation is s. When
// s is larger the output is unavailable with NaN and Err. The step must be
// finite and not negative.
func ResolveSeam[T Float](value T, input string, sides [][]float64, u []float64, r [][]float64, step float64) (Field[T], error) {
	if err := CheckStdDevs(nil, u); err != nil {
		return Field[T]{}, err
	}
	if r != nil {
		if err := CheckCorrelation(r, len(u)); err != nil {
			return Field[T]{}, err
		}
	}
	best, bestU, err := widestSide(sides, u, r)
	if err != nil {
		return Field[T]{}, err
	}
	if best < 0 || math.IsNaN(step) || math.IsInf(step, 0) || step < 0 {
		return unavailable(value, "no finite slope near the seam"), nil
	}
	if step > SeamStepLimit*bestU {
		return unavailable(value, "output step across the seam is larger than 0.01 of the standard deviation"), nil
	}
	scale := 1.0
	if bestU > 0 {
		scale = (bestU + step) / bestU
	}
	grad := make([]T, len(u))
	for k, v := range sides[best] {
		if u[k] == 0 && (math.IsNaN(v) || math.IsInf(v, 0)) {
			grad[k] = T(v)
		} else {
			grad[k] = T(v * scale)
		}
	}
	sd := T(bestU + step)
	if !isFinite(sd) {
		return unavailable(value, "standard deviation is not finite"), nil
	}
	return Field[T]{
		Uncertain: Uncertain[T]{Value: value, StdDev: sd, Warning: &Warning{Kind: NearLimit, Input: input}},
		Gradient:  grad,
	}, nil
}

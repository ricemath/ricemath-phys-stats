package physstats

// DiscoveryPValue returns [p,Z], where p=P(N>=n;b) and Z=Phi^-1(1-p).
// The probability is dimensionless; Z is in Gaussian standard deviations.
// InvalidInputError checks n in [1,1e6], then finite background b in (0,1e7]
// events. NoValueError reports p below the smallest normal value or p>=1.
func DiscoveryPValue[T Float](n uint32, b T) ([2]T, error) {
	if n < 1 {
		return [2]T{}, &InvalidInputError{Name: "n", Reason: "must be at least 1"}
	}
	if err := checkCount("n", n); err != nil {
		return [2]T{}, err
	}
	if err := checkPositive("b", b); err != nil {
		return [2]T{}, err
	}
	if err := checkMean("b", b); err != nil {
		return [2]T{}, err
	}
	p := countingSf(n, b)
	if p < normalMin[T]() || p >= 1 {
		return [2]T{}, &NoValueError{Reason: "the p-value is below the smallest normal value or not below 1"}
	}
	z, err := ZFromP(p)
	if err != nil {
		return [2]T{}, err
	}
	return [2]T{p, z}, nil
}

// LrDiscoveryZ returns sign(n-b)*sqrt(2*(n*ln(n/b)-n+b)), in Gaussian
// standard deviations; n=0 gives -sqrt(2*b). The stable series preserves small excesses.
// InvalidInputError checks n<=1e6, then finite background b in (0,1e7] events.
// NoValueError reports a nonfinite excess ratio or significance.
func LrDiscoveryZ[T Float](n uint32, b T) (T, error) {
	if err := checkCount("n", n); err != nil {
		return 0, err
	}
	if err := checkPositive("b", b); err != nil {
		return 0, err
	}
	if err := checkMean("b", b); err != nil {
		return 0, err
	}
	if n == 0 {
		return -sqrt(2 * b), nil
	}
	x := (T(n) - b) / b
	if !isFinite(x) {
		return 0, &NoValueError{Reason: "the excess ratio is not finite"}
	}
	z := sqrt(2 * (b * countingH(x)))
	if !isFinite(z) {
		return 0, &NoValueError{Reason: "the likelihood-ratio significance is not finite"}
	}
	if x < 0 {
		return -z, nil
	}
	return z, nil
}

// DiscoveryCount returns the smallest event count n>=1 with P(N>=n;b)<=Q(z).
// InvalidInputError checks finite background b>0, b<=1e7 events, then finite
// significance z>0 in Gaussian standard deviations, in that order.
// NoValueError reports a doubling probe above the count bound 1e6.
func DiscoveryCount[T Float](b, z T) (uint32, error) {
	if err := checkPositive("b", b); err != nil {
		return 0, err
	}
	if err := checkMean("b", b); err != nil {
		return 0, err
	}
	if err := checkPositive("z", z); err != nil {
		return 0, err
	}
	p0 := normalSf(z)
	lo, hi := uint32(0), uint32(1)
	for countingSf(hi, b) > p0 {
		lo = hi
		hi *= 2
		if hi > 1_000_000 {
			return 0, &NoValueError{Reason: "the discovery count passes 1e6"}
		}
	}
	for hi-lo > 1 {
		mid := lo + (hi-lo)/2
		if countingSf(mid, b) <= p0 {
			hi = mid
		} else {
			lo = mid
		}
	}
	return hi, nil
}

func countingSf[T Float](n uint32, b T) T {
	if n == 0 {
		return 1
	}
	if b <= 0 {
		return 0
	}
	if T(n) > b {
		return poissonUpper(n, b)
	}
	return 1 - poissonLower(n-1, b)
}

// countingG is ln(1+x)-x, evaluated as a series near zero.
func countingG[T Float](x T) T {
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

func countingH[T Float](x T) T {
	if x <= -1 {
		return 1
	}
	if abs(x) <= 0.5 {
		return T(x*x) + T((1+x)*countingG(x))
	}
	return T((1+x)*ln1p(x)) - x
}

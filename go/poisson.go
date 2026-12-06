package physstats

import "math"

// PoissonPmf returns P(N=n) = exp(-mu)*mu^n/n!, a dimensionless probability.
// The count n and mean mu are in events. InvalidInputError checks n<=1e6,
// then finite mu in [0,1e7], naming the first invalid input.
func PoissonPmf[T Float](n uint32, mu T) (T, error) {
	if err := checkCount("n", n); err != nil {
		return 0, err
	}
	if err := checkMean("mu", mu); err != nil {
		return 0, err
	}
	return poissonPmf(n, mu), nil
}

// PoissonCdf returns P(N<=n) = sum(k=0..n) exp(-mu)*mu^k/k!,
// a dimensionless probability. The count n and mean mu are in events.
// InvalidInputError checks n<=1e6, then finite mu in [0,1e7],
// naming the first invalid input.
func PoissonCdf[T Float](n uint32, mu T) (T, error) {
	if err := checkCount("n", n); err != nil {
		return 0, err
	}
	if err := checkMean("mu", mu); err != nil {
		return 0, err
	}
	if mu <= 0 {
		return 1, nil
	}
	if T(n) < mu {
		return poissonLower(n, mu), nil
	}
	return 1 - poissonUpper(n+1, mu), nil
}

// PoissonSf returns P(N>=n) = sum(k=n..infinity) exp(-mu)*mu^k/k!,
// a dimensionless probability including n. The count n and mean mu are in events.
// InvalidInputError checks n<=1e6, then finite mu in [0,1e7],
// naming the first invalid input.
func PoissonSf[T Float](n uint32, mu T) (T, error) {
	if err := checkCount("n", n); err != nil {
		return 0, err
	}
	if err := checkMean("mu", mu); err != nil {
		return 0, err
	}
	if n == 0 {
		return 1, nil
	}
	if mu <= 0 {
		return 0, nil
	}
	if T(n) > mu {
		return poissonUpper(n, mu), nil
	}
	return 1 - poissonLower(n-1, mu), nil
}

// poissonPmf uses the saddle-point form to avoid cancellation at large n.
func poissonPmf[T Float](n uint32, mu T) T {
	if mu <= 0 {
		if n == 0 {
			return 1
		}
		return 0
	}
	if n == 0 {
		return exp(-mu)
	}
	x := T(n)
	return exp(-(poissonStirlerr[T](n) + poissonBd0(x, mu))) / sqrt(T(2*math.Pi)*x)
}

// poissonStirlerr is ln(n!)-(n+1/2)*ln(n)+n-ln(sqrt(2*pi)).
func poissonStirlerr[T Float](n uint32) T {
	x := T(n)
	if n <= 15 {
		ls := T(0.5) * ln(T(2*math.Pi))
		return ((lnGamma(x+1) - T((x+0.5)*ln(x))) + x) - ls
	}
	s0, s1 := T(1)/T(12), T(1)/T(360)
	s2, s3, s4 := T(1)/T(1260), T(1)/T(1680), T(1)/T(1188)
	x2 := x * x
	return (s0 - (s1-(s2-(s3-s4/x2)/x2)/x2)/x2) / x
}

// poissonBd0 evaluates x*ln(x/mu)+mu-x without cancellation near x=mu.
func poissonBd0[T Float](x, mu T) T {
	d, sum := x-mu, x+mu
	if abs(d) < sum/10 {
		v := d / sum
		s := d * v
		ej := (2 * x) * v
		v2 := v * v
		for j := uint16(1); j <= 1000; j++ {
			ej *= v2
			t := ej / T(2*j+1)
			s += t
			if abs(t) <= abs(s)*epsilon[T]() {
				break
			}
		}
		return s
	}
	return (T(x*ln(x/mu)) + mu) - x
}

// poissonLower sums downward from the largest term, for n<mu.
func poissonLower[T Float](n uint32, mu T) T {
	t := poissonPmf(n, mu)
	s := t
	for k := n; k > 0; k-- {
		t = (t * T(k)) / mu
		s += t
		if t <= s*epsilon[T]() {
			break
		}
	}
	return s
}

// poissonUpper sums upward from the largest term, for m>mu.
func poissonUpper[T Float](m uint32, mu T) T {
	t := poissonPmf(m, mu)
	s := t
	for k := m; k < math.MaxUint32; {
		k++
		t = (t * mu) / T(k)
		s += t
		if t <= s*epsilon[T]() {
			break
		}
	}
	return s
}

package physstats

// UpperLimit solves P(N<=n;mu)=1-cl for the Poisson mean mu, in expected events.
// InvalidInputError checks n<=1e6, then finite cl in (0,1), naming the first failure.
// NoValueError reports a NaN root probe or failure to find a finite upper bracket.
func UpperLimit[T Float](n uint32, cl T) (T, error) {
	if err := firstError(checkCount("n", n), checkLevel("cl", cl)); err != nil {
		return 0, err
	}
	return limitUpperAt(n, 1-cl)
}

// LowerLimit solves P(N>=n;mu)=1-cl for the Poisson mean mu, in expected events;
// n=0 returns zero. InvalidInputError checks n<=1e6, then finite cl in (0,1).
// NoValueError reports a NaN root probe or failure to find a finite upper bracket.
func LowerLimit[T Float](n uint32, cl T) (T, error) {
	if err := firstError(checkCount("n", n), checkLevel("cl", cl)); err != nil {
		return 0, err
	}
	return limitLowerAt(n, 1-cl)
}

// CentralInterval returns Poisson mean bounds in expected events, with tail
// probability (1-cl)/2 on each side (the Garwood interval).
// InvalidInputError checks n<=1e6, then finite cl in (0,1), naming the first failure.
// NoValueError reports a NaN root probe or failure to find a finite upper bracket.
func CentralInterval[T Float](n uint32, cl T) ([2]T, error) {
	if err := firstError(checkCount("n", n), checkLevel("cl", cl)); err != nil {
		return [2]T{}, err
	}
	alpha := (1 - cl) * 0.5
	lo, err := limitLowerAt(n, alpha)
	if err != nil {
		return [2]T{}, err
	}
	up, err := limitUpperAt(n, alpha)
	if err != nil {
		return [2]T{}, err
	}
	return [2]T{lo, up}, nil
}

func limitUpperAt[T Float](n uint32, alpha T) (T, error) {
	return rootDecreasing(func(mu T) (T, error) { return clsCdf(n, mu) - alpha, nil }, T(0), T(n)+1)
}

func limitLowerAt[T Float](n uint32, alpha T) (T, error) {
	if n == 0 {
		return 0, nil
	}
	return rootDecreasing(func(mu T) (T, error) { return alpha - limitSf(n, mu), nil }, T(0), T(n))
}

// Root probes use the internal tails: their means need not obey public input bounds.
func limitSf[T Float](n uint32, mu T) T {
	if n == 0 {
		return 1
	}
	if mu <= 0 {
		return 0
	}
	if T(n) > mu {
		return poissonUpper(n, mu)
	}
	return 1 - poissonLower(n-1, mu)
}

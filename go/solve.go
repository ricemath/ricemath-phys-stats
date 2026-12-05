package physstats

// rootDecreasing doubles the upper probe, then bisects to adjacent endpoints.
// It returns the smallest nonpositive probe, propagating callback errors.
func rootDecreasing[T Float](f func(T) (T, error), lo, start T) (T, error) {
	value := func(x T) (T, error) {
		v, err := f(x)
		if err != nil {
			return 0, err
		}
		if isNaN(v) {
			return 0, &NoValueError{Reason: "the function of the root search is NaN"}
		}
		return v, nil
	}
	flo, err := value(lo)
	if err != nil {
		return 0, err
	}
	if flo <= 0 {
		return lo, nil
	}
	hi := start
	for {
		v, err := value(hi)
		if err != nil {
			return 0, err
		}
		if v <= 0 {
			break
		}
		lo = hi
		hi *= 2
		if !isFinite(hi) {
			return 0, &NoValueError{Reason: "the root search found no upper end"}
		}
	}
	for range 4096 {
		mid := lo + T((hi-lo)*0.5)
		if mid <= lo || mid >= hi {
			break
		}
		v, err := value(mid)
		if err != nil {
			return 0, err
		}
		if v > 0 {
			lo = mid
		} else {
			hi = mid
		}
	}
	return hi, nil
}

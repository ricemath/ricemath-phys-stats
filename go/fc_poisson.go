package physstats

import "math"

// FcAcceptance returns inclusive observed-count endpoints ranked by
// R(n)=P(n;mu+b)/P(n;max(n,b)), adding higher-ranked neighbors until probability>=cl.
// Means mu and b are expected events; cl is dimensionless. Ties take the lower count.
// InvalidInputError checks finite mu and b in [0,1e7], their sum (named mu) in
// [0,1e7], then finite cl in (0,1), in that order.
func FcAcceptance[T Float](mu, b, cl T) ([2]uint32, error) {
	if err := firstError(checkMean("mu", mu), checkMean("b", b), checkMean("mu", mu+b), checkLevel("cl", cl)); err != nil {
		return [2]uint32{}, err
	}
	return fcAccept(mu, b, cl), nil
}

// FcInterval returns the first and last mu=k*step whose acceptance holds n,
// in expected signal events, scanning through muMax with known background b.
// InvalidInputError checks n<=1e6, finite b in [0,1e7], finite cl in (0,1),
// finite step>0, finite mu_max>=0, then mu_max/step<=1e6 (named step).
// Each grid point and its sum with b must be in [0,1e7] (named mu).
// NoValueError means no accepted point or an upper end not below muMax.
func FcInterval[T Float](n uint32, b, cl, step, muMax T) ([2]T, error) {
	if err := firstError(checkCount("n", n), checkMean("b", b), checkLevel("cl", cl), checkPositive("step", step), checkNonneg("mu_max", muMax)); err != nil {
		return [2]T{}, err
	}
	if muMax/step > T(1_000_000) {
		return [2]T{}, &InvalidInputError{Name: "step", Reason: "mu_max / step must be at most 1e6"}
	}
	var last, lo, hi uint32
	found, sawGrid := false, false
	for k := uint32(0); ; k++ {
		mu := T(k) * step
		if mu > muMax {
			break
		}
		last, sawGrid = k, true
		v, err := FcAcceptance(mu, b, cl)
		if err != nil {
			return [2]T{}, err
		}
		if v[0] <= n && n <= v[1] {
			if !found {
				lo, found = k, true
			}
			hi = k
		}
		if k == math.MaxUint32 {
			break
		}
	}
	if !sawGrid || !found || hi == last {
		return [2]T{}, &NoValueError{Reason: "the upper end is not below mu_max"}
	}
	return [2]T{T(lo) * step, T(hi) * step}, nil
}

// fcCountFloor finds the largest integer <=mean by integer bisection.
func fcCountFloor[T Float](mean T) uint32 {
	lo, hi := uint32(0), uint32(10_000_000)
	for hi-lo > 1 {
		mid := lo + (hi-lo)/2
		if T(mid) <= mean {
			lo = mid
		} else {
			hi = mid
		}
	}
	if T(hi) <= mean {
		return hi
	}
	return lo
}

func fcRank[T Float](n uint32, mean, b T) T {
	return poissonPmf(n, mean) / poissonPmf(n, fmax(T(n), b))
}

func fcAccept[T Float](mu, b, cl T) [2]uint32 {
	mean := mu + b
	if mean <= 0 {
		return [2]uint32{}
	}
	k := fcCountFloor(mean)
	start := k + 1
	if fcRank(k, mean, b) >= fcRank(start, mean, b) {
		start = k
	}
	left, right := start, start
	sum := poissonPmf(start, mean)
	for sum < cl {
		if right == math.MaxUint32 {
			break
		}
		next := right + 1
		if left > 0 && fcRank(left-1, mean, b) >= fcRank(next, mean, b) {
			left--
			sum += poissonPmf(left, mean)
		} else {
			right = next
			sum += poissonPmf(right, mean)
		}
	}
	return [2]uint32{left, right}
}

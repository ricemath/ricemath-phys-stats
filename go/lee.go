package physstats

// GrossVitellsPGlobal returns Q(sqrt(q)) + nRef*exp(-(q-qRef)/2), the
// dimensionless one-parameter Gross-Vitells up-crossing bound, without clipping to one.
// InvalidInputError checks finite, nonnegative q, n_ref, q_ref in that order;
// NoValueError reports a nonfinite bound. nRef counts expected up-crossings.
func GrossVitellsPGlobal[T Float](q, nRef, qRef T) (T, error) {
	global, _, err := leeGlobalAndLocal(q, nRef, qRef)
	return global, err
}

// TrialsFactor returns p_global/Q(sqrt(q)), a dimensionless ratio using
// GrossVitellsPGlobal. InvalidInputError checks finite, nonnegative q, n_ref,
// q_ref in order. NoValueError reports a nonfinite bound or ratio, or a local
// p-value below the smallest positive normal value of T.
func TrialsFactor[T Float](q, nRef, qRef T) (T, error) {
	global, local, err := leeGlobalAndLocal(q, nRef, qRef)
	if err != nil {
		return 0, err
	}
	if local < normalMin[T]() {
		return 0, &NoValueError{Reason: "local p-value underflows"}
	}
	return finiteOr(global/local, "trials factor is not finite")
}

func leeGlobalAndLocal[T Float](q, nRef, qRef T) (global, local T, err error) {
	if inputErr := checkNonneg("q", q); inputErr != nil {
		return 0, 0, inputErr
	}
	if inputErr := checkNonneg("n_ref", nRef); inputErr != nil {
		return 0, 0, inputErr
	}
	if inputErr := checkNonneg("q_ref", qRef); inputErr != nil {
		return 0, 0, inputErr
	}
	local = normalSf(sqrt(q))
	e := (q - qRef) * 0.5
	global, err = finiteOr(T(local)+T(nRef*exp(-e)), "global p-value is not finite")
	return global, local, err
}

// SidakPGlobal returns 1-(1-pLocal)^trials for independent trials, computed as
// -expm1(trials*ln1p(-pLocal)). Inputs and output are dimensionless.
// InvalidInputError checks finite p_local in [0,1], then finite trials >= 1.
func SidakPGlobal[T Float](pLocal, trials T) (T, error) {
	if !isFinite(pLocal) || pLocal < 0 || pLocal > 1 {
		return 0, &InvalidInputError{Name: "p_local", Reason: "must be finite and in [0, 1]"}
	}
	if !isFinite(trials) || trials < 1 {
		return 0, &InvalidInputError{Name: "trials", Reason: "must be finite and at least 1"}
	}
	return -expM1(trials * ln1p(-pLocal)), nil
}

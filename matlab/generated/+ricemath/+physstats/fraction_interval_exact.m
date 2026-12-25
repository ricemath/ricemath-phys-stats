function [result, err] = fraction_interval_exact(k, n, cl)
% Exact (Clopper-Pearson) interval of a fraction; out points to two values.
% Usage: result = ricemath.physstats.fraction_interval_exact(k, n, cl)
% Inputs: real numeric arrays; singleton dimensions broadcast.
% k: dimensionless (Gaussian standard deviations for z and n_sigma).
% n: events.
% cl: dimensionless (Gaussian standard deviations for z and n_sigma).
% Outputs: C output order; named fields for multiple values.
% A single input selects float32; count outputs remain uint32.
% Errors: one output throws; [result, err] returns C error details.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_physstats_call('fraction_interval_exact', k, n, cl);
    else
        result = ricemath_physstats_call('fraction_interval_exact', k, n, cl);
    end
end

function [result, err] = upper_limit(n, cl)
% Classical Poisson upper limit.
% Usage: result = ricemath.physstats.upper_limit(n, cl)
% Inputs: real numeric arrays; singleton dimensions broadcast.
% n: events.
% cl: dimensionless (Gaussian standard deviations for z and n_sigma).
% Outputs: C output order; named fields for multiple values.
% A single input selects float32; count outputs remain uint32.
% Errors: one output throws; [result, err] returns C error details.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_physstats_call('upper_limit', n, cl);
    else
        result = ricemath_physstats_call('upper_limit', n, cl);
    end
end

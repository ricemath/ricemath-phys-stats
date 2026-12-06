function [result, err] = poisson_pmf(n, mu)
% Poisson probability mass.
% Usage: result = ricemath.physstats.poisson_pmf(n, mu)
% Inputs: real numeric arrays; singleton dimensions broadcast.
% n: events.
% mu: events.
% Outputs: C output order; named fields for multiple values.
% A single input selects float32; count outputs remain uint32.
% Errors: one output throws; [result, err] returns C error details.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_physstats_call('poisson_pmf', n, mu);
    else
        result = ricemath_physstats_call('poisson_pmf', n, mu);
    end
end

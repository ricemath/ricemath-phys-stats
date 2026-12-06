function [result, err] = central_interval(n, cl)
% Central Poisson interval; out points to two values.
% Usage: result = ricemath.physstats.central_interval(n, cl)
% Inputs: real numeric arrays; singleton dimensions broadcast.
% n: events.
% cl: dimensionless (Gaussian standard deviations for z and n_sigma).
% Outputs: C output order; named fields for multiple values.
% A single input selects float32; count outputs remain uint32.
% Errors: one output throws; [result, err] returns C error details.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_physstats_call('central_interval', n, cl);
    else
        result = ricemath_physstats_call('central_interval', n, cl);
    end
end

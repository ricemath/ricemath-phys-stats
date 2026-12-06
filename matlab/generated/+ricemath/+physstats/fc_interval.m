function [result, err] = fc_interval(n, b, cl, step, mu_max)
% Feldman-Cousins interval; out points to two values.
% Usage: result = ricemath.physstats.fc_interval(n, b, cl, step, mu_max)
% Inputs: real numeric arrays; singleton dimensions broadcast.
% n: events.
% b: events.
% cl: dimensionless (Gaussian standard deviations for z and n_sigma).
% step: events.
% mu_max: events.
% Outputs: C output order; named fields for multiple values.
% A single input selects float32; count outputs remain uint32.
% Errors: one output throws; [result, err] returns C error details.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_physstats_call('fc_interval', n, b, cl, step, mu_max);
    else
        result = ricemath_physstats_call('fc_interval', n, b, cl, step, mu_max);
    end
end

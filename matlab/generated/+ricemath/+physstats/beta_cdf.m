function [result, err] = beta_cdf(x, a, b)
% Regularized incomplete beta function.
% Usage: result = ricemath.physstats.beta_cdf(x, a, b)
% Inputs: real numeric arrays; singleton dimensions broadcast.
% x: dimensionless (Gaussian standard deviations for z and n_sigma).
% a: dimensionless (Gaussian standard deviations for z and n_sigma).
% b: events.
% Outputs: C output order; named fields for multiple values.
% A single input selects float32; count outputs remain uint32.
% Errors: one output throws; [result, err] returns C error details.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_physstats_call('beta_cdf', x, a, b);
    else
        result = ricemath_physstats_call('beta_cdf', x, a, b);
    end
end

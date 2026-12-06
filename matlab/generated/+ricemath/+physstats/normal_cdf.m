function [result, err] = normal_cdf(z)
% Standard normal distribution function.
% Usage: result = ricemath.physstats.normal_cdf(z)
% Inputs: real numeric arrays; singleton dimensions broadcast.
% z: dimensionless (Gaussian standard deviations for z and n_sigma).
% Outputs: C output order; named fields for multiple values.
% A single input selects float32; count outputs remain uint32.
% Errors: one output throws; [result, err] returns C error details.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_physstats_call('normal_cdf', z);
    else
        result = ricemath_physstats_call('normal_cdf', z);
    end
end

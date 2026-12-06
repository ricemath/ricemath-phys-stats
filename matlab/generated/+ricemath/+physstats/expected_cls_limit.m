function [result, err] = expected_cls_limit(sigma, cl, n_sigma)
% Expected asymptotic CLs upper limit.
% Usage: result = ricemath.physstats.expected_cls_limit(sigma, cl, n_sigma)
% Inputs: real numeric arrays; singleton dimensions broadcast.
% sigma: events.
% cl: dimensionless (Gaussian standard deviations for z and n_sigma).
% n_sigma: dimensionless (Gaussian standard deviations for z and n_sigma).
% Outputs: C output order; named fields for multiple values.
% A single input selects float32; count outputs remain uint32.
% Errors: one output throws; [result, err] returns C error details.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_physstats_call('expected_cls_limit', sigma, cl, n_sigma);
    else
        result = ricemath_physstats_call('expected_cls_limit', sigma, cl, n_sigma);
    end
end

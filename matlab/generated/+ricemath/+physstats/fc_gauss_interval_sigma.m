function [result, err] = fc_gauss_interval_sigma(x, sigma, cl)
% Gaussian Feldman-Cousins interval with a standard deviation; out points to two values.
% Usage: result = ricemath.physstats.fc_gauss_interval_sigma(x, sigma, cl)
% Inputs: real numeric arrays; singleton dimensions broadcast.
% x: dimensionless (Gaussian standard deviations for z and n_sigma).
% sigma: events.
% cl: dimensionless (Gaussian standard deviations for z and n_sigma).
% Outputs: C output order; named fields for multiple values.
% A single input selects float32; count outputs remain uint32.
% Errors: one output throws; [result, err] returns C error details.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_physstats_call('fc_gauss_interval_sigma', x, sigma, cl);
    else
        result = ricemath_physstats_call('fc_gauss_interval_sigma', x, sigma, cl);
    end
end

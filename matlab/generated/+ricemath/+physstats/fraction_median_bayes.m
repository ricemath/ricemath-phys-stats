function [result, err] = fraction_median_bayes(k, n, prior_a, prior_b)
% Median of the Bayesian posterior of a fraction.
% Usage: result = ricemath.physstats.fraction_median_bayes(k, n, prior_a, prior_b)
% Inputs: real numeric arrays; singleton dimensions broadcast.
% k: dimensionless (Gaussian standard deviations for z and n_sigma).
% n: events.
% prior_a: dimensionless (Gaussian standard deviations for z and n_sigma).
% prior_b: dimensionless (Gaussian standard deviations for z and n_sigma).
% Outputs: C output order; named fields for multiple values.
% A single input selects float32; count outputs remain uint32.
% Errors: one output throws; [result, err] returns C error details.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_physstats_call('fraction_median_bayes', k, n, prior_a, prior_b);
    else
        result = ricemath_physstats_call('fraction_median_bayes', k, n, prior_a, prior_b);
    end
end

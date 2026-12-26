function [result, err] = count_ratio_interval(a, b, exposure_a, exposure_b, cl, method, prior_a, prior_b)
<<<<<<< HEAD
% Limits of the ratio of two counts; upper is NaN when absent (kind absent_limit).
=======
% Limits of the ratio of two counts; out is [low, high]. high is NaN and the status is `RM_PHYSSTATS_ABSENT_LIMIT` when the upper limit does not exist. method: 0 exact, 1 wilson, 2 bayes (priors).
>>>>>>> 11121cf23757e06efe5b768877cd1626f4ab5ad2
% Usage: result = ricemath.physstats.count_ratio_interval(a, b, exposure_a, exposure_b, cl, method, prior_a, prior_b)
% Inputs: real numeric arrays; singleton dimensions broadcast.
% a: dimensionless (Gaussian standard deviations for z and n_sigma).
% b: events.
% exposure_a: dimensionless (Gaussian standard deviations for z and n_sigma).
% exposure_b: dimensionless (Gaussian standard deviations for z and n_sigma).
% cl: dimensionless (Gaussian standard deviations for z and n_sigma).
% method: dimensionless (Gaussian standard deviations for z and n_sigma).
% prior_a: dimensionless (Gaussian standard deviations for z and n_sigma).
% prior_b: dimensionless (Gaussian standard deviations for z and n_sigma).
% Outputs: C output order; named fields for multiple values.
% A single input selects float32; count outputs remain uint32.
% Errors: one output throws; [result, err] returns C error details.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_physstats_call('count_ratio_interval', a, b, exposure_a, exposure_b, cl, method, prior_a, prior_b);
    else
        result = ricemath_physstats_call('count_ratio_interval', a, b, exposure_a, exposure_b, cl, method, prior_a, prior_b);
    end
end

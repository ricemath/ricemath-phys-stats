function [result, err] = hardness_ratio_interval(hard, soft, exposure_hard, exposure_soft, cl, method, prior_a, prior_b)
<<<<<<< HEAD
% Limits of the hardness ratio (hard - soft) / (hard + soft).
=======
% Limits of the hardness ratio; out is [low, high] inside [-1, 1]; the upper limit is 1 when the rate ratio has none, so no limit is absent. method: 0 exact, 1 wilson, 2 bayes (priors).
>>>>>>> 11121cf23757e06efe5b768877cd1626f4ab5ad2
% Usage: result = ricemath.physstats.hardness_ratio_interval(hard, soft, exposure_hard, exposure_soft, cl, method, prior_a, prior_b)
% Inputs: real numeric arrays; singleton dimensions broadcast.
% hard: dimensionless (Gaussian standard deviations for z and n_sigma).
% soft: dimensionless (Gaussian standard deviations for z and n_sigma).
% exposure_hard: dimensionless (Gaussian standard deviations for z and n_sigma).
% exposure_soft: dimensionless (Gaussian standard deviations for z and n_sigma).
% cl: dimensionless (Gaussian standard deviations for z and n_sigma).
% method: dimensionless (Gaussian standard deviations for z and n_sigma).
% prior_a: dimensionless (Gaussian standard deviations for z and n_sigma).
% prior_b: dimensionless (Gaussian standard deviations for z and n_sigma).
% Outputs: C output order; named fields for multiple values.
% A single input selects float32; count outputs remain uint32.
% Errors: one output throws; [result, err] returns C error details.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_physstats_call('hardness_ratio_interval', hard, soft, exposure_hard, exposure_soft, cl, method, prior_a, prior_b);
    else
        result = ricemath_physstats_call('hardness_ratio_interval', hard, soft, exposure_hard, exposure_soft, cl, method, prior_a, prior_b);
    end
end

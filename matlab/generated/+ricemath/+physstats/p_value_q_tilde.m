function [result, err] = p_value_q_tilde(q, mu_over_sigma)
% Boundary-adjusted p-value and significance; out points to [p, z].
% Usage: result = ricemath.physstats.p_value_q_tilde(q, mu_over_sigma)
% Inputs: real numeric arrays; singleton dimensions broadcast.
% q: dimensionless (Gaussian standard deviations for z and n_sigma).
% mu_over_sigma: dimensionless (Gaussian standard deviations for z and n_sigma).
% Outputs: C output order; named fields for multiple values.
% A single input selects float32; count outputs remain uint32.
% Errors: one output throws; [result, err] returns C error details.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_physstats_call('p_value_q_tilde', q, mu_over_sigma);
    else
        result = ricemath_physstats_call('p_value_q_tilde', q, mu_over_sigma);
    end
end

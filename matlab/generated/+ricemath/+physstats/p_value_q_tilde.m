function result = p_value_q_tilde(q, mu_over_sigma)
% Boundary-adjusted p-value and significance; out points to [p, z].
% Usage: result = ricemath.physstats.p_value_q_tilde(q, mu_over_sigma)
% Inputs: real numeric arrays; singleton dimensions broadcast.
% q: dimensionless (Gaussian standard deviations for z and n_sigma).
% mu_over_sigma: dimensionless (Gaussian standard deviations for z and n_sigma).
% Outputs: C output order; named fields for multiple values.
% A single input selects float32; count outputs remain uint32.
% Errors: ricemath:physstats:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_physstats_call('p_value_q_tilde', q, mu_over_sigma);
end

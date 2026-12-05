function result = gross_vitells_p_global(q, n_ref, q_ref)
% Gross-Vitells global p-value bound.
% Usage: result = ricemath.physstats.gross_vitells_p_global(q, n_ref, q_ref)
% Inputs: real numeric arrays; singleton dimensions broadcast.
% q: dimensionless (Gaussian standard deviations for z and n_sigma).
% n_ref: dimensionless (Gaussian standard deviations for z and n_sigma).
% q_ref: dimensionless (Gaussian standard deviations for z and n_sigma).
% Outputs: C output order; named fields for multiple values.
% A single input selects float32; count outputs remain uint32.
% Errors: ricemath:physstats:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_physstats_call('gross_vitells_p_global', q, n_ref, q_ref);
end

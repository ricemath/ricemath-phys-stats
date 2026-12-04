function result = cls_from_q(q, q_asimov)
% Asymptotic CLs ratio.
% Usage: result = ricemath.physstats.cls_from_q(q, q_asimov)
% Inputs: real numeric arrays; singleton dimensions broadcast.
% q: dimensionless (Gaussian standard deviations for z and n_sigma).
% q_asimov: dimensionless (Gaussian standard deviations for z and n_sigma).
% Outputs: C output order; named fields for multiple values.
% A single input selects float32; count outputs remain uint32.
% Errors: ricemath:physstats:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_physstats_call('cls_from_q', q, q_asimov);
end

function result = sidak_p_global(p_local, trials)
% Sidak global p-value.
% Usage: result = ricemath.physstats.sidak_p_global(p_local, trials)
% Inputs: real numeric arrays; singleton dimensions broadcast.
% Counts and means: events; z and sigma: Gaussian standard deviations.
% Probabilities, ratios and confidence levels are dimensionless.
% Outputs: C output order; named fields for multiple values.
% A single input selects float32; count outputs remain uint32.
% Errors: ricemath:physstats:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_physstats_call('sidak_p_global', p_local, trials);
end

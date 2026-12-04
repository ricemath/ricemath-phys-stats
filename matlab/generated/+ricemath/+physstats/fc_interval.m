function result = fc_interval(n, b, cl, step, mu_max)
% Feldman-Cousins interval; out points to two values.
% Usage: result = ricemath.physstats.fc_interval(n, b, cl, step, mu_max)
% Inputs: real numeric arrays; singleton dimensions broadcast.
% Counts and means: events; z and sigma: Gaussian standard deviations.
% Probabilities, ratios and confidence levels are dimensionless.
% Outputs: C output order; named fields for multiple values.
% A single input selects float32; count outputs remain uint32.
% Errors: ricemath:physstats:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_physstats_call('fc_interval', n, b, cl, step, mu_max);
end

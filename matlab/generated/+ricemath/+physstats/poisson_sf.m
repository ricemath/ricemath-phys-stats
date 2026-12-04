function result = poisson_sf(n, mu)
% Poisson upper tail above n.
% Usage: result = ricemath.physstats.poisson_sf(n, mu)
% Inputs: real numeric arrays; singleton dimensions broadcast.
% Counts and means: events; z and sigma: Gaussian standard deviations.
% Probabilities, ratios and confidence levels are dimensionless.
% Outputs: C output order; named fields for multiple values.
% A single input selects float32; count outputs remain uint32.
% Errors: ricemath:physstats:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_physstats_call('poisson_sf', n, mu);
end

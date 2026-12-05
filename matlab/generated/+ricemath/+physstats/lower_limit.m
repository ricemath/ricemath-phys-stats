function result = lower_limit(n, cl)
% Classical Poisson lower limit.
% Usage: result = ricemath.physstats.lower_limit(n, cl)
% Inputs: real numeric arrays; singleton dimensions broadcast.
% n: events.
% cl: dimensionless (Gaussian standard deviations for z and n_sigma).
% Outputs: C output order; named fields for multiple values.
% A single input selects float32; count outputs remain uint32.
% Errors: ricemath:physstats:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_physstats_call('lower_limit', n, cl);
end

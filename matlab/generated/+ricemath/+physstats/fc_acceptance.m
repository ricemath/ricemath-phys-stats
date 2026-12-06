function result = fc_acceptance(mu, b, cl)
% Feldman-Cousins acceptance region; out points to two counts.
% Usage: result = ricemath.physstats.fc_acceptance(mu, b, cl)
% Inputs: real numeric arrays; singleton dimensions broadcast.
% mu: events.
% b: events.
% cl: dimensionless (Gaussian standard deviations for z and n_sigma).
% Outputs: C output order; named fields for multiple values.
% A single input selects float32; count outputs remain uint32.
% Errors: ricemath:physstats:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_physstats_call('fc_acceptance', mu, b, cl);
end

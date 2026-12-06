function [result, err] = fc_acceptance(mu, b, cl)
% Feldman-Cousins acceptance region; out points to two counts.
% Usage: result = ricemath.physstats.fc_acceptance(mu, b, cl)
% Inputs: real numeric arrays; singleton dimensions broadcast.
% mu: events.
% b: events.
% cl: dimensionless (Gaussian standard deviations for z and n_sigma).
% Outputs: C output order; named fields for multiple values.
% A single input selects float32; count outputs remain uint32.
% Errors: one output throws; [result, err] returns C error details.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_physstats_call('fc_acceptance', mu, b, cl);
    else
        result = ricemath_physstats_call('fc_acceptance', mu, b, cl);
    end
end

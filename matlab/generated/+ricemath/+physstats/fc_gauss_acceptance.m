function [result, err] = fc_gauss_acceptance(m, cl)
% Gaussian Feldman-Cousins acceptance range; out points to two values.
% Usage: result = ricemath.physstats.fc_gauss_acceptance(m, cl)
% Inputs: real numeric arrays; singleton dimensions broadcast.
% m: dimensionless (Gaussian standard deviations for z and n_sigma).
% cl: dimensionless (Gaussian standard deviations for z and n_sigma).
% Outputs: C output order; named fields for multiple values.
% A single input selects float32; count outputs remain uint32.
% Errors: one output throws; [result, err] returns C error details.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_physstats_call('fc_gauss_acceptance', m, cl);
    else
        result = ricemath_physstats_call('fc_gauss_acceptance', m, cl);
    end
end

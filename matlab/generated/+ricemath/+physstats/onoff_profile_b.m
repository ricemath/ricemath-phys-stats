function [result, err] = onoff_profile_b(n_on, n_off, tau, s)
% Profiled background of the on/off model.
% Usage: result = ricemath.physstats.onoff_profile_b(n_on, n_off, tau, s)
% Inputs: real numeric arrays; singleton dimensions broadcast.
% n_on: events.
% n_off: events.
% tau: dimensionless (Gaussian standard deviations for z and n_sigma).
% s: events.
% Outputs: C output order; named fields for multiple values.
% A single input selects float32; count outputs remain uint32.
% Errors: one output throws; [result, err] returns C error details.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_physstats_call('onoff_profile_b', n_on, n_off, tau, s);
    else
        result = ricemath_physstats_call('onoff_profile_b', n_on, n_off, tau, s);
    end
end

function [result, err] = li_ma_z(n_on, n_off, alpha)
% Signed Li-Ma on/off significance.
% Usage: result = ricemath.physstats.li_ma_z(n_on, n_off, alpha)
% Inputs: real numeric arrays; singleton dimensions broadcast.
% n_on: events.
% n_off: events.
% alpha: dimensionless (Gaussian standard deviations for z and n_sigma).
% Outputs: C output order; named fields for multiple values.
% A single input selects float32; count outputs remain uint32.
% Errors: one output throws; [result, err] returns C error details.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_physstats_call('li_ma_z', n_on, n_off, alpha);
    else
        result = ricemath_physstats_call('li_ma_z', n_on, n_off, alpha);
    end
end

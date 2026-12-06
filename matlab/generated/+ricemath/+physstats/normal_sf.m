function [result, err] = normal_sf(z)
% Standard normal upper tail.
% Usage: result = ricemath.physstats.normal_sf(z)
% Inputs: real numeric arrays; singleton dimensions broadcast.
% z: dimensionless (Gaussian standard deviations for z and n_sigma).
% Outputs: C output order; named fields for multiple values.
% A single input selects float32; count outputs remain uint32.
% Errors: one output throws; [result, err] returns C error details.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_physstats_call('normal_sf', z);
    else
        result = ricemath_physstats_call('normal_sf', z);
    end
end

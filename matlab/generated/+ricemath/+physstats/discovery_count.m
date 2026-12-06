function [result, err] = discovery_count(b, z)
% Smallest count that reaches the significance; out is a u32.
% Usage: result = ricemath.physstats.discovery_count(b, z)
% Inputs: real numeric arrays; singleton dimensions broadcast.
% b: events.
% z: dimensionless (Gaussian standard deviations for z and n_sigma).
% Outputs: C output order; named fields for multiple values.
% A single input selects float32; count outputs remain uint32.
% Errors: one output throws; [result, err] returns C error details.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_physstats_call('discovery_count', b, z);
    else
        result = ricemath_physstats_call('discovery_count', b, z);
    end
end

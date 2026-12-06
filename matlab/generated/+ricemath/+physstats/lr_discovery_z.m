function [result, err] = lr_discovery_z(n, b)
% Likelihood-ratio discovery significance.
% Usage: result = ricemath.physstats.lr_discovery_z(n, b)
% Inputs: real numeric arrays; singleton dimensions broadcast.
% n: events.
% b: events.
% Outputs: C output order; named fields for multiple values.
% A single input selects float32; count outputs remain uint32.
% Errors: one output throws; [result, err] returns C error details.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_physstats_call('lr_discovery_z', n, b);
    else
        result = ricemath_physstats_call('lr_discovery_z', n, b);
    end
end

function [result, err] = discovery_p_value(n, b)
% Counting discovery p-value and significance; out points to [p, z].
% Usage: result = ricemath.physstats.discovery_p_value(n, b)
% Inputs: real numeric arrays; singleton dimensions broadcast.
% n: events.
% b: events.
% Outputs: C output order; named fields for multiple values.
% A single input selects float32; count outputs remain uint32.
% Errors: one output throws; [result, err] returns C error details.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_physstats_call('discovery_p_value', n, b);
    else
        result = ricemath_physstats_call('discovery_p_value', n, b);
    end
end

function [result, err] = asimov_discovery_z_unc(s, b, sigma_b)
% Median discovery significance with background uncertainty.
% Usage: result = ricemath.physstats.asimov_discovery_z_unc(s, b, sigma_b)
% Inputs: real numeric arrays; singleton dimensions broadcast.
% s: events.
% b: events.
% sigma_b: events.
% Outputs: C output order; named fields for multiple values.
% A single input selects float32; count outputs remain uint32.
% Errors: one output throws; [result, err] returns C error details.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_physstats_call('asimov_discovery_z_unc', s, b, sigma_b);
    else
        result = ricemath_physstats_call('asimov_discovery_z_unc', s, b, sigma_b);
    end
end

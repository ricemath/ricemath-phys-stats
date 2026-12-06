function [result, err] = z_from_p(p)
% One-sided Gaussian significance of a p-value.
% Usage: result = ricemath.physstats.z_from_p(p)
% Inputs: real numeric arrays; singleton dimensions broadcast.
% p: dimensionless (Gaussian standard deviations for z and n_sigma).
% Outputs: C output order; named fields for multiple values.
% A single input selects float32; count outputs remain uint32.
% Errors: one output throws; [result, err] returns C error details.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_physstats_call('z_from_p', p);
    else
        result = ricemath_physstats_call('z_from_p', p);
    end
end

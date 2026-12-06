function [result, err] = sidak_p_global(p_local, trials)
% Sidak global p-value.
% Usage: result = ricemath.physstats.sidak_p_global(p_local, trials)
% Inputs: real numeric arrays; singleton dimensions broadcast.
% p_local: dimensionless (Gaussian standard deviations for z and n_sigma).
% trials: dimensionless (Gaussian standard deviations for z and n_sigma).
% Outputs: C output order; named fields for multiple values.
% A single input selects float32; count outputs remain uint32.
% Errors: one output throws; [result, err] returns C error details.
% Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [result, err] = ricemath_physstats_call('sidak_p_global', p_local, trials);
    else
        result = ricemath_physstats_call('sidak_p_global', p_local, trials);
    end
end

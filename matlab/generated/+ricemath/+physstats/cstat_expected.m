function [result, err] = cstat_expected(model)
% Mean and variance of the C-stat when the counts follow the model.
% Usage: result = ricemath.physstats.cstat_expected(model)
% Inputs: vectors of equal length, except a scalar input.
% model: real numbers; vectors have the length of the first vector input.
% Outputs: one value, or a 1x2 array for cstat_expected [mean variance].
% Errors: vector calls throw an error that names the bad input; err is [].
% Copyright (c) 2026 Kevin J. Rice
    err = [];
    result = ricemath_physstats_mex('cstat_expected', false, model(:));
end

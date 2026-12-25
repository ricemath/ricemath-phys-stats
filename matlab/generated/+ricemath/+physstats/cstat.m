function [result, err] = cstat(counts, model)
% C-stat (Poisson deviance) of counts against a model, one value.
% Usage: result = ricemath.physstats.cstat(counts, model)
% Inputs: vectors of equal length, except a scalar input.
% counts: whole numbers from 0 to 4294967295 (counts); vectors have one length.
% model: real numbers; vectors have the length of the first vector input.
% Outputs: one value, or a 1x2 array for cstat_expected [mean variance].
% Errors: vector calls throw an error that names the bad input; err is [].
% Copyright (c) 2026 Kevin J. Rice
    err = [];
    result = ricemath_physstats_mex('cstat', false, counts(:), model(:));
end

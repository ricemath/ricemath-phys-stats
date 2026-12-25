function [result, err] = wstat(on_counts, off_counts, model_signal, tau)
% W-stat for an on region with an off region of known background.
% Usage: result = ricemath.physstats.wstat(on_counts, off_counts, model_signal, tau)
% Inputs: vectors of equal length, except a scalar input.
% on_counts: whole numbers from 0 to 4294967295 (counts); vectors have one length.
% off_counts: whole numbers from 0 to 4294967295 (counts); vectors have one length.
% model_signal: real numbers; vectors have the length of the first vector input.
% tau: one real number.
% Outputs: one value, or a 1x2 array for cstat_expected [mean variance].
% Errors: vector calls throw an error that names the bad input; err is [].
% Copyright (c) 2026 Kevin J. Rice
    err = [];
    result = ricemath_physstats_mex('wstat', false, on_counts(:), off_counts(:), model_signal(:), tau);
end

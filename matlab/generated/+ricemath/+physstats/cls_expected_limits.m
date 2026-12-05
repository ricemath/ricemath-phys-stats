function result = cls_expected_limits(b, cl)
% Expected CLs limits; out points to five values.
% Usage: result = ricemath.physstats.cls_expected_limits(b, cl)
% Inputs: real numeric arrays; singleton dimensions broadcast.
% b: events.
% cl: dimensionless (Gaussian standard deviations for z and n_sigma).
% Outputs: C output order; named fields for multiple values.
% A single input selects float32; count outputs remain uint32.
% Errors: ricemath:physstats:<C kind name>, with C detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_physstats_call('cls_expected_limits', b, cl);
end

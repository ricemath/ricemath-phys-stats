function test_errors()
    % Given core errors, both public output forms preserve their text and detail.
    % Copyright (c) 2026 Kevin J. Rice
    check_error(@() ricemath.physstats.normal_sf(NaN), 257, 'invalid_input', ...
                'z', 'must not be NaN', 'invalid input z: must not be NaN');
    reason = 'the CLs denominator is below the smallest normal value';
    check_error(@() ricemath.physstats.cls_from_q(1500, 0), 2, 'no_value', ...
                '', reason, ['no value: ', reason]);
    [value, fault] = ricemath.physstats.normal_sf(single(0));
    assert(isa(value, 'single'));
    assert(isempty(fault));
    [value, fault] = ricemath.physstats.normal_sf([0, NaN]);
    assert(isempty(value));
    assert(fault.status, 257);
    [value, fault] = ricemath.physstats.p_value_from_q(single([1, -1]));
    assert(isempty(value));
    assert(fault.field, 'q');
end

function check_error(call, status, kind, field, reason, message)
    % A C error returns no result, and exposes only populated detail fields.
    % Copyright (c) 2026 Kevin J. Rice
    [value, fault] = call();
    assert(isempty(value));
    assert(fault.status, status);
    assert(fault.kind_name, kind);
    assert(fault.field, field);
    assert(fault.reason, reason);
    assert(fault.message, message);
    assert(fault.code, status);
    assert(fault.set, uint32(0));
    assert(sort(fieldnames(fault)), ...
           sort({'status'; 'kind_name'; 'message'; 'code'; 'set'; 'field'; 'reason'}));
    caught = false;
    try
        call();
    catch thrown
        caught = true;
        assert(thrown.identifier, ['ricemath:physstats:', kind]);
        assert(thrown.message, message);
    end
    assert(caught);
end

%!test
%! test_errors();

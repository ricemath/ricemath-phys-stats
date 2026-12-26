function test_measured()
    % Verify measured inputs: reference agreement, plain bits, errors, limits and coverage.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    check_reference(fullfile(root, 'tests', 'data', 'uncertain_reference.tsv'));
    check_plain_bits();
    check_errors();
    check_limits();
    check_coverage(root);
end

function check_reference(path)
    % Compare value, std_dev and gradient with each reference row, exact and measured.
    rows = strsplit(strtrim(fileread(path)), '\n');
    for index = 1:numel(rows)
        if rows{index}(1) == '#'
            continue
        end
        cols = strsplit(rows{index}, '\t');
        name = cols{1};
        [counts, output] = split_counts(name, cols{2});
        x = sscanf(strrep(cols{3}, ';', ' '), '%f')';
        expected = sscanf(cols{4}, '%f');
        slope = sscanf(strrep(cols{5}, ';', ' '), '%f')';
        plain = call_with(name, counts, num2cell(x));
        exact = call_with(name, counts, cellfun(@(v) struct('value', v, 'std_dev', 0), ...
                                                num2cell(x), 'UniformOutput', false));
        assert(exact.value(output) == pick(plain, output), [name, ': nominal bits']);
        assert(exact.std_dev(output), 0, [name, ': exact inputs give zero deviation']);
        assert(abs(exact.value(output) - expected) <= 1e-9 * max(abs(expected), 1e-300), name);
        gap = max(abs(exact.gradient(output, :) - slope));
        assert(gap <= 1e-8 * max(abs(slope)) + 1e-300, ...
               sprintf('%s row %d: gradient', name, index));
        dev = 1e-6 * max(abs(x), 1e-3);
        mixed = num2cell(x);
        mixed{1} = struct('value', x(1), 'std_dev', dev(1));
        got = call_with(name, counts, mixed);
        want = abs(slope(1)) * dev(1);
        assert(abs(got.std_dev(output) - want) <= ...
               1e-6 * want + 1e-9 * dev(1) * max(abs(slope)), ...
               [name, ': deviation from the gradient']);
    end
end

function [counts, output] = split_counts(name, text)
    % Decode column 2: n_on:n_off, n:output, n, or the output index when there is no count.
    parts = sscanf(strrep(text, ':', ' '), '%f')';
    output = 1;
    counts = {};
    if any(strcmp(name, {'li_ma_z', 'onoff_profile_b', 'onoff_q'}))
        counts = num2cell(parts);
    elseif any(strcmp(name, {'cls_values', 'discovery_p_value'}))
        counts = {parts(1)};
        output = parts(2) + 1;
        if strcmp(name, 'discovery_p_value')
            counts = {parts(1)};
        end
    elseif any(strcmp(name, {'cls_upper_limit', 'lr_discovery_z'}))
        counts = {parts(1)};
    else
        output = parts(1) + 1;
    end
end

function result = call_with(name, counts, reals)
    % Call a function by name through the package.
    args = [counts, reals];
    result = feval(['ricemath.physstats.', name], args{:});
end

function value = pick(plain, output)
    % Take one output of a plain result (struct of named outputs or one array).
    if isstruct(plain)
        names = fieldnames(plain);
        value = plain.(names{output});
    else
        value = plain;
    end
end

function check_plain_bits()
    % A plain call is the same before and after the measured path exists.
    value = ricemath.physstats.normal_sf(1.5);
    assert(isa(value, 'double') && value == ricemath.physstats.normal_sf(double(1.5)));
    assert(isa(ricemath.physstats.normal_sf(single(1.5)), 'single'));
end

function check_errors()
    % Struct arrays, bad nominal inputs and bad deviations are refused with a reason.
    bad = {repmat(struct('value', 1, 'std_dev', 0.1), 1, 2), 'a struct array'; ...
           struct('value', 1, 'std_dev', -1), 'std_dev'; ...
           struct('value', 1, 'std_dev', Inf), 'std_dev'; ...
           struct('value', 1, 'std_dev', NaN), 'std_dev'; ...
           struct('value', 1), 'record'; ...
           struct('value', 'a', 'std_dev', 0), 'value'};
    for index = 1:size(bad, 1)
        caught = '';
        try
            ricemath.physstats.normal_sf(bad{index, 1});
        catch fault
            caught = fault.message;
            assert(strcmp(fault.identifier, 'ricemath:physstats:invalid_input'));
        end
        assert(~isempty(strfind(caught, bad{index, 2})), bad{index, 2});
    end
    caught = false;
    try
        ricemath.physstats.poisson_pmf(-1, struct('value', 2, 'std_dev', 0.1));
    catch
        caught = true;
    end
    assert(caught);
    caught = false;
    try
        ricemath.physstats.z_from_p(struct('value', 2, 'std_dev', 0.1));
    catch
        caught = true;
    end
    assert(caught);
end

function check_limits()
    % An interval that leaves its range warns with near_limit and still returns a result.
    lastwarn('');
    result = ricemath.physstats.z_from_p(struct('value', 3e-308, 'std_dev', 1e-308));
    [~, identifier] = lastwarn();
    assert(strcmp(identifier, 'ricemath:physstats:near_limit'));
    assert(isfinite(result.value) && isfinite(result.std_dev));
    lastwarn('');
    ricemath.physstats.z_from_p(struct('value', 0.3, 'std_dev', 0.01));
    assert(isempty(lastwarn()));
end

function check_coverage(root)
    % Every function with a measured form accepts a record, and none is missed.
    generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    [status, listed] = system(['python3 -I "', generator, '" --list-measured']);
    assert(status, 0);
    names = strsplit(strtrim(listed), '\n');
    scope = fileread(fullfile(root, 'docs', 'uncertainty-scope.md'));
    for name = names
        wanted = ~isempty(strfind(scope, ['| `', name{1}, '_propagate` | in scope']));
        count = nargin(['ricemath.physstats.', name{1}]);
        args = repmat({struct('value', 1, 'std_dev', 0)}, 1, count);
        message = '';
        try
            ricemath.physstats.(name{1})(args{:});
        catch fault
            message = fault.message;
        end
        assert(wanted ~= ~isempty(strfind(message, 'no measured form')), name{1});
    end
end

%!test
%! test_measured();

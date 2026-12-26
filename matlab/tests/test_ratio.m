function test_ratio()
    % Given the oracle rows of tests/data/count_ratio.tsv, the limits agree within the
    % tolerance of the Rust test, and a limit that does not exist is NaN with the kind absent_limit.
    % Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    path = fullfile(here, '..', '..', 'tests', 'data', 'count_ratio.tsv');
    lines = strsplit(strtrim(fileread(path)), '\n');
    rows = 0;
    absent = 0;
    for index = 1:numel(lines)
        line = strtrim(lines{index});
        if isempty(line) || line(1) == '#'
            continue
        end
        cols = strsplit(line, '\t');
        parts = strsplit(cols{2}, '|');
        args = str2double(parts(1:5));
        method = find(strcmp(parts{6}, {'exact', 'wilson', 'bayes'})) - 1;
        priors = [1, 1];
        if numel(parts) >= 8
            priors = str2double(parts(7:8));
        end
        want = strsplit(cols{3}, ' ');
        if strcmp(cols{1}, 'ratio')
            [r, err] = ricemath.physstats.count_ratio_interval(args(1), args(2), args(3), ...
                args(4), args(5), method, priors(1), priors(2));
        else
            [r, err] = ricemath.physstats.hardness_ratio_interval(args(1), args(2), args(3), ...
                args(4), args(5), method, priors(1), priors(2));
        end
        assert(near(r.lower, str2double(want{1})), ['lower ', line]);
        if strcmp(want{2}, 'none')
            assert(isnan(r.upper), ['upper is NaN ', line]);
            assert(strcmp(err.kind_name, 'absent_limit'), ['kind ', line]);
            absent = absent + 1;
        else
            assert(isempty(err), ['no status ', line]);
            assert(near(r.upper, str2double(want{2})), ['upper ', line]);
        end
        rows = rows + 1;
    end
    assert(rows > 0 && absent > 0);
    % One output: the NaN is returned and no error is raised.
    r = ricemath.physstats.count_ratio_interval(3, 0, 1, 1, 0.9, 0, 1, 1);
    assert(isnan(r.upper) && r.lower > 0);
    % Hardness has no absent limit: its upper limit is 1.
    r = ricemath.physstats.hardness_ratio_interval(3, 0, 1, 1, 0.9, 0, 1, 1);
    assert(r.upper == 1);
    [value, fault] = ricemath.physstats.count_ratio_interval(0, 0, 1, 1, 0.9, 0, 1, 1);
    assert(isempty(value));
    assert(strcmp(fault.kind_name, 'invalid_input'));
end

function result = near(got, want)
    % Compare with the tolerance of the Rust test.
    % Copyright (c) 2026 Kevin J. Rice
    result = abs(got - want) <= 1e-9 + 1e-9 * abs(want);
end

%!test
%! test_ratio();

function test_z_bi_fc_gauss()
    % Given the reference rows of tests/data/z_bi_fc_gauss.tsv,
    % the bound functions agree and bad input is reported.
    % Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    path = fullfile(here, '..', '..', 'tests', 'data', 'z_bi_fc_gauss.tsv');
    lines = strsplit(strtrim(fileread(path)), '\n');
    rows = 0;
    for index = 1:numel(lines)
        line = strtrim(lines{index});
        if isempty(line) || line(1) == '#'
            continue
        end
        cols = strsplit(line, '\t');
        args = str2double(strsplit(cols{2}, '|'));
        want = str2double(strsplit(cols{3}, ' '));
        switch cols{1}
            case 'zbi'
                p = ricemath.physstats.onoff_p_bi(args(1), args(2), args(3));
                assert(abs(p - want(1)) <= 1e-11 * abs(want(1)), ['onoff_p_bi ', cols{2}]);
                if args(1) > 0
                    z = ricemath.physstats.onoff_z_bi(args(1), args(2), args(3));
                    tol = 1e-11 * max(1, abs(want(2)));
                    assert(abs(z - want(2)) <= tol, ['onoff_z_bi ', cols{2}]);
                end
            case 'fcacc'
                r = ricemath.physstats.fc_gauss_acceptance(args(1), args(2));
                ok = near(r.lower, want(1)) && near(r.upper, want(2));
                assert(ok, ['fc_gauss_acceptance ', cols{2}]);
            case 'fcint'
                r = ricemath.physstats.fc_gauss_interval(args(1), args(2));
                ok = near(r.lower, want(1)) && near(r.upper, want(2));
                assert(ok, ['fc_gauss_interval ', cols{2}]);
                s = ricemath.physstats.fc_gauss_interval_sigma(2 * args(1), 2, args(2));
                assert(near(s.upper, 2 * want(2)), ['fc_gauss_interval_sigma ', cols{2}]);
            otherwise
                continue
        end
        rows = rows + 1;
    end
    assert(rows > 0);
    [value, fault] = ricemath.physstats.onoff_p_bi(3, 3, 0);
    assert(isempty(value));
    assert(fault.kind_name, 'invalid_input');
    [value, fault] = ricemath.physstats.fc_gauss_interval(1, 2);
    assert(isempty(value));
    assert(fault.kind_name, 'invalid_input');
    [value, fault] = ricemath.physstats.fc_gauss_interval_sigma(1, 0, 0.9);
    assert(isempty(value));
    assert(fault.kind_name, 'invalid_input');
end

function result = near(got, want)
    % Compare with the tolerance of the Rust test; equal infinities match.
    % Copyright (c) 2026 Kevin J. Rice
    result = isequal(got, want) || abs(got - want) <= 1e-10 * max(1, abs(want));
end

%!test
%! test_z_bi_fc_gauss();

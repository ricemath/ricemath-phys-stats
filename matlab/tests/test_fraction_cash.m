function test_fraction_cash()
    % Given reference rows, the beta and fraction wrappers agree within the Rust test tolerance.
    % Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    path = fullfile(here, '..', '..', 'tests', 'data', 'fraction_cash.tsv');
    lines = strsplit(strtrim(fileread(path)), '\n');
    names = struct('beta_cdf', 'beta_cdf', 'beta_quantile', 'beta_quantile', ...
                   'bayes', 'fraction_interval_bayes', 'median', 'fraction_median_bayes', ...
                   'exact', 'fraction_interval_exact', 'wilson', 'fraction_interval_wilson');
    tolerance = struct('beta_cdf', 1e-9, 'beta_quantile', 1e-12, 'bayes', 1e-11, ...
                       'median', 1e-11, 'exact', 1e-10, 'wilson', 1e-10);
    checked = 0;
    for index = 1:numel(lines)
        if isempty(lines{index}) || lines{index}(1) == '#'
            continue
        end
        cols = strsplit(lines{index}, '\t');
        if ~isfield(names, cols{1})
            continue
        end
        args = num2cell(str2double(strsplit(cols{2}, '|')));
        want = str2double(strsplit(strtrim(cols{3}), ' '));
        got = feval(['ricemath.physstats.', names.(cols{1})], args{:});
        if isstruct(got)
            got = cell2mat(struct2cell(got));
        end
        bound = tolerance.(cols{1}) * abs(want(:)) + 1e-14;
        assert(all(abs(double(got(:)) - want(:)) <= bound), lines{index});
        checked = checked + 1;
    end
    assert(checked > 0);
    % One invalid input returns an error record and throws with one output.
    [result, fault] = ricemath.physstats.beta_cdf(2, 1, 1);
    assert(isempty(result));
    assert(fault.status ~= 0);
    failed = false;
    try
        ricemath.physstats.beta_cdf(2, 1, 1);
    catch
        failed = true;
    end
    assert(failed);
end

%!test
%! test_fraction_cash();

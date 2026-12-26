function test_count_ratio()
    % Given oracle rows, the ratio and hardness wrappers agree and an absent limit is reported.
    % Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    path = fullfile(here, '..', '..', 'tests', 'data', 'count_ratio.tsv');
    lines = strsplit(strtrim(fileread(path)), '\n');
    names = struct('ratio', 'count_ratio_interval', 'hardness', 'hardness_ratio_interval');
    methods = struct('exact', 0, 'wilson', 1, 'bayes', 2);
    checked = 0;
    absent = 0;
    for index = 1:numel(lines)
        cols = strsplit(lines{index}, '\t');
        if isempty(lines{index}) || lines{index}(1) == '#' || ~isfield(names, cols{1})
            continue
        end
        fields = strsplit(cols{2}, '|');
        args = [str2double(fields(1:5)), methods.(fields{6}), str2double(fields(7:end)), 1, 1];
        args = num2cell(args(1:8));
        want = strsplit(strtrim(cols{3}), ' ');
        name = ['ricemath.physstats.', names.(cols{1})];
        if strcmp(want{2}, 'none')
            [result, fault] = feval(name, args{:});
            assert(isnan(result.upper), lines{index});
            low = str2double(want{1});
            assert(abs(result.lower - low) <= 1e-10 * abs(low) + 1e-14, lines{index});
            assert(strcmp(fault.kind_name, 'absent_limit'), lines{index});
            absent = absent + 1;
        else
            got = feval(name, args{:});
            low = str2double(want{1});
            high = str2double(want{2});
            assert(abs(got.lower - low) <= 1e-10 * abs(low) + 1e-14, lines{index});
            assert(abs(got.upper - high) <= 1e-10 * abs(high) + 1e-14, lines{index});
        end
        checked = checked + 1;
    end
    assert(checked > 0);
    assert(absent > 0);
    % Both counts 0 is invalid input and throws with one output.
    failed = false;
    try
        ricemath.physstats.count_ratio_interval(0, 0, 1, 1, 0.9, 0, 1, 1);
    catch fault
        failed = strcmp(fault.identifier, 'ricemath:physstats:invalid_input');
    end
    assert(failed);
end

%!test
%! test_count_ratio();
